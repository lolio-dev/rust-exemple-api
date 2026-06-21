// crates/infra/migration/src/m20240101_000002_create_resources.rs
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.create_table(
            Table::create()
                .table(Resources::Table)
                .if_not_exists()
                .col(ColumnDef::new(Resources::Id).uuid().not_null().primary_key())
                .col(ColumnDef::new(Resources::OwnerId).uuid().not_null())
                .col(ColumnDef::new(Resources::Title).string().not_null())
                .col(ColumnDef::new(Resources::DeletedAt).timestamp_with_time_zone().null())
                .col(ColumnDef::new(Resources::CreatedAt).timestamp_with_time_zone().not_null())
                .to_owned(),
        )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Resources::Table).to_owned()).await
    }
}

#[derive(Iden)]
enum Resources {
    Table,
    Id,
    OwnerId,
    Title,
    DeletedAt,
    CreatedAt,
}