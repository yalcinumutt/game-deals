use std::time::Duration;

use serde::Deserialize;

use crate::{
    error::AppError,
    models::{LiveDeal, LiveQuery},
};

const METACRITIC_BASE: &str = "https://www.metacritic.com";

#[derive(Clone)]
pub struct CheapSharkClient {
    http: reqwest::Client,
    base_url: String,
}

/// CheapShark returns every value as a string.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDeal {
    #[serde(rename = "dealID")]
    deal_id: String,
    #[serde(rename = "storeID")]
    store_id: String,
    title: String,
    metacritic_link: Option<String>,
    is_on_sale: String,
    thumb: String,
    deal_rating: String,
    sale_price: String,
    normal_price: String,
}

fn parse<T: std::str::FromStr>(field: &str, value: &str) -> Result<T, AppError> {
    value
        .parse()
        .map_err(|_| AppError::Upstream(format!("invalid `{field}` value: {value:?}")))
}

impl TryFrom<RawDeal> for LiveDeal {
    type Error = AppError;

    fn try_from(raw: RawDeal) -> Result<Self, AppError> {
        let metacritic_link = raw
            .metacritic_link
            .filter(|link| !link.is_empty())
            .map(|link| match link.strip_prefix('/') {
                Some(path) => format!("{METACRITIC_BASE}/{path}"),
                None => link,
            });

        Ok(LiveDeal {
            deal_id: raw.deal_id,
            store_id: parse("storeID", &raw.store_id)?,
            title: raw.title,
            metacritic_link,
            is_on_sale: raw.is_on_sale == "1",
            thumbnail: raw.thumb,
            deal_rating: parse("dealRating", &raw.deal_rating)?,
            sale_price: parse("salePrice", &raw.sale_price)?,
            normal_price: parse("normalPrice", &raw.normal_price)?,
        })
    }
}

impl CheapSharkClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent(concat!("game-deals/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("failed to build HTTP client");

        Self {
            http,
            base_url: base_url.into().trim_end_matches('/').to_string(),
        }
    }

    pub async fn deals(&self, query: &LiveQuery) -> Result<Vec<LiveDeal>, AppError> {
        let store_id = query.store_id.unwrap_or(1);
        let upper_price = query.upper_price.unwrap_or(15);
        let page_size = query.page_size.unwrap_or(15).clamp(1, 60);

        let raw: Vec<RawDeal> = self
            .http
            .get(format!("{}/deals", self.base_url))
            .query(&[
                ("storeID", store_id),
                ("upperPrice", upper_price),
                ("pageSize", page_size),
            ])
            .send()
            .await
            .and_then(|res| res.error_for_status())
            .map_err(|err| AppError::Upstream(err.without_url().to_string()))?
            .json()
            .await
            .map_err(|err| AppError::Upstream(err.without_url().to_string()))?;

        raw.into_iter().map(LiveDeal::try_from).collect()
    }
}
