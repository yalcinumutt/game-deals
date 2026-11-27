//! Shapes of CheapShark's responses, exactly as the upstream API sends them
//! (numbers and flags are mostly strings). Converted to the public types in
//! [`super::types`].

use std::{fmt::Display, str::FromStr};

use serde::{Deserialize, Deserializer, de};

#[derive(Deserialize)]
#[serde(untagged)]
enum StrOrNum<T> {
    Num(T),
    Str(String),
}

pub fn num<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr + Deserialize<'de>,
    T::Err: Display,
{
    match StrOrNum::<T>::deserialize(d)? {
        StrOrNum::Num(n) => Ok(n),
        StrOrNum::Str(s) => s.trim().parse().map_err(de::Error::custom),
    }
}

pub fn opt_num<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr + Deserialize<'de>,
    T::Err: Display,
{
    match Option::<StrOrNum<T>>::deserialize(d)? {
        None => Ok(None),
        Some(StrOrNum::Num(n)) => Ok(Some(n)),
        Some(StrOrNum::Str(s)) if s.trim().is_empty() => Ok(None),
        Some(StrOrNum::Str(s)) => s.trim().parse().map(Some).map_err(de::Error::custom),
    }
}

pub fn flag<'de, D>(d: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Flag {
        Bool(bool),
        Num(i64),
        Str(String),
    }
    Ok(match Flag::deserialize(d)? {
        Flag::Bool(b) => b,
        Flag::Num(n) => n != 0,
        Flag::Str(s) => matches!(s.trim(), "1" | "true"),
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawDeal {
    pub internal_name: String,
    pub title: String,
    pub metacritic_link: Option<String>,
    #[serde(rename = "dealID")]
    pub deal_id: String,
    #[serde(rename = "storeID", deserialize_with = "num")]
    pub store_id: u32,
    #[serde(rename = "gameID", deserialize_with = "num")]
    pub game_id: u64,
    #[serde(deserialize_with = "num")]
    pub sale_price: f64,
    #[serde(deserialize_with = "num")]
    pub normal_price: f64,
    #[serde(deserialize_with = "flag")]
    pub is_on_sale: bool,
    #[serde(deserialize_with = "num")]
    pub savings: f64,
    #[serde(default, deserialize_with = "opt_num")]
    pub metacritic_score: Option<u32>,
    pub steam_rating_text: Option<String>,
    #[serde(default, deserialize_with = "opt_num")]
    pub steam_rating_percent: Option<u32>,
    #[serde(default, deserialize_with = "opt_num")]
    pub steam_rating_count: Option<u32>,
    #[serde(rename = "steamAppID", default, deserialize_with = "opt_num")]
    pub steam_app_id: Option<u64>,
    #[serde(default, deserialize_with = "opt_num")]
    pub release_date: Option<i64>,
    #[serde(default, deserialize_with = "opt_num")]
    pub last_change: Option<i64>,
    #[serde(deserialize_with = "num")]
    pub deal_rating: f64,
    pub thumb: String,
}

#[derive(Deserialize)]
pub struct RawPrice {
    #[serde(deserialize_with = "num")]
    pub price: f64,
    #[serde(default, deserialize_with = "opt_num")]
    pub date: Option<i64>,
}

#[derive(Deserialize)]
pub struct RawGameSummary {
    #[serde(rename = "gameID", deserialize_with = "num")]
    pub game_id: u64,
    #[serde(rename = "steamAppID", default, deserialize_with = "opt_num")]
    pub steam_app_id: Option<u64>,
    #[serde(deserialize_with = "num")]
    pub cheapest: f64,
    #[serde(rename = "cheapestDealID")]
    pub cheapest_deal_id: String,
    pub external: String,
    #[serde(rename = "internalName")]
    pub internal_name: String,
    pub thumb: String,
}

#[derive(Deserialize)]
pub struct RawGameInfo {
    pub title: String,
    #[serde(rename = "steamAppID", default, deserialize_with = "opt_num")]
    pub steam_app_id: Option<u64>,
    pub thumb: String,
}

#[derive(Deserialize)]
pub struct RawGameDeal {
    #[serde(rename = "storeID", deserialize_with = "num")]
    pub store_id: u32,
    #[serde(rename = "dealID")]
    pub deal_id: String,
    #[serde(deserialize_with = "num")]
    pub price: f64,
    #[serde(rename = "retailPrice", deserialize_with = "num")]
    pub retail_price: f64,
    #[serde(deserialize_with = "num")]
    pub savings: f64,
}

#[derive(Deserialize)]
pub struct RawGame {
    pub info: RawGameInfo,
    #[serde(rename = "cheapestPriceEver")]
    pub cheapest_price_ever: Option<RawPrice>,
    pub deals: Vec<RawGameDeal>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawDealGameInfo {
    #[serde(rename = "storeID", deserialize_with = "num")]
    pub store_id: u32,
    #[serde(rename = "gameID", deserialize_with = "num")]
    pub game_id: u64,
    pub name: String,
    #[serde(rename = "steamAppID", default, deserialize_with = "opt_num")]
    pub steam_app_id: Option<u64>,
    #[serde(deserialize_with = "num")]
    pub sale_price: f64,
    #[serde(deserialize_with = "num")]
    pub retail_price: f64,
    pub steam_rating_text: Option<String>,
    #[serde(default, deserialize_with = "opt_num")]
    pub steam_rating_percent: Option<u32>,
    #[serde(default, deserialize_with = "opt_num")]
    pub steam_rating_count: Option<u32>,
    #[serde(default, deserialize_with = "opt_num")]
    pub metacritic_score: Option<u32>,
    pub metacritic_link: Option<String>,
    #[serde(default, deserialize_with = "opt_num")]
    pub release_date: Option<i64>,
    pub publisher: Option<String>,
    #[serde(default, deserialize_with = "flag")]
    pub steamworks: bool,
    pub thumb: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawCheaperStore {
    #[serde(rename = "dealID")]
    pub deal_id: String,
    #[serde(rename = "storeID", deserialize_with = "num")]
    pub store_id: u32,
    #[serde(deserialize_with = "num")]
    pub sale_price: f64,
    #[serde(deserialize_with = "num")]
    pub retail_price: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawDealLookup {
    pub game_info: RawDealGameInfo,
    #[serde(default)]
    pub cheaper_stores: Vec<RawCheaperStore>,
    pub cheapest_price: Option<RawPrice>,
}

#[derive(Deserialize)]
pub struct RawStoreImages {
    pub banner: String,
    pub logo: String,
    pub icon: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RawStore {
    #[serde(rename = "storeID", deserialize_with = "num")]
    pub store_id: u32,
    pub store_name: String,
    #[serde(deserialize_with = "flag")]
    pub is_active: bool,
    pub images: RawStoreImages,
}

#[derive(Deserialize)]
pub struct RawAlert {
    #[serde(deserialize_with = "num")]
    pub price: f64,
    pub game: String,
    #[serde(rename = "gameID", deserialize_with = "num")]
    pub game_id: u64,
}
