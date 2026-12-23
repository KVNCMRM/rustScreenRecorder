//! Friendly no-arguments mode: shown when the binary is run with no
//! subcommand (e.g. double-clicked on Windows, where there's no shell to
//! type flags into). Gates first use behind a one-time Terms of Use
//! acceptance, then offers a numbered menu for the common actions instead
//! of requiring the user to know the CLI flags.

use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::cli::{AudioArgs, RecordArgs};
use crate::ffmpeg;

const MARKER_FILE_NAME: &str = ".rustScreenRecorder_terms_accepted";

/// The bundled Terms of Use, shown verbatim before first use.
pub fn license_text() -> &'static str {
    include_str!("../TERMS.md")
}

/// Where the one-time acceptance marker lives, given a base directory.
/// Pure (no filesystem access) so it's testable without touching disk.
pub fn marker_path(base_dir: &Path) -> PathBuf {
    base_dir.join(MARKER_FILE_NAME)
}

/// Interprets a yes/no answer to the license prompt. Accepts English and
/// Turkish affirmatives ("y", "yes", "e", "evet"), case-insensitively;
/// anything else (including empty input) is a decline.
pub fn parse_yes_no(input: &str) -> bool {
    matches!(
        input.trim().to_lowercase().as_str(),
        "y" | "yes" | "e" | "evet"
    )
}

#[derive(Debug, PartialEq, Eq)]
pub enum MenuChoice {
    RecordScreen,
    RecordScreenWithMic,
    RecordAudio,
    ListDevices,
    Exit,
}

/// Maps a menu line to an action. `None` means the input didn't match any
/// known choice (caller should reprompt).
pub fn parse_menu_choice(input: &str) -> Option<MenuChoice> {
    match input.trim() {
        "1" => Some(MenuChoice::RecordScreen),
        "2" => Some(MenuChoice::RecordScreenWithMic),
        "3" => Some(MenuChoice::RecordAudio),
        "4" => Some(MenuChoice::ListDevices),
        "5" | "0" | "q" | "Q" => Some(MenuChoice::Exit),
        _ => None,
    }
}

/// Parses the optional duration prompt: empty means "record until Ctrl+C".
pub fn parse_duration_input(input: &str) -> Result<Option<u32>, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<u32>()
        .map(Some)
        .map_err(|_| format!("'{trimmed}' geçerli bir saniye sayısı değil."))
}

/// A device name the user typed is required for devices that don't have a
/// sensible default (Windows DirectShow, mic input); empty input means
/// "none given".
pub fn non_empty(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Where the terms-accepted marker file (see [`marker_path`]) lives:
/// `%APPDATA%` on Windows, `$HOME` elsewhere. Exposed so other front-ends
/// (the Windows GUI) check/record acceptance in the same place as the CLI.
pub fn base_dir() -> PathBuf {
    match std::env::consts::OS {
        "windows" => std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir),
        _ => std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir),
    }
}

fn prompt(label: &str) -> io::Result<String> {
    print!("{label}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().lock().read_line(&mut line)?;
    Ok(line)
}

fn pause() {
    println!("\nDevam etmek için Enter'a basın...");
    let _ = io::stdin().lock().read_line(&mut String::new());
}

/// Ensures the Terms of Use have been accepted at least once on this
/// machine, printing them and asking for acceptance if not. Returns
/// `Ok(true)` if accepted (now or previously), `Ok(false)` if declined.
fn ensure_license_accepted() -> Result<bool> {
    let marker = marker_path(&base_dir());
    if marker.exists() {
        return Ok(true);
    }

    println!("{}", license_text());
    let answer = prompt("\nKullanım şartlarını kabul ediyor musunuz? (e/h): ")?;
    if !parse_yes_no(&answer) {
        return Ok(false);
    }

    if let Some(parent) = marker.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&marker, "accepted\n")?;
    Ok(true)
}

fn run_record(args: RecordArgs) -> Result<()> {
    ffmpeg::check_ffmpeg()?;
    let cfg = ffmpeg::RecordConfig::from_args(&args)?;
    crate::recorder::run(&cfg)
}

fn run_audio(args: AudioArgs) -> Result<()> {
    ffmpeg::check_ffmpeg()?;
    let cfg = ffmpeg::AudioConfig::from_args(&args)?;
    crate::recorder::run_audio(&cfg)
}

fn perform(choice: MenuChoice) -> Result<()> {
    match choice {
        MenuChoice::RecordScreen => {
            let duration = parse_duration_input(&prompt(
                "Süre (saniye, boş = Ctrl+C ile durdurana kadar): ",
            )?)
            .map_err(anyhow::Error::msg)?;
            run_record(RecordArgs {
                output: None,
                format: None,
                fps: None,
                duration,
                display: None,
                region: None,
                audio: None,
                no_cursor: false,
                overwrite: false,
                agent: false,
            })
        }
        MenuChoice::RecordScreenWithMic => {
            ffmpeg::check_ffmpeg()?;
            ffmpeg::list_devices()?;
            let device = non_empty(&prompt("\nMikrofon cihaz adı/indeksi: ")?);
            let duration = parse_duration_input(&prompt(
                "Süre (saniye, boş = Ctrl+C ile durdurana kadar): ",
            )?)
            .map_err(anyhow::Error::msg)?;
            run_record(RecordArgs {
                output: None,
                format: None,
                fps: None,
                duration,
                display: None,
                region: None,
                audio: device,
                no_cursor: false,
                overwrite: false,
                agent: false,
            })
        }
        MenuChoice::RecordAudio => {
            ffmpeg::check_ffmpeg()?;
            ffmpeg::list_devices()?;
            let device = non_empty(&prompt("\nSes cihazı adı/indeksi: ")?);
            let duration = parse_duration_input(&prompt(
                "Süre (saniye, boş = Ctrl+C ile durdurana kadar): ",
            )?)
            .map_err(anyhow::Error::msg)?;
            run_audio(AudioArgs {
                output: None,
                duration,
                device,
                overwrite: false,
                agent: false,
            })
        }
        MenuChoice::ListDevices => {
            ffmpeg::check_ffmpeg()?;
            ffmpeg::list_devices()
        }
        MenuChoice::Exit => Ok(()),
    }
}

/// Entry point for running with no subcommand: license gate, then a
/// menu loop until the user exits.
pub fn run() -> Result<()> {
    if !ensure_license_accepted()? {
        println!("Şartlar kabul edilmedi; çıkılıyor.");
        return Ok(());
    }

    loop {
        println!(
            "\nrustScreenRecorder\n\
             1) Ekranı kaydet\n\
             2) Ekranı mikrofonla kaydet\n\
             3) Sadece ses kaydet\n\
             4) Cihazları listele\n\
             5) Çıkış"
        );
        let input = prompt("Seçim: ")?;
        let Some(choice) = parse_menu_choice(&input) else {
            println!("Geçersiz seçim.");
            continue;
        };
        if choice == MenuChoice::Exit {
            break;
        }
        if let Err(e) = perform(choice) {
            println!("Hata: {e}");
        }
        pause();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_yes_no_accepts_english_and_turkish_affirmatives() {
        assert!(parse_yes_no("y"));
        assert!(parse_yes_no("Yes"));
        assert!(parse_yes_no("e"));
        assert!(parse_yes_no("EVET"));
        assert!(parse_yes_no("  evet  \n"));
    }

    #[test]
    fn parse_yes_no_rejects_anything_else() {
        assert!(!parse_yes_no("n"));
        assert!(!parse_yes_no("hayir"));
        assert!(!parse_yes_no(""));
        assert!(!parse_yes_no("\n"));
    }

    #[test]
    fn parse_menu_choice_maps_digits() {
        assert_eq!(parse_menu_choice("1"), Some(MenuChoice::RecordScreen));
        assert_eq!(
            parse_menu_choice("2\n"),
            Some(MenuChoice::RecordScreenWithMic)
        );
        assert_eq!(parse_menu_choice("3"), Some(MenuChoice::RecordAudio));
        assert_eq!(parse_menu_choice("4"), Some(MenuChoice::ListDevices));
        assert_eq!(parse_menu_choice("5"), Some(MenuChoice::Exit));
        assert_eq!(parse_menu_choice("q"), Some(MenuChoice::Exit));
    }

    #[test]
    fn parse_menu_choice_rejects_unknown_input() {
        assert_eq!(parse_menu_choice("banana"), None);
        assert_eq!(parse_menu_choice(""), None);
        assert_eq!(parse_menu_choice("6"), None);
    }

    #[test]
    fn parse_duration_input_empty_means_unlimited() {
        assert_eq!(parse_duration_input(""), Ok(None));
        assert_eq!(parse_duration_input("  \n"), Ok(None));
    }

    #[test]
    fn parse_duration_input_parses_seconds() {
        assert_eq!(parse_duration_input("10\n"), Ok(Some(10)));
    }

    #[test]
    fn parse_duration_input_rejects_non_numeric() {
        assert!(parse_duration_input("abc").is_err());
    }

    #[test]
    fn non_empty_trims_and_filters_blank_input() {
        assert_eq!(non_empty("  mic 0  \n"), Some("mic 0".to_string()));
        assert_eq!(non_empty("   \n"), None);
        assert_eq!(non_empty(""), None);
    }

    #[test]
    fn marker_path_is_a_dotfile_under_the_given_base_dir() {
        let base = Path::new("/tmp/example-home");
        assert_eq!(
            marker_path(base),
            base.join(".rustScreenRecorder_terms_accepted")
        );
    }

    #[test]
    fn license_text_mentions_acceptance() {
        assert!(license_text().contains("Kabul"));
    }
}
