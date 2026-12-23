use serde_json::{Value, json};
pub fn health() -> Value {
    json!({"status":"ok"})
}
pub fn openapi() -> &'static str {
    include_str!("../../../openapi.json")
}
