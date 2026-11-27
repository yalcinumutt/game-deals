use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::{HeaderValue, StatusCode, header::RETRY_AFTER},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("resource not found")]
    NotFound,
    #[error("{0}")]
    BadRequest(String),
    #[error("upstream service error: {0}")]
    Upstream(String),
    #[error("upstream rate limit reached, retry later")]
    RateLimited { retry_after: Option<u64> },
    #[error("database error")]
    Database(#[from] sqlx::Error),
}

/// Failure of a request to CheapShark. `Clone` so it can be shared between
/// callers waiting on the same coalesced request.
#[derive(Debug, Clone, thiserror::Error)]
pub enum FetchError {
    #[error("{0}")]
    Upstream(String),
    #[error("rate limited")]
    RateLimited { retry_after: Option<u64> },
    #[error("not found")]
    NotFound,
    #[error("CheapShark rejected the request")]
    Rejected,
}

impl From<FetchError> for AppError {
    fn from(err: FetchError) -> Self {
        match err {
            FetchError::Upstream(msg) => AppError::Upstream(msg),
            FetchError::RateLimited { retry_after } => AppError::RateLimited { retry_after },
            FetchError::NotFound => AppError::NotFound,
            FetchError::Rejected => AppError::BadRequest(
                "CheapShark rejected the request; check the input values".into(),
            ),
        }
    }
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

impl From<QueryRejection> for AppError {
    fn from(rejection: QueryRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    /// Machine readable error code.
    pub code: &'static str,
    /// Human readable message.
    pub message: String,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            AppError::Upstream(_) => (StatusCode::BAD_GATEWAY, "upstream_error"),
            AppError::RateLimited { .. } => (StatusCode::TOO_MANY_REQUESTS, "rate_limited"),
            AppError::Database(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };

        let message = match &self {
            // Never leak database internals to clients.
            AppError::Database(err) => {
                tracing::error!(error = ?err, "database error");
                "internal server error".to_string()
            }
            other => other.to_string(),
        };

        let mut response = (status, Json(ErrorBody { code, message })).into_response();
        if let AppError::RateLimited {
            retry_after: Some(secs),
        } = self
            && let Ok(value) = HeaderValue::from_str(&secs.to_string())
        {
            response.headers_mut().insert(RETRY_AFTER, value);
        }
        response
    }
}
