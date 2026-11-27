pub mod cheapshark;
pub mod config;
pub mod error;
pub mod models;
pub mod routes;

use axum::{Router, response::Redirect, routing::get};
use sqlx::PgPool;
use tower_http::{compression::CompressionLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::cheapshark::CheapSharkClient;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cheapshark: CheapSharkClient,
}

#[derive(OpenApi)]
#[openapi(
    info(title = "Game Deals", description = "Stored and live game deals."),
    paths(
        routes::health,
        routes::list,
        routes::live,
        routes::create,
        routes::get_one,
        routes::replace,
        routes::update,
        routes::remove,
    ),
    components(schemas(
        models::Deal,
        models::NewDeal,
        models::UpdateDeal,
        models::DealPage,
        models::LiveDeal,
        error::ErrorBody,
        routes::Health,
    ))
)]
pub struct ApiDoc;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::to("/docs") }))
        .route("/health", get(routes::health))
        .route("/deals", get(routes::list).post(routes::create))
        .route("/deals/live", get(routes::live))
        .route(
            "/deals/{id}",
            get(routes::get_one)
                .put(routes::replace)
                .patch(routes::update)
                .delete(routes::remove),
        )
        .with_state(state)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}
