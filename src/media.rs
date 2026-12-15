//! Media-file classification used by the import pipeline.

/// The video container families Radarr distinguishes when importing a movie file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoFormat {
    Mkv,
    Mp4,
    Avi,
}

/// Return the video format for a file extension.
///
/// The extension is matched case-insensitively and may be supplied with or
/// without the leading dot.
pub fn video_format(extension: &str) -> Option<VideoFormat> {
    let extension = extension.trim_start_matches('.').to_ascii_lowercase();

    match extension.as_str() {
        "mkv" | "mka" | "m2ts" | "ts" => Some(VideoFormat::Mkv),
        "mp4" | "m4v" | "mov" | "3gp" => Some(VideoFormat::Mp4),
        "avi" | "wmv" | "divx" | "xvid" => Some(VideoFormat::Avi),
        _ => None,
    }
}

/// Whether the extension belongs to a supported video file.
pub fn is_video_extension(extension: &str) -> bool {
    video_format(extension).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_movie_containers() {
        assert_eq!(video_format(".mkv"), Some(VideoFormat::Mkv));
        assert_eq!(video_format("MP4"), Some(VideoFormat::Mp4));
        assert_eq!(video_format(".avi"), Some(VideoFormat::Avi));
        assert_eq!(video_format("m2ts"), Some(VideoFormat::Mkv));
    }

    #[test]
    fn rejects_audio_and_unknown_extensions() {
        assert_eq!(video_format(".mp3"), None);
        assert_eq!(video_format(""), None);
        assert!(!is_video_extension("epub"));
    }
}
