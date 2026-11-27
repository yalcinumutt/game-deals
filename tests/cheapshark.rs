mod common;

use axum::http::{Method, StatusCode};
use common::{call, router_without_db, send};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path, query_param},
};

fn raw_deal() -> Value {
    json!({
        "internalName": "SOMEGAME",
        "title": "Some Game",
        "metacriticLink": "/game/pc/some-game",
        "dealID": "ab%2Fc%2Bd%3D",
        "storeID": "2",
        "gameID": "77",
        "salePrice": "4.99",
        "normalPrice": "19.99",
        "isOnSale": "1",
        "savings": "75.037519",
        "metacriticScore": "91",
        "steamRatingText": "Very Positive",
        "steamRatingPercent": "92",
        "steamRatingCount": "1500",
        "steamAppID": "238010",
        "releaseDate": 1382400000,
        "lastChange": 1621536418,
        "dealRating": "9.1",
        "thumb": "https://example.com/t.jpg"
    })
}

#[tokio::test]
async fn deals_are_normalised_and_paged() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(header("user-agent", "game-deals-tests"))
        .and(query_param("storeID", "1,2"))
        .and(query_param("upperPrice", "10"))
        .and(query_param("pageSize", "1"))
        .and(query_param("sortBy", "Savings"))
        .and(query_param("onSale", "1"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Page-Count", "42")
                .set_body_json(json!([raw_deal()])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());
    let (status, body) = call(
        &app,
        Method::GET,
        "/deals/live?storeId=1,2&upperPrice=10&pageSize=1&sortBy=Savings&onSale=true",
        None,
    )
    .await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["totalPages"], 42);
    assert_eq!(body["pageSize"], 1);
    assert_eq!(body["pageNumber"], 0);
    let deal = &body["items"][0];
    assert_eq!(deal["dealId"], "ab/c+d=");
    assert_eq!(
        deal["redirectUrl"],
        "https://www.cheapshark.com/redirect?dealID=ab%2Fc%2Bd%3D"
    );
    assert_eq!(deal["storeId"], 2);
    assert_eq!(deal["gameId"], 77);
    assert_eq!(deal["salePrice"], 4.99);
    assert_eq!(deal["isOnSale"], true);
    assert_eq!(deal["metacriticScore"], 91);
    assert_eq!(deal["steamAppId"], 238010);
    assert_eq!(deal["thumbnail"], "https://example.com/t.jpg");
    assert_eq!(
        deal["metacriticLink"],
        "https://www.metacritic.com/game/pc/some-game"
    );
}

#[tokio::test]
async fn identical_requests_hit_upstream_once() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([raw_deal()])))
        .expect(1)
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());
    for _ in 0..3 {
        let (status, _) = call(&app, Method::GET, "/deals/live?title=some", None).await;
        assert_eq!(status, StatusCode::OK);
    }
    // `expect(1)` is verified when the server drops.
}

#[tokio::test]
async fn deals_query_is_validated() {
    let app = router_without_db("http://unused.invalid");
    for uri in [
        "/deals/live?pageSize=0",
        "/deals/live?pageSize=61",
        "/deals/live?maxAge=0",
        "/deals/live?storeId=1;2",
        "/deals/live?sortBy=Nope",
        "/deals/live?upperPrice=abc",
    ] {
        let (status, body) = call(&app, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(body["code"], "bad_request", "{uri}");
    }
}

#[tokio::test]
async fn upstream_failures_map_to_502_and_429() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(query_param("title", "boom"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(query_param("title", "slow"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "120"))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());

    let (status, body) = call(&app, Method::GET, "/deals/live?title=boom", None).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(body["code"], "upstream_error");

    let reply = send(&app, Method::GET, "/deals/live?title=slow", &[], None).await;
    assert_eq!(reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(reply.body["code"], "rate_limited");
    assert_eq!(reply.headers["retry-after"], "120");
}

#[tokio::test]
async fn deal_lookup_sends_the_plain_id_and_handles_unknown_ids() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(query_param("id", "ab/c+d="))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "gameInfo": {
                "storeID": "1", "gameID": "93503", "name": "BioShock Infinite",
                "steamAppID": "8870", "salePrice": "29.99", "retailPrice": "29.99",
                "steamRatingText": "Very Positive", "steamRatingPercent": "93",
                "steamRatingCount": "98477", "metacriticScore": "94",
                "metacriticLink": "/game/pc/bioshock-infinite", "releaseDate": 1364169600,
                "publisher": "N/A", "steamworks": "1", "thumb": "https://example.com/b.jpg"
            },
            "cheaperStores": [
                {"dealID": "x%2By%3D", "storeID": "7", "salePrice": "9.99", "retailPrice": "29.99"}
            ],
            "cheapestPrice": {"price": "7.49", "date": 1500000000}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/deals"))
        .and(query_param("id", "missing"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());

    // `%2F` must survive routing as part of the path segment.
    let (status, body) = call(&app, Method::GET, "/deals/live/ab%2Fc%2Bd%3D", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["dealId"], "ab/c+d=");
    assert_eq!(body["gameInfo"]["name"], "BioShock Infinite");
    assert_eq!(body["gameInfo"]["steamworks"], true);
    assert_eq!(body["gameInfo"]["publisher"], Value::Null);
    assert_eq!(body["cheaperStores"][0]["dealId"], "x+y=");
    assert_eq!(body["cheapestPriceEver"]["price"], 7.49);

    let (status, body) = call(&app, Method::GET, "/deals/live/missing", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");
}

#[tokio::test]
async fn games_search_and_lookup() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games"))
        .and(query_param("title", "batman"))
        .and(query_param("limit", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "gameID": "612", "steamAppID": null, "cheapest": "2.99",
            "cheapestDealID": "Dtz%2Fv%3D", "external": "LEGO Batman",
            "internalName": "LEGOBATMAN", "thumb": "https://example.com/l.jpg"
        }])))
        .mount(&server)
        .await;
    let game = json!({
        "info": {"title": "LEGO Batman", "steamAppID": "21000", "thumb": "https://example.com/l.jpg"},
        "cheapestPriceEver": {"price": "2.28", "date": 1759177295},
        "deals": [{"storeID": "21", "dealID": "a%3D", "price": "2.99", "retailPrice": "19.99", "savings": "85.04"}]
    });
    Mock::given(method("GET"))
        .and(path("/games"))
        .and(query_param("id", "612"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&game))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/games"))
        .and(query_param("ids", "612,999"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "612": game })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/games"))
        .and(query_param("id", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());

    let (status, body) = call(&app, Method::GET, "/games?title=batman&limit=2", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["title"], "LEGO Batman");
    assert_eq!(body[0]["steamAppId"], Value::Null);
    assert_eq!(body[0]["cheapestPrice"], 2.99);
    assert_eq!(body[0]["cheapestDealId"], "Dtz/v=");

    let (status, body) = call(&app, Method::GET, "/games/612", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["gameId"], 612);
    assert_eq!(body["steamAppId"], 21000);
    assert_eq!(body["cheapestPriceEver"]["price"], 2.28);
    assert_eq!(body["deals"][0]["dealId"], "a=");
    assert_eq!(body["deals"][0]["storeId"], 21);

    // unknown ids are skipped in batch lookups
    let (status, body) = call(&app, Method::GET, "/games/batch?ids=612,999", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["gameId"], 612);

    let (status, _) = call(&app, Method::GET, "/games/1", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn games_inputs_are_validated() {
    let app = router_without_db("http://unused.invalid");
    for uri in [
        "/games",
        "/games?title=%20",
        "/games?title=x&limit=0",
        "/games/batch",
        "/games/batch?ids=",
        "/games/batch?ids=1,x",
        "/games/batch?ids=1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26",
        "/games/abc",
    ] {
        let (status, body) = call(&app, Method::GET, uri, None).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(body["code"], "bad_request", "{uri}");
    }
}

#[tokio::test]
async fn stores_have_absolute_images_and_last_change() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/stores"))
        .and(query_param("lastChange", ""))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"1": "1687194696", "2": "1687192946"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/stores"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
            "storeID": "1", "storeName": "Steam", "isActive": 1,
            "images": {"banner": "/img/stores/banners/0.png", "logo": "/img/stores/logos/0.png", "icon": "/img/stores/icons/0.png"}
        }])))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());

    let (status, body) = call(&app, Method::GET, "/stores", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["storeId"], 1);
    assert_eq!(body[0]["name"], "Steam");
    assert_eq!(body[0]["isActive"], true);
    assert_eq!(
        body[0]["images"]["icon"],
        "https://www.cheapshark.com/img/stores/icons/0.png"
    );

    let (status, body) = call(&app, Method::GET, "/stores/last-change", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"1": 1687194696_i64, "2": 1687192946_i64}));
}

#[tokio::test]
async fn alerts_flow() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/alerts"))
        .and(query_param("action", "set"))
        .and(query_param("email", "me@example.org"))
        .and(query_param("gameID", "59"))
        .and(query_param("price", "14.99"))
        .respond_with(ResponseTemplate::new(200).set_body_string("true"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/alerts"))
        .and(query_param("action", "delete"))
        .respond_with(ResponseTemplate::new(200).set_body_string("false"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/alerts"))
        .and(query_param("action", "manage"))
        .respond_with(ResponseTemplate::new(200).set_body_string("Link sent to email"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/alerts"))
        .and(query_param("action", "get"))
        .and(query_param("key", "secret"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"price": "20.00", "game": "Cyberpunk 2077", "gameID": "264414"}
        ])))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());
    let alert = json!({"email": "me@example.org", "gameId": 59, "price": 14.99});

    let (status, _) = call(&app, Method::PUT, "/alerts", Some(alert)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    // CheapShark answers `false` -> 400
    let (status, body) = call(
        &app,
        Method::DELETE,
        "/alerts",
        Some(json!({"email": "me@example.org", "gameId": 59})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["code"], "bad_request");

    let (status, _) = call(
        &app,
        Method::POST,
        "/alerts/manage",
        Some(json!({"email": "me@example.org"})),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let reply = send(
        &app,
        Method::GET,
        "/alerts",
        &[("x-alerts-key", "secret")],
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(
        reply.body,
        json!([{"gameId": 264414, "game": "Cyberpunk 2077", "price": 20.0}])
    );

    let (status, _) = call(&app, Method::GET, "/alerts", None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn alert_inputs_are_validated() {
    let app = router_without_db("http://unused.invalid");
    for alert in [
        json!({"email": "nope", "gameId": 1, "price": 5.0}),
        json!({"email": "a@b.co", "gameId": 1, "price": 0}),
        json!({"email": "a@b.co", "gameId": 1, "price": -3}),
        json!({"email": "a@b.co", "gameId": 1}),
    ] {
        let (status, body) = call(&app, Method::PUT, "/alerts", Some(alert.clone())).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{alert}");
        assert_eq!(body["code"], "bad_request");
    }
}

#[tokio::test]
async fn upstream_4xx_maps_to_client_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games"))
        .and(query_param("id", "5"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/alerts"))
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;

    let app = router_without_db(&server.uri());

    let (status, body) = call(&app, Method::GET, "/games/5", None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["code"], "not_found");

    let reply = send(
        &app,
        Method::GET,
        "/alerts",
        &[("x-alerts-key", "bad")],
        None,
    )
    .await;
    assert_eq!(reply.status, StatusCode::BAD_REQUEST);
    assert_eq!(reply.body["code"], "bad_request");
}
