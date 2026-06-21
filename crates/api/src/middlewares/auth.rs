use std::sync::Arc;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::middleware::Next;
use infra::auth::jwt;
use crate::app::AppState;
use crate::errors::http::ApiError;

pub async fn require_auth(
    State(state): State<Arc<AppState>>,
    mut req: Request,
    next: Next
) -> Result<Response, ApiError> {
    let token = req
        .headers()
        .get("Authorization")
        .and_then(|header| header.to_str().ok())
        .and_then(|header| header.strip_prefix("Bearer "))
        .ok_or_else(|| ApiError::new(StatusCode::UNAUTHORIZED, "missing token"))?;

    let claims = jwt::verify(token, &state.config.jwt_secret)
        .map_err(|_| ApiError::new(StatusCode::UNAUTHORIZED, "invalid token"))?;

    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}