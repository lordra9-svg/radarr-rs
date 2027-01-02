//! Release-title, edition and language parsing.
//!
//! This is a clean-room Rust implementation of the release naming rules that
//! Radarr applies before lookup, search and import. It intentionally handles
//! the common scene/release title forms rather than mirroring the C# regex
//! engine line for line.

use crate::languages::Language;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedMovieInfo {
    pub primary_title: String,
    pub year: Option<i32>,
    pub edition: Option<String>,
    pub languages: Vec<Language>,
}

/// Parse a release title into its primary title, release year, edition and
/// detected languages.
pub fn parse_movie_title(title: &str) -> Option<ParsedMovieInfo> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return None;
    }

    let without_extension = strip_media_extension(trimmed);
    let year_match = find_release_year(without_extension);

    let (title_segment, post_year) = match year_match {
        Some((start, end, _)) => (&without_extension[..start], &without_extension[end..]),
        None => (without_extension, ""),
    };

    let mut primary_title = clean_title_display(title_segment);
    let mut edition = find_edition(post_year);

    if let Some((remaining, title_edition)) = extract_trailing_edition(&primary_title) {
        primary_title = remaining;
        if edition.is_none() {
            edition = Some(title_edition);
        }
    }

    if primary_title.is_empty() {
        return None;
    }

    Some(ParsedMovieInfo {
        primary_title,
        year: year_match.map(|(_, _, year)| year),
        edition,
        languages: parse_languages(without_extension),
    })
}

/// Detect languages mentioned in a release title.
pub fn parse_languages(title: &str) -> Vec<Language> {
    let tokens = word_tokens(title);
    let mut languages = Vec::new();
    let mut push = |language: Language| {
        if !languages.contains(&language) {
            languages.push(language);
        }
    };

    // Radarr's full-language names are checked before abbreviation tags, and
    // Spanish (Latino) is added before regex-derived tags so it stays first.
    if tokens.iter().any(|token| token.key == "english") {
        push(Language::ENGLISH);
    }
    let has_standalone_spanish = tokens.iter().enumerate().any(|(index, token)| {
        is_spanish_full_name(&token.key)
            && !tokens
                .get(index + 1)
                .is_some_and(|next| next.key == "latino")
    });
    if has_standalone_spanish {
        push(Language::SPANISH);
    }
    if tokens.iter().any(|token| token.key == "latino") {
        push(Language::SPANISH_LATINO);
    }

    for (index, token) in tokens.iter().enumerate() {
        let next_is_latino = tokens
            .get(index + 1)
            .is_some_and(|next| next.key == "latino");

        match token.key.as_str() {
            "english" | "eng" => push(Language::ENGLISH),
            "french" | "truefrench" | "vff" | "vfq" | "vfi" | "fre" | "fra" => {
                push(Language::FRENCH)
            }
            key if is_spanish_full_name(key) && next_is_latino => {
                push(Language::SPANISH_LATINO);
            }
            key if is_spanish_full_name(key) => push(Language::SPANISH),
            "spa" if next_is_latino => push(Language::SPANISH_LATINO),
            "spa" => push(Language::SPANISH),
            "latino" => push(Language::SPANISH_LATINO),
            _ => {}
        }
    }

    languages
}

fn is_spanish_full_name(key: &str) -> bool {
    matches!(key, "spanish" | "espanol" | "español" | "castellano")
}

#[derive(Debug)]
struct Token<'a> {
    start: usize,
    end: usize,
    key: String,
    _raw: &'a str,
}

fn word_tokens(input: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let mut index = 0;

    while index < chars.len() {
        let (start, character) = chars[index];
        if !character.is_alphanumeric() {
            index += 1;
            continue;
        }

        let mut end_index = index + 1;
        let mut key = String::new();
        key.extend(character.to_lowercase());

        while end_index < chars.len() {
            let (_, next) = chars[end_index];
            if next.is_alphanumeric() {
                key.extend(next.to_lowercase());
                end_index += 1;
            } else if is_apostrophe(next)
                && chars
                    .get(end_index + 1)
                    .is_some_and(|(_, after)| after.is_alphanumeric())
            {
                end_index += 1;
            } else {
                break;
            }
        }

        let end = chars
            .get(end_index)
            .map_or(input.len(), |(offset, _)| *offset);
        tokens.push(Token {
            start,
            end,
            key,
            _raw: &input[start..end],
        });
        index = end_index;
    }

    tokens
}

fn is_apostrophe(character: char) -> bool {
    matches!(
        character,
        '\'' | '\u{0060}' | '\u{00B4}' | '\u{2018}' | '\u{2019}'
    )
}

fn strip_media_extension(title: &str) -> &str {
    let Some((stem, extension)) = title.rsplit_once('.') else {
        return title;
    };

    if matches!(
        extension.to_ascii_lowercase().as_str(),
        "mkv" | "mp4" | "avi" | "mov" | "m4v" | "ts" | "m2ts" | "wmv" | "webm"
    ) {
        stem
    } else {
        title
    }
}

fn find_release_year(title: &str) -> Option<(usize, usize, i32)> {
    let chars: Vec<(usize, char)> = title.char_indices().collect();
    let mut last_year = None;
    let mut previous_token_key: Option<String> = None;
    let mut previous_was_metadata = false;
    let mut metadata_seen = false;
    let mut index = 0;

    while index < chars.len() {
        let (start, character) = chars[index];
        if !character.is_alphanumeric() {
            index += 1;
            continue;
        }

        let mut end_index = index + 1;
        while end_index < chars.len() && chars[end_index].1.is_alphanumeric() {
            end_index += 1;
        }

        let end = chars
            .get(end_index)
            .map_or(title.len(), |(offset, _)| *offset);
        let token = &title[start..end];
        let token_key = token.to_ascii_lowercase();
        let is_metadata = is_release_metadata_token(&token_key)
            || is_metadata_pair(previous_token_key.as_deref(), &token_key)
            || (metadata_seen && is_contextual_metadata_token(&token_key));

        if last_year.is_some() && is_metadata {
            break;
        }

        let has_title_prefix = title[..start]
            .chars()
            .any(|prefix_character| prefix_character.is_alphanumeric());
        let follows_hyphen = title[..start].ends_with('-');
        let is_metadata_group_suffix =
            (previous_was_metadata || (metadata_seen && last_year.is_some())) && follows_hyphen;

        if has_title_prefix
            && !is_metadata_group_suffix
            && token.len() == 4
            && token.bytes().all(|byte| byte.is_ascii_digit())
            && let Ok(year) = token.parse::<i32>()
            && (1800..=2099).contains(&year)
            && !is_identifier_context(&title[..start])
        {
            last_year = Some((start, end, year));
        }

        previous_was_metadata = is_metadata;
        metadata_seen |= is_metadata;
        previous_token_key = Some(token_key);
        index = end_index;
    }

    last_year
}

fn is_metadata_pair(previous: Option<&str>, current: &str) -> bool {
    matches!(
        (previous, current),
        (Some("web"), "dl" | "rip") | (Some("blu"), "ray")
    )
}

fn is_release_metadata_token(token: &str) -> bool {
    if token.ends_with('p')
        && token.len() > 1
        && token[..token.len() - 1]
            .bytes()
            .all(|byte| byte.is_ascii_digit())
    {
        return true;
    }

    matches!(
        token,
        "bluray"
            | "brrip"
            | "bdrip"
            | "webdl"
            | "webrip"
            | "hdtv"
            | "dvd"
            | "dvdr"
            | "dvd5"
            | "dvd9"
            | "dvdrip"
            | "dvdscr"
            | "bdscr"
            | "hdrip"
            | "remux"
            | "hdr"
            | "hdr10"
            | "dv"
            | "atmos"
            | "dts"
            | "dtshd"
            | "truehd"
            | "ac3"
            | "aac"
            | "ddp"
            | "ddp5"
            | "hevc"
            | "avc"
            | "xvid"
            | "divx"
            | "x264"
            | "x265"
            | "h264"
            | "h265"
            | "10bit"
            | "8bit"
    )
}

fn is_contextual_metadata_token(token: &str) -> bool {
    matches!(token, "repack" | "proper" | "internal")
}

fn is_identifier_context(prefix: &str) -> bool {
    let lower = prefix.to_ascii_lowercase();
    ["tmdb-", "tmdbid-", "imdb-", "tvdb-"]
        .iter()
        .any(|marker| lower.ends_with(marker))
}

fn clean_title_display(raw: &str) -> String {
    let replaced: String = raw
        .chars()
        .map(|character| match character {
            '.' | '_' => ' ',
            other => other,
        })
        .collect();

    let collapsed = collapse_whitespace(&replaced);
    collapsed
        .trim_end_matches(|character: char| {
            character.is_whitespace()
                || matches!(character, '(' | '[' | '{' | '-' | '+' | ',' | ';' | ':')
        })
        .trim()
        .to_string()
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

const EDITION_PATTERNS: &[&[&str]] = &[
    &["extended", "directors", "cut", "fan", "edit"],
    &["extended", "directors", "cut", "fanedit"],
    &["extended", "theatrical", "version", "imax"],
    &["extended", "directors", "cut"],
    &["special", "edition", "remastered"],
    &["special", "edition", "fan", "edit"],
    &["directors", "cut", "fan", "edit"],
    &["ultimate", "hunter", "edition"],
    &["collectors", "edition"],
    &["collector", "edition"],
    &["special", "edition"],
    &["ultimate", "edition"],
    &["imperial", "edition"],
    &["diamond", "edition"],
    &["signature", "edition"],
    &["assembly", "cut"],
    &["extended", "cut"],
    &["extended", "edition"],
    &["directors", "cut"],
    &["theatrical", "cut"],
    &["final", "cut"],
    &["open", "matte"],
    &["fan", "edit"],
    &["extended"],
    &["despecialized"],
    &["uncensored"],
    &["remastered"],
    &["unrated"],
    &["uncut"],
    &["restored"],
    &["encore"],
    &["redux"],
    &["imax"],
    &["fanedit"],
    &["2in1"],
    &["3in1"],
    &["4in1"],
];

struct EditionMatch {
    start: usize,
    end: usize,
    text: String,
}

fn find_edition_matches(display: &str, tokens: &[Token<'_>]) -> Vec<EditionMatch> {
    let mut matches = Vec::new();

    for token_index in 0..tokens.len() {
        if let Some(length) = anniversary_edition_length(tokens, token_index) {
            matches.push(edition_match(display, tokens, token_index, length));
        }

        for pattern in EDITION_PATTERNS {
            let end = token_index + pattern.len();
            if end > tokens.len() {
                continue;
            }

            let matches_pattern = pattern
                .iter()
                .enumerate()
                .all(|(offset, word)| tokens[token_index + offset].key == *word);
            if matches_pattern {
                matches.push(edition_match(display, tokens, token_index, pattern.len()));
            }
        }
    }

    matches
}

fn edition_match(
    display: &str,
    tokens: &[Token<'_>],
    start_index: usize,
    length: usize,
) -> EditionMatch {
    let start = tokens[start_index].start;
    let end = tokens[start_index + length - 1].end;
    EditionMatch {
        start,
        end,
        text: display[start..end].trim().to_string(),
    }
}

fn anniversary_edition_length(tokens: &[Token<'_>], start: usize) -> Option<usize> {
    let key = &tokens.get(start)?.key;
    let digits = key.bytes().take_while(u8::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }

    let suffix = &key[digits..];
    if !matches!(suffix, "st" | "nd" | "rd" | "th") {
        return None;
    }

    if tokens.get(start + 1)?.key == "anniversary" && tokens.get(start + 2)?.key == "edition" {
        Some(3)
    } else {
        None
    }
}

fn find_edition(segment: &str) -> Option<String> {
    let display = clean_title_display(segment);
    if display.is_empty() {
        return None;
    }

    let tokens = word_tokens(&display);
    let mut matches = find_edition_matches(&display, &tokens);
    matches.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then_with(|| right.end.cmp(&left.end))
    });

    matches.into_iter().next().map(|matched| matched.text)
}

fn extract_trailing_edition(title: &str) -> Option<(String, String)> {
    let tokens = word_tokens(title);
    if tokens.is_empty() {
        return None;
    }

    let mut matches = find_edition_matches(title, &tokens)
        .into_iter()
        .filter(|matched| {
            title[matched.end..]
                .chars()
                .all(|character| character.is_whitespace() || matches!(character, ')' | ']' | '}'))
        })
        .collect::<Vec<_>>();

    matches.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then_with(|| right.end.cmp(&left.end))
    });

    for matched in matches {
        let remainder = title[..matched.start]
            .trim_end_matches(|character: char| {
                character.is_whitespace()
                    || matches!(
                        character,
                        '(' | '[' | '{' | '-' | '+' | ',' | ';' | ':' | '_' | '.'
                    )
            })
            .trim();
        let collapsed = collapse_whitespace(remainder);

        if collapsed.is_empty() || collapsed.eq_ignore_ascii_case("the") {
            continue;
        }

        return Some((collapsed, matched.text));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(input: &str) -> String {
        parse_movie_title(input)
            .expect("title should parse")
            .primary_title
    }

    fn year(input: &str) -> Option<i32> {
        parse_movie_title(input).expect("title should parse").year
    }

    fn edition(input: &str) -> Option<String> {
        parse_movie_title(input)
            .expect("title should parse")
            .edition
    }

    #[test]
    fn parses_common_release_titles() {
        assert_eq!(
            title("Kick.Ass.2.2013.German.DTS.DL.720p.BluRay.x264-Pate_"),
            "Kick Ass 2"
        );
        assert_eq!(
            year("Kick.Ass.2.2013.German.DTS.DL.720p.BluRay.x264-Pate_"),
            Some(2013)
        );
        assert_eq!(
            title("The.Good.German.2006.720p.BluRay.x264-RlsGrp"),
            "The Good German"
        );
        assert_eq!(
            year("The.Good.German.2006.720p.BluRay.x264-RlsGrp"),
            Some(2006)
        );
        assert_eq!(
            title("The.French.Movie.2013.720p.BluRay.x264 - ROUGH[PublicHD]"),
            "The French Movie"
        );
    }

    #[test]
    fn distinguishes_the_final_cut_title_from_an_edition() {
        let cases = [
            ("The.Final.Cut.2004.1080p.WEB.H264-GROUP", None),
            ("The Final Cut (2004) 1080p WEB H.264-GROUP", None),
            (
                "The.Final.Cut.2004.Final.Cut.1080p.WEB.H264-GROUP",
                Some("Final Cut"),
            ),
            (
                "The Final Cut (2004) Final Cut 1080p WEB H.264-GROUP",
                Some("Final Cut"),
            ),
        ];

        for (release, expected_edition) in cases {
            let parsed = parse_movie_title(release).expect("title should parse");
            assert_eq!(parsed.primary_title, "The Final Cut", "release: {release}");
            assert_eq!(
                parsed.edition.as_deref(),
                expected_edition,
                "release: {release}"
            );
            assert_eq!(parsed.year, Some(2004), "release: {release}");
        }
    }

    #[test]
    fn preserves_title_years_with_underscore_separators() {
        let cases = [
            (
                "Blade_Runner_2049_(2017)_1080p_BluRay",
                "Blade Runner 2049",
                2017,
            ),
            ("Wonder_Woman_1984_2020_1080p", "Wonder Woman 1984", 2020),
            ("Fear.Street.1994_(2021).1080p", "Fear Street 1994", 2021),
        ];

        for (release, expected_title, expected_year) in cases {
            let parsed = parse_movie_title(release).expect("title should parse");
            assert_eq!(parsed.primary_title, expected_title, "release: {release}");
            assert_eq!(parsed.year, Some(expected_year), "release: {release}");
        }
    }

    #[test]
    fn parses_editions_before_and_after_the_year() {
        assert_eq!(title("Fake Movie Final Cut 2016"), "Fake Movie");
        assert_eq!(
            edition("Fake Movie Final Cut 2016").as_deref(),
            Some("Final Cut")
        );
        assert_eq!(
            edition("Fake Movie 2016 Final Cut ").as_deref(),
            Some("Final Cut")
        );
        assert_eq!(
            edition("Movie Title 2012 Extended").as_deref(),
            Some("Extended")
        );
        assert_eq!(
            edition("Movie Title 2012 Extended Directors Cut Fan Edit").as_deref(),
            Some("Extended Directors Cut Fan Edit")
        );
        assert_eq!(
            edition("Movie Title 2012 Director's Cut").as_deref(),
            Some("Director's Cut")
        );
        assert_eq!(
            edition("Movie.Title.2012.(Special.Edition.Remastered).[Bluray-1080p].mkv").as_deref(),
            Some("Special Edition Remastered")
        );
        assert_eq!(
            edition("Movie Title 2012 50th Anniversary Edition.mkv").as_deref(),
            Some("50th Anniversary Edition")
        );
        assert_eq!(
            edition("Movie.1979.Redux.1080p.BluRay.DTS.x264-GROUP").as_deref(),
            Some("Redux")
        );
        assert_eq!(
            edition("Directors.Cut.German.2006.COMPLETE.PAL.DVDR-LoD"),
            None
        );
        assert_eq!(edition("Uncut.Movie.2019.720p.BluRay.x264-YOL0W"), None);
        assert_eq!(
            edition("The.Christmas.Edition.1941.720p.HDTV.x264-CRiMSON"),
            None
        );
    }

    #[test]
    fn keeps_numeric_movie_titles_and_parses_following_years() {
        let numeric = parse_movie_title("1917").expect("title should parse");
        assert_eq!(numeric.primary_title, "1917");
        assert_eq!(numeric.year, None);

        let with_year = parse_movie_title("1917.2019.1080p.BluRay");
        let parsed = with_year.expect("title should parse");
        assert_eq!(parsed.primary_title, "1917");
        assert_eq!(parsed.year, Some(2019));
    }

    #[test]
    fn ambiguous_words_do_not_stop_year_selection_without_metadata_context() {
        for release in [
            "Movie.2000.Proper.2019.1080p",
            "Movie.2000.Internal.2019.1080p",
        ] {
            let parsed = parse_movie_title(release).expect("title should parse");
            assert_eq!(parsed.year, Some(2019), "release: {release}");
        }
    }

    #[test]
    fn does_not_treat_title_word_web_as_release_metadata() {
        let parsed =
            parse_movie_title("Charlotte's.Web-2006.1080p.BluRay").expect("title should parse");
        assert_eq!(parsed.primary_title, "Charlotte's Web");
        assert_eq!(parsed.year, Some(2006));
    }

    #[test]
    fn ignores_numeric_release_group_after_dvd_and_webdl_metadata() {
        for release in ["Movie.2020.DVDR-2000", "Movie.2020.WEB-DL-2000"] {
            let parsed = parse_movie_title(release).expect("title should parse");
            assert_eq!(parsed.primary_title, "Movie", "release: {release}");
            assert_eq!(parsed.year, Some(2020), "release: {release}");
        }
    }

    #[test]
    fn selects_hyphen_delimited_release_year_after_title_number() {
        let parsed =
            parse_movie_title("Blade.Runner.2049-2017.1080p.BluRay").expect("title should parse");
        assert_eq!(parsed.primary_title, "Blade Runner 2049");
        assert_eq!(parsed.year, Some(2017));
    }

    #[test]
    fn ignores_numeric_release_group_tokens_after_quality_metadata() {
        let parsed = parse_movie_title("The.Final.Cut.2004.Final.Cut.1080p.WEB.H264-2000")
            .expect("title should parse");
        assert_eq!(parsed.primary_title, "The Final Cut");
        assert_eq!(parsed.year, Some(2004));
        assert_eq!(parsed.edition.as_deref(), Some("Final Cut"));

        let no_release_year =
            parse_movie_title("Movie.1080p.WEB.H264-2000").expect("title should parse");
        assert_eq!(no_release_year.year, None);
    }

    #[test]
    fn parses_spanish_from_spa_tags() {
        let cases = [
            "Movie Title (2019) [tmdb-572404] [m1080p BDrip] [x264] [AC3 2 0 Spa] [4,9 Mbps]",
            "Movie.Let.there.be.Titles.2021.1080p.SPA.Blu-ray.DTS-HD-franjhos",
            "Movie Title 2023 1080p WEB-DL DDP5.1 H.264 Spa-GROUP",
            "Movie Title 2005 BDRip 720p x264 AC3 English Latino URBiN4HD Eng Spa Subs",
        ];

        for release in cases {
            let languages = parse_languages(release);
            assert!(languages.contains(&Language::SPANISH), "release: {release}");
        }
    }

    #[test]
    fn keeps_full_name_spanish_latino_separate_from_spanish() {
        assert_eq!(
            parse_languages("Spanish (Latino)"),
            vec![Language::SPANISH_LATINO]
        );

        let both = parse_languages("Spanish (Latino) Spanish");
        assert!(both.contains(&Language::SPANISH));
        assert!(both.contains(&Language::SPANISH_LATINO));

        let separated = parse_languages("Movie.Title.2019.Spanish.(Latino)");
        assert!(separated.contains(&Language::SPANISH_LATINO));
        assert!(!separated.contains(&Language::SPANISH));
    }

    #[test]
    fn keeps_spanish_latino_first_and_separate_from_spanish() {
        let first_cases = [
            "Movie.Title.2019.720p_Eng-Spa(Latino)_MovieClubMx",
            "Movie.Title.1.WEB-DL.720p.Complete.Latino.YG",
            "Movie.Title.1080p.WEB.H264.Latino.YG",
            "Movie Title latino",
            "Movie Title (Temporada 11 Completa) Audio Dual Ingles/Latino 1920x1080",
            "Movie title 7x4 audio latino",
        ];

        for release in first_cases {
            let languages = parse_languages(release);
            assert_eq!(
                languages.first(),
                Some(&Language::SPANISH_LATINO),
                "release: {release}"
            );
        }

        let no_regular_spanish = [
            "Movie.Title.2019.720p_Eng-Spa(Latino)_MovieClubMx",
            "Movie.Title.2019.720p_Eng-Spa.Latino.MovieClubMx",
            "Movie.Title.2019.Spa.(Latino)",
            "Movie.Title.2019.[Spa][Latino]",
            "Movie.Title.2019.Spa_Latino",
        ];

        for release in no_regular_spanish {
            let languages = parse_languages(release);
            assert!(
                languages.contains(&Language::SPANISH_LATINO),
                "release: {release}"
            );
            assert!(
                !languages.contains(&Language::SPANISH),
                "release: {release}"
            );
        }
    }
}
