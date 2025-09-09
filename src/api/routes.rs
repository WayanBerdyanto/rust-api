use axum::{Router, routing::get};

use super::controllers::{health_check, get_users};

pub fn create_routes() -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/users", get(get_users))
}
