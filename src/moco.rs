//! Access to Moco, the time-tracking service that a Moco sync books worked
//! time in.

/// What Tijdje needs to reach a Moco account: from the environment
/// variables `TIJDJE_MOCO_ACCOUNT` and `TIJDJE_MOCO_API_KEY`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MocoCredentials {
    /// The account's subdomain, as in `{account}.mocoapp.com`.
    pub account: String,
    /// The user's API key.
    pub api_key: String,
}
