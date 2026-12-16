use std::sync::Arc;

use super::ServiceError;
use super::ValidationError;
use super::now_rfc3339;
use crate::models::Movie;
use crate::repositories::{MovieChanges, MovieRepository, NewMovie, RepositoryError};

pub const DEFAULT_MINIMUM_AVAILABILITY: &str = "released";
const MINIMUM_AVAILABILITIES: &[&str] = &["tba", "announced", "inCinemas", "released", "preDB"];

pub struct CreateMovieInput {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub release_date: Option<String>,
    pub imdb_id: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: Option<i64>,
}

pub struct UpdateMovieInput {
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub release_date: Option<String>,
    pub imdb_id: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: Option<i64>,
}

pub struct MovieService {
    repository: Arc<dyn MovieRepository>,
}

impl MovieService {
    pub fn new(repository: Arc<dyn MovieRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self, tmdb_id: Option<i64>) -> Result<Vec<Movie>, ServiceError> {
        if let Some(tmdb_id) = tmdb_id {
            return Ok(self
                .repository
                .get_by_tmdb_id(tmdb_id)
                .await?
                .into_iter()
                .collect());
        }

        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Movie, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("movie {id}")))
    }

    pub async fn create(&self, input: CreateMovieInput) -> Result<Movie, ServiceError> {
        let mut errors = Vec::new();

        if input.tmdb_id <= 0 {
            errors.push(
                ValidationError::new("tmdbId", "TmdbId must be greater than 0")
                    .with_attempted(input.tmdb_id),
            );
        } else if self
            .repository
            .get_by_tmdb_id(input.tmdb_id)
            .await?
            .is_some()
        {
            errors.push(
                ValidationError::new("tmdbId", "This movie has already been added to Radarr")
                    .with_attempted(input.tmdb_id),
            );
        }

        let title = input.title.trim();

        if title.is_empty() {
            errors.push(ValidationError::new("title", "Title is required"));
        }

        let minimum_availability = match validate_minimum_availability(
            input
                .minimum_availability
                .as_deref()
                .unwrap_or(DEFAULT_MINIMUM_AVAILABILITY),
        ) {
            Ok(value) => value,
            Err(error) => {
                errors.push(error);
                DEFAULT_MINIMUM_AVAILABILITY.to_string()
            }
        };
        let quality_profile_id = input.quality_profile_id.unwrap_or(1);

        if quality_profile_id <= 0 {
            errors.push(
                ValidationError::new(
                    "qualityProfileId",
                    "QualityProfileId must be greater than 0",
                )
                .with_attempted(quality_profile_id),
            );
        }

        let release_date = match input.release_date.as_deref() {
            Some(value) => match validate_release_date(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let tmdb_id = input.tmdb_id;
        let now = now_rfc3339();
        let movie = NewMovie {
            tmdb_id,
            title: title.to_string(),
            original_title: input.original_title,
            sort_title: sort_title(title),
            year: input.year,
            overview: input.overview,
            studio: input.studio,
            runtime: input.runtime,
            release_date,
            imdb_id: input.imdb_id,
            genres: input.genres.unwrap_or_default(),
            monitored: input.monitored.unwrap_or(true),
            minimum_availability,
            path: input.path,
            root_folder_path: input.root_folder_path,
            quality_profile_id,
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        match self.repository.create(movie).await {
            Ok(movie) => Ok(movie),
            Err(RepositoryError::Conflict) => Err(ServiceError::Validation(vec![
                ValidationError::new("tmdbId", "This movie has already been added to Radarr")
                    .with_attempted(tmdb_id),
            ])),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn update(&self, id: i64, input: UpdateMovieInput) -> Result<Movie, ServiceError> {
        let _existing = self.get(id).await?;
        let UpdateMovieInput {
            title,
            original_title,
            year,
            overview,
            studio,
            runtime,
            release_date,
            imdb_id,
            genres,
            monitored,
            minimum_availability,
            path,
            root_folder_path,
            quality_profile_id,
        } = input;
        let mut errors = Vec::new();
        let title = match title {
            Some(title) => {
                let title = title.trim();

                if title.is_empty() {
                    errors.push(ValidationError::new("title", "Title is required"));
                    None
                } else {
                    Some(title.to_string())
                }
            }
            None => None,
        };
        let sort_title = title.as_deref().map(sort_title);
        let release_date = match release_date {
            Some(value) => match validate_release_date(&value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };
        let minimum_availability = match minimum_availability {
            Some(value) => match validate_minimum_availability(&value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };
        let quality_profile_id = match quality_profile_id {
            Some(value) if value <= 0 => {
                errors.push(
                    ValidationError::new(
                        "qualityProfileId",
                        "QualityProfileId must be greater than 0",
                    )
                    .with_attempted(value),
                );
                None
            }
            other => other,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let changes = MovieChanges {
            title,
            original_title,
            sort_title,
            year,
            overview,
            studio,
            runtime,
            release_date,
            imdb_id,
            genres,
            monitored,
            minimum_availability,
            path,
            root_folder_path,
            quality_profile_id,
            updated_at: now_rfc3339(),
        };

        self.repository
            .update(id, changes)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("movie {id}")))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("movie {id}")));
        }

        Ok(())
    }
}

fn validate_minimum_availability(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();
    let Some(canonical) = MINIMUM_AVAILABILITIES
        .iter()
        .find(|candidate| candidate.eq_ignore_ascii_case(value))
    else {
        return Err(ValidationError::new(
            "minimumAvailability",
            format!(
                "MinimumAvailability must be one of {}",
                MINIMUM_AVAILABILITIES.join(", ")
            ),
        )
        .with_attempted(value));
    };

    Ok((*canonical).to_string())
}

fn validate_release_date(value: &str) -> Result<String, ValidationError> {
    let value = value.trim();

    if parse_release_date(value).is_none() {
        return Err(ValidationError::new(
            "releaseDate",
            "ReleaseDate must be a valid date in YYYY-MM-DD format",
        )
        .with_attempted(value));
    }

    Ok(value.to_string())
}

pub(crate) fn parse_release_date(value: &str) -> Option<time::Date> {
    let value = value.trim();
    let bytes = value.as_bytes();

    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes
            .iter()
            .enumerate()
            .any(|(index, byte)| index != 4 && index != 7 && !byte.is_ascii_digit())
    {
        return None;
    }

    let year = value[0..4].parse::<i32>().ok()?;
    let month = time::Month::try_from(value[5..7].parse::<u8>().ok()?).ok()?;
    let day = value[8..10].parse::<u8>().ok()?;

    time::Date::from_calendar_date(year, month, day).ok()
}

pub(crate) fn sort_title(title: &str) -> String {
    let lower = title.trim().to_lowercase();

    for article in ["the ", "a ", "an "] {
        if let Some(rest) = lower.strip_prefix(article) {
            return rest.to_string();
        }
    }

    lower
}

pub(crate) fn clean_title(title: &str) -> String {
    title
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};

    use async_trait::async_trait;

    use super::*;
    use crate::repositories::{MovieChanges, MovieRepository, NewMovie, RepositoryError};

    #[derive(Default)]
    struct FakeMovieRepository {
        movies: Mutex<Vec<Movie>>,
        next_id: AtomicI64,
        conflict_on_create: AtomicBool,
    }

    #[async_trait]
    impl MovieRepository for FakeMovieRepository {
        async fn list(&self) -> Result<Vec<Movie>, RepositoryError> {
            Ok(self.movies.lock().unwrap().clone())
        }

        async fn get(&self, id: i64) -> Result<Option<Movie>, RepositoryError> {
            Ok(self
                .movies
                .lock()
                .unwrap()
                .iter()
                .find(|movie| movie.id == id)
                .cloned())
        }

        async fn get_by_tmdb_id(&self, tmdb_id: i64) -> Result<Option<Movie>, RepositoryError> {
            Ok(self
                .movies
                .lock()
                .unwrap()
                .iter()
                .find(|movie| movie.tmdb_id == tmdb_id)
                .cloned())
        }

        async fn create(&self, movie: NewMovie) -> Result<Movie, RepositoryError> {
            let mut movies = self.movies.lock().unwrap();

            if self.conflict_on_create.load(Ordering::SeqCst)
                || movies
                    .iter()
                    .any(|existing| existing.tmdb_id == movie.tmdb_id)
            {
                return Err(RepositoryError::Conflict);
            }

            let id = self.next_id.fetch_add(1, Ordering::SeqCst) + 1;
            let movie = Movie {
                id,
                tmdb_id: movie.tmdb_id,
                title: movie.title,
                original_title: movie.original_title,
                sort_title: movie.sort_title,
                year: movie.year,
                overview: movie.overview,
                studio: movie.studio,
                runtime: movie.runtime,
                release_date: movie.release_date,
                imdb_id: movie.imdb_id,
                genres: movie.genres,
                monitored: movie.monitored,
                minimum_availability: movie.minimum_availability,
                has_file: false,
                path: movie.path,
                root_folder_path: movie.root_folder_path,
                quality_profile_id: movie.quality_profile_id,
                added: movie.added,
                created_at: movie.created_at,
                updated_at: movie.updated_at,
            };

            movies.push(movie.clone());
            Ok(movie)
        }

        async fn update(
            &self,
            id: i64,
            changes: MovieChanges,
        ) -> Result<Option<Movie>, RepositoryError> {
            let mut movies = self.movies.lock().unwrap();
            let Some(movie) = movies.iter_mut().find(|movie| movie.id == id) else {
                return Ok(None);
            };

            if let Some(value) = changes.title {
                movie.title = value;
            }
            if let Some(value) = changes.original_title {
                movie.original_title = Some(value);
            }
            if let Some(value) = changes.sort_title {
                movie.sort_title = value;
            }
            if let Some(value) = changes.year {
                movie.year = Some(value);
            }
            if let Some(value) = changes.overview {
                movie.overview = Some(value);
            }
            if let Some(value) = changes.studio {
                movie.studio = Some(value);
            }
            if let Some(value) = changes.runtime {
                movie.runtime = Some(value);
            }
            if let Some(value) = changes.release_date {
                movie.release_date = Some(value);
            }
            if let Some(value) = changes.imdb_id {
                movie.imdb_id = Some(value);
            }
            if let Some(value) = changes.genres {
                movie.genres = value;
            }
            if let Some(value) = changes.monitored {
                movie.monitored = value;
            }
            if let Some(value) = changes.minimum_availability {
                movie.minimum_availability = value;
            }
            if let Some(value) = changes.path {
                movie.path = Some(value);
            }
            if let Some(value) = changes.root_folder_path {
                movie.root_folder_path = Some(value);
            }
            if let Some(value) = changes.quality_profile_id {
                movie.quality_profile_id = value;
            }
            movie.updated_at = changes.updated_at;

            Ok(Some(movie.clone()))
        }

        async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
            let mut movies = self.movies.lock().unwrap();
            let before = movies.len();
            movies.retain(|movie| movie.id != id);
            Ok(movies.len() != before)
        }
    }

    fn service() -> MovieService {
        MovieService::new(Arc::new(FakeMovieRepository::default()))
    }

    fn create_input(tmdb_id: i64, title: &str) -> CreateMovieInput {
        CreateMovieInput {
            tmdb_id,
            title: title.to_string(),
            original_title: None,
            year: None,
            overview: None,
            studio: None,
            runtime: None,
            release_date: None,
            imdb_id: None,
            genres: None,
            monitored: None,
            minimum_availability: None,
            path: None,
            root_folder_path: None,
            quality_profile_id: None,
        }
    }

    #[test]
    fn release_dates_require_ascii_digits() {
        assert!(parse_release_date("2024-01-01").is_some());
        assert!(parse_release_date("2024-01-+1").is_none());
        assert!(parse_release_date("2024-1-01").is_none());
        assert!(parse_release_date("0").is_none());
    }

    #[tokio::test]
    async fn create_applies_domain_rules_without_a_database() {
        let service = service();
        let mut input = create_input(603, "  The Matrix  ");
        input.year = Some(1999);
        input.runtime = Some(136);
        input.genres = Some(vec!["Action".to_string()]);

        let movie = service.create(input).await.unwrap();

        assert_eq!(movie.title, "The Matrix");
        assert_eq!(movie.sort_title, "matrix");
        assert_eq!(clean_title(&movie.title), "thematrix");
        assert!(movie.monitored);
        assert_eq!(movie.minimum_availability, "released");
        assert_eq!(movie.quality_profile_id, 1);
    }

    #[tokio::test]
    async fn create_returns_radarr_style_validation_errors() {
        let service = service();
        let error = service.create(create_input(0, "   ")).await.unwrap_err();

        match error {
            ServiceError::Validation(errors) => {
                let properties: Vec<_> = errors
                    .iter()
                    .map(|error| error.property_name.as_str())
                    .collect();
                assert!(properties.contains(&"tmdbId"));
                assert!(properties.contains(&"title"));
            }
            other => panic!("expected validation error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn insert_time_conflict_maps_to_validation_error() {
        let repository = Arc::new(FakeMovieRepository::default());
        repository.conflict_on_create.store(true, Ordering::SeqCst);
        let service = MovieService::new(repository);

        let error = service
            .create(create_input(603, "The Matrix"))
            .await
            .unwrap_err();

        match error {
            ServiceError::Validation(errors) => {
                assert_eq!(errors[0].property_name, "tmdbId");
                assert_eq!(
                    errors[0].error_message,
                    "This movie has already been added to Radarr"
                );
            }
            other => panic!("expected validation error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn duplicate_tmdb_id_is_a_validation_error() {
        let service = service();
        service
            .create(create_input(603, "The Matrix"))
            .await
            .unwrap();
        let error = service
            .create(create_input(603, "The Matrix"))
            .await
            .unwrap_err();

        assert!(matches!(error, ServiceError::Validation(_)));
    }

    #[tokio::test]
    async fn update_merges_existing_fields() {
        let service = service();
        let created = service
            .create(CreateMovieInput {
                original_title: Some("The Matrix".to_string()),
                year: Some(1999),
                overview: Some("A hacker learns the truth.".to_string()),
                runtime: Some(136),
                release_date: None,
                monitored: Some(true),
                ..create_input(603, "The Matrix")
            })
            .await
            .unwrap();

        let updated = service
            .update(
                created.id,
                UpdateMovieInput {
                    title: Some("The Matrix Reloaded".to_string()),
                    original_title: None,
                    year: Some(2003),
                    overview: None,
                    studio: None,
                    runtime: None,
                    release_date: None,
                    imdb_id: None,
                    genres: Some(vec!["Action".to_string()]),
                    monitored: Some(false),
                    minimum_availability: Some("inCinemas".to_string()),
                    path: Some("/movies/The Matrix Reloaded (2003)".to_string()),
                    root_folder_path: Some("/movies".to_string()),
                    quality_profile_id: None,
                },
            )
            .await
            .unwrap();

        assert_eq!(updated.title, "The Matrix Reloaded");
        assert_eq!(updated.sort_title, "matrix reloaded");
        assert_eq!(updated.year, Some(2003));
        assert_eq!(
            updated.overview.as_deref(),
            Some("A hacker learns the truth.")
        );
        assert_eq!(updated.runtime, Some(136));
        assert_eq!(updated.genres, vec!["Action"]);
        assert!(!updated.monitored);
        assert_eq!(updated.minimum_availability, "inCinemas");
        assert_eq!(
            updated.path.as_deref(),
            Some("/movies/The Matrix Reloaded (2003)")
        );
    }
}
