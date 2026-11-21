use serde::{Deserialize, Serialize};

use crate::{Client, Error, client::NONE};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: u64,
    pub username: String,
    pub avatar_url: Option<String>,
    pub member_since: String,
    pub level: Level,
    pub class: Option<Class>,
    pub team: Option<Team>,
    pub zen: Zen,
    pub transfer: Transfer,
    pub download: Download,
    pub freeleech: Freeleech,
    pub silver_leech: bool,
    pub leech_bonuses: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Level {
    pub level: u32,
    pub xp: u64,
    pub xp_into_level: u64,
    pub xp_to_next_level: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Class {
    pub slug: String,
    pub effective_slug: String,
    pub foundation: String,
    pub tree_bonus_bp: i32,
    pub progress: ClassProgress,
    pub voies: Voies,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassProgress {
    pub quests_completed: u32,
    pub quests_total: u32,
    pub stars: u32,
    pub grade: Option<Grade>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Grade {
    pub tier: String,
    pub level: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Voies {
    pub seed: Voie,
    pub upload: Voie,
    pub specialization: Voie,
    pub competitivity: Voie,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Voie {
    pub star: bool,
    pub quests_completed: u32,
    pub quests_total: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Team {
    pub name: String,
    pub slug: String,
    pub tag: String,
    pub role: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Zen {
    pub balance: i64,
    pub total_earned: u64,
    pub total_spent: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Transfer {
    pub uploaded: TransferVolume,
    pub downloaded: TransferVolume,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TransferVolume {
    pub actual: u64,
    pub credit: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub allowed: bool,
    pub blocked_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Freeleech {
    pub active: bool,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct ProfileApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn profile(&self) -> ProfileApi<'_> {
        ProfileApi { client: self }
    }
}

impl ProfileApi<'_> {
    pub async fn details(&self) -> Result<Profile, Error> {
        self.client.get("/user/profile", NONE).await
    }
}
