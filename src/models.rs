use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use utoipa::{IntoParams, ToSchema};

use crate::error::AppError;

/// A deal stored in the database.
#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Deal {
    pub id: i64,
    pub title: String,
    pub metacritic_link: Option<String>,
    pub is_on_sale: bool,
    pub thumbnail: String,
    /// Rating between 0 and 10.
    pub deal_rating: f64,
}

/// Payload used to create or fully replace a deal.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewDeal {
    pub title: String,
    pub metacritic_link: Option<String>,
    #[serde(default)]
    pub is_on_sale: bool,
    pub thumbnail: String,
    pub deal_rating: f64,
}

/// Payload used to partially update a deal. Omitted fields are left untouched.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateDeal {
    pub title: Option<String>,
    pub metacritic_link: Option<String>,
    pub is_on_sale: Option<bool>,
    pub thumbnail: Option<String>,
    pub deal_rating: Option<f64>,
}

fn validate_title(title: &str) -> Result<(), AppError> {
    if title.trim().is_empty() {
        return Err(AppError::BadRequest("title must not be empty".into()));
    }
    Ok(())
}

fn validate_rating(rating: f64) -> Result<(), AppError> {
    if !(0.0..=10.0).contains(&rating) {
        return Err(AppError::BadRequest(
            "dealRating must be between 0 and 10".into(),
        ));
    }
    Ok(())
}

impl NewDeal {
    pub fn validate(&self) -> Result<(), AppError> {
        validate_title(&self.title)?;
        validate_rating(self.deal_rating)
    }
}

impl UpdateDeal {
    pub fn validate(&self) -> Result<(), AppError> {
        if let Some(title) = &self.title {
            validate_title(title)?;
        }
        if let Some(rating) = self.deal_rating {
            validate_rating(rating)?;
        }
        Ok(())
    }
}

/// Query parameters for listing stored deals.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query, rename_all = "camelCase")]
pub struct ListQuery {
    /// Page size, 1-100 (default 20).
    pub limit: Option<i64>,
    /// Number of deals to skip (default 0).
    pub offset: Option<i64>,
    /// Only return deals that are (or are not) on sale.
    pub is_on_sale: Option<bool>,
}

impl ListQuery {
    pub fn limit(&self) -> i64 {
        self.limit.unwrap_or(20).clamp(1, 100)
    }

    pub fn offset(&self) -> i64 {
        self.offset.unwrap_or(0).max(0)
    }
}

/// A page of stored deals.
#[derive(Debug, Serialize, ToSchema)]
pub struct DealPage {
    pub items: Vec<Deal>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

/// Query parameters for fetching live deals from CheapShark.
#[derive(Debug, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query, rename_all = "camelCase")]
pub struct LiveQuery {
    /// CheapShark store id (default 1 = Steam).
    pub store_id: Option<u32>,
    /// Maximum sale price (default 15).
    pub upper_price: Option<u32>,
    /// Number of deals to return, 1-60 (default 15).
    pub page_size: Option<u32>,
}

/// A deal fetched live from CheapShark.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LiveDeal {
    pub deal_id: String,
    pub store_id: u32,
    pub title: String,
    pub metacritic_link: Option<String>,
    pub is_on_sale: bool,
    pub thumbnail: String,
    pub deal_rating: f64,
    pub sale_price: f64,
    pub normal_price: f64,
}
