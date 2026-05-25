use std::{env, net::SocketAddr, sync::Arc};

use anyhow::Context;
use backend::{RealStore, build_router};
use clickhouse::Client as ClickHouseClient;
use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let database_url = env::var("DATABASE_URL").context("DATABASE_URL must point at Postgres")?;
    let clickhouse_url =
        env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "http://localhost:8123".to_string());
    let clickhouse_database = env::var("CLICKHOUSE_DATABASE").unwrap_or_else(|_| "app".to_string());
    let clickhouse_user = env::var("CLICKHOUSE_USER").unwrap_or_else(|_| "app".to_string());
    let clickhouse_password = env::var("CLICKHOUSE_PASSWORD").unwrap_or_else(|_| "app".to_string());

    let postgres = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("failed to connect to Postgres")?;

    let clickhouse = ClickHouseClient::default()
        .with_url(clickhouse_url)
        .with_database(clickhouse_database)
        .with_user(clickhouse_user)
        .with_password(clickhouse_password);

    let store = Arc::new(RealStore::new(postgres, clickhouse));
    let app = build_router(store);

    let addr: SocketAddr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()
        .context("BIND_ADDR must be a valid socket address")?;

    tracing::info!(%addr, "starting backend");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
