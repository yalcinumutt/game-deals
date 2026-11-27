pub mod cheapshark;
pub mod config;
pub mod error;
pub mod extract;
pub mod models;
pub mod routes;

use axum::{
    Router,
    response::Redirect,
    routing::{get, post},
};
use sqlx::PgPool;
use tower_http::{compression::CompressionLayer, trace::TraceLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::{
    cheapshark::CheapSharkClient,
    routes::{alerts, deals, games, live, stores},
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub cheapshark: CheapSharkClient,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Game Deals",
        description = "Stored deals plus live game deals, games, stores and price alerts from CheapShark."
    ),
    paths(
        routes::health,
        deals::list,
        deals::create,
        deals::get_one,
        deals::replace,
        deals::update,
        deals::remove,
        live::list,
        live::lookup,
        games::search,
        games::batch,
        games::get_one,
        stores::list,
        stores::last_change,
        alerts::set,
        alerts::remove,
        alerts::manage,
        alerts::list,
    ),
    components(schemas(
        models::Deal,
        models::NewDeal,
        models::UpdateDeal,
        models::DealPage,
        error::ErrorBody,
        routes::Health,
        cheapshark::types::SortBy,
        cheapshark::types::LiveDeal,
        cheapshark::types::LiveDealPage,
        cheapshark::types::DealDetails,
        cheapshark::types::DealGameInfo,
        cheapshark::types::CheaperStore,
        cheapshark::types::PriceRecord,
        cheapshark::types::GameSummary,
        cheapshark::types::GameDetails,
        cheapshark::types::GameStoreDeal,
        cheapshark::types::Store,
        cheapshark::types::StoreImages,
        cheapshark::types::SetAlert,
        cheapshark::types::DeleteAlert,
        cheapshark::types::ManageAlerts,
        cheapshark::types::Alert,
    ))
)]
pub struct ApiDoc;

pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/", get(|| async { Redirect::to("/docs") }))
        .route("/health", get(routes::health))
        // Stored deals (database)
        .route("/deals", get(deals::list).post(deals::create))
        .route(
            "/deals/{id}",
            get(deals::get_one)
                .put(deals::replace)
                .patch(deals::update)
                .delete(deals::remove),
        )
        // Live data (CheapShark)
        .route("/deals/live", get(live::list))
        .route("/deals/live/{deal_id}", get(live::lookup))
        .route("/games", get(games::search))
        .route("/games/batch", get(games::batch))
        .route("/games/{game_id}", get(games::get_one))
        .route("/stores", get(stores::list))
        .route("/stores/last-change", get(stores::last_change))
        .route(
            "/alerts",
            get(alerts::list).put(alerts::set).delete(alerts::remove),
        )
        .route("/alerts/manage", post(alerts::manage))
        .with_state(state)
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
}
