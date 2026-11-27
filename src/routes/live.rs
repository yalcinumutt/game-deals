//! Live deals, fetched from CheapShark.

use axum::{Json, extract::State};

use crate::{
    AppState,
    cheapshark::types::{DealDetails, LiveDealPage, LiveDealsQuery},
    error::{AppError, ErrorBody},
    extract::{ApiPath, ApiQuery},
};

/// Search live deals across stores.
#[utoipa::path(
    get, path = "/deals/live", tag = "live", params(LiveDealsQuery),
    responses(
        (status = 200, body = LiveDealPage),
        (status = 400, body = ErrorBody),
        (status = 429, description = "CheapShark rate limit; see Retry-After", body = ErrorBody),
        (status = 502, body = ErrorBody),
    )
)]
pub async fn list(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<LiveDealsQuery>,
) -> Result<Json<LiveDealPage>, AppError> {
    Ok(Json(state.cheapshark.deals(&query).await?))
}

/// Look up one deal: game info, cheaper alternatives and the all-time low.
#[utoipa::path(
    get, path = "/deals/live/{deal_id}", tag = "live",
    params(("deal_id" = String, Path, description = "Deal id as returned by the API (URL-encode it)")),
    responses((status = 200, body = DealDetails), (status = 404, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn lookup(
    State(state): State<AppState>,
    ApiPath(deal_id): ApiPath<String>,
) -> Result<Json<DealDetails>, AppError> {
    Ok(Json(state.cheapshark.deal(&deal_id).await?))
}
