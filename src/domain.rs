use crate::error::ApiError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub price_cents: i64,
    pub category: String,
    pub thumbnail: String,
    pub rating: f64,
    // A presentation field matching the existing mobile Product contract.
    pub price: f64,
}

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

impl ProductInput {
    pub fn validate(mut self) -> Result<Self, ApiError> {
        self.title = self.title.trim().to_owned();
        self.category = self.category.trim().to_lowercase();
        if self.title.is_empty() || self.title.chars().count() > 120 {
            return Err(ApiError::validation("title must contain 1–120 characters"));
        }
        if self.description.chars().count() > 2000 {
            return Err(ApiError::validation(
                "description must not exceed 2000 characters",
            ));
        }
        if !(0..=99_999_999).contains(&self.price_cents) {
            return Err(ApiError::validation(
                "priceCents must be between 0 and 99999999",
            ));
        }
        if self.category.is_empty() || self.category.chars().count() > 60 {
            return Err(ApiError::validation(
                "category must contain 1–60 characters",
            ));
        }
        if !self.rating.is_finite() || !(0.0..=5.0).contains(&self.rating) {
            return Err(ApiError::validation("rating must be between 0 and 5"));
        }
        if self.thumbnail.len() > 2048
            || (!self.thumbnail.is_empty() && !self.thumbnail.starts_with("https://"))
        {
            return Err(ApiError::validation("thumbnail must be empty or use HTTPS"));
        }
        Ok(self)
    }
}

#[derive(Deserialize, Default)]
pub struct Search {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub skip: i64,
    pub limit: Option<i64>,
    pub category: Option<String>,
}
impl Search {
    pub fn validate(self) -> Result<Self, ApiError> {
        if self.q.chars().count() > 120
            || self
                .category
                .as_ref()
                .is_some_and(|s| s.chars().count() > 60)
        {
            return Err(ApiError::validation("Search text is too long"));
        }
        if self.skip < 0 || self.skip > 100_000 || !(1..=100).contains(&self.limit.unwrap_or(12)) {
            return Err(ApiError::validation(
                "skip must be 0–100000 and limit must be 1–100",
            ));
        }
        Ok(self)
    }
}

pub fn product_id(raw: &str) -> Result<i64, ApiError> {
    raw.parse::<i64>()
        .ok()
        .filter(|id| *id > 0)
        .ok_or_else(|| ApiError::validation("Invalid product id"))
}
