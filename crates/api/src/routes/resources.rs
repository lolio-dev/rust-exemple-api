use axum::{routing::{get}, Router};
use std::sync::Arc;
use crate::app::AppState;
use crate::handlers::resources::{create_resource, delete_resource, get_one_resource, list_resources, update_resource};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/",    get(list_resources).post(create_resource))
        .route("/:id", get(get_one_resource).patch(update_resource).delete(delete_resource))
}