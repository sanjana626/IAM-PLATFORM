use axum::{Json, http::StatusCode};
use serde::{Deserialize, Serialize};

use crate::auth::{jwt::create_token, password::hash_password};

#[derive(Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub message: String,
    pub token: String,
}

pub async fn register(Json(payload): Json<RegisterRequest>) -> (StatusCode, Json<AuthResponse>) {
    let _hashed = hash_password(&payload.password);

    let token = create_token(
        payload.email.clone(),
        "secret_key",
    );

    (
        StatusCode::CREATED,
        Json(AuthResponse {
            message: "User registered".to_string(),
            token,
        }),
    )
}

pub async fn login(Json(payload): Json<LoginRequest>) -> (StatusCode, Json<AuthResponse>) {
    let token = create_token(
        payload.email.clone(),
        "secret_key",
    );

    (
        StatusCode::OK,
        Json(AuthResponse {
            message: "Login successful".to_string(),
            token,
        }),
    )
}