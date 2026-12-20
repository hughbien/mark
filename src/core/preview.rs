use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use time::{OffsetDateTime, format_description::well_known::Rfc3339};

/// Identity and original creation time stored at the start of each preview.
#[derive(Clone, Debug, PartialEq)]
pub struct Metadata {
    pub filename: String,
    pub created_at: OffsetDateTime,
}

impl Metadata {
    /// Read the leading four-line comment, ignoring the rest of the page.
    pub fn parse(page: &str) -> Option<Self> {
        let mut lines = page.lines();
        if lines.next()? != "<!--" {
            return None;
        }
        let filename = lines
            .next()?
            .strip_prefix("filename: ")?
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&#10;", "\n")
            .replace("&#13;", "\r")
            .replace("&amp;", "&");
        let timestamp = lines.next()?.strip_prefix("created_at: ")?;
        if lines.next()? != "-->" || !Path::new(&filename).is_absolute() {
            return None;
        }
        let created_at = OffsetDateTime::parse(timestamp, &Rfc3339).ok()?;
        Some(Self {
            filename,
            created_at,
        })
    }

    /// Encode path characters that could break the comment or its line boundaries.
    pub(crate) fn comment(&self) -> String {
        let filename = self
            .filename
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\n', "&#10;")
            .replace('\r', "&#13;");
        let created_at = self
            .created_at
            .format(&Rfc3339)
            .expect("valid RFC 3339 creation time");
        format!("<!--\nfilename: {filename}\ncreated_at: {created_at}\n-->\n")
    }
}

/// A chosen output file and its persistent header.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub path: PathBuf,
    pub metadata: Metadata,
}

/// Index of one preview directory. Even files without valid metadata reserve their names.
#[derive(Default)]
pub struct Previews {
    by_source: HashMap<String, Preview>,
    occupied: HashSet<PathBuf>,
}

impl Previews {
    /// Record an existing directory entry or a successfully written preview.
    pub fn record(&mut self, path: PathBuf, metadata: Option<Metadata>) {
        self.occupied.insert(path.clone());
        if let Some(metadata) = metadata {
            self.by_source
                .insert(metadata.filename.clone(), Preview { path, metadata });
        }
    }

    /// Reuse the path for this absolute source or choose an unused name in the directory.
    pub fn select(&self, directory: &Path, filename: &str, now: OffsetDateTime) -> Preview {
        if let Some(preview) = self.by_source.get(filename) {
            return preview.clone();
        }

        let source = Path::new(filename);
        let parent = source
            .parent()
            .and_then(Path::file_name)
            .unwrap_or_default();
        let stem = source.file_stem().unwrap_or_default();
        let name = slug(&format!(
            "{}-{}",
            parent.to_string_lossy(),
            stem.to_string_lossy()
        ));
        let date = now.date();
        let prefix = format!(
            "{:04}{:02}{:02}-{name}",
            date.year(),
            date.month() as u8,
            date.day()
        );
        let mut path = directory.join(format!("{prefix}.html"));
        let mut suffix = 2;
        while self.occupied.contains(&path) {
            path = directory.join(format!("{prefix}-{suffix}.html"));
            suffix += 1;
        }
        Preview {
            path,
            metadata: Metadata {
                filename: filename.to_owned(),
                created_at: now.replace_nanosecond(0).unwrap(),
            },
        }
    }
}

fn slug(text: &str) -> String {
    let parts = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>();
    if parts.is_empty() {
        "preview".to_owned()
    } else {
        parts.join("-").to_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_metadata_without_allowing_an_early_comment_end() {
        let metadata = Metadata {
            filename: if cfg!(windows) {
                "C:/A --> &gt;\nB.md"
            } else {
                "/A --> &gt;\nB.md"
            }
            .into(),
            created_at: OffsetDateTime::UNIX_EPOCH,
        };
        let header = metadata.comment();
        assert_eq!(header.matches("-->").count(), 1);
        assert_eq!(Metadata::parse(&header), Some(metadata));
        assert!(Metadata::parse(&header.replace("1970", "oops")).is_none());
        assert!(Metadata::parse("<!--\nfilename: /a\n-->").is_none());
    }

    #[test]
    fn reuses_across_days_and_avoids_occupied_names() {
        let dir = Path::new("previews");
        let now = OffsetDateTime::UNIX_EPOCH;
        let mut previews = Previews::default();
        let source = "/work/My_Project/README.md";
        let original = previews.select(dir, source, now);
        assert_eq!(original.path, dir.join("19700101-my-project-readme.html"));
        previews.record(original.path.clone(), Some(original.metadata.clone()));
        assert_eq!(
            previews.select(dir, source, now + time::Duration::DAY),
            original
        );
        previews.record(dir.join("19700101-my-project-readme-2.html"), None);
        let other = previews.select(dir, "/home/My Project/README.md", now);
        assert_eq!(other.path, dir.join("19700101-my-project-readme-3.html"));
    }

    #[test]
    fn collapses_separators_without_splitting_camel_case() {
        assert_eq!(slug("_MyProject.. #Rust --- Über_"), "myproject-rust-über");
        assert_eq!(slug("---"), "preview");
    }
}
