use std::sync::Arc;
use domain::repositories::resource_repository::ResourceRepository;
use domain::repositories::user_repository::UserRepository;
use crate::config::Config;

pub struct AppState {
    pub user_repo: Arc<dyn UserRepository>,
    pub resource_repo: Arc<dyn ResourceRepository>,
    pub config: Config,
}

