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

pub struct Config {
    pub open: Option<String>,
    pub template: Cow<'static, str>,
}

impl Config {
    pub fn load() -> Result<Self> {
        let mut config = Self {
            open: None,
            template: Cow::Borrowed(DEFAULT_TEMPLATE),
        };
        let Some(home) = std::env::home_dir() else {
            return Ok(config);
        };
        let dir = home.join(".mark");
        let path = dir.join("config.toml");
        if let Some(text) = read_optional(&path)? {
            let file: ConfigFile = toml::from_str(&text)
                .with_context(|| format!("cannot parse {}", path.display()))?;
            config.open = file.mark.open;
            if let Some(command) = &config.open {
                ensure!(
                    !command.trim().is_empty(),
                    "{}: mark.open must name an executable",
                    path.display()
                );
            }
        }
        let path = dir.join("template.html");
        if let Some(template) = read_optional(&path)? {
            ensure!(
                template.contains("{{ content }}"),
                "{}: missing {{{{ content }}}} placeholder",
                path.display()
            );
            config.template = Cow::Owned(template);
        }
        Ok(config)
    }
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}
