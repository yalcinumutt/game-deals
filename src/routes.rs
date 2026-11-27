use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::{
    AppState,
    error::{AppError, ErrorBody},
    models::{Deal, DealPage, ListQuery, LiveDeal, LiveQuery, NewDeal, UpdateDeal},
};

#[derive(Serialize, ToSchema)]
pub struct Health {
    pub status: &'static str,
}

/// Liveness check.
#[utoipa::path(get, path = "/health", responses((status = 200, body = Health)))]
pub async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

/// List stored deals.
#[utoipa::path(
    get, path = "/deals", params(ListQuery),
    responses((status = 200, body = DealPage))
)]
pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<DealPage>, AppError> {
    let (limit, offset) = (query.limit(), query.offset());

    let items = sqlx::query_as::<_, Deal>(
        "SELECT id, title, metacritic_link, is_on_sale, thumbnail, deal_rating
         FROM deals
         WHERE ($1::bool IS NULL OR is_on_sale = $1)
         ORDER BY id
         LIMIT $2 OFFSET $3",
    )
    .bind(query.is_on_sale)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;

    let total: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM deals WHERE ($1::bool IS NULL OR is_on_sale = $1)",
    )
    .bind(query.is_on_sale)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(DealPage {
        items,
        total,
        limit,
        offset,
    }))
}

/// Fetch current deals live from CheapShark.
#[utoipa::path(
    get, path = "/deals/live", params(LiveQuery),
    responses(
        (status = 200, body = Vec<LiveDeal>),
        (status = 502, description = "CheapShark failed", body = ErrorBody),
    )
)]
pub async fn live(
    State(state): State<AppState>,
    Query(query): Query<LiveQuery>,
) -> Result<Json<Vec<LiveDeal>>, AppError> {
    Ok(Json(state.cheapshark.deals(&query).await?))
}

/// Create a deal.
#[utoipa::path(
    post, path = "/deals", request_body = NewDeal,
    responses(
        (status = 201, body = Deal),
        (status = 400, body = ErrorBody),
    )
)]
pub async fn create(
    State(state): State<AppState>,
    Json(new): Json<NewDeal>,
) -> Result<(StatusCode, Json<Deal>), AppError> {
    new.validate()?;

    let deal = sqlx::query_as::<_, Deal>(
        "INSERT INTO deals (title, metacritic_link, is_on_sale, thumbnail, deal_rating)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, title, metacritic_link, is_on_sale, thumbnail, deal_rating",
    )
    .bind(&new.title)
    .bind(&new.metacritic_link)
    .bind(new.is_on_sale)
    .bind(&new.thumbnail)
    .bind(new.deal_rating)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(deal)))
}

/// Get a deal by id.
#[utoipa::path(
    get, path = "/deals/{id}", params(("id" = i64, Path, description = "Deal id")),
    responses((status = 200, body = Deal), (status = 404, body = ErrorBody))
)]
pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Deal>, AppError> {
    sqlx::query_as::<_, Deal>(
        "SELECT id, title, metacritic_link, is_on_sale, thumbnail, deal_rating
         FROM deals WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .map(Json)
    .ok_or(AppError::NotFound)
}

/// Replace a deal.
#[utoipa::path(
    put, path = "/deals/{id}", params(("id" = i64, Path, description = "Deal id")),
    request_body = NewDeal,
    responses((status = 200, body = Deal), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody))
)]
pub async fn replace(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(new): Json<NewDeal>,
) -> Result<Json<Deal>, AppError> {
    new.validate()?;

    sqlx::query_as::<_, Deal>(
        "UPDATE deals
         SET title = $2, metacritic_link = $3, is_on_sale = $4, thumbnail = $5,
             deal_rating = $6, updated_at = now()
         WHERE id = $1
         RETURNING id, title, metacritic_link, is_on_sale, thumbnail, deal_rating",
    )
    .bind(id)
    .bind(&new.title)
    .bind(&new.metacritic_link)
    .bind(new.is_on_sale)
    .bind(&new.thumbnail)
    .bind(new.deal_rating)
    .fetch_optional(&state.db)
    .await?
    .map(Json)
    .ok_or(AppError::NotFound)
}

/// Partially update a deal.
#[utoipa::path(
    patch, path = "/deals/{id}", params(("id" = i64, Path, description = "Deal id")),
    request_body = UpdateDeal,
    responses((status = 200, body = Deal), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody))
)]
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(patch): Json<UpdateDeal>,
) -> Result<Json<Deal>, AppError> {
    patch.validate()?;

    sqlx::query_as::<_, Deal>(
        "UPDATE deals
         SET title           = COALESCE($2, title),
             metacritic_link = COALESCE($3, metacritic_link),
             is_on_sale      = COALESCE($4, is_on_sale),
             thumbnail       = COALESCE($5, thumbnail),
             deal_rating     = COALESCE($6, deal_rating),
             updated_at      = now()
         WHERE id = $1
         RETURNING id, title, metacritic_link, is_on_sale, thumbnail, deal_rating",
    )
    .bind(id)
    .bind(&patch.title)
    .bind(&patch.metacritic_link)
    .bind(patch.is_on_sale)
    .bind(&patch.thumbnail)
    .bind(patch.deal_rating)
    .fetch_optional(&state.db)
    .await?
    .map(Json)
    .ok_or(AppError::NotFound)
}

/// Delete a deal.
#[utoipa::path(
    delete, path = "/deals/{id}", params(("id" = i64, Path, description = "Deal id")),
    responses((status = 204, description = "Deleted"), (status = 404, body = ErrorBody))
)]
pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    let result = sqlx::query("DELETE FROM deals WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}
