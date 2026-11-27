#![allow(dead_code)]

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Method, Request, StatusCode},
};
use game_deals::{AppState, app, cheapshark::CheapSharkClient};
use http_body_util::BodyExt;
use serde_json::Value;
use sqlx::PgPool;
use tower::ServiceExt;

pub fn router(db: PgPool, cheapshark_url: &str) -> Router {
    app(AppState {
        db,
        cheapshark: CheapSharkClient::new(cheapshark_url, "game-deals-tests"),
    })
}

/// Router for tests that never touch the database.
pub fn router_without_db(cheapshark_url: &str) -> Router {
    let db = PgPool::connect_lazy("postgres://unused@localhost/unused").unwrap();
    router(db, cheapshark_url)
}

pub struct Reply {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

pub async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        req = req.header(*name, *value);
    }
    let body = match body {
        Some(json) => {
            req = req.header("content-type", "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let (parts, body) = res.into_parts();
    let bytes = body.collect().await.unwrap().to_bytes();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    Reply {
        status: parts.status,
        headers: parts.headers,
        body,
    }
}

pub async fn call(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let reply = send(app, method, uri, &[], body).await;
    (reply.status, reply.body)
}
