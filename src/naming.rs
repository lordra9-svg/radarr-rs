//! File naming helpers shared by the organizer.
//!
//! These follow the Radarr naming rules: `{{` and `}}` emit literal braces,
//! single-brace tokens are replaced case-insensitively, and a path component is
//! limited to 255 UTF-8 bytes.

use unicode_normalization::UnicodeNormalization;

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

/// Convert a movie title into an indexer scene-search query.
///
/// Elision apostrophes (for example `l'arche`, `qu'on`, `Jusqu'à`) become
/// word separators, while possessive/contraction apostrophes (for example
/// `Pan's`, `Don't`, `C'mon`) are removed. Other non-word characters become
/// `+`, accents are stripped, and separators are collapsed.
pub fn clean_scene_title(title: &str) -> String {
    let without_the = strip_leading_the(title);
    let expanded = without_the.replace('&', "and");
    let chars: Vec<char> = expanded.chars().collect();
    let mut elided = String::with_capacity(expanded.len());

    for (index, character) in chars.iter().copied().enumerate() {
        if is_apostrophe(character) {
            if is_elision_apostrophe(&chars, index) {
                elided.push(' ');
            }
            continue;
        }

        if character == '.' {
            continue;
        }

        elided.push(character);
    }

    let accentless: String = elided
        .nfd()
        .filter(|character| !unicode_normalization::char::is_combining_mark(*character))
        .collect();
    let mut cleaned = String::with_capacity(accentless.len());

    for character in accentless.chars() {
        if character.is_alphanumeric() || character == '_' {
            cleaned.push(character);
        } else if !cleaned.ends_with('+') {
            cleaned.push('+');
        }
    }

    cleaned.trim_matches(['+', ' ']).to_string()
}

fn strip_leading_the(title: &str) -> &str {
    let mut indices = title.char_indices();
    let Some((_, first)) = indices.next() else {
        return title;
    };
    let Some((_, second)) = indices.next() else {
        return title;
    };
    let Some((_, third)) = indices.next() else {
        return title;
    };
    let Some((fourth_index, fourth)) = indices.next() else {
        return title;
    };

    if first.eq_ignore_ascii_case(&'t')
        && second.eq_ignore_ascii_case(&'h')
        && third.eq_ignore_ascii_case(&'e')
        && fourth.is_whitespace()
    {
        &title[fourth_index + fourth.len_utf8()..]
    } else {
        title
    }
}

fn is_apostrophe(character: char) -> bool {
    matches!(
        character,
        '\'' | '\u{0060}' | '\u{00B4}' | '\u{2018}' | '\u{2019}'
    )
}

fn is_elision_apostrophe(chars: &[char], apostrophe_index: usize) -> bool {
    let mut word_start = apostrophe_index;
    while word_start > 0
        && (chars[word_start - 1].is_alphanumeric() || chars[word_start - 1] == '_')
    {
        word_start -= 1;
    }

    let word: String = chars[word_start..apostrophe_index]
        .iter()
        .flat_map(|character| character.to_lowercase())
        .collect();
    let word_char_count = chars[word_start..apostrophe_index].len();

    let preceding_is_elision = (word_char_count == 1
        && matches!(word.as_str(), "c" | "d" | "j" | "l" | "m" | "n" | "s" | "t"))
        || word.ends_with("qu");
    if !preceding_is_elision {
        return false;
    }

    let Some(next) = chars.get(apostrophe_index + 1).copied() else {
        return false;
    };
    let lower_next = next.to_lowercase().next().unwrap_or(next);

    matches!(lower_next, 'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'h')
        || ('\u{00C0}'..='\u{017F}').contains(&next)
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

    #[test]
    fn replaces_elision_apostrophes_with_search_separators() {
        let cases = [
            (
                "Les Aventuriers de l'arche perdue",
                "Les+Aventuriers+de+l+arche+perdue",
            ),
            (
                "Les Aventuriers de l`arche perdue",
                "Les+Aventuriers+de+l+arche+perdue",
            ),
            (
                "Les Aventuriers de l\u{00B4}arche perdue",
                "Les+Aventuriers+de+l+arche+perdue",
            ),
            (
                "Les Aventuriers de l\u{2018}arche perdue",
                "Les+Aventuriers+de+l+arche+perdue",
            ),
            (
                "Les Aventuriers de l\u{2019}arche perdue",
                "Les+Aventuriers+de+l+arche+perdue",
            ),
            (
                "Harry Potter et le Prisonnier d'Azkaban",
                "Harry+Potter+et+le+Prisonnier+d+Azkaban",
            ),
            ("Moi qui t'aimais", "Moi+qui+t+aimais"),
            (
                "Qu'est-ce qu'on a fait au Bon Dieu ?",
                "Qu+est+ce+qu+on+a+fait+au+Bon+Dieu",
            ),
            ("Jusqu'à la garde", "Jusqu+a+la+garde"),
            ("L'Été meurtrier", "L+Ete+meurtrier"),
        ];

        for (input, expected) in cases {
            assert_eq!(clean_scene_title(input), expected, "input: {input}");
        }
    }

    #[test]
    fn strips_precomposed_and_decomposed_accents_equally() {
        assert_eq!(clean_scene_title("Amélie"), "Amelie");
        assert_eq!(clean_scene_title("Ame\u{0301}lie"), "Amelie");
    }

    #[test]
    fn removes_non_elision_apostrophes_from_search_titles() {
        let cases = [
            ("Pan's Labyrinth", "Pans+Labyrinth"),
            ("Don't Look Up", "Dont+Look+Up"),
            ("C'mon C'mon", "Cmon+Cmon"),
            ("Rock'n Roll", "Rockn+Roll"),
            ("The Matrix", "Matrix"),
            ("Fast & Furious", "Fast+and+Furious"),
        ];

        for (input, expected) in cases {
            assert_eq!(clean_scene_title(input), expected, "input: {input}");
        }
    }
}
