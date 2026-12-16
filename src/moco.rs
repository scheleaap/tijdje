//! The adapter to Moco, the time-tracking service that a Moco sync books
//! worked time in: it implements the App's [`crate::app::ports::Moco`] port.

mod errors;
pub mod http;

/// What Tijdje needs to reach a Moco account: from the config file's
/// `moco.account` and `moco.api_key` (see [`crate::config`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MocoCredentials {
    /// The account's subdomain, as in `{account}.mocoapp.com`.
    pub account: String,
    /// The user's API key.
    pub api_key: String,
}

/// The Moco project that worked time on [`crate::domain::SYNCED_PROJECT`] is
/// booked on.
pub const MOCO_PROJECT_ID: u64 = 949_153_338;

/// The task of [`MOCO_PROJECT_ID`] that worked time is booked on.
pub const MOCO_TASK_ID: u64 = 38_277_351;
