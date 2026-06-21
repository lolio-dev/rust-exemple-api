use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, NotSet, QueryFilter, Set};
use sea_orm::sqlx::types::chrono::Utc;
use uuid::Uuid;
use domain::entities::resource::Resource;
use domain::errors::DomainError;
use domain::repositories::resource_repository::ResourceRepository;

use crate::entities::resources;

pub struct PgResourceRepo {
    pub db: DatabaseConnection,
}

#[async_trait]
impl ResourceRepository for PgResourceRepo {
    async fn find_all(&self, owner_id: Uuid) -> Result<Vec<Resource>, DomainError> {
        let rows = resources::Entity::find()
            .filter(resources::Column::OwnerId.eq(owner_id))
            .filter(resources::Column::DeletedAt.is_null())
            .all(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;


        Ok(rows.into_iter().map(|m| Resource {
            id: m.id,
            owner_id: m.owner_id,
            title: m.title,
            deleted_at: m.deleted_at.map(Into::into),
            created_at: m.created_at.into(),
        }).collect())
    }

    async fn find_by_id(&self, id: Uuid) -> Result<Option<Resource>, DomainError> {
        let row = resources::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(row.map(|m| Resource {
            id: m.id,
            owner_id: m.owner_id,
            title: m.title,
            deleted_at: m.deleted_at.map(Into::into),
            created_at: m.created_at.into(),
        }))
    }

    async fn create(&self, resource: Resource) -> Result<Resource, DomainError> {
        let model = resources::ActiveModel {
            id: Set(resource.id),
            owner_id: Set(resource.owner_id),
            title: Set(resource.title.clone()),
            deleted_at: Set(None),
            created_at: Set(Utc::now().into()),
        };

        model.insert(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(resource)
    }

    async fn update(&self, resource: Resource) -> Result<Resource, DomainError> {
        let model = resources::ActiveModel {
            id: Set(resource.id),
            title: Set(resource.title.clone()),
            owner_id: NotSet,
            created_at: NotSet,
            deleted_at: NotSet,
        };

        model.update(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(resource)
    }

    async fn delete(&self, id: Uuid) -> Result<(), DomainError> {
        let model = resources::ActiveModel {
            id: Set(id),
            deleted_at: Set(Some(Utc::now().into())),
            owner_id: NotSet,
            created_at: NotSet,
            title: NotSet
        };

        model.update(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(())
    }
}