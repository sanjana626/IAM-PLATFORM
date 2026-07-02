use axum::{
    routing::{delete, get, post, put},
    Router,
};

use crate::handlers::organization_handler::{
    create_organization,
    delete_organization,
    get_organizations,
    update_organization,
};

pub fn routes() -> Router {
    Router::new()
        .route("/organizations", get(get_organizations))
        .route("/organizations", post(create_organization))
        .route("/organizations", put(update_organization))
        .route("/organizations", delete(delete_organization))
}