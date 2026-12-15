use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    pub id: i64,
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub sort_title: String,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub imdb_id: Option<String>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub minimum_availability: String,
    pub has_file: bool,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: i64,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemResource {
    pub app_name: &'static str,
    pub instance_name: &'static str,
    pub version: &'static str,
    pub build_time: String,
    pub is_debug: bool,
    pub is_production: bool,
    pub is_admin: bool,
    pub is_user_interactive: bool,
    pub startup_path: String,
    pub app_data: String,
    pub os_name: &'static str,
    pub os_version: &'static str,
    pub is_net_core: bool,
    pub is_linux: bool,
    pub is_osx: bool,
    pub is_windows: bool,
    pub is_docker: bool,
    pub is_containerized: bool,
    pub mode: &'static str,
    pub branch: &'static str,
    pub database_type: &'static str,
    pub database_version: &'static str,
    pub authentication: &'static str,
    pub migration_version: i32,
    pub url_base: &'static str,
    pub runtime_version: &'static str,
    pub runtime_name: &'static str,
    pub start_time: String,
    pub package_version: &'static str,
    pub package_author: &'static str,
    pub package_update_mechanism: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_update_mechanism_message: Option<String>,
}
