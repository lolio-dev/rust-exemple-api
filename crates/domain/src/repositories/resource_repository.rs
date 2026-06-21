use crate::{entities::resource::Resource, errors::DomainError};
use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait ResourceRepository: Send + Sync {
    async fn find_all(&self, owner_id: Uuid) -> Result<Vec<Resource>, DomainError>;
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Resource>, DomainError>;
    async fn create(&self, resource: Resource) -> Result<Resource, DomainError>;
    async fn update(&self, resource: Resource) -> Result<Resource, DomainError>;
    async fn delete(&self, id: Uuid) -> Result<(), DomainError>;
}