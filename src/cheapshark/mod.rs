//! Client for the CheapShark API (<https://apidocs.cheapshark.com>).
//!
//! CheapShark rate limits aggressively, so successful responses are cached and
//! identical in-flight requests are coalesced into one upstream call.

mod raw;
pub mod types;

use std::{collections::BTreeMap, sync::Arc, time::Duration};

use moka::future::Cache;
use reqwest::{StatusCode, header::RETRY_AFTER};
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{AppError, FetchError};
use raw::*;
use types::*;

const SHORT_TTL: Duration = Duration::from_secs(5 * 60);
const LONG_TTL: Duration = Duration::from_secs(60 * 60);
const MAX_CACHE_ENTRIES: u64 = 2_000;

type Params = Vec<(&'static str, String)>;

#[derive(Debug)]
struct Cached {
    body: Vec<u8>,
    total_pages: Option<u32>,
}

#[derive(Clone, Copy)]
enum Ttl {
    /// Prices change about hourly; five minutes keeps results fresh enough.
    Short,
    /// Reference data such as the store list.
    Long,
}

#[derive(Clone)]
pub struct CheapSharkClient {
    http: reqwest::Client,
    base_url: String,
    short: Cache<String, Arc<Cached>>,
    long: Cache<String, Arc<Cached>>,
}

fn upstream(err: reqwest::Error) -> FetchError {
    FetchError::Upstream(err.without_url().to_string())
}

/// CheapShark answers unknown ids with an empty array/object instead of a 404.
fn lookup<T: DeserializeOwned>(value: Value) -> Result<T, AppError> {
    let empty = match &value {
        Value::Null => true,
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    };
    if empty {
        return Err(AppError::NotFound);
    }
    serde_json::from_value(value).map_err(unexpected)
}

fn unexpected(err: serde_json::Error) -> AppError {
    AppError::Upstream(format!("unexpected response from CheapShark: {err}"))
}

impl CheapSharkClient {
    pub fn new(base_url: impl Into<String>, user_agent: impl AsRef<str>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent(user_agent.as_ref())
            .build()
            .expect("failed to build HTTP client");
        let cache = |ttl| {
            Cache::builder()
                .max_capacity(MAX_CACHE_ENTRIES)
                .time_to_live(ttl)
                .build()
        };

        Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
            short: cache(SHORT_TTL),
            long: cache(LONG_TTL),
        }
    }

    async fn request(&self, path: &str, query: &Params) -> Result<Cached, FetchError> {
        let res = self
            .http
            .get(format!("{}/{path}", self.base_url))
            .query(query)
            .send()
            .await
            .map_err(upstream)?;

        if res.status() == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = res
                .headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse().ok());
            return Err(FetchError::RateLimited { retry_after });
        }

        match res.status() {
            StatusCode::NOT_FOUND => return Err(FetchError::NotFound),
            StatusCode::BAD_REQUEST => return Err(FetchError::Rejected),
            _ => {}
        }

        let res = res.error_for_status().map_err(upstream)?;
        let total_pages = res
            .headers()
            .get("x-total-page-count")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok());
        let body = res.bytes().await.map_err(upstream)?.to_vec();

        Ok(Cached { body, total_pages })
    }

    async fn json<T: DeserializeOwned>(
        &self,
        path: &'static str,
        query: Params,
        ttl: Ttl,
    ) -> Result<(T, Option<u32>), AppError> {
        let key = format!(
            "{path}?{}",
            query
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join("&")
        );
        let cache = match ttl {
            Ttl::Short => &self.short,
            Ttl::Long => &self.long,
        };

        // Only successful responses are cached; concurrent identical requests share one call.
        let cached = cache
            .try_get_with(key, async {
                self.request(path, &query).await.map(Arc::new)
            })
            .await
            .map_err(|err| AppError::from((*err).clone()))?;

        let value = serde_json::from_slice(&cached.body).map_err(unexpected)?;
        Ok((value, cached.total_pages))
    }

    // ---- deals ----

    pub async fn deals(&self, query: &LiveDealsQuery) -> Result<LiveDealPage, AppError> {
        let params = query.to_upstream()?;
        let (raw, total_pages): (Vec<RawDeal>, _) = self.json("deals", params, Ttl::Short).await?;

        Ok(LiveDealPage {
            items: raw.into_iter().map(Into::into).collect(),
            page_number: query.page_number.unwrap_or(0),
            page_size: query.page_size.unwrap_or(60),
            total_pages,
        })
    }

    pub async fn deal(&self, deal_id: &str) -> Result<DealDetails, AppError> {
        let params = vec![("id", deal_id.to_string())];
        let (value, _): (Value, _) = self.json("deals", params, Ttl::Short).await?;
        Ok(DealDetails::from_raw(deal_id, lookup(value)?))
    }

    // ---- games ----

    pub async fn games(&self, query: &GamesQuery) -> Result<Vec<GameSummary>, AppError> {
        let params = query.to_upstream()?;
        let (raw, _): (Vec<RawGameSummary>, _) = self.json("games", params, Ttl::Short).await?;
        Ok(raw.into_iter().map(Into::into).collect())
    }

    pub async fn game(&self, game_id: u64) -> Result<GameDetails, AppError> {
        let params = vec![("id", game_id.to_string())];
        let (value, _): (Value, _) = self.json("games", params, Ttl::Short).await?;
        Ok(GameDetails::from_raw(game_id, lookup(value)?))
    }

    /// Games in the order requested; ids CheapShark does not know are skipped.
    pub async fn games_batch(&self, ids: &[u64]) -> Result<Vec<GameDetails>, AppError> {
        let joined = ids.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        let (value, _): (Value, _) = self
            .json("games", vec![("ids", joined)], Ttl::Short)
            .await?;

        let mut by_id: BTreeMap<String, RawGame> = match value {
            Value::Object(_) => serde_json::from_value(value).map_err(unexpected)?,
            _ => BTreeMap::new(),
        };
        Ok(ids
            .iter()
            .filter_map(|id| {
                by_id
                    .remove(&id.to_string())
                    .map(|raw| GameDetails::from_raw(*id, raw))
            })
            .collect())
    }

    // ---- stores ----

    pub async fn stores(&self) -> Result<Vec<Store>, AppError> {
        let (raw, _): (Vec<RawStore>, _) = self.json("stores", vec![], Ttl::Long).await?;
        Ok(raw.into_iter().map(Into::into).collect())
    }

    /// Store id -> unix timestamp (seconds) of the store's latest update.
    pub async fn stores_last_change(&self) -> Result<BTreeMap<String, i64>, AppError> {
        let (raw, _): (BTreeMap<String, Value>, _) = self
            .json("stores", vec![("lastChange", String::new())], Ttl::Short)
            .await?;

        raw.into_iter()
            .map(|(store, ts)| {
                let ts = match &ts {
                    Value::String(s) => s.trim().parse().ok(),
                    other => other.as_i64(),
                };
                ts.map(|ts| (store, ts))
                    .ok_or_else(|| AppError::Upstream("invalid store timestamp".into()))
            })
            .collect()
    }

    // ---- alerts (never cached) ----

    async fn alert_action(&self, params: Params) -> Result<String, AppError> {
        let cached = self.request("alerts", &params).await?;
        Ok(String::from_utf8_lossy(&cached.body).trim().to_string())
    }

    /// Returns whether CheapShark accepted the alert.
    pub async fn set_alert(&self, alert: &SetAlert) -> Result<bool, AppError> {
        let body = self
            .alert_action(vec![
                ("action", "set".into()),
                ("email", alert.email.clone()),
                ("gameID", alert.game_id.to_string()),
                ("price", format!("{:.2}", alert.price)),
            ])
            .await?;
        Ok(body == "true")
    }

    /// Returns whether CheapShark accepted the deletion.
    pub async fn delete_alert(&self, alert: &DeleteAlert) -> Result<bool, AppError> {
        let body = self
            .alert_action(vec![
                ("action", "delete".into()),
                ("email", alert.email.clone()),
                ("gameID", alert.game_id.to_string()),
            ])
            .await?;
        Ok(body == "true")
    }

    pub async fn manage_alerts(&self, email: &str) -> Result<(), AppError> {
        self.alert_action(vec![("action", "manage".into()), ("email", email.into())])
            .await
            .map(drop)
    }

    pub async fn alerts(&self, key: &str) -> Result<Vec<Alert>, AppError> {
        let body = self
            .alert_action(vec![("action", "get".into()), ("key", key.into())])
            .await?;
        let raw: Vec<RawAlert> = serde_json::from_str(&body).map_err(|_| AppError::NotFound)?;
        Ok(raw.into_iter().map(Into::into).collect())
    }
}
