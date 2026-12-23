use serde::Deserialize;
#[derive(Deserialize, Default)]
pub struct Search {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub skip: i64,
    pub limit: Option<i64>,
    pub category: Option<String>,
}
