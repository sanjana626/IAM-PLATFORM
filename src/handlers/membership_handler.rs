use axum::{http::StatusCode, Json};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct CreateMembershipRequest {
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct MembershipResponse {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization_id: Uuid,
    pub role_id: Uuid,
}

pub async fn create_membership(
    Json(payload): Json<CreateMembershipRequest>,
) -> (StatusCode, Json<MembershipResponse>) {
    (
        StatusCode::CREATED,
        Json(MembershipResponse {
            id: Uuid::new_v4(),
            user_id: payload.user_id,
            organization_id: payload.organization_id,
            role_id: payload.role_id,
        }),
    )
}

pub async fn get_memberships() -> Json<Vec<MembershipResponse>> {
    Json(vec![])
}

pub async fn delete_membership() -> StatusCode {
    StatusCode::NO_CONTENT
}