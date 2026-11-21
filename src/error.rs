use std::{fmt, time::Duration};

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Network(Box<dyn std::error::Error + Send + Sync>),
    Timeout,
    MissingToken,
    Decode(serde_json::Error),
    RateLimited { retry_after: Option<Duration> },
    Api { status: u16, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(error) => write!(f, "C411 request failed: {error}"),
            Self::MissingToken => write!(f, "T411_API_TOKEN is missing or empty"),
            Self::Timeout => write!(f, "C411 request timed out"),
            Self::Decode(error) => write!(f, "C411 response could not be decoded: {error}"),
            Self::RateLimited { .. } => write!(f, "C411 rate limit reached"),
            Self::Api { status, message } => write!(f, "C411 returned {status}: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Network(error) => Some(error.as_ref()),
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else {
            Self::Network(Box::new(error.without_url()))
        }
    }
}
