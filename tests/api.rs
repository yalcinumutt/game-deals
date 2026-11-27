use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
};
use game_deals::{AppState, app, cheapshark::CheapSharkClient};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param},
};

fn router(db: PgPool, cheapshark_url: &str) -> Router {
    app(AppState {
        db,
        cheapshark: CheapSharkClient::new(cheapshark_url),
    })
}

/// Router for tests that never touch the database.
fn router_without_db(cheapshark_url: &str) -> Router {
    let db = PgPool::connect_lazy("postgres://unused@localhost/unused").unwrap();
    router(db, cheapshark_url)
}

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(json) => {
            req = req.header("content-type", "application/json");
            Body::from(json.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, value)
}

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
async fn live_deals_are_normalised() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(query_param("storeID", "2"))
        .and(query_param("upperPrice", "10"))
        .and(query_param("pageSize", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "internalName": "X",
            "title": "Some Game",
            "metacriticLink": "/game/pc/some-game",
            "dealID": "abc",
            "storeID": "2",
            "gameID": "1",
            "salePrice": "4.99",
            "normalPrice": "19.99",
            "isOnSale": "1",
            "dealRating": "9.1",
            "thumb": "https://example.com/t.jpg"
        }])))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());
    let (status, body) = call(
        &app,
        Method::GET,
        "/deals/live?storeId=2&upperPrice=10&pageSize=1",
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([{
            "dealId": "abc",
            "storeId": 2,
            "title": "Some Game",
            "metacriticLink": "https://www.metacritic.com/game/pc/some-game",
            "isOnSale": true,
            "thumbnail": "https://example.com/t.jpg",
            "dealRating": 9.1,
            "salePrice": 4.99,
            "normalPrice": 19.99
        }])
    );
}

#[tokio::test]
async fn live_deals_upstream_failure_is_502() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());
    let (status, body) = call(&app, Method::GET, "/deals/live", None).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "upstream_error");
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
