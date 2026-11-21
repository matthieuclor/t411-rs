use std::{env, fmt, time::Duration};

use reqwest::{RequestBuilder, StatusCode, Url, header::RETRY_AFTER};
use serde::{Serialize, de::DeserializeOwned};

use crate::Error;

const BASE_URL: &str = "https://c411.org/api";
const TIMEOUT: Duration = Duration::from_secs(30);
pub(crate) const NONE: &[(&str, &str)] = &[];

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: String,
    passkey: Option<String>,
    timeout: Duration,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl Client {
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_base_url(token, BASE_URL)
    }

    /// Creates a client with an API base URL, including the `/api` prefix.
    pub fn with_base_url(token: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            http: reqwest::Client::new(),
            base_url: base_url.into().trim_end_matches('/').to_owned(),
            token: token.into(),
            passkey: None,
            timeout: TIMEOUT,
        }
    }

    /// Reads the required API token and optional tracker passkey from the environment.
    pub fn from_env() -> Result<Self, Error> {
        let token = env::var("T411_API_TOKEN")
            .ok()
            .filter(|token| !token.trim().is_empty())
            .ok_or(Error::MissingToken)?;
        let mut client = Self::new(token);
        client.passkey = env::var("T411_API_PASSKEY")
            .ok()
            .filter(|passkey| !passkey.trim().is_empty());
        Ok(client)
    }

    /// Configures the tracker passkey for use by the caller.
    pub fn with_passkey(mut self, passkey: impl Into<String>) -> Self {
        self.passkey = Some(passkey.into());
        self
    }

    /// Returns the configured tracker passkey, if any.
    pub fn passkey(&self) -> Option<&str> {
        self.passkey.as_deref()
    }

    /// Returns the primary tracker announce URL for creating a new torrent.
    pub fn announce_url(&self) -> Option<Url> {
        self.tracker_url("https://c411.org/announce")
    }

    /// Returns the backup tracker announce URL.
    pub fn backup_announce_url(&self) -> Option<Url> {
        self.tracker_url("https://tk.c411.tw/announce")
    }

    fn tracker_url(&self, base: &str) -> Option<Url> {
        let passkey = self.passkey()?.trim();
        if passkey.is_empty() || matches!(passkey, "." | "..") {
            return None;
        }
        let mut url = Url::parse(base).ok()?;
        url.path_segments_mut().ok()?.push(passkey);
        Some(url)
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &(impl Serialize + ?Sized),
    ) -> Result<T, Error> {
        self.send(self.request(reqwest::Method::GET, path).query(query))
            .await
    }

    pub(crate) fn request(&self, method: reqwest::Method, path: &str) -> RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base_url))
            .bearer_auth(&self.token)
            .timeout(self.timeout)
    }

    pub(crate) async fn send<T: DeserializeOwned>(
        &self,
        request: RequestBuilder,
    ) -> Result<T, Error> {
        let response = request.send().await?;
        let status = response.status();

        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .map(Duration::from_secs);
            return Err(Error::RateLimited { retry_after });
        }

        let body = response.bytes().await?;
        if !status.is_success() {
            let message = serde_json::from_slice::<serde_json::Value>(&body)
                .ok()
                .and_then(|error| {
                    error
                        .get("message")
                        .or_else(|| error.get("error"))
                        .and_then(|message| message.as_str())
                        .map(str::to_owned)
                })
                .unwrap_or_default();
            return Err(Error::Api {
                status: status.as_u16(),
                message,
            });
        }
        serde_json::from_slice(&body).map_err(Error::Decode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_tracker_urls_from_the_passkey() {
        let client = Client::new("api-token");
        assert!(client.announce_url().is_none());
        assert!(client.backup_announce_url().is_none());

        let client = client.with_passkey("test-passkey");
        assert_eq!(
            client.announce_url().unwrap().as_str(),
            "https://c411.org/announce/test-passkey"
        );
        assert_eq!(
            client.backup_announce_url().unwrap().as_str(),
            "https://tk.c411.tw/announce/test-passkey"
        );
    }

    #[test]
    fn treats_the_passkey_as_one_path_segment() {
        let client = Client::new("api-token").with_passkey("a/b?c#d");
        assert_eq!(
            client.announce_url().unwrap().as_str(),
            "https://c411.org/announce/a%2Fb%3Fc%23d"
        );
        assert!(client.with_passkey(" ").announce_url().is_none());
    }
}
