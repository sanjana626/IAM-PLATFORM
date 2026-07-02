use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct CreateOrgRequest {
    pub name: String,
}

#[derive(Serialize)]
pub struct OrganizationResponse {
    pub id: Uuid,
    pub name: String,
}

pub async fn create_organization(
    Json(payload): Json<CreateOrgRequest>
) -> (StatusCode, Json<OrganizationResponse>) {
    let org = OrganizationResponse {
        id: Uuid::new_v4(),
        name: payload.name,
    };

    (StatusCode::CREATED, Json(org))
}

pub async fn get_organizations() -> Json<Vec<OrganizationResponse>> {
    Json(vec![])
}

pub async fn update_organization(
    Json(payload): Json<CreateOrgRequest>
) -> Json<OrganizationResponse> {
    Json(OrganizationResponse {
        id: Uuid::new_v4(),
        name: payload.name,
    })
}

pub async fn delete_organization() -> StatusCode {
    StatusCode::NO_CONTENT
}