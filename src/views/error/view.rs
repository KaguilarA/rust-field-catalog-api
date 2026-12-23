use serde_json::{Value, json};
pub fn render(code: &str, message: &str) -> Value {
    json!({"error":{"code":code,"message":message}})
}
