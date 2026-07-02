use axum::{
    routing::post,
    Router,
};

use crate::handlers::role_handler::create_role;

pub fn routes() -> Router {
    Router::new()
        .route("/roles", post(create_role))
}