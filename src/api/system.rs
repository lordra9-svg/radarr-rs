use axum::Json;
use axum::extract::State;

use crate::AppState;
use crate::models::SystemResource;

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

pub async fn status(State(state): State<AppState>) -> Json<SystemResource> {
    let started_at = state
        .started_at
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    let startup_path = std::env::current_dir()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let app_data = std::env::var("RADARR_RS_APPDATA").unwrap_or_else(|_| "data".to_string());

    Json(SystemResource {
        app_name: "Radarr",
        instance_name: "radarr-rs",
        version: env!("CARGO_PKG_VERSION"),
        build_time: started_at.clone(),
        is_debug: cfg!(debug_assertions),
        is_production: !cfg!(debug_assertions),
        is_admin: false,
        is_user_interactive: false,
        startup_path,
        app_data,
        os_name: std::env::consts::OS,
        os_version: std::env::consts::ARCH,
        is_net_core: false,
        is_linux: cfg!(target_os = "linux"),
        is_osx: cfg!(target_os = "macos"),
        is_windows: cfg!(target_os = "windows"),
        is_docker: false,
        is_containerized: false,
        mode: "console",
        branch: "main",
        database_type: "sqLite",
        database_version: "3",
        authentication: "forms",
        migration_version: 2,
        url_base: "",
        runtime_version: env!("CARGO_PKG_VERSION"),
        runtime_name: "rust",
        start_time: started_at,
        package_version: env!("CARGO_PKG_VERSION"),
        package_author: "Lordra9",
        package_update_mechanism: "external",
        package_update_mechanism_message: None,
    })
}
