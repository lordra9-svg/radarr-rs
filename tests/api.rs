use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use radarr_rs::bootstrap;
use radarr_rs::build_app;
use radarr_rs::db;
use radarr_rs::metadata::{
    MetadataError, MetadataMovie, MetadataProvider, MetadataSearchResult,
    UnconfiguredMetadataProvider, tmdb::TmdbProvider,
};
use serde_json::Value;
use tower::ServiceExt;

const API_KEY: &str = "test-api-key";

fn authed(builder: axum::http::request::Builder) -> axum::http::request::Builder {
    builder.header("x-api-key", API_KEY)
}

async fn test_app() -> axum::Router {
    test_app_with(Arc::new(UnconfiguredMetadataProvider)).await
}

async fn test_app_with(metadata: Arc<dyn MetadataProvider>) -> axum::Router {
    let pool = db::connect_memory().await.expect("in-memory database");

    build_app(bootstrap::sqlite_state(pool, metadata, Some(API_KEY.to_string()), false).await)
}

async fn response_json(response: axum::response::Response) -> Value {
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("response body")
        .to_bytes();

    serde_json::from_slice(&bytes).expect("json response")
}

struct FakeMetadataProvider;

#[async_trait]
impl MetadataProvider for FakeMetadataProvider {
    fn name(&self) -> &'static str {
        "fake"
    }

    fn is_configured(&self) -> bool {
        true
    }

    async fn search(&self, _query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError> {
        Ok(vec![MetadataSearchResult {
            tmdb_id: 603,
            title: "The Matrix".to_string(),
            original_title: Some("The Matrix".to_string()),
            year: Some(1999),
            release_date: Some("1999-03-30".to_string()),
            overview: Some("A hacker learns the truth.".to_string()),
        }])
    }

    async fn get_movie(&self, tmdb_id: i64) -> Result<MetadataMovie, MetadataError> {
        Ok(MetadataMovie {
            tmdb_id,
            title: "The Matrix".to_string(),
            original_title: Some("The Matrix".to_string()),
            year: Some(1999),
            overview: Some("A hacker learns the truth.".to_string()),
            studio: Some("Warner Bros.".to_string()),
            runtime: Some(136),
            release_date: Some("1999-03-30".to_string()),
            imdb_id: Some("tt0133093".to_string()),
            genres: vec!["Action".to_string(), "Science Fiction".to_string()],
        })
    }
}

#[tokio::test]
async fn system_status_matches_radarr_v3_resource() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/system/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["appName"], "Radarr");
    assert_eq!(body["instanceName"], "radarr-rs");
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(body["databaseType"], "sqLite");
    assert_eq!(body["authentication"], "forms");
    assert_eq!(body["mode"], "console");
    assert_eq!(body["runtimeName"], "rust");
    assert_eq!(body["migrationVersion"], 3);
    assert_eq!(body["isLinux"], cfg!(target_os = "linux"));
    assert!(body["startTime"].is_string());
    assert!(body["packageVersion"].is_string());
}

#[tokio::test]
async fn movie_crud_uses_radarr_v3_shapes() {
    let app = test_app().await;

    let create_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v3/movie"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"tmdbId":603,"title":"The Matrix","year":1999,"runtime":136,"releaseDate":"1999-03-30","genres":["Action","Science Fiction"],"minimumAvailability":"released"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(create_response.status(), StatusCode::CREATED);
    let location = create_response
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();

    let movie = response_json(create_response).await;
    assert_eq!(movie["title"], "The Matrix");
    assert_eq!(movie["tmdbId"], 603);
    assert_eq!(movie["sortTitle"], "matrix");
    assert_eq!(movie["cleanTitle"], "thematrix");
    assert_eq!(movie["titleSlug"], "603");
    assert_eq!(movie["minimumAvailability"], "released");
    assert_eq!(movie["status"], "released");
    assert_eq!(movie["releaseDate"], "1999-03-30");
    assert_eq!(movie["monitored"], true);
    assert_eq!(movie["hasFile"], false);
    assert_eq!(movie["isAvailable"], true);
    assert_eq!(movie["movieFileId"], 0);
    assert_eq!(movie["qualityProfileId"], 1);
    assert_eq!(movie["statistics"]["movieFileCount"], 0);
    assert_eq!(
        movie["genres"],
        serde_json::json!(["Action", "Science Fiction"])
    );
    let movie_id = movie["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v3/movie/{movie_id}"));

    let duplicate_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v3/movie"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"tmdbId":603,"title":"Duplicate"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(duplicate_response.status(), StatusCode::BAD_REQUEST);
    let duplicate_errors = response_json(duplicate_response).await;
    let duplicate_errors = duplicate_errors.as_array().unwrap();
    assert!(duplicate_errors.iter().any(|error| {
        error["propertyName"] == "tmdbId"
            && error["errorMessage"] == "This movie has already been added to Radarr"
            && error["severity"] == "error"
    }));

    let update_response = app
        .clone()
        .oneshot(
            authed(Request::put(format!("/api/v3/movie/{movie_id}")))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"The Matrix Reloaded","monitored":false,"minimumAvailability":"inCinemas"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(update_response.status(), StatusCode::ACCEPTED);
    let updated = response_json(update_response).await;
    assert_eq!(updated["title"], "The Matrix Reloaded");
    assert_eq!(updated["sortTitle"], "matrix reloaded");
    assert_eq!(updated["year"], 1999);
    assert_eq!(updated["monitored"], false);
    assert_eq!(updated["minimumAvailability"], "inCinemas");

    let list_response = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/movie")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(list_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(list_response).await.as_array().unwrap().len(),
        1
    );

    let by_tmdb_response = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/movie?tmdbId=603")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(by_tmdb_response.status(), StatusCode::OK);
    assert_eq!(
        response_json(by_tmdb_response)
            .await
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let unsupported_delete = app
        .clone()
        .oneshot(
            authed(Request::delete(format!(
                "/api/v3/movie/{movie_id}?deleteFiles=true"
            )))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(unsupported_delete.status(), StatusCode::NOT_IMPLEMENTED);

    let still_exists = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v3/movie/{movie_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(still_exists.status(), StatusCode::OK);

    let delete_response = app
        .clone()
        .oneshot(
            authed(Request::delete(format!("/api/v3/movie/{movie_id}")))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(delete_response.status(), StatusCode::OK);

    let get_response = app
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v3/movie/{movie_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(get_response.status(), StatusCode::NOT_FOUND);
    assert!(response_json(get_response).await["message"].is_string());
}

#[tokio::test]
async fn movie_validation_returns_radarr_v3_failure_array() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::post("/api/v3/movie"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"tmdbId":0,"title":"  ","minimumAvailability":"later","qualityProfileId":0,"releaseDate":"1999-99-99"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(response).await;
    let errors = errors.as_array().unwrap();

    for property in [
        "tmdbId",
        "title",
        "minimumAvailability",
        "qualityProfileId",
        "releaseDate",
    ] {
        assert!(
            errors.iter().any(|error| {
                error["propertyName"] == property
                    && error["errorMessage"].is_string()
                    && error["severity"] == "error"
            }),
            "missing validation error for {property}"
        );
    }
}

#[tokio::test]
async fn movie_lookup_maps_metadata_to_radarr_movie_resources() {
    let app = test_app_with(Arc::new(FakeMetadataProvider)).await;

    let search_response = app
        .clone()
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/movie/lookup?term=matrix")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(search_response.status(), StatusCode::OK);
    let results = response_json(search_response).await;
    let results = results.as_array().unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].get("id").is_none());
    assert_eq!(results[0]["title"], "The Matrix");
    assert_eq!(results[0]["tmdbId"], 603);
    assert_eq!(results[0]["year"], 1999);
    assert_eq!(results[0]["sortTitle"], "matrix");
    assert_eq!(results[0]["cleanTitle"], "thematrix");
    assert_eq!(results[0]["releaseDate"], "1999-03-30");
    assert_eq!(results[0]["isAvailable"], true);

    let tmdb_response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/movie/lookup/tmdb?tmdbId=603")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(tmdb_response.status(), StatusCode::OK);
    let movie = response_json(tmdb_response).await;
    assert_eq!(movie["title"], "The Matrix");
    assert_eq!(movie["studio"], "Warner Bros.");
    assert_eq!(movie["runtime"], 136);
    assert_eq!(movie["isAvailable"], true);
    assert_eq!(movie["imdbId"], "tt0133093");
    assert_eq!(movie["releaseDate"], "1999-03-30");
    assert_eq!(
        movie["genres"],
        serde_json::json!(["Action", "Science Fiction"])
    );
}

#[tokio::test]
async fn movie_lookup_reports_unconfigured_metadata() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/movie/lookup?term=matrix")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    let body = response_json(response).await;
    assert!(body["message"].as_str().unwrap().contains("not configured"));
    assert!(body.get("error").is_none());
}

#[tokio::test]
async fn queue_returns_radarr_v3_paging_envelope() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v3/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["page"], 1);
    assert_eq!(body["pageSize"], 10);
    assert_eq!(body["totalRecords"], 0);
    assert_eq!(body["records"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn tmdb_provider_status_reflects_api_key() {
    let unconfigured =
        TmdbProvider::new(None, TmdbProvider::default_url()).expect("unconfigured provider");
    let configured = TmdbProvider::new(Some("key".to_string()), TmdbProvider::default_url())
        .expect("configured provider");

    assert_eq!(unconfigured.name(), "tmdb");
    assert!(!unconfigured.is_configured());
    assert_eq!(configured.name(), "tmdb");
    assert!(configured.is_configured());
}

#[tokio::test]
async fn auth_setup_login_and_protected_routes() {
    let app = test_app().await;

    let status_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v3/auth/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(status_response.status(), StatusCode::OK);
    let status = response_json(status_response).await;
    assert_eq!(status["setupRequired"], true);

    let unauthorized = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v3/movie")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let setup_response = app
        .clone()
        .oneshot(
            Request::post("/api/v3/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(setup_response.status(), StatusCode::CREATED);
    let cookie = setup_response
        .headers()
        .get(header::SET_COOKIE)
        .expect("session cookie")
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let setup = response_json(setup_response).await;
    assert_eq!(setup["username"], "admin");

    let me_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v3/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(me_response.status(), StatusCode::OK);
    assert_eq!(response_json(me_response).await["username"], "admin");

    let movie_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v3/movie")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(movie_response.status(), StatusCode::OK);

    let repeat_setup = app
        .clone()
        .oneshot(
            Request::post("/api/v3/auth/setup")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"other","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(repeat_setup.status(), StatusCode::CONFLICT);

    let wrong_login = app
        .clone()
        .oneshot(
            Request::post("/api/v3/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"username":"admin","password":"wrong"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(wrong_login.status(), StatusCode::UNAUTHORIZED);

    let login_response = app
        .clone()
        .oneshot(
            Request::post("/api/v3/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"username":"admin","password":"correct horse"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(login_response.status(), StatusCode::OK);

    let logout_response = app
        .clone()
        .oneshot(
            Request::post("/api/v3/auth/logout")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(logout_response.status(), StatusCode::NO_CONTENT);

    let after_logout = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v3/auth/me")
                .header(header::COOKIE, &cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(after_logout.status(), StatusCode::UNAUTHORIZED);

    let api_key_response = app
        .oneshot(
            Request::builder()
                .uri("/api/v3/movie")
                .header("x-api-key", API_KEY)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(api_key_response.status(), StatusCode::OK);
}
