use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use radarr_rs::bootstrap;
use radarr_rs::build_app;
use radarr_rs::db;
use radarr_rs::metadata::UnconfiguredMetadataProvider;
use radarr_rs::metadata::tmdb::TmdbProvider;
use serde_json::Value;
use tower::ServiceExt;

const API_KEY: &str = "test-api-key";

fn authed(builder: axum::http::request::Builder) -> axum::http::request::Builder {
    builder.header("x-api-key", API_KEY)
}

async fn test_app() -> axum::Router {
    let pool = db::connect_memory().await.expect("in-memory database");

    build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(UnconfiguredMetadataProvider),
        Some(API_KEY.to_string()),
        false,
    ))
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

#[tokio::test]
async fn system_status_is_available() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/system/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response_json(response).await;
    assert_eq!(body["appName"], "radarr-rs");
    assert_eq!(body["database"], "sqlite");
}

#[tokio::test]
async fn movie_crud() {
    let app = test_app().await;

    let create_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/movie"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"tmdbId":603,"title":"The Matrix","year":1999,"runtime":136,"genres":["Action","Science Fiction"]}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(create_response.status(), StatusCode::CREATED);

    let movie = response_json(create_response).await;
    assert_eq!(movie["title"], "The Matrix");
    assert_eq!(movie["tmdbId"], 603);
    assert_eq!(movie["sortTitle"], "matrix");
    assert_eq!(movie["minimumAvailability"], "released");
    assert_eq!(movie["monitored"], true);
    assert_eq!(
        movie["genres"],
        serde_json::json!(["Action", "Science Fiction"])
    );
    let movie_id = movie["id"].as_i64().unwrap();

    let duplicate_response = app
        .clone()
        .oneshot(
            authed(Request::post("/api/v1/movie"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"tmdbId":603,"title":"Duplicate"}"#))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(duplicate_response.status(), StatusCode::CONFLICT);

    let update_response = app
        .clone()
        .oneshot(
            authed(Request::put(format!("/api/v1/movie/{movie_id}")))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"title":"The Matrix Reloaded","monitored":false,"minimumAvailability":"inCinemas"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(update_response.status(), StatusCode::OK);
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
                .uri("/api/v1/movie")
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

    let delete_response = app
        .clone()
        .oneshot(
            authed(Request::delete(format!("/api/v1/movie/{movie_id}")))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

    let get_response = app
        .oneshot(
            authed(Request::builder())
                .uri(format!("/api/v1/movie/{movie_id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(get_response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn metadata_endpoint_reports_not_configured() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/search?q=matrix")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
    let body = response_json(response).await;
    assert_eq!(body["error"], "not_implemented");
}

#[tokio::test]
async fn metadata_movie_endpoint_reports_not_configured() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/movie/603")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn queue_is_empty() {
    let app = test_app().await;
    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/queue")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response_json(response).await.as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn metadata_status_reports_tmdb_configuration() {
    let pool = db::connect_memory().await.expect("in-memory database");
    let unconfigured =
        TmdbProvider::new(None, TmdbProvider::default_url()).expect("unconfigured provider");
    let app = build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(unconfigured),
        Some(API_KEY.to_string()),
        false,
    ));

    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = response_json(response).await;
    assert_eq!(body["configured"], false);
    assert_eq!(body["provider"], "tmdb");
    assert_eq!(body["planned"], true);

    let pool = db::connect_memory().await.expect("in-memory database");
    let configured = TmdbProvider::new(Some("key".to_string()), TmdbProvider::default_url())
        .expect("configured provider");
    let app = build_app(bootstrap::sqlite_state(
        pool,
        Arc::new(configured),
        Some(API_KEY.to_string()),
        false,
    ));

    let response = app
        .oneshot(
            authed(Request::builder())
                .uri("/api/v1/metadata/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = response_json(response).await;
    assert_eq!(body["configured"], true);
    assert_eq!(body["provider"], "tmdb");
    assert_eq!(body["planned"], false);
}

#[tokio::test]
async fn auth_setup_login_and_protected_routes() {
    let app = test_app().await;

    let status_response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/status")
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
                .uri("/api/v1/movie")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(unauthorized.status(), StatusCode::UNAUTHORIZED);

    let setup_response = app
        .clone()
        .oneshot(
            Request::post("/api/v1/auth/setup")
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
                .uri("/api/v1/auth/me")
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
                .uri("/api/v1/movie")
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
            Request::post("/api/v1/auth/setup")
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
            Request::post("/api/v1/auth/login")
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
            Request::post("/api/v1/auth/login")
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
            Request::post("/api/v1/auth/logout")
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
                .uri("/api/v1/auth/me")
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
                .uri("/api/v1/movie")
                .header("x-api-key", API_KEY)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(api_key_response.status(), StatusCode::OK);
}
