use axum::{
    routing::post,
    Router,
};

use crate::handlers::session_handler::create_session;

pub fn routes() -> Router {
    Router::new()
        .route("/sessions", post(create_session))
}