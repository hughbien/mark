use std::borrow::Cow;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use mark_core::DEFAULT_TEMPLATE;
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct ConfigFile {
    mark: Settings,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    open: Option<String>,
}

pub fn load_opener() -> Result<Option<String>> {
    let Some(home) = std::env::home_dir() else {
        return Ok(None);
    };
    let path = home.join(".mark/config.toml");
    let Some(text) = read_optional(&path)? else {
        return Ok(None);
    };
    let file: ConfigFile =
        toml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    if let Some(command) = &file.mark.open {
        ensure!(
            !command.trim().is_empty(),
            "{}: mark.open must name an executable",
            path.display()
        );
    }
    Ok(file.mark.open)
}

pub fn load_template() -> Result<Cow<'static, str>> {
    let Some(home) = std::env::home_dir() else {
        return Ok(Cow::Borrowed(DEFAULT_TEMPLATE));
    };
    let path = home.join(".mark/template.html");
    let Some(template) = read_optional(&path)? else {
        return Ok(Cow::Borrowed(DEFAULT_TEMPLATE));
    };
    ensure!(
        template.contains("{{ content }}"),
        "{}: missing {{{{ content }}}} placeholder",
        path.display()
    );
    Ok(Cow::Owned(template))
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}
