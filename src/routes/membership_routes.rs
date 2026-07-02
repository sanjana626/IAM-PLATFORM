use axum::{
    routing::{delete, get, post},
    Router,
};

use crate::handlers::membership_handler::{
    create_membership,
    delete_membership,
    get_memberships,
};

pub fn routes() -> Router {
    Router::new()
        .route("/memberships", get(get_memberships))
        .route("/memberships", post(create_membership))
        .route("/memberships", delete(delete_membership))
}