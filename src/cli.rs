use std::path::PathBuf;

use clap::{Parser, Subcommand};

use crate::format::OutputFormat;

#[derive(Parser)]
#[command(
    name = "rustScreenRecorder",
    version,
    about = "Fast, open-source, cross-platform screen recorder (macOS, Windows, Linux)"
)]
pub struct Cli {
    /// `None` when run with no subcommand (e.g. double-clicked on Windows);
    /// the caller falls back to the interactive menu in that case.
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand)]
pub enum Command {
    /// Record the screen to a video (or GIF) file.
    Record(RecordArgs),
    /// Record ambient/microphone audio only, with no video.
    Audio(AudioArgs),
    /// List capture devices (displays / audio inputs) ffmpeg can see on this machine.
    Devices,
    /// List supported output formats and their defaults.
    Formats,
    /// Verify ffmpeg is installed and show its version.
    Check,
}

#[derive(Parser, Debug)]
pub struct RecordArgs {
    /// Where to save the recording. The format is inferred from the
    /// extension unless --format overrides it. Defaults to a timestamped
    /// file in the current directory.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Output format; overrides whatever --output's extension implies.
    /// Pick this based on where the recording is headed (e.g. mp4 for
    /// sharing, webm for the web, gif for a short inline clip).
    #[arg(short, long, value_enum)]
    pub format: Option<OutputFormat>,

    /// Frames per second. Defaults to 30 for video, 15 for GIF.
    #[arg(long)]
    pub fps: Option<u32>,

    /// Stop automatically after this many seconds. Omit to record until Ctrl+C.
    #[arg(short, long)]
    pub duration: Option<u32>,

    /// macOS only: index of the display to capture (see `rustScreenRecorder devices`).
    /// Omit to auto-detect the first "Capture screen" device — avfoundation's
    /// own index 0 is usually a camera, not a screen, and the right index
    /// varies by machine (other cameras/virtual devices shift it).
    #[arg(long)]
    pub display: Option<u32>,

    /// Crop to a region of the captured desktop: WIDTHxHEIGHT+X+Y (e.g. 1280x720+0+0).
    #[arg(long, value_parser = parse_region)]
    pub region: Option<Region>,

    /// Record audio from this input device. Platform-specific:
    /// macOS avfoundation audio index, Windows DirectShow device name,
    /// or a PulseAudio source name on Linux. See `rustScreenRecorder devices`.
    #[arg(long)]
    pub audio: Option<String>,

    /// Hide the mouse cursor in the recording (not supported on macOS).
    #[arg(long)]
    pub no_cursor: bool,

    /// Overwrite the output file if it already exists.
    #[arg(short = 'y', long)]
    pub overwrite: bool,

    /// Mark this recording as started by an AI agent rather than a human
    /// operator, so the desktop notification shown at start/finish says so
    /// (see TERMS.md section 5 on use by AI agents).
    #[arg(long)]
    pub agent: bool,
}

#[derive(Parser, Debug)]
pub struct AudioArgs {
    /// Where to save the recording. Defaults to a timestamped .m4a file in
    /// the current directory.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Stop automatically after this many seconds. Omit to record until Ctrl+C.
    #[arg(short, long)]
    pub duration: Option<u32>,

    /// Audio input device: macOS avfoundation audio index (defaults to 0),
    /// Windows DirectShow device name, or a PulseAudio source name on
    /// Linux. See `rustScreenRecorder devices`.
    #[arg(long)]
    pub device: Option<String>,

    /// Overwrite the output file if it already exists.
    #[arg(short = 'y', long)]
    pub overwrite: bool,

    /// Mark this recording as started by an AI agent rather than a human
    /// operator, so the desktop notification shown at start/finish says so
    /// (see TERMS.md section 5 on use by AI agents).
    #[arg(long)]
    pub agent: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub w: u32,
    pub h: u32,
    pub x: u32,
    pub y: u32,
}

fn parse_region(s: &str) -> Result<Region, String> {
    // Format: WIDTHxHEIGHT+X+Y
    let (size, offset) = s
        .split_once('+')
        .ok_or_else(|| format!("expected WIDTHxHEIGHT+X+Y, got `{s}`"))?;
    let (w, h) = size
        .split_once('x')
        .ok_or_else(|| format!("expected WIDTHxHEIGHT+X+Y, got `{s}`"))?;
    let (x, y) = offset
        .split_once('+')
        .ok_or_else(|| format!("expected WIDTHxHEIGHT+X+Y, got `{s}`"))?;

    let parse = |v: &str, label: &str| {
        v.parse::<u32>()
            .map_err(|_| format!("invalid {label} `{v}` in region `{s}`"))
    };

    Ok(Region {
        w: parse(w, "width")?,
        h: parse(h, "height")?,
        x: parse(x, "x offset")?,
        y: parse(y, "y offset")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_region() {
        let r = parse_region("1280x720+0+0").unwrap();
        assert_eq!((r.w, r.h, r.x, r.y), (1280, 720, 0, 0));

        let r = parse_region("640x480+100+50").unwrap();
        assert_eq!((r.w, r.h, r.x, r.y), (640, 480, 100, 50));
    }

    #[test]
    fn rejects_malformed_region() {
        assert!(parse_region("1280x720").is_err());
        assert!(parse_region("abcx720+0+0").is_err());
        assert!(parse_region("1280x720+0").is_err());
    }
}
