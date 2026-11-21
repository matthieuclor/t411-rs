# t411-rs

An asynchronous Rust client for the C411 API.

## Authentication

Set `T411_API_TOKEN` to the API token. `Client::from_env()` reads it from
the process environment and sends it as a Bearer token. Enable the
`profile:read` scope for profile access. The TMDB lookup uses the Torznab/RSS scope.

`T411_API_PASSKEY` is optional and is available through `Client::passkey()`.
The documented endpoints here use Bearer authentication, so the client does
not send the passkey. Use `client.announce_url()` and
`client.backup_announce_url()` to build tracker URLs for a new torrent.
Both URLs contain your passkey. The client does not load dotenv files itself.

C411 API keys have fixed scopes. Uploading torrents requires the upload scope.
Drafts, presentation templates and spending free downloads each have their
own scope. A Torznab download does not spend a free download.

## Usage

```no_run
use t411_rs::{Client, TmdbType};

# async fn example() -> Result<(), t411_rs::Error> {
let client = Client::from_env()?;
let profile = client.profile().details().await?;
let categories = client.categories().list().await?;
let options = client.categories().options(6).await?;
let releases = client.torrents().by_tmdb(27205, TmdbType::Movie).await?;

println!("{} has {} matching releases", profile.username, releases.count);
# Ok(())
# }
```

Use `client.torrents().upload(upload).await` for multipart uploads. The response
is returned as JSON because the supplied documentation does not show its schema.
C411 applies upload rules and moderation. The API documentation examples specify
a maximum of 10 MB for the torrent and 3 MB for the NFO.

The category list decoder assumes either a JSON array or an envelope with a
`data` array. The supplied documentation does not show this response.

## Development

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
and `cargo test`. Use `cargo cov` with cargo-llvm-cov for coverage and
`cargo audit` with cargo-audit to audit dependencies. Integration tests
use Wiremock and require no C411 credentials.
