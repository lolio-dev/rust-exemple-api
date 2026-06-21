use std::sync::Arc;
use axum::extract::State;
use axum::Json;
use axum::response::IntoResponse;
use chrono::{Duration, Utc};
use uuid::Uuid;
use domain::entities::user::User;
use infra::auth::{jwt, password};
use crate::app::AppState;
use shared::dto::auth::{AuthResponse, LoginRequest, RegisterRequest};
use shared::types::claims::Claims;
use shared::types::role::Role;
use crate::errors::http::ApiError;
use crate::extractors::validated_json::ValidatedJson;

pub async fn register(
    State(state): State<Arc<AppState>>,
    ValidatedJson(body): ValidatedJson<RegisterRequest>
) -> Result<impl IntoResponse, ApiError> {
    let hash = password::hash(&body.password)
        .map_err(|e| ApiError::new(axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let user = User {
        id: Uuid::new_v4(),
        email: body.email.clone(),
        password_hash: hash,
        role: Role::User,
        created_at: Utc::now(),
    };

    let user = state.user_repo.create_user(user).await?;

    let claims = Claims {
        sub: user.id,
        exp: (Utc::now() + Duration::minutes(15)).timestamp() as usize,
        role: user.role.to_string(),
        email: user.email,
    };

    let token = jwt::sign(&claims, &state.config.jwt_secret)
        .map_err(|e| ApiError::new(axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResponse { access_token: token }))
}

pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginRequest>
) -> Result<impl IntoResponse, ApiError> {
    let user = state.user_repo
        .find_by_email(&body.email).await?
        .ok_or_else(|| ApiError::new(axum::http::StatusCode::UNAUTHORIZED, "Invalid credentials"))?;

    let valid = password::verify(&body.password, &user.password_hash)
        .map_err(|e| ApiError::new(axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    if !valid {
        return Err(ApiError::new(axum::http::StatusCode::UNAUTHORIZED, "Invalid credentials"));
    }

    let claims = Claims {
        sub: user.id,
        email: user.email,
        role: user.role.to_string(),
        exp: (Utc::now() + Duration::minutes(15)).timestamp() as usize,
    };

    let token = jwt::sign(&claims, &state.config.jwt_secret)
        .map_err(|e| ApiError::new(axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(AuthResponse { access_token: token }))
}