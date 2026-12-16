//! Core language identifiers matching Radarr v3 language resources.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
pub struct Language {
    pub id: i32,
    pub name: &'static str,
}

impl Language {
    pub const UNKNOWN: Self = Self {
        id: 0,
        name: "Unknown",
    };
    pub const ENGLISH: Self = Self {
        id: 1,
        name: "English",
    };
    pub const FRENCH: Self = Self {
        id: 2,
        name: "French",
    };
    pub const SPANISH: Self = Self {
        id: 3,
        name: "Spanish",
    };
    pub const SPANISH_LATINO: Self = Self {
        id: 37,
        name: "Spanish (Latino)",
    };
}

impl std::fmt::Display for Language {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_radarr_language_ids() {
        assert_eq!(Language::UNKNOWN.id, 0);
        assert_eq!(Language::ENGLISH.id, 1);
        assert_eq!(Language::FRENCH.id, 2);
        assert_eq!(Language::SPANISH.id, 3);
        assert_eq!(Language::SPANISH_LATINO.id, 37);
        assert_eq!(Language::SPANISH.to_string(), "Spanish");
    }
}
