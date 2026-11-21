use serde_json::{Value, json};
use t411_rs::{Client, Error, TmdbType, Upload};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::*};

fn client(server: &MockServer) -> Client {
    Client::with_base_url("test-token", format!("{}/api/", server.uri()))
        .with_passkey("test-passkey")
}

fn fixture(contents: &str) -> Value {
    serde_json::from_str(contents).unwrap()
}

#[tokio::test]
async fn profile_round_trips() {
    let server = MockServer::start().await;
    let expected = fixture(include_str!("fixtures/profile.json"));
    let client = client(&server);
    Mock::given(method("GET"))
        .and(path("/api/user/profile"))
        .and(header("authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&expected))
        .expect(1)
        .mount(&server)
        .await;

    let profile = client.profile().details().await.unwrap();
    assert_eq!(serde_json::to_value(profile).unwrap(), expected);
    assert_eq!(client.passkey(), Some("test-passkey"));
    let debug = format!("{client:?}");
    assert!(!debug.contains("test-passkey"));
    assert!(!debug.contains("test-token"));
}

#[tokio::test]
async fn categories_and_options() {
    let server = MockServer::start().await;
    let client = client(&server);
    let categories = json!([{"id":1,"name":"Film","slug":"film","subcategories":[{"id":6,"name":"Film","slug":"film"}]}]);
    for payload in [categories.clone(), json!({"data": categories})] {
        Mock::given(method("GET"))
            .and(path("/api/categories"))
            .respond_with(ResponseTemplate::new(200).set_body_json(payload))
            .expect(1)
            .mount(&server)
            .await;
        let result = client.categories().list().await.unwrap();
        assert_eq!(serde_json::to_value(result).unwrap(), categories);
        server.reset().await;
    }

    let options = fixture(include_str!("fixtures/options.json"));
    Mock::given(method("GET"))
        .and(path("/api/categories/6/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&options))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.categories().options(6).await.unwrap();
    assert_eq!(serde_json::to_value(result).unwrap(), options["data"]);
}

#[tokio::test]
async fn finds_releases_by_tmdb() {
    let server = MockServer::start().await;
    let expected = fixture(include_str!("fixtures/releases.json"));
    Mock::given(method("GET"))
        .and(path("/api/torrents/by-tmdb"))
        .and(query_param("tmdbId", "27205"))
        .and(query_param("tmdbType", "movie"))
        .and(header("authorization", "Bearer test-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&expected))
        .expect(1)
        .mount(&server)
        .await;

    let releases = client(&server)
        .torrents()
        .by_tmdb(27205, TmdbType::Movie)
        .await
        .unwrap();
    assert_eq!(serde_json::to_value(releases).unwrap(), expected);
}

#[tokio::test]
async fn uploads_multipart() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/torrents"))
        .and(header("authorization", "Bearer test-token"))
        .and(header_regex(
            "content-type",
            "^multipart/form-data; boundary=",
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 1})))
        .expect(2)
        .mount(&server)
        .await;
    let mut upload = Upload::new(
        b"torrent bytes".to_vec(),
        b"nfo bytes".to_vec(),
        "Title",
        "A sufficiently long description.",
        1,
        6,
    );
    upload.html_description = true;
    upload.tmdb_data = Some(json!({"id": 27205}));
    upload.rawg_data = Some(json!({"id": 1}));
    upload.tpdb_data = Some(json!({"kind": "scene"}));
    upload.options = Some(json!({"1": [4], "2": 10}));
    assert_eq!(
        client(&server).torrents().upload(upload).await.unwrap(),
        json!({"id": 1})
    );

    let standard = Upload::new(
        b"torrent bytes".to_vec(),
        b"nfo bytes".to_vec(),
        "Title",
        "A sufficiently long description.",
        1,
        6,
    );
    client(&server).torrents().upload(standard).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    let standard_body = std::str::from_utf8(&requests[1].body).unwrap();
    assert!(!standard_body.contains("name=\"descriptionFormat\""));
    let body = std::str::from_utf8(&requests[0].body).unwrap();
    for field in [
        "torrent",
        "nfo",
        "title",
        "description",
        "categoryId",
        "subcategoryId",
        "descriptionFormat",
        "options",
        "tmdbData",
        "rawgData",
        "tpdbData",
    ] {
        assert!(body.contains(&format!("name=\"{field}\"")));
    }
    assert!(body.contains("torrent bytes"));
    assert!(body.contains("nfo bytes"));
    assert!(body.contains("{\"1\":[4],\"2\":10}"));
    assert!(!body.contains("test-passkey"));
}

#[tokio::test]
async fn handles_api_errors() {
    let server = MockServer::start().await;
    use std::error::Error as _;

    let client = client(&server);
    for response in [
        ResponseTemplate::new(403).set_body_json(json!({"message": "Missing scope"})),
        ResponseTemplate::new(401).set_body_json(json!({"error": "Invalid token"})),
        ResponseTemplate::new(429).insert_header("Retry-After", "30"),
        ResponseTemplate::new(200).set_body_string("not json"),
    ] {
        Mock::given(method("GET"))
            .and(path("/api/user/profile"))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
        let error = client.profile().details().await.unwrap_err();
        let message_text = error.to_string();
        match &error {
            Error::Api {
                status: 403,
                message,
            } => {
                assert_eq!(message, "Missing scope");
                assert_eq!(message_text, "C411 returned 403: Missing scope");
            }
            Error::Api {
                status: 401,
                message,
            } => assert_eq!(message, "Invalid token"),
            Error::RateLimited { retry_after } => {
                assert_eq!(retry_after.unwrap().as_secs(), 30);
                assert_eq!(message_text, "C411 rate limit reached");
            }
            Error::Decode(_) => {
                assert!(error.source().is_some());
                assert!(message_text.starts_with("C411 response could not be decoded:"));
            }
            error => panic!("Unexpected error: {error}"),
        }
        server.reset().await;
    }
}

#[test]
fn reads_credentials_from_env() {
    use std::{env, process::Command};

    // Set credentials in isolated processes so parallel tests keep their own environment.
    const CASE: &str = "T411_TEST_ENV_CASE";
    if let Ok(case) = env::var(CASE) {
        match case.as_str() {
            "missing" | "blank" => {
                let error = Client::from_env().unwrap_err();
                assert!(matches!(error, Error::MissingToken));
                assert_eq!(error.to_string(), "T411_API_TOKEN is missing or empty");
            }
            "no-passkey" => assert!(Client::from_env().unwrap().passkey().is_none()),
            "configured" => {
                let client = Client::from_env().unwrap();
                assert_eq!(client.passkey(), Some("test-passkey"));
                assert!(!format!("{client:?}").contains("test-token"));
            }
            _ => panic!("Unknown credentials test case"),
        }
        return;
    }

    for (case, token, passkey) in [
        ("missing", None, None),
        ("blank", Some(" "), None),
        ("no-passkey", Some("test-token"), None),
        ("configured", Some("test-token"), Some("test-passkey")),
    ] {
        let mut command = Command::new(env::current_exe().unwrap());
        command
            .args(["--exact", "reads_credentials_from_env"])
            .env(CASE, case)
            .env_remove("T411_API_TOKEN")
            .env_remove("T411_API_PASSKEY");
        if let Some(token) = token {
            command.env("T411_API_TOKEN", token);
        }
        if let Some(passkey) = passkey {
            command.env("T411_API_PASSKEY", passkey);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{case}: {:?}", output);
    }
}

#[tokio::test]
async fn reports_request_timeout() {
    use std::{error::Error as _, time::Duration};

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/user/profile"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(1)))
        .mount(&server)
        .await;

    let error = client(&server)
        .timeout(Duration::from_millis(50))
        .profile()
        .details()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Timeout));
    assert_eq!(error.to_string(), "C411 request timed out");
    assert!(error.source().is_none());
}

#[tokio::test]
async fn reports_invalid_request_url() {
    use std::error::Error as _;

    let error = Client::with_base_url("test-token", "not a URL")
        .profile()
        .details()
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Network(_)));
    assert!(error.to_string().starts_with("C411 request failed:"));
    assert!(error.source().is_some());
}
