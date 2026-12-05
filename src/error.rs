//! HTTP failures, transport errors, and invalid local arguments.

use std::{fmt, sync::LazyLock};

use laravel::http::client;
use serde_json::{Map, Value};
use thiserror::Error;

pub type Result<T> = std::result::Result<T, LexwareOfficeException>;

/// The status, message and complete object returned by Lexware Office.
#[derive(Debug)]
pub struct HttpFailure {
    pub status: Option<u16>,
    pub message: String,
    pub error: Map<String, Value>,
}

impl fmt::Display for HttpFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

/// Failures reported by the Lexware Office client. Match variants to handle individual cases.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LexwareOfficeException {
    #[error("{0}")]
    Validation(HttpFailure),
    #[error("{0}")]
    Unauthorized(HttpFailure),
    #[error("{0}")]
    NotFound(HttpFailure),
    #[error("{0}")]
    Conflict(HttpFailure),
    #[error("{0}")]
    RateLimited(HttpFailure),
    #[error("{0}")]
    Server(HttpFailure),
    #[error("Unable to reach Lexware Office.")]
    Connection(#[source] client::ConnectionError),
    #[error("Subscription {deleted_id} was deleted but its replacement could not be created.")]
    SubscriptionReplacementFailed {
        deleted_id: String,
        #[source]
        source: Box<Self>,
    },
    #[error("{0}")]
    Unexpected(HttpFailure),
    #[error("Invalid successful response from Lexware Office (HTTP {status}).")]
    MalformedResponse {
        status: u16,
        #[source]
        source: serde_json::Error,
    },
    #[error("Unable to update the Lexware Office pacing counter.")]
    Cache(#[source] Box<dyn std::error::Error + Send + Sync>),
    #[error("Unable to prepare the Lexware Office HTTP request.")]
    Request(#[source] client::Error),
    #[error("Unable to encode the Lexware Office JSON request.")]
    Encode(#[source] serde_json::Error),
    #[error("Unable to encode the multipart upload.")]
    Multipart(#[source] client::reqwest::Error),
    #[error("{0}")]
    InvalidArgument(&'static str),
    #[error("{0}")]
    Configuration(String),
}

impl LexwareOfficeException {
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::MalformedResponse { status, .. } => Some(*status),
            Self::SubscriptionReplacementFailed { source, .. } => source.status(),
            _ => self.http_failure().and_then(|failure| failure.status),
        }
    }

    /// The upstream error object, or an empty map when no object was returned.
    pub fn error(&self) -> &Map<String, Value> {
        static EMPTY: LazyLock<Map<String, Value>> = LazyLock::new(Map::new);
        match self {
            Self::SubscriptionReplacementFailed { source, .. } => source.error(),
            _ => self.http_failure().map_or(&EMPTY, |failure| &failure.error),
        }
    }

    /// The original issue objects from either Lexware validation format.
    pub fn issues(&self) -> Vec<&Value> {
        let Self::Validation(failure) = self else {
            return Vec::new();
        };
        failure
            .error
            .get("details")
            .filter(|value| !value.is_null())
            .or_else(|| failure.error.get("IssueList"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|issue| issue.is_object())
            .collect()
    }

    fn http_failure(&self) -> Option<&HttpFailure> {
        match self {
            Self::Validation(failure)
            | Self::Unauthorized(failure)
            | Self::NotFound(failure)
            | Self::Conflict(failure)
            | Self::RateLimited(failure)
            | Self::Server(failure)
            | Self::Unexpected(failure) => Some(failure),
            _ => None,
        }
    }
}
