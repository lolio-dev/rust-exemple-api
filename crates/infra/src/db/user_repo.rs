use async_trait::async_trait;
use sea_orm::{ActiveModelTrait, DatabaseConnection, EntityTrait, QueryFilter, Set, ColumnTrait};
use sea_orm::sqlx::types::chrono::Utc;
use domain::{entities::user::User, errors::DomainError, repositories::user_repository::UserRepository};
use uuid::Uuid;
use shared::types::role::Role;
use crate::entities::users;

pub struct PgUserRepo {
    pub db: DatabaseConnection
}

#[async_trait]
impl UserRepository for PgUserRepo {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, DomainError> {
        let row = users::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(row.map(|m| User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            role: match m.role.as_str() {
                "admin" => Role::Admin,
                _ => Role::User
            },
            created_at: m.created_at.into()
        }))
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        let row = users::Entity::find()
            .filter(users::Column::Email.eq(email))
            .one(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(row.map(|m| User {
            id: m.id,
            email: m.email,
            password_hash: m.password_hash,
            role: match m.role.as_str() {
                "admin" => Role::Admin,
                _ => Role::User
            },
            created_at: m.created_at.into()
        }))
    }

    async fn create_user(&self, user: User) -> Result<User, DomainError> {
        let model = users::ActiveModel {
            id: Set(user.id),
            email: Set(user.email.clone()),
            password_hash: Set(user.password_hash.clone()),
            role: Set(user.role.to_string()),
            created_at: Set(Utc::now().into()),
        };

        model.insert(&self.db)
            .await
            .map_err(|e| DomainError::Internal(e.to_string()))?;

        Ok(user)
    }
}