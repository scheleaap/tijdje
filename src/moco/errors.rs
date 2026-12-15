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
pub(super) fn transport_error(error: ureq::Error) -> MocoError {
    MocoError(match error {
        ureq::Error::Timeout(_) => "Moco did not answer in time".to_owned(),
        ureq::Error::Json(error) => format!("Moco sent an unexpected answer: {error}"),
        error => format!("Could not reach Moco: {error}"),
    })
}
