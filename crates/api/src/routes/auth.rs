use std::sync::Arc;
use axum::Router;
use axum::routing::post;
use crate::app::AppState;
use crate::handlers::auth::{login, register};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}