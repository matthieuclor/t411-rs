use reqwest::{
    Method,
    multipart::{Form, Part},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Client, Error};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TmdbType {
    Movie,
    Tv,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Releases {
    pub tmdb_id: u64,
    pub tmdb_type: TmdbType,
    pub count: u32,
    pub releases: Vec<Release>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: u64,
    pub info_hash: String,
    pub name: String,
    pub size: u64,
    pub seeders: u32,
    pub leechers: u32,
    pub completed: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub codec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub created_at: String,
    pub url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TmdbQuery {
    tmdb_id: u64,
    tmdb_type: TmdbType,
}

/// Files and metadata for a multipart upload.
pub struct Upload {
    pub torrent: Vec<u8>,
    pub nfo: Vec<u8>,
    pub title: String,
    pub description: String,
    pub category_id: u64,
    pub subcategory_id: u64,
    pub html_description: bool,
    pub options: Option<Value>,
    pub uploader_note: Option<String>,
    pub slot_justification: Option<String>,
    pub tmdb_data: Option<Value>,
    pub rawg_data: Option<Value>,
    pub tpdb_data: Option<Value>,
}

impl Upload {
    pub fn new(
        torrent: Vec<u8>,
        nfo: Vec<u8>,
        title: impl Into<String>,
        description: impl Into<String>,
        category_id: u64,
        subcategory_id: u64,
    ) -> Self {
        Self {
            torrent,
            nfo,
            title: title.into(),
            description: description.into(),
            category_id,
            subcategory_id,
            html_description: false,
            options: None,
            uploader_note: None,
            slot_justification: None,
            tmdb_data: None,
            rawg_data: None,
            tpdb_data: None,
        }
    }

    fn into_form(self) -> Form {
        let mut form = Form::new()
            .part(
                "torrent",
                Part::bytes(self.torrent).file_name("upload.torrent"),
            )
            .part("nfo", Part::bytes(self.nfo).file_name("upload.nfo"))
            .text("title", self.title)
            .text("description", self.description)
            .text("categoryId", self.category_id.to_string())
            .text("subcategoryId", self.subcategory_id.to_string());

        if self.html_description {
            form = form.text("descriptionFormat", "html");
        }
        for (name, value) in [
            ("uploaderNote", self.uploader_note),
            ("slotJustification", self.slot_justification),
            ("options", self.options.map(|value| value.to_string())),
            ("tmdbData", self.tmdb_data.map(|value| value.to_string())),
            ("rawgData", self.rawg_data.map(|value| value.to_string())),
            ("tpdbData", self.tpdb_data.map(|value| value.to_string())),
        ] {
            if let Some(value) = value {
                form = form.text(name, value);
            }
        }
        form
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TorrentsApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn torrents(&self) -> TorrentsApi<'_> {
        TorrentsApi { client: self }
    }
}

impl TorrentsApi<'_> {
    pub async fn by_tmdb(&self, tmdb_id: u64, tmdb_type: TmdbType) -> Result<Releases, Error> {
        self.client
            .get("/torrents/by-tmdb", &TmdbQuery { tmdb_id, tmdb_type })
            .await
    }

    /// Uploads a torrent and returns the server response as JSON.
    pub async fn upload(&self, upload: Upload) -> Result<Value, Error> {
        let request = self
            .client
            .request(Method::POST, "/torrents")
            .multipart(upload.into_form());
        self.client.send(request).await
    }
}
