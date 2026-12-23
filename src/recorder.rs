use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Once, OnceLock};
use std::time::Duration;

use anyhow::{bail, Result};

use crate::ffmpeg::{self, AudioConfig, RecordConfig};

static CTRLC_INIT: Once = Once::new();
static CURRENT_STOP_FLAG: OnceLock<Mutex<Arc<AtomicBool>>> = OnceLock::new();

/// The flag the OS-level Ctrl+C handler currently signals. A fresh
/// `AtomicBool` is swapped in for each recording (see `run_process`), so
/// the handler itself only needs to be registered once per process —
/// `ctrlc::set_handler` errors if called a second time, which the
/// interactive menu's multi-recording loop would otherwise hit.
fn current_stop_flag() -> &'static Mutex<Arc<AtomicBool>> {
    CURRENT_STOP_FLAG.get_or_init(|| Mutex::new(Arc::new(AtomicBool::new(false))))
}

/// Stop the recording currently in progress, if any — the GUI's "Stop"
/// button calls this directly rather than relying on an OS Ctrl+C signal.
/// A no-op if nothing is recording yet.
pub fn request_stop() {
    if let Some(slot) = CURRENT_STOP_FLAG.get() {
        slot.lock().unwrap().store(true, Ordering::SeqCst);
    }
}

fn ensure_ctrlc_handler_installed() -> Result<()> {
    let mut install_err = None;
    CTRLC_INIT.call_once(|| {
        if let Err(e) = ctrlc::set_handler(|| {
            current_stop_flag()
                .lock()
                .unwrap()
                .store(true, Ordering::SeqCst);
        }) {
            install_err = Some(e);
        }
    });
    match install_err {
        Some(e) => Err(e.into()),
        None => Ok(()),
    }
}

/// Spawn ffmpeg for `cfg` and run until it stops on its own (duration
/// limit) or the user presses Ctrl+C, in which case we ask it to finish
/// the file cleanly rather than killing it outright.
pub fn run(cfg: &RecordConfig) -> Result<()> {
    let label = format!("{}, {} fps", cfg.format, cfg.fps);
    run_process(
        ffmpeg::build_command(cfg)?,
        &cfg.output,
        &label,
        cfg.duration,
        cfg.by_agent,
    )
}

/// Spawn ffmpeg for an audio-only `cfg` and run it the same way as `run`.
pub fn run_audio(cfg: &AudioConfig) -> Result<()> {
    run_process(
        ffmpeg::build_audio_command(cfg)?,
        &cfg.output,
        "audio only",
        cfg.duration,
        cfg.by_agent,
    )
}

fn run_process(
    mut cmd: Command,
    output: &Path,
    label: &str,
    duration: Option<u32>,
    by_agent: bool,
) -> Result<()> {
    // Give any transient window (e.g. a just-suppressed console window, see
    // ffmpeg::suppress_console_window) time to fully settle before gdigrab's
    // first captured frame, so it doesn't get caught mid-close on screen.
    // 300ms only reduced the artifact rather than eliminating it, so this
    // allows a full DWM window-animation cycle (default ~400-600ms) to finish.
    #[cfg(windows)]
    std::thread::sleep(Duration::from_millis(700));

    let mut child = cmd.spawn().map_err(|e| {
        anyhow::anyhow!("failed to start ffmpeg: {e}")
    })?;

    // ffmpeg's stderr is piped rather than inherited (a console-less GUI
    // front-end has no console to inherit); drain it ourselves so it never
    // fills the OS pipe buffer and blocks ffmpeg, and so the CLI still
    // sees ffmpeg's warnings as before.
    if let Some(stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(stderr).lines().map_while(Result::ok) {
                eprintln!("{line}");
            }
        });
    }

    ensure_ctrlc_handler_installed()?;
    let stop_requested = Arc::new(AtomicBool::new(false));
    *current_stop_flag().lock().unwrap() = stop_requested.clone();

    println!(
        "Recording to {} ({}){}. Press Ctrl+C to stop.",
        output.display(),
        label,
        duration
            .map(|d| format!(", stopping after {d}s"))
            .unwrap_or_default()
    );
    let (start_title, start_body) = crate::notify::started_text(label, by_agent);
    crate::notify::notify(&start_title, &start_body);

    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                bail!("ffmpeg exited with {status}");
            }
            break;
        }

        if stop_requested.load(Ordering::SeqCst) {
            request_graceful_stop(&mut child);
            wait_for_exit(&mut child, Duration::from_secs(5))?;
            break;
        }

        std::thread::sleep(Duration::from_millis(100));
    }

    println!("Saved {}", output.display());
    let (finish_title, finish_body) = crate::notify::finished_text(output, by_agent);
    crate::notify::notify(&finish_title, &finish_body);
    Ok(())
}

/// ffmpeg treats a 'q' on stdin as a request to stop and finalize the
/// output file cleanly; this works the same way on macOS, Windows and
/// Linux, unlike relying on signal delivery.
fn request_graceful_stop(child: &mut std::process::Child) {
    if let Some(stdin) = child.stdin.as_mut() {
        let _ = stdin.write_all(b"q\n");
        let _ = stdin.flush();
    }
}

fn wait_for_exit(child: &mut std::process::Child, timeout: Duration) -> Result<()> {
    let start = std::time::Instant::now();
    while start.elapsed() < timeout {
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    // ffmpeg didn't finish in time; stop forcing a clean shutdown and kill it.
    let _ = child.kill();
    let _ = child.wait();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ensure_ctrlc_handler_installed_is_idempotent() {
        // Registering twice used to return "Ctrl-C signal handler already
        // registered" the second time, which crashed the interactive
        // menu's second recording in the same process.
        assert!(ensure_ctrlc_handler_installed().is_ok());
        assert!(ensure_ctrlc_handler_installed().is_ok());
    }

    #[test]
    fn current_stop_flag_can_be_swapped_for_each_new_recording() {
        let first = Arc::new(AtomicBool::new(false));
        *current_stop_flag().lock().unwrap() = first.clone();
        assert!(!current_stop_flag().lock().unwrap().load(Ordering::SeqCst));

        first.store(true, Ordering::SeqCst);
        assert!(current_stop_flag().lock().unwrap().load(Ordering::SeqCst));

        let second = Arc::new(AtomicBool::new(false));
        *current_stop_flag().lock().unwrap() = second.clone();
        assert!(!current_stop_flag().lock().unwrap().load(Ordering::SeqCst));
    }
}
