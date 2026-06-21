use sea_orm::{Database, DatabaseConnection};

pub async fn create_pool(database_url: &str) -> anyhow::Result<DatabaseConnection> {
    let db = Database::connect(database_url).await?;
    Ok(db)
}