use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};

use crate::cli::{AudioArgs, RecordArgs, Region};
use crate::format::OutputFormat;

/// Fully resolved recording configuration (CLI defaults applied).
pub struct RecordConfig {
    pub output: std::path::PathBuf,
    pub format: OutputFormat,
    pub fps: u32,
    pub duration: Option<u32>,
    pub display: u32,
    pub region: Option<Region>,
    pub audio_device: Option<String>,
    pub show_cursor: bool,
    pub by_agent: bool,
}

impl RecordConfig {
    pub fn from_args(args: &RecordArgs) -> Result<Self> {
        let output = args
            .output
            .clone()
            .unwrap_or_else(|| default_output_path(args.format));

        // The format is chosen explicitly, or inferred from wherever the
        // recording is being saved to (the output path's extension).
        let format = args
            .format
            .or_else(|| OutputFormat::from_path(&output))
            .unwrap_or(OutputFormat::Mp4);

        if !output.extension().map(|e| e == format.extension()).unwrap_or(false) {
            bail!(
                "output path `{}` doesn't match the {} format (expected a .{} extension); \
                 pass --format to override or change the extension",
                output.display(),
                format,
                format.extension()
            );
        }

        if output.exists() && !args.overwrite {
            bail!(
                "`{}` already exists; pass -y/--overwrite to replace it",
                output.display()
            );
        }

        if args.audio.is_some() && !format.supports_audio() {
            bail!("the {format} format has no audio track; drop --audio or pick another format");
        }

        let display = args.display.unwrap_or_else(|| {
            if std::env::consts::OS == "macos" {
                detect_macos_screen_display()
            } else {
                0 // unused on this platform's capture input
            }
        });

        Ok(Self {
            output,
            format,
            fps: args.fps.unwrap_or(format.default_fps()),
            duration: args.duration,
            display,
            region: args.region,
            audio_device: args.audio.clone(),
            show_cursor: !args.no_cursor,
            by_agent: args.agent,
        })
    }
}

/// avfoundation numbers cameras and screens together in one list (see
/// `rustScreenRecorder devices`), so index 0 is usually a camera, not a
/// screen, and the right index shifts with however many cameras/virtual
/// devices are present. Find the first entry actually labeled "Capture
/// screen" instead of assuming a fixed index.
fn detect_macos_screen_display() -> u32 {
    let output = Command::new("ffmpeg")
        .args(["-f", "avfoundation", "-list_devices", "true", "-i", ""])
        .output();

    let stderr = match &output {
        Ok(o) => String::from_utf8_lossy(&o.stderr),
        Err(_) => {
            eprintln!(
                "warning: couldn't probe avfoundation devices to find the screen; \
                 defaulting to display index 0. Pass --display N explicitly \
                 (see `rustScreenRecorder devices`) if that's wrong."
            );
            return 0;
        }
    };

    for line in stderr.lines() {
        if line.contains("Capture screen") {
            if let Some(index) = last_bracketed_number(line) {
                return index;
            }
        }
    }

    eprintln!(
        "warning: no \"Capture screen\" device found in avfoundation's device list; \
         defaulting to display index 0, which may be a camera. Run \
         `rustScreenRecorder devices` and pass --display N to pick explicitly."
    );
    0
}

/// Extracts the device index from an avfoundation device-list line, e.g.
/// `[AVFoundation indev @ 0x...] [2] Capture screen 0` -> `2`. Takes the
/// last `[...]` group that parses as a plain number, since the leading
/// `[AVFoundation indev @ 0x...]` group never does.
fn last_bracketed_number(line: &str) -> Option<u32> {
    let mut result = None;
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find(']') else {
            break;
        };
        if let Ok(n) = after_open[..close].trim().parse::<u32>() {
            result = Some(n);
        }
        rest = &after_open[close + 1..];
    }
    result
}

fn default_output_path(format: Option<OutputFormat>) -> std::path::PathBuf {
    let ext = format.unwrap_or(OutputFormat::Mp4).extension();
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    std::path::PathBuf::from(format!("recording-{secs}.{ext}"))
}

/// Fully resolved audio-only recording configuration (no video).
pub struct AudioConfig {
    pub output: std::path::PathBuf,
    pub device: String,
    pub duration: Option<u32>,
    pub by_agent: bool,
}

impl AudioConfig {
    pub fn from_args(args: &AudioArgs) -> Result<Self> {
        let output = args.output.clone().unwrap_or_else(default_audio_output_path);

        if output.exists() && !args.overwrite {
            bail!(
                "`{}` already exists; pass -y/--overwrite to replace it",
                output.display()
            );
        }

        let device = match std::env::consts::OS {
            "windows" => args.device.clone().ok_or_else(|| {
                anyhow::anyhow!(
                    "--device is required on Windows; see `rustScreenRecorder devices` \
                     for DirectShow audio device names"
                )
            })?,
            "macos" => args.device.clone().unwrap_or_else(|| "0".to_string()),
            _ => args.device.clone().unwrap_or_else(|| "default".to_string()),
        };

        Ok(Self {
            output,
            device,
            duration: args.duration,
            by_agent: args.agent,
        })
    }
}

fn default_audio_output_path() -> std::path::PathBuf {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    std::path::PathBuf::from(format!("audio-{secs}.m4a"))
}

/// Run `ffmpeg -version` and return its first line, or a clear install hint.
pub fn check_ffmpeg() -> Result<String> {
    let output = Command::new("ffmpeg").arg("-version").output();
    match output {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout);
            Ok(text.lines().next().unwrap_or("ffmpeg").to_string())
        }
        _ => bail!(
            "ffmpeg wasn't found on PATH.\n{}",
            install_hint()
        ),
    }
}

fn install_hint() -> &'static str {
    match std::env::consts::OS {
        "macos" => "Install it with: brew install ffmpeg",
        "windows" => "Install it with: winget install ffmpeg  (or: choco install ffmpeg)",
        _ => "Install it with your package manager, e.g.: sudo apt install ffmpeg",
    }
}

/// Build the `ffmpeg` command for this recording, including the
/// platform-specific capture input(s).
pub fn build_command(cfg: &RecordConfig) -> Result<Command> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-hide_banner").arg("-loglevel").arg("warning");
    cmd.arg("-y"); // existence was already checked in RecordConfig::from_args

    let has_audio = add_capture_inputs(&mut cmd, cfg)?;

    if let Some(secs) = cfg.duration {
        cmd.arg("-t").arg(secs.to_string());
    }

    if let Some(vf) = video_filter(cfg) {
        cmd.arg("-vf").arg(vf);
    }

    for a in cfg.format.video_codec_args() {
        cmd.arg(a);
    }

    if has_audio {
        for a in cfg.format.audio_codec_args() {
            cmd.arg(a);
        }
    } else {
        cmd.arg("-an");
    }

    cmd.arg(&cfg.output);
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::null());
    // Piped, not inherited: a console-less GUI front-end has no console
    // handle to inherit, which hangs the child; `recorder::run_process`
    // drains this pipe itself instead.
    cmd.stderr(Stdio::piped());
    suppress_console_window(&mut cmd);

    Ok(cmd)
}

/// Build the `ffmpeg` command for an audio-only recording (no video).
pub fn build_audio_command(cfg: &AudioConfig) -> Result<Command> {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-hide_banner").arg("-loglevel").arg("warning");
    cmd.arg("-y");

    match std::env::consts::OS {
        "macos" => {
            cmd.arg("-f").arg("avfoundation");
            cmd.arg("-i").arg(format!(":{}", cfg.device));
        }
        "windows" => {
            cmd.arg("-f").arg("dshow");
            cmd.arg("-i").arg(format!("audio={}", cfg.device));
        }
        _ => {
            cmd.arg("-f").arg("pulse");
            cmd.arg("-i").arg(&cfg.device);
        }
    }

    if let Some(secs) = cfg.duration {
        cmd.arg("-t").arg(secs.to_string());
    }

    cmd.arg("-c:a").arg("aac").arg("-b:a").arg("192k");
    cmd.arg(&cfg.output);
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::null());
    cmd.stderr(Stdio::piped());
    suppress_console_window(&mut cmd);

    Ok(cmd)
}

/// On Windows, ffmpeg.exe is a console-subsystem binary: spawned from a
/// console-less GUI process, Windows would otherwise allocate it a brand
/// new (visible, black) console window, which then sits on top of
/// whatever gdigrab is capturing and ends up baked into the recording.
/// CREATE_NO_WINDOW suppresses that. A no-op on other platforms.
#[cfg(windows)]
fn suppress_console_window(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    cmd.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn suppress_console_window(_cmd: &mut Command) {}

/// Add the OS-specific capture input(s) to `cmd`. Returns whether an audio
/// input was attached (so the caller knows whether to map/encode audio).
fn add_capture_inputs(cmd: &mut Command, cfg: &RecordConfig) -> Result<bool> {
    let draw_mouse = if cfg.show_cursor { "1" } else { "0" };

    match std::env::consts::OS {
        "macos" => {
            let audio = cfg.audio_device.as_deref().unwrap_or("none");
            cmd.arg("-f").arg("avfoundation");
            cmd.arg("-framerate").arg(cfg.fps.to_string());
            cmd.arg("-capture_cursor").arg(if cfg.show_cursor { "1" } else { "0" });
            cmd.arg("-i").arg(format!("{}:{}", cfg.display, audio));
            Ok(cfg.audio_device.is_some())
        }
        "windows" => {
            cmd.arg("-f").arg("gdigrab");
            cmd.arg("-framerate").arg(cfg.fps.to_string());
            cmd.arg("-draw_mouse").arg(draw_mouse);
            cmd.arg("-i").arg("desktop");

            if let Some(device) = &cfg.audio_device {
                cmd.arg("-f").arg("dshow");
                cmd.arg("-i").arg(format!("audio={device}"));
                cmd.arg("-map").arg("0:v").arg("-map").arg("1:a");
            }
            Ok(cfg.audio_device.is_some())
        }
        _ => {
            // Linux. XWayland lets x11grab work on many Wayland sessions,
            // but native Wayland compositors generally need a PipeWire
            // input instead; we can't probe that portably here, so we
            // warn and still try x11grab as the proven, widely-supported
            // default.
            if std::env::var_os("WAYLAND_DISPLAY").is_some() {
                eprintln!(
                    "warning: Wayland session detected; x11grab may not capture this \
                     compositor. If recording comes out blank, try an XWayland fallback \
                     or a build of ffmpeg with -f pipewire support."
                );
            }

            let display = std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string());
            cmd.arg("-f").arg("x11grab");
            cmd.arg("-framerate").arg(cfg.fps.to_string());
            cmd.arg("-draw_mouse").arg(draw_mouse);
            cmd.arg("-i").arg(display);

            if let Some(device) = &cfg.audio_device {
                cmd.arg("-f").arg("pulse");
                cmd.arg("-i").arg(device);
                cmd.arg("-map").arg("0:v").arg("-map").arg("1:a");
            }
            Ok(cfg.audio_device.is_some())
        }
    }
}

/// The `-vf` filter graph for this recording: an optional crop, followed by
/// the GIF palette pipeline when the output format is GIF.
fn video_filter(cfg: &RecordConfig) -> Option<String> {
    let crop = cfg
        .region
        .map(|r| format!("crop={}:{}:{}:{}", r.w, r.h, r.x, r.y));

    match cfg.format {
        OutputFormat::Gif => {
            let mut chain = Vec::new();
            if let Some(c) = &crop {
                chain.push(c.clone());
            }
            chain.push(format!("fps={}", cfg.fps));
            chain.push("split[s0][s1]".to_string());
            let head = chain.join(",");
            Some(format!(
                "{head};[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer"
            ))
        }
        _ => crop,
    }
}

/// Best-effort device listing for `rustScreenRecorder devices`, delegated to
/// ffmpeg's own device-enumeration input formats where one exists.
pub fn list_devices() -> Result<()> {
    print!("{}", list_devices_text()?);
    Ok(())
}

/// Same device listing as [`list_devices`], but returned as text instead of
/// printed — for front-ends (the Windows GUI) that show it in their own UI
/// rather than a terminal.
pub fn list_devices_text() -> Result<String> {
    match std::env::consts::OS {
        "macos" => run_and_capture_stderr(
            "avfoundation",
            &["-f", "avfoundation", "-list_devices", "true", "-i", ""],
        ),
        "windows" => run_and_capture_stderr(
            "dshow",
            &["-f", "dshow", "-list_devices", "true", "-i", "dummy"],
        ),
        _ => Ok(format!(
            "Linux doesn't enumerate screen-capture devices through ffmpeg:\n\
             - Video: the whole X11 display is captured by default (DISPLAY={}).\n  \
               Use `xrandr --listmonitors` to find a specific monitor's geometry,\n  \
               then pass --region WIDTHxHEIGHT+X+Y to crop to it.\n\
             - Audio: list PulseAudio sources with `pactl list short sources`\n  \
               and pass the source name to --audio.\n",
            std::env::var("DISPLAY").unwrap_or_else(|_| ":0.0".to_string())
        )),
    }
}

fn run_and_capture_stderr(label: &str, args: &[&str]) -> Result<String> {
    let output = Command::new("ffmpeg")
        .args(args)
        .output()
        .with_context(|| format!("failed to run ffmpeg for {label} device listing"))?;
    // These ffmpeg "list_devices" probes always exit non-zero (no real
    // input was opened); the device list itself is on stderr.
    Ok(String::from_utf8_lossy(&output.stderr).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn default_output_path_uses_format_extension() {
        let p = default_output_path(Some(OutputFormat::Webm));
        assert_eq!(p.extension().unwrap(), "webm");
    }

    #[test]
    fn default_audio_output_path_uses_m4a_extension() {
        let p = default_audio_output_path();
        assert_eq!(p.extension().unwrap(), "m4a");
    }

    #[test]
    fn video_filter_adds_crop_and_palette_for_gif() {
        let cfg = RecordConfig {
            output: Path::new("out.gif").to_path_buf(),
            format: OutputFormat::Gif,
            fps: 15,
            duration: None,
            display: 0,
            region: Some(Region { w: 100, h: 50, x: 1, y: 2 }),
            audio_device: None,
            show_cursor: true,
            by_agent: false,
        };
        let vf = video_filter(&cfg).unwrap();
        assert!(vf.starts_with("crop=100:50:1:2,fps=15,split"));
        assert!(vf.contains("paletteuse"));
    }

    #[test]
    fn video_filter_is_plain_crop_for_video_formats() {
        let cfg = RecordConfig {
            output: Path::new("out.mp4").to_path_buf(),
            format: OutputFormat::Mp4,
            fps: 30,
            duration: None,
            display: 0,
            region: Some(Region { w: 10, h: 20, x: 0, y: 0 }),
            audio_device: None,
            show_cursor: true,
            by_agent: false,
        };
        assert_eq!(video_filter(&cfg).unwrap(), "crop=10:20:0:0");
    }

    #[test]
    fn video_filter_is_none_without_region_for_non_gif() {
        let cfg = RecordConfig {
            output: Path::new("out.mp4").to_path_buf(),
            format: OutputFormat::Mp4,
            fps: 30,
            duration: None,
            display: 0,
            region: None,
            audio_device: None,
            show_cursor: true,
            by_agent: false,
        };
        assert!(video_filter(&cfg).is_none());
    }

    #[test]
    fn last_bracketed_number_finds_the_device_index_not_the_pointer() {
        let line = "[AVFoundation indev @ 0x7990c0c140] [2] Capture screen 0";
        assert_eq!(last_bracketed_number(line), Some(2));
    }

    #[test]
    fn last_bracketed_number_is_none_without_a_numeric_bracket() {
        let line = "[AVFoundation indev @ 0x7990c0c140] AVFoundation video devices:";
        assert_eq!(last_bracketed_number(line), None);
    }
}
