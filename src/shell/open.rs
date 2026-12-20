use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result, ensure};

pub fn previews(opener: Option<&str>, paths: &[PathBuf]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    if let Some(program) = opener {
        return run(Command::new(program).args(paths));
    }
    #[cfg(target_os = "macos")]
    return run(Command::new("open").args(paths));

    // These platform launchers take one document at a time.
    #[cfg(not(target_os = "macos"))]
    {
        for path in paths {
            #[cfg(windows)]
            run(Command::new("rundll32.exe")
                .arg("url.dll,FileProtocolHandler")
                .arg(path))?;
            #[cfg(not(windows))]
            run(Command::new("xdg-open").arg(path))?;
        }
        Ok(())
    }
}

fn run(command: &mut Command) -> Result<()> {
    let status = command
        .status()
        .with_context(|| format!("cannot launch {}", command.get_program().to_string_lossy()))?;
    ensure!(
        status.success(),
        "{} failed with {status}",
        command.get_program().to_string_lossy()
    );
    Ok(())
}
