use anyhow::Result;
use axum::{middleware, routing::get, Router};
use std::sync::Arc;
use api::app::AppState;
use api::config::Config;
use api::handlers::users::me;
use api::middlewares::auth::require_auth;
use api::routes;
use infra::db::pool::create_pool;
use infra::db::resource_repo::PgResourceRepo;
use infra::db::user_repo::PgUserRepo;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env()?;

    let db = create_pool(&config.database_url).await?;

    let state = Arc::new(AppState {
        user_repo: Arc::new(PgUserRepo { db: db.clone() } ),
        resource_repo: Arc::new(PgResourceRepo { db }),
        config: config.clone(),
    });


    let protected = Router::new()
        .route("/me", get(me))
        .nest("/resources", routes::resources::router())
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let app = Router::new()
        .nest("/auth", routes::auth::router())
        .merge(protected)
        .with_state(state);

    let addr = format!("0.0.0.0:{}", config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("Server is listening on http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}