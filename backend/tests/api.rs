use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use backend::{AppStore, CreateEventResponse, HealthResponse, SummaryResponse, build_router};
use serde_json::Value;
use tower::ServiceExt;

#[derive(Default)]
struct FakeStore {
    messages: Mutex<Vec<String>>,
    fail_health: bool,
}

#[async_trait]
impl AppStore for FakeStore {
    async fn health(&self) -> anyhow::Result<HealthResponse> {
        if self.fail_health {
            anyhow::bail!("database unavailable");
        }

        Ok(HealthResponse {
            service: "rust-next-data-backend",
            postgres_version: "PostgreSQL 18".to_string(),
            clickhouse_version: "25.12".to_string(),
        })
    }

    async fn create_event(&self, message: &str) -> anyhow::Result<CreateEventResponse> {
        let mut messages = self.messages.lock().unwrap();
        messages.push(message.to_string());

        Ok(CreateEventResponse {
            id: messages.len() as i64,
            message: message.to_string(),
        })
    }

    async fn summary(&self) -> anyhow::Result<SummaryResponse> {
        let count = self.messages.lock().unwrap().len();

        Ok(SummaryResponse {
            postgres_events: count as i64,
            clickhouse_events: count as u64,
        })
    }
}

#[tokio::test]
async fn health_returns_versions_from_store() {
    let app = build_router(Arc::new(FakeStore::default()));
    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json_body(response).await,
        serde_json::json!({
            "service": "rust-next-data-backend",
            "postgres_version": "PostgreSQL 18",
            "clickhouse_version": "25.12"
        })
    );
}

#[tokio::test]
async fn create_event_trims_message_and_updates_summary() {
    let store = Arc::new(FakeStore::default());
    let app = build_router(store);

    let create_response = app
        .clone()
        .oneshot(json_request(
            "/api/events",
            serde_json::json!({ "message": "  eval completed  " }),
        ))
        .await
        .unwrap();

    assert_eq!(create_response.status(), StatusCode::OK);
    assert_eq!(
        json_body(create_response).await,
        serde_json::json!({ "id": 1, "message": "eval completed" })
    );

    let summary_response = app
        .oneshot(Request::get("/api/summary").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(summary_response.status(), StatusCode::OK);
    assert_eq!(
        json_body(summary_response).await,
        serde_json::json!({ "postgres_events": 1, "clickhouse_events": 1 })
    );
}

#[tokio::test]
async fn create_event_rejects_blank_message() {
    let app = build_router(Arc::new(FakeStore::default()));
    let response = app
        .oneshot(json_request(
            "/api/events",
            serde_json::json!({ "message": "  " }),
        ))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        json_body(response).await,
        serde_json::json!({ "error": "message cannot be empty" })
    );
}

#[tokio::test]
async fn create_event_rejects_malformed_json() {
    let app = build_router(Arc::new(FakeStore::default()));
    let response = app
        .oneshot(
            Request::post("/api/events")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from("{"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn store_errors_return_internal_server_error() {
    let app = build_router(Arc::new(FakeStore {
        fail_health: true,
        ..FakeStore::default()
    }));
    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        json_body(response).await,
        serde_json::json!({ "error": "internal server error" })
    );
}

fn json_request(path: &str, body: Value) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

async fn json_body(response: axum::response::Response) -> Value {
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}
