use std::env;

use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub metadata_provider: String,
    pub tmdb_api_key: Option<String>,
    pub tmdb_url: String,
    pub api_key: Option<String>,
    pub secure_cookies: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let host = env::var("RADARR_RS_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("RADARR_RS_PORT")
            .ok()
            .map(|value| {
                value
                    .parse::<u16>()
                    .context("RADARR_RS_PORT must be a number")
            })
            .transpose()?
            .unwrap_or(7878);
        let database_url = env::var("RADARR_RS_DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/radarr-rs.db?mode=rwc".to_string());
        let metadata_provider = env::var("RADARR_RS_METADATA_PROVIDER")
            .unwrap_or_else(|_| "tmdb".to_string())
            .to_ascii_lowercase();
        let tmdb_api_key = env::var("RADARR_RS_TMDB_API_KEY").ok();
        let tmdb_url = env::var("RADARR_RS_TMDB_URL")
            .unwrap_or_else(|_| "https://api.themoviedb.org/3".to_string());
        let api_key = env::var("RADARR_RS_API_KEY").ok();
        let secure_cookies = env::var("RADARR_RS_SECURE_COOKIES")
            .map(|value| matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        if metadata_provider != "tmdb" && metadata_provider != "none" {
            anyhow::bail!(
                "RADARR_RS_METADATA_PROVIDER must be 'tmdb' or 'none', got '{metadata_provider}'"
            );
        }

        Ok(Self {
            host,
            port,
            database_url,
            metadata_provider,
            tmdb_api_key,
            tmdb_url,
            api_key,
            secure_cookies,
        })
    }
}
