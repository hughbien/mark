use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use mark_core::{Metadata, Previews, render_export, render_markdown, render_page};
use time::OffsetDateTime;

pub struct Storage {
    directory: PathBuf,
    previews: Previews,
    _lock: File,
}

impl Storage {
    pub fn load() -> Result<Self> {
        let directory = std::env::temp_dir().join("mark");
        Self::load_directory(&directory)
            .with_context(|| format!("cannot prepare preview directory {}", directory.display()))
    }

    fn load_directory(directory: &Path) -> Result<Self> {
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        builder.recursive(true).create(directory)?;
        let info = directory.symlink_metadata()?;
        ensure!(info.is_dir(), "expected a directory, not a symbolic link");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            ensure!(
                info.permissions().mode() & 0o022 == 0,
                "directory is writable by other users"
            );
        }

        // Serialize discovery and replacement so simultaneous invocations agree on names.
        let lock = File::options()
            .create(true)
            .write(true)
            .truncate(false)
            .open(directory.join(".lock"))?;
        lock.lock()?;
        let mut previews = Previews::default();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("html"))
            {
                let metadata = if entry.file_type()?.is_file() {
                    read_metadata(&path)
                } else {
                    None
                };
                previews.record(path, metadata);
            }
        }
        Ok(Self {
            directory: directory.to_owned(),
            previews,
            _lock: lock,
        })
    }

    pub fn render(&mut self, input: &Path, template: &str) -> Result<PathBuf> {
        let (source, markdown) = read_source(input)?;
        let filename = source.to_str().context("source path must be valid UTF-8")?;
        let document = render_markdown(&markdown, &source);
        let preview = self
            .previews
            .select(&self.directory, filename, OffsetDateTime::now_utc());
        let page = render_page(template, &document, &preview.metadata);
        write_page(&preview.path, &page)
            .with_context(|| format!("cannot save {}", preview.path.display()))?;
        self.previews
            .record(preview.path.clone(), Some(preview.metadata));
        Ok(preview.path)
    }
}

fn read_source(input: &Path) -> Result<(PathBuf, String)> {
    let source = input.canonicalize().context("cannot locate source file")?;
    ensure!(source.is_file(), "expected a regular file");
    let markdown = fs::read_to_string(&source).context("cannot read Markdown")?;
    Ok((source, markdown))
}

pub fn export(input: &Path, output: &Path, template: &str) -> Result<()> {
    let (source, markdown) = read_source(input).with_context(|| input.display().to_string())?;
    let page = render_export(template, &markdown, input);
    if output == Path::new("-") {
        let mut stdout = io::stdout().lock();
        let result = stdout
            .write_all(page.as_bytes())
            .and_then(|()| stdout.flush());
        if let Err(error) = result
            && error.kind() != io::ErrorKind::BrokenPipe
        {
            return Err(error).context("cannot write HTML to stdout");
        }
        return Ok(());
    }

    match output.symlink_metadata() {
        Ok(info) => {
            ensure!(
                info.is_file(),
                "{}: expected a regular output file",
                output.display()
            );
            ensure!(
                output.canonicalize()? != source,
                "{}: output would replace the input file",
                output.display()
            );
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(error).with_context(|| format!("cannot inspect {}", output.display()));
        }
    }
    write_page(output, &page).with_context(|| format!("cannot save {}", output.display()))
}

// Unrecognized or unreadable files still occupy their paths, but are never reused.
fn read_metadata(path: &Path) -> Option<Metadata> {
    let mut reader = BufReader::new(File::open(path).ok()?).take(64 * 1024);
    let mut header = String::new();
    for _ in 0..4 {
        reader.read_line(&mut header).ok()?;
    }
    Metadata::parse(&header)
}

// Keep the previous page intact until its replacement has been written completely.
fn write_page(path: &Path, page: &str) -> io::Result<()> {
    let staging = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = File::options();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.write(true).create_new(true).open(&staging)?;
    let result = file.write_all(page.as_bytes());
    drop(file);
    let result = result.and_then(|()| fs::rename(&staging, path));
    if result.is_err() {
        let _ = fs::remove_file(staging);
    }
    result
}
