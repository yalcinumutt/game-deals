use std::env;

use anyhow::{Context, Result};

pub const DEFAULT_CHEAPSHARK_URL: &str = "https://www.cheapshark.com/api/1.0";

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub cheapshark_base_url: String,
    pub cheapshark_user_agent: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL").context("DATABASE_URL must be set")?,
            host: env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "3000".into())
                .parse()
                .context("PORT must be a valid port number")?,
            cheapshark_base_url: env::var("CHEAPSHARK_BASE_URL")
                .unwrap_or_else(|_| DEFAULT_CHEAPSHARK_URL.into()),
            // CheapShark asks for a descriptive User-Agent, ideally with a contact.
            cheapshark_user_agent: env::var("CHEAPSHARK_USER_AGENT")
                .unwrap_or_else(|_| concat!("game-deals/", env!("CARGO_PKG_VERSION")).into()),
        })
    }
}
