use axum::{Json};
use serde_json::json;

pub async fn health_check() -> Json<serde_json::Value> {
    Json(json!({"status": "ok"}))
}

pub async fn get_users() -> Json<serde_json::Value> {
    Json(json!([
        { "id": 1, "name": "Alice" },
        { "id": 2, "name": "Bob" }
    ]))
}
