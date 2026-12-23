# rustScreenRecorder

A fast, open-source, cross-platform screen recorder CLI written in Rust.
Runs on **macOS**, **Windows**, and **Linux**.

`rustScreenRecorder` is a lightweight orchestrator around [ffmpeg](https://ffmpeg.org):
it picks the right native OS capture backend for you (AVFoundation on
macOS, GDI on Windows, X11 on Linux) and lets ffmpeg's proven, highly
optimized encoders do the actual video work — so recording stays fast and
the binary stays small.

## Why a format flag?

The right output format depends on where the recording is going:

- **MP4** — sharing, uploading, default for everything
- **MKV** — long or resumable-feeling recordings
- **WebM** — smaller files for the web
- **GIF** — short, looping, inline clips (no audio)

Pass `--format`, or just name the output file with the right extension —
`rustScreenRecorder` infers the format from wherever you're saving the recording to.

```bash
rustScreenRecorder record -o demo.mp4          # format inferred: mp4
rustScreenRecorder record -o clip.gif --fps 12 # format inferred: gif
rustScreenRecorder record -o out.mkv --format webm   # error: extension/format mismatch, caught early
```

## Install

Requires [ffmpeg](https://ffmpeg.org) on `PATH`:

| OS      | Install                                   |
|---------|--------------------------------------------|
| macOS   | `brew install ffmpeg`                      |
| Windows | `winget install ffmpeg` or `choco install ffmpeg` |
| Linux   | `sudo apt install ffmpeg` (or your distro's package manager) |

Then build the recorder itself:

```bash
cargo build --release
# binary at target/release/rustScreenRecorder
```

## Usage

```bash
rustScreenRecorder check              # confirm ffmpeg is found, print its version
rustScreenRecorder formats            # list supported output formats
rustScreenRecorder devices            # list capture devices ffmpeg can see
rustScreenRecorder record [OPTIONS]   # start a screen recording
rustScreenRecorder audio [OPTIONS]    # record ambient/microphone audio only, no video
```

### `audio` options

| Flag | Description |
|------|-------------|
| `-o, --output <PATH>` | Output file. Defaults to a timestamped `.m4a` file in the current directory. |
| `-d, --duration <SECONDS>` | Stop automatically after N seconds. Omit to record until Ctrl+C. |
| `--device <DEVICE>` | Audio input: macOS avfoundation index (defaults to 0), Windows DirectShow device name (required), or a PulseAudio source name on Linux. See `rustScreenRecorder devices`. |
| `-y, --overwrite` | Overwrite the output file if it exists. |
| `--agent` | Mark the recording as started by an AI agent, not a human — changes the start/finish desktop notification's wording accordingly (see `TERMS.md` section 5). |

### `record` options

| Flag | Description |
|------|-------------|
| `-o, --output <PATH>` | Output file. Defaults to a timestamped file in the current directory. |
| `-f, --format <mp4\|mkv\|webm\|gif>` | Explicit format; overrides the extension inference. |
| `--fps <N>` | Frame rate. Defaults to 30 (video) or 15 (GIF). |
| `-d, --duration <SECONDS>` | Stop automatically after N seconds. Omit to record until Ctrl+C. |
| `--display <INDEX>` | macOS only: which display to capture (see `rustScreenRecorder devices`). |
| `--region <WxH+X+Y>` | Crop to a region of the desktop, e.g. `1280x720+0+0`. |
| `--audio <DEVICE>` | Record audio from this input (platform-specific; see `rustScreenRecorder devices`). |
| `--no-cursor` | Hide the mouse cursor (not supported on macOS). |
| `-y, --overwrite` | Overwrite the output file if it exists. |
| `--agent` | Mark the recording as started by an AI agent, not a human — changes the start/finish desktop notification's wording accordingly (see `TERMS.md` section 5). |

Stop a running recording with **Ctrl+C** — `rustScreenRecorder` asks ffmpeg to
finish the file cleanly rather than killing it, so the output isn't
corrupted.

### Examples

```bash
# Record the primary display to an MP4 until you press Ctrl+C
rustScreenRecorder record -o demo.mp4

# A 10-second GIF of the top-left corner of the screen
rustScreenRecorder record -o clip.gif -d 10 --region 800x600+0+0

# Record with audio (device name/index is platform-specific; see `devices`)
rustScreenRecorder record -o talk.mp4 --audio "MacBook Pro Microphone"
```

## Platform notes

- **macOS**: displays are indexed by AVFoundation (`rustScreenRecorder devices` lists
  them); `--region` crops after capture since AVFoundation captures a whole
  display.
- **Windows**: captures the full virtual desktop by default; use `--region`
  to crop to one monitor (find its offset/resolution in Display Settings).
- **Linux**: captures via X11 (`DISPLAY`, default `:0.0`). On native Wayland
  compositors, X11 capture may not see the screen — an XWayland fallback or
  a pipewire-enabled ffmpeg build is needed there. Use `xrandr --listmonitors`
  to find a monitor's geometry for `--region`.

## Development

```bash
cargo test     # unit tests for format inference, CLI parsing, filter graphs
cargo build --release
```

## License

Apache License, Version 2.0 — see [LICENSE](LICENSE). Usage/acceptance terms
(recording consent, privacy, data-protection law such as GDPR/KVKK, no
warranty): see [TERMS.md](TERMS.md).
