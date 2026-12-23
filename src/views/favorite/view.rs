use crate::{models::product::model::Product, views::product::view::ProductView};
use serde_json::{Value, json};
pub fn list(products: Vec<Product>) -> Value {
    let products: Vec<ProductView> = products.into_iter().map(Into::into).collect();
    json!({"products":products})
}
