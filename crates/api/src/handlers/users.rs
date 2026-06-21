use axum::{Extension, Json};
use axum::response::IntoResponse;
use shared::types::claims::Claims;
use crate::errors::http::ApiError;

pub async fn me(Extension(claims): Extension<Claims>) -> Result<impl IntoResponse, ApiError> {
    println!("claims: {:?}", claims);
    Ok(Json(serde_json::json!({
        "id": claims.sub,
        "email": claims.email,
        "role": claims.role,
    })))
}
