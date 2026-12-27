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
use serde_json::{Value, json};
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
    assert_eq!(body["migrationVersion"], 4);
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
fn indexer_payload(name: &str) -> Value {
    json!({
        "name": name,
        "implementation": "Newznab",
        "configContract": "NewznabSettings",
        "enableRss": true,
        "enableAutomaticSearch": true,
        "enableInteractiveSearch": true,
        "priority": 25,
        "downloadClientId": 0,
        "tags": [],
        "fields": [
            {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
            {"order": 1, "name": "apiPath", "value": "/api"},
            {"order": 2, "name": "apiKey", "value": "real-secret"},
            {"order": 3, "name": "categories", "value": [2000, 5000]}
        ]
    })
}

async fn post_indexer(app: &axum::Router, uri: &str, payload: Value) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::post(uri))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn put_indexer(app: &axum::Router, uri: &str, payload: Value) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::put(uri))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(payload.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn get_request(app: &axum::Router, uri: &str) -> axum::response::Response {
    app.clone()
        .oneshot(
            authed(Request::builder())
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap()
}

async fn delete_request(app: &axum::Router, uri: &str) -> axum::response::Response {
    app.clone()
        .oneshot(authed(Request::delete(uri)).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn indexer_crud_lifecycle_masks_secrets_and_preserves_masked_key() {
    let app = test_app().await;
    let mut payload = indexer_payload("NZB A (Prowlarr)");
    payload["tags"] = json!([2, 1, 1]);

    let create_response = post_indexer(&app, "/api/v3/indexer", payload).await;
    assert_eq!(create_response.status(), StatusCode::CREATED);
    let location = create_response
        .headers()
        .get(header::LOCATION)
        .expect("location header")
        .to_str()
        .unwrap()
        .to_string();
    let created = response_json(create_response).await;
    let id = created["id"].as_i64().unwrap();
    assert_eq!(location, format!("/api/v3/indexer/{id}"));
    assert_eq!(created["name"], "NZB A (Prowlarr)");
    assert_eq!(created["implementationName"], "Newznab");
    assert_eq!(created["implementation"], "Newznab");
    assert_eq!(created["configContract"], "NewznabSettings");
    assert_eq!(created["infoLink"], "");
    assert_eq!(created["tags"], json!([1, 2]));
    assert_eq!(created["presets"], json!([]));
    assert_eq!(created["enableRss"], true);
    assert_eq!(created["enableAutomaticSearch"], true);
    assert_eq!(created["enableInteractiveSearch"], true);
    assert_eq!(created["supportsRss"], true);
    assert_eq!(created["supportsSearch"], true);
    assert_eq!(created["protocol"], "usenet");
    assert_eq!(created["priority"], 25);
    assert_eq!(created["downloadClientId"], 0);
    assert!(created["added"].as_str().unwrap().contains('T'));
    assert_eq!(created["fields"][0]["name"], "baseUrl");
    assert_eq!(created["fields"][0]["value"], "http://prowlarr:9696/1/");
    assert_eq!(created["fields"][2]["name"], "apiKey");
    assert_eq!(created["fields"][2]["value"], "********");
    assert_eq!(created["fields"][3]["value"], json!([2000, 5000]));

    let get_response = get_request(&app, &format!("/api/v3/indexer/{id}")).await;
    assert_eq!(get_response.status(), StatusCode::OK);
    let fetched = response_json(get_response).await;
    assert_eq!(fetched["fields"][2]["value"], "********");

    let partial_update = put_indexer(
        &app,
        &format!("/api/v3/indexer/{id}"),
        json!({"priority": 30}),
    )
    .await;
    assert_eq!(partial_update.status(), StatusCode::ACCEPTED);
    let partial = response_json(partial_update).await;
    assert_eq!(partial["priority"], 30);
    assert_eq!(partial["name"], "NZB A (Prowlarr)");
    assert_eq!(partial["fields"][2]["value"], "********");
    assert_eq!(partial["fields"][3]["value"], json!([2000, 5000]));

    let update_response = put_indexer(
        &app,
        &format!("/api/v3/indexer/{id}"),
        json!({
            "id": 9999,
            "name": "NZB B (Prowlarr)",
            "priority": 40,
            "fields": [
                {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/2/"},
                {"order": 1, "name": "apiPath", "value": "/api"},
                {"order": 2, "name": "apiKey", "value": "********"},
                {"order": 3, "name": "categories", "value": [3000]}
            ]
        }),
    )
    .await;
    assert_eq!(update_response.status(), StatusCode::ACCEPTED);
    assert_eq!(
        update_response
            .headers()
            .get(header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap(),
        format!("/api/v3/indexer/{id}")
    );
    let updated = response_json(update_response).await;
    assert_eq!(updated["id"], id);
    assert_eq!(updated["name"], "NZB B (Prowlarr)");
    assert_eq!(updated["priority"], 40);
    assert_eq!(updated["fields"][2]["value"], "********");
    assert_eq!(updated["fields"][3]["value"], json!([3000]));

    // A second masked update still succeeds, proving the stored secret was preserved.
    let second_update = put_indexer(
        &app,
        &format!("/api/v3/indexer/{id}"),
        json!({
            "priority": 41,
            "fields": [
                {"name": "apiKey", "value": "********"}
            ]
        }),
    )
    .await;
    assert_eq!(second_update.status(), StatusCode::ACCEPTED);
    let second = response_json(second_update).await;
    assert_eq!(second["priority"], 41);
    assert_eq!(second["fields"][0]["value"], "********");

    assert_eq!(
        get_request(&app, "/api/v3/indexer/9999").await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        put_indexer(&app, "/api/v3/indexer/9999", json!({"name": "Missing"}))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        delete_request(&app, "/api/v3/indexer/9999").await.status(),
        StatusCode::NOT_FOUND
    );

    let delete_response = delete_request(&app, &format!("/api/v3/indexer/{id}")).await;
    assert_eq!(delete_response.status(), StatusCode::OK);
    assert_eq!(response_json(delete_response).await, json!({}));

    let missing = get_request(&app, &format!("/api/v3/indexer/{id}")).await;
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
    assert!(response_json(missing).await["message"].is_string());
    assert_eq!(
        delete_request(&app, &format!("/api/v3/indexer/{id}"))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn indexer_rejects_generated_config_contract_over_limit() {
    let app = test_app().await;
    let implementation = "a".repeat(100);
    let payload = json!({
        "name": "Long Implementation",
        "implementation": implementation,
        "fields": [{"name": "baseUrl", "value": "http://example.invalid"}]
    });
    let create = post_indexer(&app, "/api/v3/indexer", payload.clone()).await;
    assert_eq!(create.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(create).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"] == "configContract"
            && error["errorMessage"] == "ConfigContract must be 100 characters or fewer"
    }));

    let probe = post_indexer(&app, "/api/v3/indexer/test", payload.clone()).await;
    assert_eq!(probe.status(), StatusCode::BAD_REQUEST);

    let mut explicit = payload;
    explicit["configContract"] = json!("CustomSettings");
    let created = post_indexer(&app, "/api/v3/indexer", explicit).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = response_json(created).await;
    assert_eq!(created["configContract"], "CustomSettings");
}

#[tokio::test]
async fn indexer_validation_errors_and_placeholder_rules() {
    let app = test_app().await;

    let masked_create = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Masked",
            "implementation": "Newznab",
            "fields": [{"order": 0, "name": "apiKey", "value": "********"}]
        }),
    )
    .await;
    assert_eq!(masked_create.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(masked_create).await;
    let errors = errors.as_array().unwrap();
    assert!(errors.iter().any(|error| {
        error["propertyName"]
            .as_str()
            .unwrap()
            .starts_with("fields")
            && error["errorMessage"] == "Field 'apiKey' requires a value"
            && error["severity"] == "error"
    }));

    let invalid = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "   ",
            "implementation": "  ",
            "configContract": "",
            "priority": 51,
            "tags": [-1],
            "fields": [
                {"name": "apiKey", "value": "x"},
                {"name": "APIKEY", "value": "y"},
                {"name": "", "value": 1}
            ]
        }),
    )
    .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(invalid).await;
    let errors = errors.as_array().unwrap();
    for property in [
        "name",
        "implementation",
        "configContract",
        "priority",
        "tags",
        "fields[1].name",
        "fields[2].name",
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

    let bad_fields_shape = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Bad fields",
            "implementation": "Newznab",
            "fields": "not-an-array"
        }),
    )
    .await;
    assert_eq!(bad_fields_shape.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(bad_fields_shape).await;
    assert!(
        errors
            .as_array()
            .unwrap()
            .iter()
            .any(|error| error["propertyName"] == "fields")
    );

    let created = post_indexer(&app, "/api/v3/indexer", indexer_payload("First")).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let id = response_json(created).await["id"].as_i64().unwrap();

    let duplicate = post_indexer(&app, "/api/v3/indexer", indexer_payload("first")).await;
    assert_eq!(duplicate.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(duplicate).await;
    assert!(
        errors
            .as_array()
            .unwrap()
            .iter()
            .any(|error| error["propertyName"] == "name")
    );

    let bad_update = put_indexer(
        &app,
        &format!("/api/v3/indexer/{id}"),
        json!({
            "name": " ",
            "priority": 99,
            "tags": [-5],
            "fields": [
                {"name": "baseUrl", "value": "http://x"},
                {"name": "BASEURL", "value": "http://y"}
            ]
        }),
    )
    .await;
    assert_eq!(bad_update.status(), StatusCode::BAD_REQUEST);
    let errors = response_json(bad_update).await;
    let errors = errors.as_array().unwrap();
    for property in ["name", "priority", "tags", "fields[1].name"] {
        assert!(
            errors.iter().any(|error| error["propertyName"] == property),
            "missing validation error for {property}"
        );
    }

    let empty_secret = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Empty secret",
            "implementation": "Newznab",
            "fields": [{"order": 0, "name": "apiKey", "value": ""}]
        }),
    )
    .await;
    assert_eq!(empty_secret.status(), StatusCode::CREATED);
    let empty_secret_body = response_json(empty_secret).await;
    assert_eq!(empty_secret_body["fields"][0]["value"], "");
    let empty_secret_id = empty_secret_body["id"].as_i64().unwrap();

    let placeholder_without_existing = put_indexer(
        &app,
        &format!("/api/v3/indexer/{empty_secret_id}"),
        json!({
            "fields": [{"order": 0, "name": "apiKey", "value": "********"}]
        }),
    )
    .await;
    assert_eq!(
        placeholder_without_existing.status(),
        StatusCode::BAD_REQUEST
    );
    let errors = response_json(placeholder_without_existing).await;
    assert!(errors.as_array().unwrap().iter().any(|error| {
        error["propertyName"]
            .as_str()
            .unwrap()
            .starts_with("fields")
            && error["errorMessage"] == "Field 'apiKey' requires a value"
    }));
}

#[tokio::test]
async fn indexer_torznab_protocol_and_unknown_implementation() {
    let app = test_app().await;

    let torznab = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Torznab A",
            "implementation": "torznab",
            "fields": [{"order": 0, "name": "apiKey", "value": "token-value"}]
        }),
    )
    .await;
    assert_eq!(torznab.status(), StatusCode::CREATED);
    let torznab = response_json(torznab).await;
    assert_eq!(torznab["implementation"], "Torznab");
    assert_eq!(torznab["implementationName"], "Torznab");
    assert_eq!(torznab["configContract"], "TorznabSettings");
    assert_eq!(torznab["protocol"], "torrent");
    assert_eq!(torznab["fields"][0]["value"], "********");

    let custom_torznab = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Custom Torznab",
            "implementation": "Custom",
            "configContract": "CustomTorznabSettings"
        }),
    )
    .await;
    assert_eq!(custom_torznab.status(), StatusCode::CREATED);
    let custom_torznab = response_json(custom_torznab).await;
    assert_eq!(custom_torznab["implementation"], "Custom");
    assert_eq!(custom_torznab["protocol"], "torrent");

    let custom_usenet = post_indexer(
        &app,
        "/api/v3/indexer",
        json!({
            "name": "Custom Usenet",
            "implementation": "Custom",
            "configContract": "CustomSettings"
        }),
    )
    .await;
    assert_eq!(custom_usenet.status(), StatusCode::CREATED);
    let custom_usenet = response_json(custom_usenet).await;
    assert_eq!(custom_usenet["protocol"], "usenet");
}

#[tokio::test]
async fn indexer_schema_templates_are_not_swallowed() {
    let app = test_app().await;
    let response = get_request(&app, "/api/v3/indexer/schema").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    let templates = body.as_array().unwrap();
    assert_eq!(templates.len(), 2);

    let newznab = &templates[0];
    assert_eq!(newznab["id"], 0);
    assert_eq!(newznab["name"], "Newznab");
    assert_eq!(newznab["implementation"], "Newznab");
    assert_eq!(newznab["implementationName"], "Newznab");
    assert_eq!(newznab["configContract"], "NewznabSettings");
    assert_eq!(newznab["protocol"], "usenet");
    assert_eq!(newznab["priority"], 25);
    assert_eq!(newznab["downloadClientId"], 0);
    assert_eq!(newznab["enableRss"], true);
    assert_eq!(newznab["enableAutomaticSearch"], true);
    assert_eq!(newznab["enableInteractiveSearch"], true);
    assert_eq!(newznab["tags"], json!([]));
    assert_eq!(newznab["presets"], json!([]));
    let fields = newznab["fields"].as_array().unwrap();
    let names: Vec<_> = fields
        .iter()
        .map(|field| field["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["baseUrl", "apiPath", "apiKey", "categories"]);
    for (index, field) in fields.iter().enumerate() {
        assert_eq!(field["order"], index);
    }
    assert_eq!(fields[0]["value"], "");
    assert_eq!(fields[1]["value"], "/api");
    assert_eq!(fields[2]["value"], "");
    assert_eq!(fields[3]["value"], json!([]));

    let torznab = &templates[1];
    assert_eq!(torznab["id"], 0);
    assert_eq!(torznab["name"], "Torznab");
    assert_eq!(torznab["implementation"], "Torznab");
    assert_eq!(torznab["implementationName"], "Torznab");
    assert_eq!(torznab["configContract"], "TorznabSettings");
    assert_eq!(torznab["protocol"], "torrent");
}

#[tokio::test]
async fn indexer_test_endpoint_validates_without_persisting() {
    let app = test_app().await;

    let test_response = post_indexer(
        &app,
        "/api/v3/indexer/test",
        json!({
            "name": "Test NZB",
            "implementation": "newznab",
            "fields": [{"order": 0, "name": "apiKey", "value": "secret"}]
        }),
    )
    .await;
    assert_eq!(test_response.status(), StatusCode::OK);
    let tested = response_json(test_response).await;
    assert_eq!(tested["id"], 0);
    assert_eq!(tested["name"], "Test NZB");
    assert_eq!(tested["implementation"], "Newznab");
    assert_eq!(tested["protocol"], "usenet");
    assert_eq!(tested["fields"][0]["value"], "********");
    assert!(tested["added"].is_string());

    let list = get_request(&app, "/api/v3/indexer").await;
    assert_eq!(response_json(list).await.as_array().unwrap().len(), 0);

    let masked_test = post_indexer(
        &app,
        "/api/v3/indexer/test",
        json!({
            "name": "Test Masked",
            "implementation": "Newznab",
            "fields": [{"order": 0, "name": "apiKey", "value": "********"}]
        }),
    )
    .await;
    assert_eq!(masked_test.status(), StatusCode::BAD_REQUEST);

    let created = post_indexer(&app, "/api/v3/indexer", indexer_payload("Existing")).await;
    assert_eq!(created.status(), StatusCode::CREATED);
    let created = response_json(created).await;
    let id = created["id"].as_i64().unwrap();
    let added = created["added"].as_str().unwrap().to_string();

    let test_existing = post_indexer(
        &app,
        "/api/v3/indexer/test",
        json!({
            "id": id,
            "priority": 33,
            "fields": [
                {"order": 0, "name": "apiKey", "value": "********"},
                {"order": 1, "name": "categories", "value": [7000]}
            ]
        }),
    )
    .await;
    assert_eq!(test_existing.status(), StatusCode::OK);
    let test_existing = response_json(test_existing).await;
    assert_eq!(test_existing["id"], id);
    assert_eq!(test_existing["added"], added);
    assert_eq!(test_existing["priority"], 33);
    assert_eq!(test_existing["fields"][0]["value"], "********");
    assert_eq!(test_existing["fields"][1]["value"], json!([7000]));

    let stored = get_request(&app, &format!("/api/v3/indexer/{id}")).await;
    let stored = response_json(stored).await;
    assert_eq!(stored["priority"], 25);
    assert_eq!(stored["fields"][3]["value"], json!([2000, 5000]));
}

#[tokio::test]
async fn indexer_accepts_prowlarr_payload_force_save_and_ordering() {
    let app = test_app().await;

    let prowlarr_payload = json!({
        "id": 0,
        "name": "NZB A (Prowlarr)",
        "fields": [
            {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/1/"},
            {"order": 1, "name": "apiPath", "value": "/api"},
            {"order": 2, "name": "apiKey", "value": "prowlarr-key"},
            {"order": 3, "name": "categories", "value": [2000, 5000]}
        ],
        "implementationName": "Newznab",
        "implementation": "Newznab",
        "configContract": "NewznabSettings",
        "infoLink": "",
        "tags": [],
        "presets": [],
        "enableRss": true,
        "enableAutomaticSearch": true,
        "enableInteractiveSearch": true,
        "protocol": "usenet",
        "priority": 25,
        "downloadClientId": 0,
        "supportsRss": true,
        "supportsSearch": true,
        "added": "0001-01-01T00:00:00Z",
        "unknownField": "ignored"
    });

    let create_response =
        post_indexer(&app, "/api/v3/indexer?forceSave=true", prowlarr_payload).await;
    assert_eq!(create_response.status(), StatusCode::CREATED);
    let created = response_json(create_response).await;
    let id = created["id"].as_i64().unwrap();
    assert_eq!(created["name"], "NZB A (Prowlarr)");
    assert_eq!(created["fields"][2]["value"], "********");
    assert_ne!(created["added"], "0001-01-01T00:00:00Z");

    let update_response = put_indexer(
        &app,
        &format!("/api/v3/indexer/{id}?forceSave=true"),
        json!({
            "id": 0,
            "name": "NZB B (Prowlarr)",
            "priority": 20,
            "fields": [
                {"order": 0, "name": "baseUrl", "value": "http://prowlarr:9696/2/"},
                {"order": 1, "name": "apiPath", "value": "/api"},
                {"order": 2, "name": "apiKey", "value": "********"},
                {"order": 3, "name": "categories", "value": [2000]}
            ]
        }),
    )
    .await;
    assert_eq!(update_response.status(), StatusCode::ACCEPTED);
    let updated = response_json(update_response).await;
    assert_eq!(updated["id"], id);
    assert_eq!(updated["name"], "NZB B (Prowlarr)");
    assert_eq!(updated["priority"], 20);

    for name in ["zeta", "Alpha", "beta"] {
        let response = post_indexer(&app, "/api/v3/indexer", indexer_payload(name)).await;
        assert_eq!(response.status(), StatusCode::CREATED);
    }

    let list = get_request(&app, "/api/v3/indexer").await;
    assert_eq!(list.status(), StatusCode::OK);
    let list = response_json(list).await;
    let names: Vec<_> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|indexer| indexer["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Alpha", "beta", "NZB B (Prowlarr)", "zeta"]);
}
