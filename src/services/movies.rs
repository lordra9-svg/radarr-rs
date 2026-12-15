use std::sync::Arc;

use super::ServiceError;
use super::now_rfc3339;
use crate::models::Movie;
use crate::repositories::{MovieChanges, MovieRepository, NewMovie};

pub const DEFAULT_MINIMUM_AVAILABILITY: &str = "released";
const MINIMUM_AVAILABILITIES: &[&str] = &["announced", "inCinemas", "released", "preDB"];

pub struct CreateMovieInput {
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

pub struct UpdateMovieInput {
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

pub struct MovieService {
    repository: Arc<dyn MovieRepository>,
}

impl MovieService {
    pub fn new(repository: Arc<dyn MovieRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Movie>, ServiceError> {
        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Movie, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("movie {id}")))
    }

    pub async fn create(&self, input: CreateMovieInput) -> Result<Movie, ServiceError> {
        if input.tmdb_id <= 0 {
            return Err(ServiceError::BadRequest(
                "tmdbId must be greater than 0".to_string(),
            ));
        }

        let title = input.title.trim();

        if title.is_empty() {
            return Err(ServiceError::BadRequest("title is required".to_string()));
        }

        let minimum_availability = validate_minimum_availability(
            input
                .minimum_availability
                .as_deref()
                .unwrap_or(DEFAULT_MINIMUM_AVAILABILITY),
        )?;
        let quality_profile_id =
            validate_quality_profile_id(input.quality_profile_id.unwrap_or(1))?;
        let now = now_rfc3339();
        let movie = NewMovie {
            tmdb_id: input.tmdb_id,
            title: title.to_string(),
            original_title: input.original_title,
            sort_title: sort_title(title),
            year: input.year,
            overview: input.overview,
            studio: input.studio,
            runtime: input.runtime,
            genres: input.genres.unwrap_or_default(),
            monitored: input.monitored.unwrap_or(true),
            minimum_availability,
            quality_profile_id,
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        };

        Ok(self.repository.create(movie).await?)
    }

    pub async fn update(&self, id: i64, input: UpdateMovieInput) -> Result<Movie, ServiceError> {
        let existing = self.get(id).await?;
        let title = input.title.unwrap_or(existing.title);
        let title = title.trim();

        if title.is_empty() {
            return Err(ServiceError::BadRequest("title is required".to_string()));
        }

        let minimum_availability = validate_minimum_availability(
            input
                .minimum_availability
                .as_deref()
                .unwrap_or(&existing.minimum_availability),
        )?;
        let quality_profile_id = validate_quality_profile_id(
            input
                .quality_profile_id
                .unwrap_or(existing.quality_profile_id),
        )?;
        let changes = MovieChanges {
            title: title.to_string(),
            original_title: input.original_title.or(existing.original_title),
            sort_title: sort_title(title),
            year: input.year.or(existing.year),
            overview: input.overview.or(existing.overview),
            studio: input.studio.or(existing.studio),
            runtime: input.runtime.or(existing.runtime),
            genres: input.genres.unwrap_or(existing.genres),
            monitored: input.monitored.unwrap_or(existing.monitored),
            minimum_availability,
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

fn validate_minimum_availability(value: &str) -> Result<String, ServiceError> {
    let value = value.trim();

    if !MINIMUM_AVAILABILITIES.contains(&value) {
        return Err(ServiceError::BadRequest(format!(
            "minimumAvailability must be one of {}",
            MINIMUM_AVAILABILITIES.join(", ")
        )));
    }

    Ok(value.to_string())
}

fn validate_quality_profile_id(value: i64) -> Result<i64, ServiceError> {
    if value <= 0 {
        return Err(ServiceError::BadRequest(
            "qualityProfileId must be greater than 0".to_string(),
        ));
    }

    Ok(value)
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

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicI64, Ordering};

    use async_trait::async_trait;

    use super::*;
    use crate::repositories::{MovieChanges, MovieRepository, NewMovie, RepositoryError};

    #[derive(Default)]
    struct FakeMovieRepository {
        movies: Mutex<Vec<Movie>>,
        next_id: AtomicI64,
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

        async fn create(&self, movie: NewMovie) -> Result<Movie, RepositoryError> {
            let mut movies = self.movies.lock().unwrap();

            if movies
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
                genres: movie.genres,
                monitored: movie.monitored,
                minimum_availability: movie.minimum_availability,
                has_file: false,
                path: None,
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

            movie.title = changes.title;
            movie.original_title = changes.original_title;
            movie.sort_title = changes.sort_title;
            movie.year = changes.year;
            movie.overview = changes.overview;
            movie.studio = changes.studio;
            movie.runtime = changes.runtime;
            movie.genres = changes.genres;
            movie.monitored = changes.monitored;
            movie.minimum_availability = changes.minimum_availability;
            movie.quality_profile_id = changes.quality_profile_id;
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

    #[tokio::test]
    async fn create_applies_domain_rules_without_a_database() {
        let service = service();

        let movie = service
            .create(CreateMovieInput {
                tmdb_id: 603,
                title: "  The Matrix  ".to_string(),
                original_title: None,
                year: Some(1999),
                overview: None,
                studio: None,
                runtime: Some(136),
                genres: Some(vec!["Action".to_string()]),
                monitored: None,
                minimum_availability: None,
                quality_profile_id: None,
            })
            .await
            .unwrap();

        assert_eq!(movie.title, "The Matrix");
        assert_eq!(movie.sort_title, "matrix");
        assert!(movie.monitored);
        assert_eq!(movie.minimum_availability, "released");
        assert_eq!(movie.quality_profile_id, 1);
    }

    #[tokio::test]
    async fn create_rejects_invalid_values() {
        let service = service();
        let base = |tmdb_id, title: &str| CreateMovieInput {
            tmdb_id,
            title: title.to_string(),
            original_title: None,
            year: None,
            overview: None,
            studio: None,
            runtime: None,
            genres: None,
            monitored: None,
            minimum_availability: None,
            quality_profile_id: None,
        };

        assert!(matches!(
            service.create(base(0, "No Id")).await,
            Err(ServiceError::BadRequest(_))
        ));
        assert!(matches!(
            service.create(base(1, "   ")).await,
            Err(ServiceError::BadRequest(_))
        ));
    }

    #[tokio::test]
    async fn duplicate_tmdb_id_conflicts() {
        let service = service();
        let input = || CreateMovieInput {
            tmdb_id: 603,
            title: "The Matrix".to_string(),
            original_title: None,
            year: None,
            overview: None,
            studio: None,
            runtime: None,
            genres: None,
            monitored: None,
            minimum_availability: None,
            quality_profile_id: None,
        };

        service.create(input()).await.unwrap();
        assert!(matches!(
            service.create(input()).await,
            Err(ServiceError::Conflict(_))
        ));
    }

    #[tokio::test]
    async fn update_merges_existing_fields() {
        let service = service();
        let created = service
            .create(CreateMovieInput {
                tmdb_id: 603,
                title: "The Matrix".to_string(),
                original_title: Some("The Matrix".to_string()),
                year: Some(1999),
                overview: Some("A hacker learns the truth.".to_string()),
                studio: None,
                runtime: Some(136),
                genres: None,
                monitored: Some(true),
                minimum_availability: None,
                quality_profile_id: None,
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
                    genres: Some(vec!["Action".to_string()]),
                    monitored: Some(false),
                    minimum_availability: Some("inCinemas".to_string()),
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
    }
}
