use axum::{Json, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct PermissionRequest {
    pub name: String,
}

pub async fn create_permission(Json(_): Json<PermissionRequest>) -> StatusCode {
    StatusCode::CREATED
}