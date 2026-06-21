pub use sea_orm_migration::prelude::*;

mod m20260524_160828_create_users;
mod m20260524_183754_create_resources;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260524_160828_create_users::Migration),
            Box::new(m20260524_183754_create_resources::Migration),
        ]
    }
}
