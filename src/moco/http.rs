//! The production [`super::Moco`]: Moco's HTTP API, reached with a blocking
//! client.

use std::{iter, thread, time::Duration};

use jiff::civil::Date;
use serde::{Deserialize, de::DeserializeOwned};
use ureq::{RequestBuilder, typestate::WithoutBody};

use super::{MOCO_PROJECT_ID, MOCO_TASK_ID, Moco, MocoCredentials, MocoError, RequestId};
use crate::{
    domain::{ActivityWrite, BookedActivity, SyncRange},
    events::{AppEvent, EventSender},
};

/// A blocking client for one user's Moco account.
#[derive(Debug, Clone)]
pub struct MocoClient {
    agent: ureq::Agent,
    base_url: String,
    authorization: String,
}

/// The identity of the API key's user, from `GET /session`.
#[derive(Deserialize)]
struct Session {
    id: u64,
}

/// The fields of a Moco activity that the domain needs.
#[derive(Deserialize)]
struct Activity {
    id: u64,
    date: Date,
    seconds: i64,
}

impl From<Activity> for BookedActivity {
    fn from(activity: Activity) -> Self {
        Self {
            id: activity.id,
            date: activity.date,
            seconds: activity.seconds,
        }
    }
}

/// How long a request to Moco may take before it fails, so a hanging Moco
/// doesn't keep the Sync dialog's spinner going for long.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The production [`Moco`]: runs each request on its own thread with a
/// [`MocoClient`] and posts the result to the event queue (ADR-0004).
#[derive(Debug)]
pub struct HttpMoco {
    client: MocoClient,
    sender: EventSender,
}

impl HttpMoco {
    /// Creates a Moco that sends requests with `client` and results to
    /// `sender`.
    pub fn new(client: MocoClient, sender: EventSender) -> Self {
        Self { client, sender }
    }
}

impl Moco for HttpMoco {
    fn fetch_booked_activities(&mut self, request: RequestId, range: SyncRange) {
        let (client, sender) = (self.client.clone(), self.sender.clone());
        thread::spawn(move || {
            let activities = client.booked_activities(range);
            // Without a queue, the app has quit and nobody waits for it.
            sender.send(AppEvent::BookedActivities {
                request,
                activities,
            })
        });
    }

    /// Not implemented yet: reports every day write as failed.
    fn write_day(&mut self, request: RequestId, _writes: Vec<ActivityWrite>) {
        // Without a queue, the app has quit and nobody waits for it.
        self.sender.send(AppEvent::DayWritten {
            request,
            result: Err(MocoError(
                "Writing to Moco is not implemented yet".to_owned(),
            )),
        });
    }
}

impl MocoClient {
    /// Creates a client for the account and API key in `credentials`.
    pub fn new(credentials: &MocoCredentials) -> Self {
        Self::with_base_url(
            &format!("https://{}.mocoapp.com/api/v1", credentials.account),
            &credentials.api_key,
            TIMEOUT,
        )
    }

    /// Creates a client for the API at `base_url` (without a trailing
    /// slash) that authenticates with `api_key` and gives up on a request
    /// after `timeout`.
    pub fn with_base_url(base_url: &str, api_key: &str, timeout: Duration) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(timeout))
            .http_status_as_error(false)
            .build()
            .into();
        Self {
            agent,
            base_url: base_url.to_owned(),
            authorization: format!("Token token={api_key}"),
        }
    }

    /// Returns the user's activities on [`MOCO_PROJECT_ID`]'s task
    /// [`MOCO_TASK_ID`] from the first to the last day of `range`.
    ///
    /// # Errors
    ///
    /// Returns why Moco could not be asked or refused to answer.
    pub fn booked_activities(&self, range: SyncRange) -> Result<Vec<BookedActivity>, MocoError> {
        let user: Session = self.fetch(self.get("session"))?.content;
        let first_page = self.fetch(self.get("activities").query_pairs([
            ("from", range.first.to_string()),
            ("to", range.last.to_string()),
            ("user_id", user.id.to_string()),
            ("project_id", MOCO_PROJECT_ID.to_string()),
            ("task_id", MOCO_TASK_ID.to_string()),
        ]));
        let pages = iter::successors(Some(first_page), |page: &Result<Page<Vec<Activity>>, _>| {
            let next = page.as_ref().ok()?.next.as_deref()?;
            Some(self.fetch(self.authorized(self.agent.get(next))))
        });
        pages
            .map(|page| page.map(|page| page.content))
            .collect::<Result<Vec<_>, _>>()
            .map(|pages| {
                pages
                    .into_iter()
                    .flatten()
                    .map(BookedActivity::from)
                    .collect()
            })
    }

    /// Returns an authorized `GET` of `path`, relative to the base URL.
    fn get(&self, path: &str) -> RequestBuilder<WithoutBody> {
        self.authorized(self.agent.get(format!("{}/{path}", self.base_url)))
    }

    /// Returns `request` with the API key.
    fn authorized(&self, request: RequestBuilder<WithoutBody>) -> RequestBuilder<WithoutBody> {
        request.header("Authorization", &self.authorization)
    }

    /// Sends `request` and returns the JSON body of its response.
    fn fetch<T: DeserializeOwned>(
        &self,
        request: RequestBuilder<WithoutBody>,
    ) -> Result<Page<T>, MocoError> {
        let mut response = request.call().map_err(transport_error)?;
        check_status(response.status().as_u16())?;
        let next = response
            .headers()
            .get("Link")
            .and_then(|link| link.to_str().ok())
            .and_then(next_page_url);
        let content = response.body_mut().read_json().map_err(transport_error)?;
        Ok(Page { content, next })
    }
}

/// Returns the error for a response with `status`, if it is not a success.
fn check_status(status: u16) -> Result<(), MocoError> {
    match status {
        200..=299 => Ok(()),
        401 | 403 => Err(MocoError(
            "Moco rejected the API key in TIJDJE_MOCO_API_KEY".to_owned(),
        )),
        429 => Err(MocoError(
            "Too many requests to Moco: try again in a minute".to_owned(),
        )),
        _ => Err(MocoError(format!(
            "Moco answered with HTTP status {status}"
        ))),
    }
}

/// Returns the error for a request that got no usable response.
fn transport_error(error: ureq::Error) -> MocoError {
    MocoError(match error {
        ureq::Error::Timeout(_) => "Moco did not answer in time".to_owned(),
        ureq::Error::Json(error) => format!("Moco sent an unexpected answer: {error}"),
        error => format!("Could not reach Moco: {error}"),
    })
}

/// A response's content, and the URL of the next page if there is one.
struct Page<T> {
    content: T,
    next: Option<String>,
}

/// Returns the URL with `rel="next"` from a `Link` header, if any.
fn next_page_url(link: &str) -> Option<String> {
    link.split(',')
        .find(|part| part.contains(r#"rel="next""#))
        .and_then(|part| Some(part.split_once('<')?.1.split_once('>')?.0.to_owned()))
}
