use serde::Deserialize;
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProductInput {
    pub title: String,
    pub description: String,
    pub price_cents: i64,
    pub category: String,
    #[serde(default)]
    pub thumbnail: String,
    pub rating: f64,
}
