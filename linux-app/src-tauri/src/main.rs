#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

use rust_screen_recorder::cli::{AudioArgs, RecordArgs};
use rust_screen_recorder::{ffmpeg, interactive, recorder};
use tauri::{AppHandle, Emitter};

#[tauri::command]
fn get_license_text() -> String {
    interactive::license_text().to_string()
}

fn marker_path() -> PathBuf {
    interactive::marker_path(&interactive::base_dir())
}

#[tauri::command]
fn is_license_accepted() -> bool {
    marker_path().exists()
}

#[tauri::command]
fn accept_license() -> Result<(), String> {
    let marker = marker_path();
    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&marker, "accepted\n").map_err(|e| e.to_string())
}

#[tauri::command]
fn check_ffmpeg() -> Result<String, String> {
    ffmpeg::check_ffmpeg().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_devices() -> Result<String, String> {
    ffmpeg::list_devices_text().map_err(|e| e.to_string())
}

#[tauri::command]
fn start_record_screen(app: AppHandle, duration: Option<u32>, audio: Option<String>) {
    std::thread::spawn(move || {
        let result = (|| -> anyhow::Result<PathBuf> {
            ffmpeg::check_ffmpeg()?;
            let args = RecordArgs {
                output: None,
                format: None,
                fps: None,
                duration,
                display: None,
                region: None,
                audio,
                no_cursor: false,
                overwrite: false,
                agent: false,
            };
            let cfg = ffmpeg::RecordConfig::from_args(&args)?;
            let output = cfg.output.clone();
            recorder::run(&cfg)?;
            Ok(output)
        })();
        emit_result(&app, result);
    });
}

#[tauri::command]
fn start_record_audio(app: AppHandle, duration: Option<u32>, device: Option<String>) {
    std::thread::spawn(move || {
        let result = (|| -> anyhow::Result<PathBuf> {
            ffmpeg::check_ffmpeg()?;
            let args = AudioArgs {
                output: None,
                duration,
                device,
                overwrite: false,
                agent: false,
            };
            let cfg = ffmpeg::AudioConfig::from_args(&args)?;
            let output = cfg.output.clone();
            recorder::run_audio(&cfg)?;
            Ok(output)
        })();
        emit_result(&app, result);
    });
}

fn emit_result(app: &AppHandle, result: anyhow::Result<PathBuf>) {
    match result {
        Ok(path) => {
            let _ = app.emit("recording-finished", path.display().to_string());
        }
        Err(e) => {
            let _ = app.emit("recording-error", e.to_string());
        }
    }
}

#[tauri::command]
fn stop_recording() {
    recorder::request_stop();
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_license_text,
            is_license_accepted,
            accept_license,
            check_ffmpeg,
            list_devices,
            start_record_screen,
            start_record_audio,
            stop_recording,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
