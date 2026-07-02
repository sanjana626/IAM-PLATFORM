use axum::http::StatusCode;

pub async fn create_api_key() -> StatusCode {
    StatusCode::CREATED
}