//! Shared recording logic for both front-ends: the CLI/interactive-menu
//! binary (`src/main.rs`) and the Windows GUI (`windows-app/src-tauri`).
//! Keeping this as a library means both call the same ffmpeg command
//! building, device listing, and process-lifecycle code — no duplicated
//! logic between the terminal and graphical front-ends.

pub mod cli;
pub mod ffmpeg;
pub mod format;
pub mod interactive;
pub mod notify;
pub mod recorder;
