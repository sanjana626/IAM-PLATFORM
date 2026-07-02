use axum::{Json, http::StatusCode};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RoleRequest {
    pub name: String,
}

pub async fn create_role(Json(_): Json<RoleRequest>) -> StatusCode {
    StatusCode::CREATED
}