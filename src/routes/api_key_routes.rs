use axum::{
    routing::post,
    Router,
};

use crate::handlers::api_key_handler::create_api_key;

pub fn routes() -> Router {
    Router::new()
        .route("/api-keys", post(create_api_key))
}