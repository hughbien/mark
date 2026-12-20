#![forbid(unsafe_code)]

mod config;
mod open;
mod storage;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, after_help = "Example: mark README.md docs/guide.md")]
struct Cli {
    /// Markdown files to open in the browser
    #[arg(required = true, value_name = "FILE")]
    files: Vec<PathBuf>,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("mark: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    let config = config::Config::load()?;
    let mut store = storage::Storage::load()?;
    let mut paths = Vec::new();
    let mut code = ExitCode::SUCCESS;
    for input in cli.files {
        match store.render(&input, &config.template) {
            Ok(path) => paths.push(path),
            Err(error) => {
                eprintln!("mark: {}: {error:#}", input.display());
                code = ExitCode::FAILURE;
            }
        }
    }
    // The opener may itself start another instance of mark.
    drop(store);
    open::previews(config.open.as_deref(), &paths)?;
    Ok(code)
}
