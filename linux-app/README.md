# pyphi Screen Recorder — Linux GUI

A Tauri desktop GUI for the `rustScreenRecorder` CLI, for Linux.

## Building

GTK/WebKitGTK cannot be cross-compiled from macOS, so this is built natively
inside a Linux container:

```bash
docker run --rm \
  -v "$PWD/..":/work \
  -v cargo-registry-cache:/usr/local/cargo/registry \
  -w /work/linux-app/src-tauri \
  rust:bookworm \
  bash -c '
    apt-get update -qq && apt-get install -y -qq --no-install-recommends \
      libwebkit2gtk-4.1-dev build-essential curl wget file \
      libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev \
      pkg-config libgtk-3-dev
    cargo install tauri-cli --version "^2" --locked
    cargo tauri build --no-bundle
  '
```

The binary lands at `src-tauri/target/release/rust-screen-recorder-gui`.

## Running

The binary is dynamically linked against the system's GTK3 and WebKitGTK
(`libwebkit2gtk-4.1`), same as any Tauri app — these are not bundled into
the executable. Install the runtime packages on the target machine first:

```bash
# Debian/Ubuntu
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0

# Fedora
sudo dnf install webkit2gtk4.1 gtk3
```

Screen/audio capture uses `x11grab` + `pulse` under the hood (see
`src/ffmpeg.rs`); on Wayland sessions XWayland is required for `x11grab`.
