use std::io::Write as _;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{bail, Result};

use crate::ffmpeg::{self, AudioConfig, RecordConfig};

/// Spawn ffmpeg for `cfg` and run until it stops on its own (duration
/// limit) or the user presses Ctrl+C, in which case we ask it to finish
/// the file cleanly rather than killing it outright.
pub fn run(cfg: &RecordConfig) -> Result<()> {
    let label = format!("{}, {} fps", cfg.format, cfg.fps);
    run_process(ffmpeg::build_command(cfg)?, &cfg.output, &label, cfg.duration)
}

/// Spawn ffmpeg for an audio-only `cfg` and run it the same way as `run`.
pub fn run_audio(cfg: &AudioConfig) -> Result<()> {
    run_process(
        ffmpeg::build_audio_command(cfg)?,
        &cfg.output,
        "audio only",
        cfg.duration,
    )
}

fn run_process(mut cmd: Command, output: &Path, label: &str, duration: Option<u32>) -> Result<()> {
    let mut child = cmd.spawn().map_err(|e| {
        anyhow::anyhow!("failed to start ffmpeg: {e}")
    })?;

    let stop_requested = Arc::new(AtomicBool::new(false));
    let handler_flag = stop_requested.clone();
    ctrlc::set_handler(move || {
        handler_flag.store(true, Ordering::SeqCst);
    })?;

    println!(
        "Recording to {} ({}){}. Press Ctrl+C to stop.",
        output.display(),
        label,
        duration
            .map(|d| format!(", stopping after {d}s"))
            .unwrap_or_default()
    );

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
