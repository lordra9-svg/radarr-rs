//! TMDB metadata provider.
//!
//! The provider is replaceable behind [`MetadataProvider`]. TMDB needs an API
//! key (v3 key or v4 read access token), supplied through
//! `RADARR_RS_TMDB_API_KEY`. Without a key the provider reports itself as
//! unconfigured and metadata calls return a clear not-configured error.

use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::{MetadataError, MetadataMovie, MetadataProvider, MetadataSearchResult};
use crate::dates::parse_release_date;

const DEFAULT_BASE_URL: &str = "https://api.themoviedb.org/3";
const USER_AGENT: &str = "radarr-rs/0.1 (https://github.com/lordra9-svg/radarr-rs)";

pub struct TmdbProvider {
    client: reqwest::Client,
    base_url: String,
    api_key: Option<String>,
}

impl TmdbProvider {
    pub fn new(api_key: Option<String>, base_url: &str) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder().user_agent(USER_AGENT).build()?;
        let api_key = api_key
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
        })
    }

    pub fn default_url() -> &'static str {
        DEFAULT_BASE_URL
    }

    fn configured_key(&self) -> Result<&str, MetadataError> {
        self.api_key.as_deref().ok_or(MetadataError::NotConfigured)
    }

    fn build_url(
        &self,
        path: &str,
        query: &[(&str, &str)],
        use_bearer: bool,
        key: &str,
    ) -> Result<reqwest::Url, MetadataError> {
        let mut url = reqwest::Url::parse(&format!("{}{}", self.base_url, path))
            .map_err(|_| MetadataError::Request("invalid TMDB URL".to_string()))?;

        {
            let mut pairs = url.query_pairs_mut();

            for (name, value) in query {
                pairs.append_pair(name, value);
            }

            if !use_bearer {
                pairs.append_pair("api_key", key);
            }
        }

        Ok(url)
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, MetadataError> {
        let key = self.configured_key()?;
        let use_bearer = key.starts_with("eyJ");
        let url = self.build_url(path, query, use_bearer, key)?;
        let mut request = self.client.get(url);

        if use_bearer {
            request = request.bearer_auth(key);
        }

        let response = request
            .send()
            .await
            .map_err(|_| MetadataError::Request("TMDB request failed".to_string()))?;

        if !response.status().is_success() {
            return Err(MetadataError::Request(format!(
                "TMDB returned HTTP {}",
                response.status().as_u16()
            )));
        }

        response
            .json::<T>()
            .await
            .map_err(|_| MetadataError::Request("TMDB returned invalid JSON".to_string()))
    }
}

#[async_trait]
impl MetadataProvider for TmdbProvider {
    fn name(&self) -> &'static str {
        "tmdb"
    }

    fn is_configured(&self) -> bool {
        self.api_key.is_some()
    }

    async fn search(&self, query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError> {
        let response: SearchResponse = self
            .get_json(
                "/search/movie",
                &[("query", query), ("include_adult", "false")],
            )
            .await?;

        Ok(parse_search_response(response))
    }

    async fn get_movie(&self, tmdb_id: i64) -> Result<MetadataMovie, MetadataError> {
        let details: MovieDetails = self.get_json(&format!("/movie/{tmdb_id}"), &[]).await?;

        Ok(parse_movie_details(details))
    }
}

fn parse_search_response(response: SearchResponse) -> Vec<MetadataSearchResult> {
    response
        .results
        .into_iter()
        .filter(|item| item.id > 0 && !item.title.trim().is_empty())
        .map(|item| MetadataSearchResult {
            tmdb_id: item.id,
            title: item.title,
            original_title: item.original_title,
            year: item.release_date.as_deref().and_then(year_from_date),
            release_date: normalize_release_date(item.release_date),
            overview: item.overview,
        })
        .collect()
}

fn parse_movie_details(details: MovieDetails) -> MetadataMovie {
    MetadataMovie {
        tmdb_id: details.id,
        title: details.title,
        original_title: details.original_title,
        year: details.release_date.as_deref().and_then(year_from_date),
        overview: details.overview,
        studio: details
            .production_companies
            .into_iter()
            .next()
            .map(|company| company.name),
        runtime: details.runtime.filter(|runtime| *runtime > 0),
        release_date: normalize_release_date(details.release_date),
        imdb_id: details.imdb_id,
        genres: details.genres.into_iter().map(|genre| genre.name).collect(),
    }
}

fn normalize_release_date(value: Option<String>) -> Option<String> {
    let value = value?;
    let value = value.trim();

    if parse_release_date(value).is_some() {
        Some(value.to_string())
    } else {
        None
    }
}

fn year_from_date(date: &str) -> Option<i32> {
    date.get(..4)?.parse().ok()
}

#[derive(Debug, Deserialize)]
struct SearchResponse {
    #[serde(default)]
    results: Vec<SearchItem>,
}

#[derive(Debug, Deserialize)]
struct SearchItem {
    #[serde(default)]
    id: i64,
    #[serde(default)]
    title: String,
    #[serde(default)]
    original_title: Option<String>,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    overview: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MovieDetails {
    id: i64,
    title: String,
    #[serde(default)]
    original_title: Option<String>,
    #[serde(default)]
    release_date: Option<String>,
    #[serde(default)]
    overview: Option<String>,
    #[serde(default)]
    runtime: Option<i32>,
    #[serde(default)]
    imdb_id: Option<String>,
    #[serde(default)]
    genres: Vec<Genre>,
    #[serde(default)]
    production_companies: Vec<Company>,
}

#[derive(Debug, Deserialize)]
struct Genre {
    name: String,
}

#[derive(Debug, Deserialize)]
struct Company {
    name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_results_use_tmdb_ids_and_release_year() {
        let response: SearchResponse = serde_json::from_str(
            r#"{
                "results": [
                    {
                        "id": 603,
                        "title": "The Matrix",
                        "original_title": "The Matrix",
                        "release_date": "1999-03-30",
                        "overview": "A hacker learns the truth."
                    },
                    {
                        "id": 0,
                        "title": "Ignored"
                    },
                    {
                        "id": 604,
                        "title": " "
                    }
                ]
            }"#,
        )
        .unwrap();

        let results = parse_search_response(response);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].tmdb_id, 603);
        assert_eq!(results[0].title, "The Matrix");
        assert_eq!(results[0].year, Some(1999));
        assert_eq!(results[0].release_date.as_deref(), Some("1999-03-30"));
    }

    #[test]
    fn details_map_studio_runtime_and_genres() {
        let details: MovieDetails = serde_json::from_str(
            r#"{
                "id": 603,
                "title": "The Matrix",
                "original_title": "The Matrix",
                "release_date": "1999-03-30",
                "overview": "A hacker learns the truth.",
                "runtime": 136,
                "imdb_id": "tt0133093",
                "genres": [{"id": 28, "name": "Action"}, {"id": 878, "name": "Science Fiction"}],
                "production_companies": [{"name": "Warner Bros."}, {"name": "Village Roadshow"}]
            }"#,
        )
        .unwrap();

        let movie = parse_movie_details(details);

        assert_eq!(movie.tmdb_id, 603);
        assert_eq!(movie.year, Some(1999));
        assert_eq!(movie.release_date.as_deref(), Some("1999-03-30"));
        assert_eq!(movie.studio.as_deref(), Some("Warner Bros."));
        assert_eq!(movie.runtime, Some(136));
        assert_eq!(movie.imdb_id.as_deref(), Some("tt0133093"));
        assert_eq!(movie.genres, vec!["Action", "Science Fiction"]);
    }

    #[test]
    fn provider_is_unconfigured_without_a_key() {
        let provider = TmdbProvider::new(None, TmdbProvider::default_url()).unwrap();

        assert_eq!(provider.name(), "tmdb");
        assert!(!provider.is_configured());
    }

    #[test]
    fn provider_is_configured_with_a_key() {
        let provider =
            TmdbProvider::new(Some("key".to_string()), TmdbProvider::default_url()).unwrap();

        assert!(provider.is_configured());
    }

    #[test]
    fn unknown_release_dates_have_no_year() {
        assert_eq!(year_from_date(""), None);
        assert_eq!(year_from_date("unknown"), None);
        assert_eq!(year_from_date("2024-01-01"), Some(2024));
    }
}
