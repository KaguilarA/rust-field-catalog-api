use sqlx::FromRow;
#[derive(Debug, Clone, FromRow)]
pub struct Product {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub price_cents: i64,
    pub category: String,
    pub thumbnail: String,
    pub rating: f64,
}
