use std::path::Path;

/// Output container/codec combinations the recorder supports.
///
/// The format can be chosen explicitly (`--format`) or inferred from the
/// output file's extension, so the right encoder is picked for wherever
/// the recording is being saved to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum OutputFormat {
    Mp4,
    Mkv,
    Webm,
    Gif,
}

impl OutputFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "mp4" | "m4v" => Some(Self::Mp4),
            "mkv" => Some(Self::Mkv),
            "webm" => Some(Self::Webm),
            "gif" => Some(Self::Gif),
            _ => None,
        }
    }

    /// Infer the format from an output path's extension, if it has one.
    pub fn from_path(path: &Path) -> Option<Self> {
        path.extension()
            .and_then(|e| e.to_str())
            .and_then(Self::from_extension)
    }

    pub fn extension(&self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Gif => "gif",
        }
    }

    pub fn default_fps(&self) -> u32 {
        match self {
            Self::Gif => 15,
            _ => 30,
        }
    }

    /// Whether this format can carry an audio track at all.
    pub fn supports_audio(&self) -> bool {
        !matches!(self, Self::Gif)
    }

    pub fn video_codec_args(&self) -> Vec<&'static str> {
        match self {
            Self::Mp4 => vec![
                "-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p",
                "-movflags", "+faststart",
            ],
            Self::Mkv => vec!["-c:v", "libx264", "-preset", "veryfast", "-pix_fmt", "yuv420p"],
            Self::Webm => vec!["-c:v", "libvpx-vp9", "-b:v", "0", "-crf", "32", "-pix_fmt", "yuv420p"],
            // Codec args for gif live in the -vf palette filter graph instead.
            Self::Gif => vec![],
        }
    }

    pub fn audio_codec_args(&self) -> Vec<&'static str> {
        match self {
            Self::Mp4 | Self::Mkv => vec!["-c:a", "aac", "-b:a", "160k"],
            Self::Webm => vec!["-c:a", "libopus"],
            Self::Gif => vec![],
        }
    }

    pub fn all() -> &'static [OutputFormat] {
        &[Self::Mp4, Self::Mkv, Self::Webm, Self::Gif]
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Mp4 => "H.264 in MP4 - best default, widest playback support",
            Self::Mkv => "H.264 in Matroska - good for long/segmented recordings",
            Self::Webm => "VP9 in WebM - smaller files, web-native, no AAC audio",
            Self::Gif => "Looping GIF - no audio, short clips only, larger files at high fps",
        }
    }
}

impl std::fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.extension())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn infers_format_from_known_extensions() {
        assert_eq!(OutputFormat::from_extension("MP4"), Some(OutputFormat::Mp4));
        assert_eq!(OutputFormat::from_extension("mkv"), Some(OutputFormat::Mkv));
        assert_eq!(OutputFormat::from_extension("webm"), Some(OutputFormat::Webm));
        assert_eq!(OutputFormat::from_extension("gif"), Some(OutputFormat::Gif));
        assert_eq!(OutputFormat::from_extension("avi"), None);
    }

    #[test]
    fn infers_format_from_path() {
        let p = PathBuf::from("/tmp/clip.webm");
        assert_eq!(OutputFormat::from_path(&p), Some(OutputFormat::Webm));

        let p = PathBuf::from("/tmp/no_extension");
        assert_eq!(OutputFormat::from_path(&p), None);
    }

    #[test]
    fn gif_never_claims_audio_support() {
        assert!(!OutputFormat::Gif.supports_audio());
        assert!(OutputFormat::Mp4.supports_audio());
    }
}
