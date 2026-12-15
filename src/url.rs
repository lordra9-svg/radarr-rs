//! URL path resolution for provider and indexer base paths.

/// Resolve `relative` against `base` and remove `.` and `..` segments.
///
/// `base` is treated as a file path: its last segment is dropped unless it
/// ends with `/`. Absolute `relative` paths replace the base path. The result
/// never climbs above the root of an absolute path.
pub fn join_path(base: &str, relative: &str) -> String {
    if relative.starts_with('/') {
        return remove_dot_segments(relative);
    }

    if base.is_empty() {
        return remove_dot_segments(relative);
    }

    let directory = match base.rfind('/') {
        Some(index) if base.ends_with('/') => &base[..index + 1],
        Some(index) => &base[..index + 1],
        None => "",
    };

    remove_dot_segments(&format!("{directory}{relative}"))
}

fn remove_dot_segments(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();

    for segment in path.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if segments.last().is_some_and(|last| *last != "..") {
                    segments.pop();
                } else if !absolute {
                    segments.push("..");
                }
            }
            value => segments.push(value),
        }
    }

    let joined = segments.join("/");

    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() && path == "." {
        String::new()
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_dot_segments() {
        assert_eq!(join_path("", "./relative"), "relative");
        assert_eq!(join_path("/", "./relative"), "/relative");
        assert_eq!(join_path("/base", "./relative"), "/relative");
        assert_eq!(join_path("/base/sub", "./relative"), "/base/relative");
        assert_eq!(join_path("/base/sub/", "./relative"), "/base/sub/relative");
        assert_eq!(join_path("base/sub", "./relative"), "base/relative");
        assert_eq!(join_path("base/sub/", "./relative"), "base/sub/relative");
    }

    #[test]
    fn resolves_parent_segments() {
        assert_eq!(join_path("/base/sub", "../relative"), "/relative");
        assert_eq!(join_path("/base/sub/", "../relative"), "/base/relative");
        assert_eq!(join_path("/", "../relative"), "/relative");
    }

    #[test]
    fn keeps_absolute_paths_absolute() {
        assert_eq!(join_path("/base", "/other/./path"), "/other/path");
        assert_eq!(join_path("base", "/other/../path"), "/path");
    }
}
