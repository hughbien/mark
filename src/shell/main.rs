#![forbid(unsafe_code)]

use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Parser, builder::NonEmptyStringValueParser};

use mark_core::{DEFAULT_NAME, greeting};

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = concat!("Example: ", env!("CARGO_PKG_NAME"), " Ada")
)]
struct Cli {
    /// Name to greet
    #[arg(default_value = DEFAULT_NAME, value_parser = NonEmptyStringValueParser::new())]
    name: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let message = greeting(&cli.name);
    match writeln!(io::stdout().lock(), "{message}") {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            let program = env!("CARGO_PKG_NAME");
            eprintln!("{program}: cannot write to stdout: {error}");
            ExitCode::FAILURE
        }
    }
}
