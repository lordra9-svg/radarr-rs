use serde::Deserialize;

use crate::services::movies::{CreateMovieInput, UpdateMovieInput};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMovie {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub quality_profile_id: Option<i64>,
}

impl From<CreateMovie> for CreateMovieInput {
    fn from(value: CreateMovie) -> Self {
        Self {
            tmdb_id: value.tmdb_id,
            title: value.title,
            original_title: value.original_title,
            year: value.year,
            overview: value.overview,
            studio: value.studio,
            runtime: value.runtime,
            genres: value.genres,
            monitored: value.monitored,
            minimum_availability: value.minimum_availability,
            quality_profile_id: value.quality_profile_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMovie {
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub quality_profile_id: Option<i64>,
}

impl From<UpdateMovie> for UpdateMovieInput {
    fn from(value: UpdateMovie) -> Self {
        Self {
            title: value.title,
            original_title: value.original_title,
            year: value.year,
            overview: value.overview,
            studio: value.studio,
            runtime: value.runtime,
            genres: value.genres,
            monitored: value.monitored,
            minimum_availability: value.minimum_availability,
            quality_profile_id: value.quality_profile_id,
        }
    }
}
