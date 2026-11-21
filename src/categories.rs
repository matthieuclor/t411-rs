use serde::{Deserialize, Serialize};

use crate::{Client, Error, client::NONE};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
    pub subcategories: Vec<Subcategory>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Subcategory {
    pub id: u64,
    pub name: String,
    pub slug: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionType {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub allows_multiple: bool,
    pub is_required: bool,
    pub sort_order: i32,
    pub values: Vec<OptionValue>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionValue {
    pub id: u64,
    pub value: String,
    pub slug: String,
    pub sort_order: i32,
}

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum CategoryList {
    Wrapped(Data<Vec<Category>>),
    Direct(Vec<Category>),
}

#[derive(Debug, Clone, Copy)]
pub struct CategoriesApi<'a> {
    client: &'a Client,
}

impl Client {
    pub fn categories(&self) -> CategoriesApi<'_> {
        CategoriesApi { client: self }
    }
}

impl CategoriesApi<'_> {
    pub async fn list(&self) -> Result<Vec<Category>, Error> {
        match self.client.get("/categories", NONE).await? {
            CategoryList::Wrapped(response) => Ok(response.data),
            CategoryList::Direct(categories) => Ok(categories),
        }
    }

    pub async fn options(&self, subcategory_id: u64) -> Result<Vec<OptionType>, Error> {
        let path = format!("/categories/{subcategory_id}/options");
        let response: Data<Vec<OptionType>> = self.client.get(&path, NONE).await?;
        Ok(response.data)
    }
}
