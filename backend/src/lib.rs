use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use clickhouse::{Client as ClickHouseClient, Row};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tower_http::{cors::CorsLayer, trace::TraceLayer};

const SERVICE_NAME: &str = "rust-next-data-backend";

pub type SharedStore = Arc<dyn AppStore>;

#[async_trait]
pub trait AppStore: Send + Sync {
    async fn health(&self) -> anyhow::Result<HealthResponse>;
    async fn create_event(&self, message: &str) -> anyhow::Result<CreateEventResponse>;
    async fn summary(&self) -> anyhow::Result<SummaryResponse>;
}

#[derive(Clone)]
pub struct RealStore {
    postgres: PgPool,
    clickhouse: ClickHouseClient,
}

impl RealStore {
    pub fn new(postgres: PgPool, clickhouse: ClickHouseClient) -> Self {
        Self {
            postgres,
            clickhouse,
        }
    }
}

#[async_trait]
impl AppStore for RealStore {
    async fn health(&self) -> anyhow::Result<HealthResponse> {
        let postgres_version = sqlx::query_scalar::<_, String>("select version()")
            .fetch_one(&self.postgres)
            .await?;

        let clickhouse_version = self
            .clickhouse
            .query("select version()")
            .fetch_one::<String>()
            .await?;

        Ok(HealthResponse {
            service: SERVICE_NAME,
            postgres_version,
            clickhouse_version,
        })
    }

    async fn create_event(&self, message: &str) -> anyhow::Result<CreateEventResponse> {
        let id =
            sqlx::query_scalar::<_, i64>("insert into events (message) values ($1) returning id")
                .bind(message)
                .fetch_one(&self.postgres)
                .await?;

        let mut insert = self
            .clickhouse
            .insert::<AnalyticsEvent<'_>>("analytics_events")
            .await?;
        insert.write(&AnalyticsEvent { message }).await?;
        insert.end().await?;

        Ok(CreateEventResponse {
            id,
            message: message.to_string(),
        })
    }

    async fn summary(&self) -> anyhow::Result<SummaryResponse> {
        let postgres_events = sqlx::query_scalar::<_, i64>("select count(*) from events")
            .fetch_one(&self.postgres)
            .await?;

        let clickhouse_events = self
            .clickhouse
            .query("select count() from analytics_events")
            .fetch_one::<u64>()
            .await?;

        Ok(SummaryResponse {
            postgres_events,
            clickhouse_events,
        })
    }
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct HealthResponse {
    pub service: &'static str,
    pub postgres_version: String,
    pub clickhouse_version: String,
}

#[derive(Debug, Deserialize)]
struct CreateEventRequest {
    message: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct CreateEventResponse {
    pub id: i64,
    pub message: String,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
pub struct SummaryResponse {
    pub postgres_events: i64,
    pub clickhouse_events: u64,
}

#[derive(Debug, Serialize, Row)]
struct AnalyticsEvent<'a> {
    message: &'a str,
}

pub fn build_router(store: SharedStore) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/events", post(create_event))
        .route("/api/summary", get(summary))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(store)
}

async fn health(State(store): State<SharedStore>) -> Result<Json<HealthResponse>, AppError> {
    Ok(Json(store.health().await?))
}

async fn create_event(
    State(store): State<SharedStore>,
    Json(payload): Json<CreateEventRequest>,
) -> Result<Json<CreateEventResponse>, AppError> {
    let message = validate_event_message(&payload.message)?;
    Ok(Json(store.create_event(message).await?))
}

async fn summary(State(store): State<SharedStore>) -> Result<Json<SummaryResponse>, AppError> {
    Ok(Json(store.summary().await?))
}

fn validate_event_message(message: &str) -> Result<&str, AppError> {
    let message = message.trim();
    if message.is_empty() {
        return Err(AppError::bad_request("message cannot be empty"));
    }

    Ok(message)
}

#[derive(Debug)]
struct AppError {
    status: StatusCode,
    message: String,
}

impl AppError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let body = Json(serde_json::json!({ "error": self.message }));
        (self.status, body).into_response()
    }
}

impl From<anyhow::Error> for AppError {
    fn from(error: anyhow::Error) -> Self {
        tracing::error!(%error, "request failed");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "internal server error".to_string(),
        }
    }
}
