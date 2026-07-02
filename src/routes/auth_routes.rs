use axum::{
    routing::post,
    Router,
};

use crate::handlers::auth_handler::{login, register};

pub fn routes() -> Router {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
}