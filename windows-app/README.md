# rustScreenRecorder — Windows GUI

A small Tauri 2 window on top of the `rust_screen_recorder` library (the
same crate the CLI uses): Record Screen / Record Screen+Mic / Record Audio
/ List Devices / Stop, gated behind the same terms-acceptance marker file
the CLI's interactive mode uses.

## Building

```
cd windows-app/src-tauri
cargo tauri build --target x86_64-pc-windows-gnu
```

Cross-compiling from macOS only produces the raw `.exe` — NSIS installer
bundling isn't supported cross-compiling from macOS (`cargo tauri build`
without `--target` fails trying to bundle). Build the installer on a real
Windows machine instead if one is needed.

## Deploying the raw `.exe`

**`WebView2Loader.dll` must ship next to the `.exe`.** The `x86_64-pc-windows-gnu`
target dynamically links it instead of embedding it; `tauri-build` already
copies it into `target/x86_64-pc-windows-gnu/release/` alongside the binary
during the build above — just make sure both files travel together.
Without it, the window opens but freezes/errors as soon as a recording
command runs (anything that touches the webview's IPC beyond the initial
page load).
