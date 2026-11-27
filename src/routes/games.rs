use axum::{Json, extract::State};

use crate::{
    AppState,
    cheapshark::types::{BatchQuery, GameDetails, GameSummary, GamesQuery},
    error::{AppError, ErrorBody},
    extract::{ApiPath, ApiQuery},
};

/// Search games by title or Steam app id; each result includes its cheapest deal.
#[utoipa::path(
    get, path = "/games", tag = "games", params(GamesQuery),
    responses((status = 200, body = Vec<GameSummary>), (status = 400, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn search(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<GamesQuery>,
) -> Result<Json<Vec<GameSummary>>, AppError> {
    Ok(Json(state.cheapshark.games(&query).await?))
}

/// Look up several games at once (max 25), in the order requested.
#[utoipa::path(
    get, path = "/games/batch", tag = "games", params(BatchQuery),
    responses((status = 200, body = Vec<GameDetails>), (status = 400, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn batch(
    State(state): State<AppState>,
    ApiQuery(query): ApiQuery<BatchQuery>,
) -> Result<Json<Vec<GameDetails>>, AppError> {
    Ok(Json(state.cheapshark.games_batch(&query.parse()?).await?))
}

/// Look up one game with all of its current deals.
#[utoipa::path(
    get, path = "/games/{game_id}", tag = "games",
    params(("game_id" = u64, Path, description = "CheapShark game id")),
    responses((status = 200, body = GameDetails), (status = 404, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn get_one(
    State(state): State<AppState>,
    ApiPath(game_id): ApiPath<u64>,
) -> Result<Json<GameDetails>, AppError> {
    Ok(Json(state.cheapshark.game(game_id).await?))
}
