//! Public request/response types for the CheapShark-backed endpoints.

use percent_encoding::{NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use super::raw::*;
use crate::error::AppError;

const CHEAPSHARK_SITE: &str = "https://www.cheapshark.com";
const METACRITIC_SITE: &str = "https://www.metacritic.com";

/// CheapShark returns deal ids percent-encoded; we expose the plain value and
/// let HTTP clients encode it as needed.
fn decode_id(raw: &str) -> String {
    percent_decode_str(raw).decode_utf8_lossy().into_owned()
}

/// CheapShark requires sending users to deals through its redirect page.
pub fn redirect_url(deal_id: &str) -> String {
    format!(
        "{CHEAPSHARK_SITE}/redirect?dealID={}",
        utf8_percent_encode(deal_id, NON_ALPHANUMERIC)
    )
}

fn metacritic_url(link: Option<String>) -> Option<String> {
    link.filter(|l| !l.is_empty())
        .map(|l| match l.strip_prefix('/') {
            Some(path) => format!("{METACRITIC_SITE}/{path}"),
            None => l,
        })
}

fn non_zero<T: Default + PartialEq>(value: Option<T>) -> Option<T> {
    value.filter(|v| *v != T::default())
}

// ---------------------------------------------------------------- deals ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ToSchema)]
pub enum SortBy {
    DealRating,
    Title,
    Savings,
    Price,
    Metacritic,
    Reviews,
    ReviewCount,
    Release,
    Store,
    Recent,
}

impl SortBy {
    fn as_str(self) -> &'static str {
        match self {
            SortBy::DealRating => "DealRating",
            SortBy::Title => "Title",
            SortBy::Savings => "Savings",
            SortBy::Price => "Price",
            SortBy::Metacritic => "Metacritic",
            SortBy::Reviews => "Reviews",
            SortBy::ReviewCount => "ReviewCount",
            SortBy::Release => "Release",
            SortBy::Store => "Store",
            SortBy::Recent => "Recent",
        }
    }
}

/// Filters for searching live deals. Every parameter is optional.
#[derive(Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query, rename_all = "camelCase")]
pub struct LiveDealsQuery {
    /// Comma separated store ids (see `GET /stores`). All stores if omitted.
    pub store_id: Option<String>,
    /// Zero-based page number (default 0). See `totalPages` in the response.
    pub page_number: Option<u32>,
    /// Deals per page, 1-60 (default 60).
    pub page_size: Option<u32>,
    /// Sort criterion (default `DealRating`).
    pub sort_by: Option<SortBy>,
    /// Reverse the default order of `sortBy` (best first; Price and Title run lowest/A-Z first).
    pub desc: Option<bool>,
    /// Only deals priced above this value (USD).
    pub lower_price: Option<u32>,
    /// Only deals priced at or below this value (USD). 50 means no limit.
    pub upper_price: Option<u32>,
    /// Minimum Metacritic score.
    pub metacritic: Option<u32>,
    /// Minimum Steam review percentage.
    pub steam_rating: Option<u32>,
    /// Minimum number of Steam reviews.
    pub minimum_review_count: Option<u32>,
    /// Only deals found within this many hours (1-2500).
    pub max_age: Option<u32>,
    /// Comma separated Steam app ids.
    pub steam_app_id: Option<String>,
    /// Text contained anywhere in the game title.
    pub title: Option<String>,
    /// Require `title` to match exactly.
    pub exact: Option<bool>,
    /// Only AAA games (retail price above $29).
    pub aaa: Option<bool>,
    /// Only deals that redeem on Steam.
    pub steamworks: Option<bool>,
    /// Only games currently on sale.
    pub on_sale: Option<bool>,
}

fn bad(msg: &str) -> AppError {
    AppError::BadRequest(msg.to_string())
}

fn id_list(value: &str, name: &str) -> Result<String, AppError> {
    let valid = !value.is_empty()
        && value
            .split(',')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    if valid {
        Ok(value.to_string())
    } else {
        Err(bad(&format!(
            "{name} must be a comma separated list of numbers"
        )))
    }
}

impl LiveDealsQuery {
    /// Validate and translate into CheapShark's query parameters.
    pub fn to_upstream(&self) -> Result<Vec<(&'static str, String)>, AppError> {
        let mut q: Vec<(&'static str, String)> = Vec::new();

        if let Some(v) = &self.store_id {
            q.push(("storeID", id_list(v, "storeId")?));
        }
        if let Some(v) = self.page_number {
            q.push(("pageNumber", v.to_string()));
        }
        if let Some(v) = self.page_size {
            if !(1..=60).contains(&v) {
                return Err(bad("pageSize must be between 1 and 60"));
            }
            q.push(("pageSize", v.to_string()));
        }
        if let Some(v) = self.sort_by {
            q.push(("sortBy", v.as_str().to_string()));
        }
        for (key, value) in [
            ("lowerPrice", self.lower_price),
            ("upperPrice", self.upper_price),
            ("metacritic", self.metacritic),
            ("steamRating", self.steam_rating),
            ("minimumReviewCount", self.minimum_review_count),
        ] {
            if let Some(v) = value {
                q.push((key, v.to_string()));
            }
        }
        if let Some(v) = self.max_age {
            if !(1..=2500).contains(&v) {
                return Err(bad("maxAge must be between 1 and 2500"));
            }
            q.push(("maxAge", v.to_string()));
        }
        if let Some(v) = &self.steam_app_id {
            q.push(("steamAppID", id_list(v, "steamAppId")?));
        }
        if let Some(v) = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
        {
            q.push(("title", v.to_string()));
        }
        for (key, value) in [
            ("desc", self.desc),
            ("exact", self.exact),
            ("AAA", self.aaa),
            ("steamworks", self.steamworks),
            ("onSale", self.on_sale),
        ] {
            if value == Some(true) {
                q.push((key, "1".to_string()));
            }
        }
        Ok(q)
    }
}

/// A deal: the price of a game at one store.
#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LiveDeal {
    pub deal_id: String,
    pub store_id: u32,
    pub game_id: u64,
    pub title: String,
    pub internal_name: String,
    pub thumbnail: String,
    /// Current price in USD.
    pub sale_price: f64,
    /// Regular price in USD.
    pub normal_price: f64,
    /// Discount in percent.
    pub savings: f64,
    pub is_on_sale: bool,
    /// Deal quality, normalised from 0 to 10.
    pub deal_rating: f64,
    pub metacritic_score: Option<u32>,
    pub metacritic_link: Option<String>,
    pub steam_rating_text: Option<String>,
    pub steam_rating_percent: Option<u32>,
    pub steam_rating_count: Option<u32>,
    pub steam_app_id: Option<u64>,
    /// Unix timestamp (seconds).
    pub release_date: Option<i64>,
    /// Unix timestamp (seconds).
    pub last_change: Option<i64>,
    /// Send users here to buy; required by CheapShark's terms.
    pub redirect_url: String,
}

impl From<RawDeal> for LiveDeal {
    fn from(r: RawDeal) -> Self {
        let deal_id = decode_id(&r.deal_id);
        LiveDeal {
            redirect_url: redirect_url(&deal_id),
            deal_id,
            store_id: r.store_id,
            game_id: r.game_id,
            title: r.title,
            internal_name: r.internal_name,
            thumbnail: r.thumb,
            sale_price: r.sale_price,
            normal_price: r.normal_price,
            savings: r.savings,
            is_on_sale: r.is_on_sale,
            deal_rating: r.deal_rating,
            metacritic_score: non_zero(r.metacritic_score),
            metacritic_link: metacritic_url(r.metacritic_link),
            steam_rating_text: r.steam_rating_text,
            steam_rating_percent: r.steam_rating_percent,
            steam_rating_count: r.steam_rating_count,
            steam_app_id: non_zero(r.steam_app_id),
            release_date: non_zero(r.release_date),
            last_change: r.last_change,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LiveDealPage {
    pub items: Vec<LiveDeal>,
    pub page_number: u32,
    pub page_size: u32,
    /// Number of pages for this query, as reported by CheapShark.
    pub total_pages: Option<u32>,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PriceRecord {
    pub price: f64,
    /// Unix timestamp (seconds).
    pub date: Option<i64>,
}

impl From<RawPrice> for PriceRecord {
    fn from(r: RawPrice) -> Self {
        PriceRecord {
            price: r.price,
            date: r.date,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DealGameInfo {
    pub store_id: u32,
    pub game_id: u64,
    pub name: String,
    pub steam_app_id: Option<u64>,
    pub sale_price: f64,
    pub retail_price: f64,
    pub steam_rating_text: Option<String>,
    pub steam_rating_percent: Option<u32>,
    pub steam_rating_count: Option<u32>,
    pub metacritic_score: Option<u32>,
    pub metacritic_link: Option<String>,
    pub release_date: Option<i64>,
    pub publisher: Option<String>,
    pub steamworks: bool,
    pub thumbnail: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CheaperStore {
    pub deal_id: String,
    pub store_id: u32,
    pub sale_price: f64,
    pub retail_price: f64,
    pub redirect_url: String,
}

/// A single deal with its game info, cheaper alternatives and price history.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DealDetails {
    pub deal_id: String,
    pub redirect_url: String,
    pub game_info: DealGameInfo,
    /// Current deals for the same game at lower prices.
    pub cheaper_stores: Vec<CheaperStore>,
    pub cheapest_price_ever: Option<PriceRecord>,
}

impl DealDetails {
    pub fn from_raw(deal_id: &str, r: RawDealLookup) -> Self {
        let g = r.game_info;
        DealDetails {
            deal_id: deal_id.to_string(),
            redirect_url: redirect_url(deal_id),
            game_info: DealGameInfo {
                store_id: g.store_id,
                game_id: g.game_id,
                name: g.name,
                steam_app_id: non_zero(g.steam_app_id),
                sale_price: g.sale_price,
                retail_price: g.retail_price,
                steam_rating_text: g.steam_rating_text,
                steam_rating_percent: g.steam_rating_percent,
                steam_rating_count: g.steam_rating_count,
                metacritic_score: non_zero(g.metacritic_score),
                metacritic_link: metacritic_url(g.metacritic_link),
                release_date: non_zero(g.release_date),
                publisher: g.publisher.filter(|p| !p.is_empty() && p != "N/A"),
                steamworks: g.steamworks,
                thumbnail: g.thumb,
            },
            cheaper_stores: r
                .cheaper_stores
                .into_iter()
                .map(|s| {
                    let deal_id = decode_id(&s.deal_id);
                    CheaperStore {
                        redirect_url: redirect_url(&deal_id),
                        deal_id,
                        store_id: s.store_id,
                        sale_price: s.sale_price,
                        retail_price: s.retail_price,
                    }
                })
                .collect(),
            cheapest_price_ever: r.cheapest_price.map(Into::into),
        }
    }
}

// ---------------------------------------------------------------- games ----

/// Search criteria for games. `title` or `steamAppId` is required.
#[derive(Debug, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
#[into_params(parameter_in = Query, rename_all = "camelCase")]
pub struct GamesQuery {
    /// Text contained in the game title.
    pub title: Option<String>,
    /// Steam app id.
    pub steam_app_id: Option<u64>,
    /// Maximum number of results (1-60).
    pub limit: Option<u32>,
    /// Require `title` to match exactly.
    pub exact: Option<bool>,
}

impl GamesQuery {
    pub fn to_upstream(&self) -> Result<Vec<(&'static str, String)>, AppError> {
        let title = self
            .title
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty());
        if title.is_none() && self.steam_app_id.is_none() {
            return Err(bad("either title or steamAppId is required"));
        }

        let mut q = Vec::new();
        if let Some(t) = title {
            q.push(("title", t.to_string()));
        }
        if let Some(id) = self.steam_app_id {
            q.push(("steamAppID", id.to_string()));
        }
        if let Some(limit) = self.limit {
            if !(1..=60).contains(&limit) {
                return Err(bad("limit must be between 1 and 60"));
            }
            q.push(("limit", limit.to_string()));
        }
        if self.exact == Some(true) {
            q.push(("exact", "1".to_string()));
        }
        Ok(q)
    }
}

/// Query for looking up several games at once.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct BatchQuery {
    /// Comma separated game ids, at most 25.
    pub ids: String,
}

impl BatchQuery {
    pub fn parse(&self) -> Result<Vec<u64>, AppError> {
        let ids = self
            .ids
            .split(',')
            .map(|part| part.trim().parse::<u64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| bad("ids must be a comma separated list of numbers"))?;
        if ids.is_empty() || ids.len() > 25 {
            return Err(bad("ids must contain between 1 and 25 game ids"));
        }
        Ok(ids)
    }
}

/// A game matching a search, with its cheapest current deal.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameSummary {
    pub game_id: u64,
    pub title: String,
    pub internal_name: String,
    pub steam_app_id: Option<u64>,
    pub thumbnail: String,
    pub cheapest_price: f64,
    pub cheapest_deal_id: String,
    pub cheapest_deal_redirect_url: String,
}

impl From<RawGameSummary> for GameSummary {
    fn from(r: RawGameSummary) -> Self {
        let cheapest_deal_id = decode_id(&r.cheapest_deal_id);
        GameSummary {
            game_id: r.game_id,
            title: r.external,
            internal_name: r.internal_name,
            steam_app_id: non_zero(r.steam_app_id),
            thumbnail: r.thumb,
            cheapest_price: r.cheapest,
            cheapest_deal_redirect_url: redirect_url(&cheapest_deal_id),
            cheapest_deal_id,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameStoreDeal {
    pub deal_id: String,
    pub store_id: u32,
    pub price: f64,
    pub retail_price: f64,
    /// Discount in percent.
    pub savings: f64,
    pub redirect_url: String,
}

/// A game with every current deal and its all-time low.
#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    pub game_id: u64,
    pub title: String,
    pub steam_app_id: Option<u64>,
    pub thumbnail: String,
    pub cheapest_price_ever: Option<PriceRecord>,
    pub deals: Vec<GameStoreDeal>,
}

impl GameDetails {
    pub fn from_raw(game_id: u64, r: RawGame) -> Self {
        GameDetails {
            game_id,
            title: r.info.title,
            steam_app_id: non_zero(r.info.steam_app_id),
            thumbnail: r.info.thumb,
            cheapest_price_ever: r.cheapest_price_ever.map(Into::into),
            deals: r
                .deals
                .into_iter()
                .map(|d| {
                    let deal_id = decode_id(&d.deal_id);
                    GameStoreDeal {
                        redirect_url: redirect_url(&deal_id),
                        deal_id,
                        store_id: d.store_id,
                        price: d.price,
                        retail_price: d.retail_price,
                        savings: d.savings,
                    }
                })
                .collect(),
        }
    }
}

// --------------------------------------------------------------- stores ----

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct StoreImages {
    pub banner: String,
    pub logo: String,
    pub icon: String,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    pub store_id: u32,
    pub name: String,
    pub is_active: bool,
    /// Absolute image URLs.
    pub images: StoreImages,
}

impl From<RawStore> for Store {
    fn from(r: RawStore) -> Self {
        let abs = |path: String| format!("{CHEAPSHARK_SITE}{path}");
        Store {
            store_id: r.store_id,
            name: r.store_name,
            is_active: r.is_active,
            images: StoreImages {
                banner: abs(r.images.banner),
                logo: abs(r.images.logo),
                icon: abs(r.images.icon),
            },
        }
    }
}

// --------------------------------------------------------------- alerts ----

/// Create or update a price alert.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetAlert {
    pub email: String,
    pub game_id: u64,
    /// Notify when any deal reaches or drops below this price (USD).
    pub price: f64,
}

/// Identify an alert to delete.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeleteAlert {
    pub email: String,
    pub game_id: u64,
}

/// Request an email containing a link to manage alerts.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ManageAlerts {
    pub email: String,
}

pub fn validate_email(email: &str) -> Result<(), AppError> {
    let ok = email.len() <= 254
        && email.split_once('@').is_some_and(|(user, domain)| {
            !user.is_empty() && domain.contains('.') && !domain.ends_with('.')
        })
        && !email.contains(char::is_whitespace);
    if ok {
        Ok(())
    } else {
        Err(bad("email is not valid"))
    }
}

impl SetAlert {
    pub fn validate(&self) -> Result<(), AppError> {
        validate_email(&self.email)?;
        if !self.price.is_finite() || self.price <= 0.0 {
            return Err(bad("price must be greater than 0"));
        }
        Ok(())
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub game_id: u64,
    pub game: String,
    pub price: f64,
}

impl From<RawAlert> for Alert {
    fn from(r: RawAlert) -> Self {
        Alert {
            game_id: r.game_id,
            game: r.game,
            price: r.price,
        }
    }
}
