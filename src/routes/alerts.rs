//! Price alerts, delegated to CheapShark (it sends the emails).
//! Emails and the alerts key are sent in bodies/headers so they stay out of URLs and logs.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};

use crate::{
    AppState,
    cheapshark::types::{Alert, DeleteAlert, ManageAlerts, SetAlert, validate_email},
    error::{AppError, ErrorBody},
    extract::ApiJson,
};

/// Create or update a price alert.
#[utoipa::path(
    put, path = "/alerts", tag = "alerts", request_body = SetAlert,
    responses((status = 204, description = "Alert saved"), (status = 400, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn set(
    State(state): State<AppState>,
    ApiJson(alert): ApiJson<SetAlert>,
) -> Result<StatusCode, AppError> {
    alert.validate()?;
    if state.cheapshark.set_alert(&alert).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::BadRequest(
            "CheapShark rejected the alert; check email, gameId and price".into(),
        ))
    }
}

/// Delete a price alert.
#[utoipa::path(
    delete, path = "/alerts", tag = "alerts", request_body = DeleteAlert,
    responses((status = 204, description = "Alert deleted"), (status = 400, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn remove(
    State(state): State<AppState>,
    ApiJson(alert): ApiJson<DeleteAlert>,
) -> Result<StatusCode, AppError> {
    validate_email(&alert.email)?;
    if state.cheapshark.delete_alert(&alert).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::BadRequest(
            "CheapShark rejected the request; check email and gameId".into(),
        ))
    }
}

/// Email the user a link for managing their alerts.
#[utoipa::path(
    post, path = "/alerts/manage", tag = "alerts", request_body = ManageAlerts,
    responses((status = 202, description = "Email sent"), (status = 400, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn manage(
    State(state): State<AppState>,
    ApiJson(req): ApiJson<ManageAlerts>,
) -> Result<StatusCode, AppError> {
    validate_email(&req.email)?;
    state.cheapshark.manage_alerts(&req.email).await?;
    Ok(StatusCode::ACCEPTED)
}

/// List alerts using the key from the management email (send it in `X-Alerts-Key`).
#[utoipa::path(
    get, path = "/alerts", tag = "alerts",
    params(("X-Alerts-Key" = String, Header, description = "Key from the management email")),
    responses((status = 200, body = Vec<Alert>), (status = 400, body = ErrorBody), (status = 404, body = ErrorBody), (status = 502, body = ErrorBody))
)]
pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Alert>>, AppError> {
    let key = headers
        .get("x-alerts-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .ok_or_else(|| AppError::BadRequest("X-Alerts-Key header is required".into()))?;
    Ok(Json(state.cheapshark.alerts(key).await?))
}
