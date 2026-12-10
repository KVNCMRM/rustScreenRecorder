mod cli;
mod ffmpeg;
mod format;
mod interactive;
mod recorder;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Command};
use format::OutputFormat;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let Some(command) = cli.command else {
        return interactive::run();
    };

    match command {
        Command::Record(args) => {
            ffmpeg::check_ffmpeg()?;
            let cfg = ffmpeg::RecordConfig::from_args(&args)?;
            recorder::run(&cfg)
        }
        Command::Audio(args) => {
            ffmpeg::check_ffmpeg()?;
            let cfg = ffmpeg::AudioConfig::from_args(&args)?;
            recorder::run_audio(&cfg)
        }
        Command::Devices => {
            ffmpeg::check_ffmpeg()?;
            ffmpeg::list_devices()
        }
        Command::Formats => {
            print_formats();
            Ok(())
        }
        Command::Check => {
            let version = ffmpeg::check_ffmpeg()?;
            println!("ffmpeg found: {version}");
            Ok(())
        }
    }
}

fn print_formats() {
    println!("Supported output formats (chosen via --format, or inferred from --output's extension):\n");
    for format in OutputFormat::all() {
        println!("  {:<5} {}", format.extension(), format.description());
    }
}
