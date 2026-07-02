use axum::Router;

pub mod auth_routes;
pub mod organization_routes;
pub mod membership_routes;
pub mod role_routes;
pub mod permission_routes;
pub mod session_routes;
pub mod api_key_routes;
pub mod audit_log_routes;

pub fn create_router() -> Router {
    Router::new()
        .merge(auth_routes::routes())
        .merge(organization_routes::routes())
        .merge(membership_routes::routes())
        .merge(role_routes::routes())
        .merge(permission_routes::routes())
        .merge(session_routes::routes())
        .merge(api_key_routes::routes())
        .merge(audit_log_routes::routes())
}