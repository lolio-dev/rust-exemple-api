use std::sync::Arc;
use axum::{Extension, Json};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use uuid::Uuid;
use domain::entities::resource::Resource;
use shared::dto::resource::{CreateResourceRequest, ResourceResponse, UpdateResourceRequest};
use shared::types::claims::Claims;
use crate::app::AppState;
use crate::errors::http::ApiError;

pub async fn list_resources(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
) -> Result<impl IntoResponse, ApiError> {
    let resources = state.resource_repo
        .find_all(claims.sub).await?;

    let response: Vec<ResourceResponse> = resources.into_iter().map(|r| ResourceResponse {
        id: r.id,
        owner_id: r.owner_id,
        title: r.title,
        created_at: r.created_at,
    }).collect();

    Ok(Json(response))
}

pub async fn get_one_resource(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    let resource = state.resource_repo
        .find_by_id(id).await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "resource not found"))?;

    Ok(Json(ResourceResponse {
        id: resource.id,
        owner_id: resource.owner_id,
        title: resource.title,
        created_at: resource.created_at,
    }))
}

pub async fn create_resource(
    State(state): State<Arc<AppState>>,
    Extension(claims): Extension<Claims>,
    Json(body): Json<CreateResourceRequest>,
) -> Result<impl IntoResponse, ApiError> {

    let resource = Resource {
        id: Uuid::new_v4(),
        owner_id: claims.sub,
        title: body.title,
        deleted_at: None,
        created_at: chrono::Utc::now(),
    };

    let resource = state.resource_repo.create(resource).await?;

    Ok((StatusCode::CREATED, Json(ResourceResponse {
        id: resource.id,
        owner_id: resource.owner_id,
        title: resource.title,
        created_at: resource.created_at,
    })))
}

pub async fn update_resource(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateResourceRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let mut resource = state.resource_repo
        .find_by_id(id).await?
        .ok_or_else(|| ApiError::new(StatusCode::NOT_FOUND, "resource not found"))?;

    resource.title = body.title;

    let resource = state.resource_repo.update(resource).await?;

    Ok(Json(ResourceResponse {
        id: resource.id,
        owner_id: resource.owner_id,
        title: resource.title,
        created_at: resource.created_at,
    }))
}

pub async fn delete_resource(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, ApiError> {
    state.resource_repo.delete(id).await?;
    Ok(StatusCode::NO_CONTENT)
}