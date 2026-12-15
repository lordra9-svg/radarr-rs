//! File naming helpers shared by the organizer.
//!
//! These follow the Radarr naming rules: `{{` and `}}` emit literal braces,
//! single-brace tokens are replaced case-insensitively, and a path component is
//! limited to 255 UTF-8 bytes.

/// Maximum length of a single file-name component on common filesystems.
pub const MAX_FILENAME_BYTES: usize = 255;

/// Render a naming pattern with the supplied tokens.
///
/// Token names are matched case-insensitively. Unknown tokens render as an
/// empty string. `{{` and `}}` render as literal `{` and `}` and are never
/// treated as token delimiters.
pub fn render(pattern: &str, tokens: &[(&str, &str)]) -> String {
    let mut output = String::with_capacity(pattern.len());
    let mut chars = pattern.char_indices().peekable();

    while let Some((_, ch)) = chars.next() {
        match ch {
            '{' if matches!(chars.peek(), Some((_, '{'))) => {
                chars.next();
                output.push('{');
            }
            '}' if matches!(chars.peek(), Some((_, '}'))) => {
                chars.next();
                output.push('}');
            }
            '{' => {
                let mut name = String::new();
                let mut closed = false;

                for (_, inner) in chars.by_ref() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }

                    name.push(inner);
                }

                if closed {
                    output.push_str(lookup(&name, tokens));
                } else {
                    output.push('{');
                    output.push_str(&name);
                }
            }
            other => output.push(other),
        }
    }

    output
}

fn lookup<'a>(name: &str, tokens: &[(&str, &'a str)]) -> &'a str {
    tokens
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name.trim()))
        .map(|(_, value)| *value)
        .unwrap_or("")
}

/// Truncate a value so that its UTF-8 encoding fits in `max_bytes`.
///
/// The cut always lands on a character boundary.
pub fn truncate(value: &str, max_bytes: usize) -> &str {
    if value.len() <= max_bytes {
        return value;
    }

    let mut end = max_bytes;

    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }

    &value[..end]
}

/// Remove apostrophes from a search query and collapse the separators left behind.
///
/// Indexers sometimes drop or mishandle `'`, `’` and `\``, returning no results
/// for titles such as `Ocean's Eleven`. Callers try the original query first and
/// use this as a fallback. A query without apostrophes is returned unchanged.
pub fn strip_apostrophes(query: &str) -> String {
    if !query.contains(['\'', '’', '`']) {
        return query.to_string();
    }

    let stripped = query.replace(['\'', '’', '`'], "");
    let mut collapsed = stripped;

    while collapsed.contains("++") {
        collapsed = collapsed.replace("++", "+");
    }

    collapsed
        .trim_matches(|character| character == '+' || character == ' ')
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKENS: &[(&str, &str)] = &[("Movie Title", "The Matrix"), ("Release Year", "1999")];

    #[test]
    fn replaces_tokens_case_insensitively() {
        assert_eq!(
            render("{movie title} ({release year})", TOKENS),
            "The Matrix (1999)"
        );
    }

    #[test]
    fn escapes_literal_braces() {
        assert_eq!(
            render("Some Escaped {{ Movie", TOKENS),
            "Some Escaped { Movie"
        );
        assert_eq!(
            render("Some Escaped }} Movie", TOKENS),
            "Some Escaped } Movie"
        );
        assert_eq!(render("{{Movie Title}}", TOKENS), "{Movie Title}");
        assert_eq!(render("{{{Movie Title}}}", TOKENS), "{The Matrix}");
    }

    #[test]
    fn leaves_an_unclosed_token_alone() {
        assert_eq!(render("Movie {Title", TOKENS), "Movie {Title");
    }

    #[test]
    fn truncates_to_a_character_boundary() {
        assert_eq!(truncate("abcdef", 4), "abcd");
        assert_eq!(truncate("aébc", 2), "a");
        assert_eq!(truncate("aébc", 3), "aé");
        assert_eq!(truncate("aébc", 4), "aéb");
        assert_eq!(truncate("aébc", 5), "aébc");
    }

    #[test]
    fn filename_limit_is_255_bytes() {
        let value = "é".repeat(200);

        assert_eq!(truncate(&value, MAX_FILENAME_BYTES).len(), 254);
    }

    #[test]
    fn strips_straight_curly_and_backtick_apostrophes() {
        assert_eq!(strip_apostrophes("Ocean's+Eleven"), "Oceans+Eleven");
        assert_eq!(strip_apostrophes("Ocean’s+Eleven"), "Oceans+Eleven");
        assert_eq!(strip_apostrophes("Ocean`s+Eleven"), "Oceans+Eleven");
    }

    #[test]
    fn collapses_separators_left_by_stripping() {
        assert_eq!(
            strip_apostrophes("Director++Ocean's++Eleven"),
            "Director+Oceans+Eleven"
        );
    }

    #[test]
    fn leaves_queries_without_apostrophes_alone() {
        assert_eq!(strip_apostrophes("The+Matrix"), "The+Matrix");
        assert_eq!(strip_apostrophes("++!"), "++!");
    }
}
