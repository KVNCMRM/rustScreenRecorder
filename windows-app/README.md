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

**`ffmpeg.exe` is not bundled.** Like the CLI, this app shells out to
`ffmpeg` on `PATH` at runtime — install it first (see the main docs site's
Windows instructions) or the Record buttons will fail.

## Microsoft Store packaging

Tauri 2 does not produce an MSIX package. Per the official guide
(v2.tauri.app/distribute/microsoft-store/), the Store instead accepts a
plain Win32 EXE/MSI installer, submitted in Partner Center as an
"EXE or MSI app" product — this is unpackaged/unsandboxed, so `ffmpeg`
spawned as a subprocess works the same as everywhere else; there is no
macOS-style App Container restriction to work around here.

Build the Store variant on a real Windows machine (cross-compiling from
macOS can't produce the NSIS installer):

```
cd windows-app/src-tauri
cargo tauri build --no-bundle
cargo tauri bundle --config tauri.microsoftstore.conf.json
```

No Windows machine handy? Run the **Windows Store Build** GitHub Actions
workflow (`.github/workflows/windows-store-build.yml`, manual
`workflow_dispatch` trigger) — it builds both the standard NSIS installer
and the Store variant on a `windows-latest` runner and uploads them as
downloadable workflow artifacts.

`tauri.microsoftstore.conf.json` overrides `webviewInstallMode` to
`offlineInstaller` so the Store install doesn't depend on a network
fetch of WebView2 at install time — required by the Store, since it
must install silently (NSIS `-setup.exe /S`) with no further prompts.

Before submitting: reserve the app name in Partner Center (requires an
enrolled Microsoft Partner Center developer account), then link the
built installer there — the Store does not host the binary itself.
