use crate::models::product::model::Product;
use serde::Serialize;
use serde_json::{Value, json};
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductView {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub price_cents: i64,
    pub category: String,
    pub thumbnail: String,
    pub rating: f64,
    pub price: f64,
}
impl From<Product> for ProductView {
    fn from(p: Product) -> Self {
        Self {
            id: p.id,
            title: p.title,
            description: p.description,
            price: p.price_cents as f64 / 100.0,
            price_cents: p.price_cents,
            category: p.category,
            thumbnail: p.thumbnail,
            rating: p.rating,
        }
    }
}
pub fn page(products: Vec<Product>, total: i64, skip: i64, limit: i64) -> Value {
    let products: Vec<ProductView> = products.into_iter().map(Into::into).collect();
    json!({"products":products,"total":total,"skip":skip,"limit":limit})
}
