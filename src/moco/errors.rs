//! How the HTTP adapter maps Moco's failures to a [`MocoError`]: HTTP
//! statuses, Moco's validation errors and failed transports.

use std::collections::BTreeMap;

use serde::Deserialize;
use ureq::{Body, http::Response};

use crate::app::ports::MocoError;

/// Returns the error for `response`, if its status is not a success.
pub(super) fn check_status(response: &mut Response<Body>) -> Result<(), MocoError> {
    match response.status().as_u16() {
        200..=299 => Ok(()),
        401 | 403 => Err(MocoError(
            "Moco rejected the API key in moco.api_key".to_owned(),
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

/// The body of a 422 response, in one of the shapes Moco documents or was
/// seen to send.
#[derive(Deserialize)]
#[serde(untagged)]
enum Refusal {
    Errors {
        errors: Errors,
    },
    Message {
        message: String,
    },
    /// Messages by field without an `errors` wrapper, as Moco answers a
    /// create, e.g. `{"date": ["bitte ausfüllen"]}`.
    ByField(BTreeMap<String, FieldErrors>),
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

/// The most characters of an answer in an unknown shape that are shown.
const MAX_ANSWER_CHARS: usize = 300;

/// Returns the error for a 422 response with `body`: Moco's own message,
/// e.g. that the day is locked or the activity is billed. An answer in a
/// shape Moco doesn't document is shown as it is, shortened, so Moco's
/// reason is never lost.
fn refusal(body: &mut Body) -> MocoError {
    body.read_to_string()
        .map(|text| {
            MocoError(serde_json::from_str::<Refusal>(&text).map_or_else(
                |_| format!("Moco's answer: {}", shortened(text.trim())),
                Refusal::reason,
            ))
        })
        .unwrap_or_else(transport_error)
}

/// Returns `text`, cut with `…` after [`MAX_ANSWER_CHARS`] characters.
fn shortened(text: &str) -> String {
    match text.char_indices().nth(MAX_ANSWER_CHARS) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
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
            }
            | Self::ByField(fields) => by_field(fields),
        }
    }
}

/// Returns the messages of `fields` as one line, in field order.
fn by_field(fields: BTreeMap<String, FieldErrors>) -> String {
    fields
        .into_iter()
        .map(|(field, errors)| format!("{field}: {}", errors.joined()))
        .collect::<Vec<_>>()
        .join("; ")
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
pub(super) fn transport_error(error: ureq::Error) -> MocoError {
    MocoError(match error {
        ureq::Error::Timeout(_) => "Moco did not answer in time".to_owned(),
        ureq::Error::Json(error) => format!("Moco sent an unexpected answer: {error}"),
        error => format!("Could not reach Moco: {error}"),
    })
}
