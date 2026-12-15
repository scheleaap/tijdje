//! The production [`Moco`]: Moco's HTTP API, reached with a blocking
//! client.

use std::{collections::BTreeMap, iter, thread, time::Duration};

use jiff::civil::Date;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use ureq::{
    Body, SendBody,
    http::{Method, Request, Response},
};

use super::{MOCO_PROJECT_ID, MOCO_TASK_ID, MocoCredentials};
use crate::{
    app::{
        AppEvent,
        ports::{Moco, MocoError, RequestId},
    },
    domain::{ActivityId, ActivityWrite, BookedActivity, Seconds, SyncRange},
    events::EventSender,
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
            id: ActivityId(activity.id),
            date: activity.date,
            seconds: Seconds(activity.seconds),
        }
    }
}

/// The body of `POST /activities`: without a description, so Moco leaves it
/// empty.
#[derive(Serialize)]
struct NewActivity {
    date: Date,
    project_id: u64,
    task_id: u64,
    seconds: i64,
}

/// The body of `PUT /activities/{id}`: only the duration, so Moco keeps the
/// other fields, the description among them.
#[derive(Serialize)]
struct DurationChange {
    seconds: i64,
}

/// How long a request to Moco may take before it fails, so a hanging Moco
/// doesn't keep the Sync dialog's spinner going for long.
const TIMEOUT: Duration = Duration::from_secs(10);

/// The production [`Moco`]: runs each request on its own thread with a
/// [`MocoClient`] and posts the result to the event queue (ADR-0004).
#[derive(Debug)]
pub struct HttpMoco {
    client: MocoClient,
    sender: EventSender<AppEvent>,
}

impl HttpMoco {
    /// Creates a Moco that sends requests with `client` and results to
    /// `sender`.
    pub fn new(client: MocoClient, sender: EventSender<AppEvent>) -> Self {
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
            });
        });
    }

    fn write_day(&mut self, request: RequestId, writes: Vec<ActivityWrite>) {
        let (client, sender) = (self.client.clone(), self.sender.clone());
        thread::spawn(move || {
            let result = client.write_day(&writes);
            // Without a queue, the app has quit and nobody waits for it.
            sender.send(AppEvent::DayWritten { request, result });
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
    /// [`MOCO_TASK_ID`] from the first to the last day of `range`, from all
    /// pages.
    ///
    /// # Errors
    ///
    /// Returns why Moco could not be asked or refused to answer, also when
    /// it points to a next page outside the base URL: that page would get
    /// the API key.
    pub fn booked_activities(&self, range: SyncRange) -> Result<Vec<BookedActivity>, MocoError> {
        let user: Session = self.get(&self.url("session"))?.content;
        let first_page = self.get(&self.url(&format!(
            "activities?from={}&to={}&user_id={}&project_id={MOCO_PROJECT_ID}&task_id={MOCO_TASK_ID}",
            range.first, range.last, user.id
        )));
        let pages = iter::successors(Some(first_page), |page: &Result<Page<Vec<Activity>>, _>| {
            let next = page.as_ref().ok()?.next.as_deref()?;
            Some(self.get_next_page(next))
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

    /// Makes `writes`, one day's reconcile decision, in order, stopping at
    /// the first that fails.
    ///
    /// # Errors
    ///
    /// Returns why the first failed write could not be made.
    pub fn write_day(&self, writes: &[ActivityWrite]) -> Result<(), MocoError> {
        writes.iter().try_for_each(|write| self.write(write))
    }

    /// Makes `write` with one request.
    fn write(&self, write: &ActivityWrite) -> Result<(), MocoError> {
        let (method, path, body) = match *write {
            ActivityWrite::Create { date, seconds } => (
                Method::POST,
                "activities".to_owned(),
                json(&NewActivity {
                    date,
                    project_id: MOCO_PROJECT_ID,
                    task_id: MOCO_TASK_ID,
                    seconds: seconds.0,
                })?,
            ),
            ActivityWrite::Update { id, seconds } => (
                Method::PUT,
                format!("activities/{id}"),
                json(&DurationChange { seconds: seconds.0 })?,
            ),
            ActivityWrite::Delete { id } => {
                (Method::DELETE, format!("activities/{id}"), SendBody::none())
            }
        };
        self.send(method, &self.url(&path), body).map(drop)
    }

    /// Returns the URL of `path`, relative to the base URL.
    fn url(&self, path: &str) -> String {
        format!("{}/{path}", self.base_url)
    }

    /// Returns the next page at `url`, if it is below the base URL.
    fn get_next_page<T: DeserializeOwned>(&self, url: &str) -> Result<Page<T>, MocoError> {
        if url.starts_with(&self.url("")) {
            self.get(url)
        } else {
            Err(MocoError(format!(
                "Moco pointed to a next page outside {}",
                self.base_url
            )))
        }
    }

    /// Gets `url` and returns the JSON body of the response, with the URL
    /// of the next page if there is one.
    fn get<T: DeserializeOwned>(&self, url: &str) -> Result<Page<T>, MocoError> {
        let mut response = self.send(Method::GET, url, SendBody::none())?;
        let next = response
            .headers()
            .get("Link")
            .and_then(|link| link.to_str().ok())
            .and_then(next_page_url);
        let content = response.body_mut().read_json().map_err(transport_error)?;
        Ok(Page { content, next })
    }

    /// Sends a `method` request to `url` with the API key and `body`.
    /// Returns the response if its status is a success.
    fn send(&self, method: Method, url: &str, body: SendBody) -> Result<Response<Body>, MocoError> {
        let request = Request::builder()
            .method(method)
            .uri(url)
            .header("Authorization", &self.authorization)
            .body(body)
            .map_err(|error| transport_error(error.into()))?;
        let mut response = self.agent.run(request).map_err(transport_error)?;
        check_status(&mut response)?;
        Ok(response)
    }
}

/// Returns `value` as a JSON body.
fn json(value: &impl Serialize) -> Result<SendBody<'static>, MocoError> {
    SendBody::from_json(value).map_err(transport_error)
}

/// Returns the error for `response`, if its status is not a success.
fn check_status(response: &mut Response<Body>) -> Result<(), MocoError> {
    match response.status().as_u16() {
        200..=299 => Ok(()),
        401 | 403 => Err(MocoError(
            "Moco rejected the API key in TIJDJE_MOCO_API_KEY".to_owned(),
        )),
        422 => Err(refusal(response.body_mut())),
        429 => Err(MocoError(
            "Too many requests to Moco: try again in a minute".to_owned(),
        )),
        status => Err(MocoError(format!(
            "Moco answered with HTTP status {status}"
        ))),
    }
}

/// The body of a 422 response, in one of the shapes Moco documents.
#[derive(Deserialize)]
#[serde(untagged)]
enum Refusal {
    Errors { errors: Errors },
    Message { message: String },
}

/// Moco's validation errors: a list of messages, or messages by field.
#[derive(Deserialize)]
#[serde(untagged)]
enum Errors {
    List(Vec<String>),
    ByField(BTreeMap<String, FieldErrors>),
}

/// The validation errors of one field.
#[derive(Deserialize)]
#[serde(untagged)]
enum FieldErrors {
    One(String),
    Many(Vec<String>),
}

/// Returns the error for a 422 response with `body`: Moco's own message,
/// e.g. that the day is locked or the activity is billed.
fn refusal(body: &mut Body) -> MocoError {
    body.read_json::<Refusal>()
        .map(|refusal| MocoError(refusal.reason()))
        .unwrap_or_else(transport_error)
}

impl Refusal {
    /// Returns Moco's reason as one line; errors by field are in field
    /// order.
    fn reason(self) -> String {
        match self {
            Self::Message { message } => message,
            Self::Errors {
                errors: Errors::List(messages),
            } => messages.join("; "),
            Self::Errors {
                errors: Errors::ByField(fields),
            } => fields
                .into_iter()
                .map(|(field, errors)| format!("{field}: {}", errors.joined()))
                .collect::<Vec<_>>()
                .join("; "),
        }
    }
}

impl FieldErrors {
    /// Returns the field's messages as one phrase.
    fn joined(self) -> String {
        match self {
            Self::One(message) => message,
            Self::Many(messages) => messages.join(", "),
        }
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
