//! Path comparison helpers.

use unicode_normalization::UnicodeNormalization;

/// Normalize a path to Unicode NFC so equivalent representations compare equal.
pub fn normalize(path: &str) -> String {
    path.nfc().collect()
}

/// Compare two paths after Unicode normalization.
pub fn paths_equal(first: &str, second: &str) -> bool {
    normalize(first) == normalize(second)
}

/// Why a library path was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    Empty,
    NotAbsolute,
}

impl std::fmt::Display for PathError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Empty => "",
            Self::NotAbsolute => "",
        };

        write!(
            formatter,
            "Invalid Path: '{value}'. Provide a valid absolute path."
        )
    }
}

impl std::error::Error for PathError {}

/// Validate a configured library path.
///
/// Empty and relative paths are rejected with a message that names the rule,
/// so API clients can show it directly instead of a template placeholder.
pub fn validate_absolute_path(path: &str) -> Result<&str, PathError> {
    let path = path.trim();

    if path.is_empty() {
        return Err(PathError::Empty);
    }

    if !path.starts_with('/') {
        return Err(PathError::NotAbsolute);
    }

    Ok(path)
}

#[cfg(test)]
mod tests {
    use unicode_normalization::UnicodeNormalization;

    use super::*;

    #[test]
    fn compares_equivalent_unicode_representations() {
        let composed = "/movies/Amélie.mkv";
        let decomposed: String = "/movies/Amélie.mkv".nfd().collect();

        assert_ne!(composed, decomposed);
        assert!(paths_equal(composed, &decomposed));
    }

    #[test]
    fn rejects_empty_and_relative_library_paths() {
        assert_eq!(validate_absolute_path(""), Err(PathError::Empty));
        assert_eq!(validate_absolute_path("   "), Err(PathError::Empty));
        assert_eq!(
            validate_absolute_path("relative/path"),
            Err(PathError::NotAbsolute)
        );
        assert_eq!(
            validate_absolute_path("/library/movies"),
            Ok("/library/movies")
        );
    }

    #[test]
    fn path_error_names_the_required_rule() {
        let message = PathError::Empty.to_string();

        assert!(message.contains("absolute path"));
        assert!(!message.contains("{path}"));
    }

    #[test]
    fn keeps_distinct_paths_distinct() {
        assert!(!paths_equal("/movies/a.mkv", "/movies/b.mkv"));
    }
}
