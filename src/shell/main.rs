#![forbid(unsafe_code)]

mod config;
mod open;
mod storage;

use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{CommandFactory, Parser, error::ErrorKind};

#[derive(Parser)]
#[command(
    version,
    about,
)]
struct Cli {
    /// Markdown files to preview
    #[arg(required = true, value_name = "FILE")]
    files: Vec<PathBuf>,

    /// Export one HTML page without opening a browser. Use - for stdout
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,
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
    if let Some(output) = cli.output {
        let [input] = cli.files.as_slice() else {
            Cli::command()
                .error(
                    ErrorKind::ArgumentConflict,
                    "--output requires exactly one Markdown file",
                )
                .print()?;
            return Ok(ExitCode::from(2));
        };
        storage::export(input, &output, &config::load_template()?)?;
        return Ok(ExitCode::SUCCESS);
    }

    let opener = config::load_opener()?;
    let template = config::load_template()?;
    let mut store = storage::Storage::load()?;
    let mut paths = Vec::new();
    let mut code = ExitCode::SUCCESS;
    for input in cli.files {
        match store.render(&input, &template) {
            Ok(path) => paths.push(path),
            Err(error) => {
                eprintln!("mark: {}: {error:#}", input.display());
                code = ExitCode::FAILURE;
            }
        }
    }
    // The opener may itself start another instance of mark.
    drop(store);
    open::previews(opener.as_deref(), &paths)?;
    Ok(code)
}
