use axum::{
    routing::post,
    Router,
};

use crate::handlers::audit_log_handler::create_audit_log;

pub fn routes() -> Router {
    Router::new()
        .route("/audit-logs", post(create_audit_log))
}