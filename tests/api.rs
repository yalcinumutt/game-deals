mod common;

use axum::http::{Method, StatusCode};
use common::{call, router, router_without_db};
use serde_json::{Value, json};
use sqlx::PgPool;

fn sample() -> Value {
    json!({
        "title": "Half-Life 3",
        "metacriticLink": "https://www.metacritic.com/game/half-life-3",
        "isOnSale": true,
        "thumbnail": "https://example.com/hl3.jpg",
        "dealRating": 9.5
    })
}

#[tokio::test]
async fn health_ok() {
    let app = router_without_db("http://unused.invalid");
    let (status, body) = call(&app, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"status": "ok"}));
}

#[tokio::test]
async fn openapi_spec_is_served() {
    let app = router_without_db("http://unused.invalid");
    let (status, body) = call(&app, Method::GET, "/api-docs/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["paths"]["/deals/{id}"].is_object());
}

#[tokio::test]
async fn create_rejects_invalid_input() {
    let app = router_without_db("http://unused.invalid");

    let mut bad = sample();
    bad["dealRating"] = json!(11);
    let (status, body) = call(&app, Method::POST, "/deals", Some(bad)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "bad_request");

    let mut blank = sample();
    blank["title"] = json!("  ");
    let (status, _) = call(&app, Method::POST, "/deals", Some(blank)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn crud_lifecycle(db: PgPool) {
    sqlx::migrate!().run(&db).await.unwrap();
    let app = router(db, "http://unused.invalid");

    // create
    let (status, created) = call(&app, Method::POST, "/deals", Some(sample())).await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_i64().unwrap();
    assert_eq!(created["title"], "Half-Life 3");

    // read
    let (status, fetched) = call(&app, Method::GET, &format!("/deals/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched, created);

    // partial update leaves other fields alone
    let (status, patched) = call(
        &app,
        Method::PATCH,
        &format!("/deals/{id}"),
        Some(json!({"isOnSale": false})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["isOnSale"], false);
    assert_eq!(patched["title"], "Half-Life 3");

    // replace
    let mut replacement = sample();
    replacement["title"] = json!("Portal 3");
    replacement["metacriticLink"] = Value::Null;
    let (status, replaced) = call(
        &app,
        Method::PUT,
        &format!("/deals/{id}"),
        Some(replacement),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(replaced["title"], "Portal 3");
    assert_eq!(replaced["metacriticLink"], Value::Null);

    // list with filter + pagination envelope
    let (status, page) = call(&app, Method::GET, "/deals?isOnSale=true&limit=5", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 1);
    assert_eq!(page["limit"], 5);
    assert_eq!(page["items"].as_array().unwrap().len(), 1);

    let (_, page) = call(&app, Method::GET, "/deals?isOnSale=false", None).await;
    assert_eq!(page["total"], 0);

    // delete
    let (status, _) = call(&app, Method::DELETE, &format!("/deals/{id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, body) = call(&app, Method::GET, &format!("/deals/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");
    let (status, _) = call(&app, Method::DELETE, &format!("/deals/{id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn malformed_requests_use_the_json_error_format() {
    let app = router_without_db("http://unused.invalid");

    let (status, body) = call(&app, Method::GET, "/deals/not-a-number", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "bad_request");

    let (status, body) = call(&app, Method::GET, "/deals?limit=abc", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "bad_request");

    let (status, body) = call(&app, Method::POST, "/deals", Some(json!({"title": "x"}))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "bad_request");
}
