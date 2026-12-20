use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;

#[test]
fn help_and_version_go_to_stdout() {
    for flag in ["-h", "--help"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(contains("Usage: mark [OPTIONS] <FILE>..."))
            .stdout(contains("-o, --output <FILE>"))
            .stderr("");
    }
    for flag in ["-V", "--version"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(concat!("mark ", env!("CARGO_PKG_VERSION"), "\n"))
            .stderr("");
    }
}

#[test]
fn invalid_arguments_report_usage_errors_on_stderr() {
    for args in [
        &[][..],
        &["--unknown"],
        &[""],
        &["-o", "-"],
        &["doc.md", "-o"],
    ] {
        cargo_bin_cmd!()
            .args(args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(contains("error:"));
    }
}

// A real executable records the OS arguments without ever opening a browser.
#[cfg(unix)]
mod files {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{PermissionsExt, symlink};
    use std::path::{Path, PathBuf};

    use assert_cmd::Command;
    use tempfile::TempDir;

    use mark_core::Metadata;

    struct Sandbox {
        _temp: TempDir,
        root: PathBuf,
    }

    impl Sandbox {
        fn new() -> Self {
            let temp = tempfile::tempdir().unwrap();
            let root = temp.path().canonicalize().unwrap();
            let sandbox = Self { _temp: temp, root };
            sandbox.write(
                "bin/mock open",
                "#!/bin/sh\nprintf 'call\\n' >> calls\nprintf '%s\\n' \"$@\" >> paths\n",
            );
            fs::set_permissions(
                sandbox.root.join("bin/mock open"),
                fs::Permissions::from_mode(0o700),
            )
            .unwrap();
            sandbox.write(".mark/config.toml", "[mark]\nopen = 'mock open'\n");
            sandbox
        }

        fn write(&self, path: &str, text: &str) {
            let path = self.root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }

        fn command(&self) -> Command {
            let mut cmd = cargo_bin_cmd!();
            cmd.current_dir(&self.root)
                .env("HOME", &self.root)
                .env("TMPDIR", &self.root)
                .env("PATH", self.root.join("bin"));
            cmd
        }

        fn paths(&self) -> Vec<PathBuf> {
            fs::read_to_string(self.root.join("paths"))
                .unwrap()
                .lines()
                .map(PathBuf::from)
                .collect()
        }

        fn read(&self, path: impl AsRef<Path>) -> String {
            fs::read_to_string(self.root.join(path)).unwrap()
        }
    }

    #[test]
    fn exports_identical_html_to_file_and_stdout_without_preview_side_effects() {
        let s = Sandbox::new();
        s.write("Some Docs/README.md", include_str!("fixtures/basic.md"));
        s.write("old page.html", "previous export");
        s.command()
            .args(["Some Docs/README.md", "-o", "old page.html"])
            .assert()
            .success()
            .stdout("")
            .stderr("");
        let html = s.read("old page.html");
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("<title>Hello, Markdown</title>"));
        assert!(html.contains("href=\"../guide.md\""));
        assert!(!html.contains("mermaid.render("));
        assert!(!html.contains(s.root.to_str().unwrap()));
        s.command()
            .args(["--output", "-", "Some Docs/README.md"])
            .assert()
            .success()
            .stdout(html)
            .stderr("");
        assert!(!s.root.join("-").exists());
        assert!(!s.root.join("mark").exists());
        assert!(!s.root.join("calls").exists());
    }

    #[test]
    fn exports_mermaid_with_the_default_template_and_honors_custom_templates() {
        let s = Sandbox::new();
        s.write("diagram.md", include_str!("fixtures/mermaid.md"));
        s.command()
            .args(["diagram.md", "-o", "-"])
            .assert()
            .success()
            .stdout(contains("mermaid.render("))
            .stderr("");
        s.write(
            ".mark/template.html",
            "<title>{{ title }}</title>{{ content }}",
        );
        s.write("-note.md", "\u{feff}# Cats & dogs\n");
        s.command()
            .args(["-o", "-", "--", "-note.md"])
            .assert()
            .success()
            .stdout("<title>Cats &amp; dogs</title><h1>Cats &amp; dogs</h1>\n")
            .stderr("");
        assert!(!s.root.join("mark").exists());
        assert!(!s.root.join("calls").exists());
    }

    #[test]
    fn rejects_multiple_inputs_before_exporting_anything() {
        let s = Sandbox::new();
        s.write("a.md", "first");
        s.write("b.md", "second");
        s.write("out.html", "keep");
        for output in ["-", "out.html"] {
            s.command()
                .args(["a.md", "b.md", "-o", output])
                .assert()
                .code(2)
                .stdout("")
                .stderr(contains("--output requires exactly one Markdown file"));
        }
        assert_eq!(s.read("out.html"), "keep");
        assert!(!s.root.join("mark").exists());
        assert!(!s.root.join("calls").exists());
    }

    #[test]
    fn export_errors_leave_the_source_and_existing_output_intact() {
        let s = Sandbox::new();
        s.write("a.md", "source");
        s.write("out.html", "previous");
        symlink("a.md", s.root.join("alias.html")).unwrap();
        for (input, output, message) in [
            ("a.md", "./a.md", "input file"),
            ("a.md", "alias.html", "alias.html"),
            ("missing.md", "out.html", "missing.md"),
            ("a.md", "missing/out.html", "missing/out.html"),
        ] {
            s.command()
                .args([input, "-o", output])
                .assert()
                .code(1)
                .stdout("")
                .stderr(contains(message));
        }
        assert_eq!(s.read("a.md"), "source");
        assert_eq!(s.read("out.html"), "previous");
        assert!(s.root.join("alias.html").is_symlink());
        assert!(!s.root.join("calls").exists());
    }

    #[test]
    fn renders_complete_pages_and_opens_them_together_in_order() {
        let s = Sandbox::new();
        s.write("Some Docs/README.md", include_str!("fixtures/basic.md"));
        s.write("Some Docs/Two.md", include_str!("fixtures/frontmatter.md"));
        s.write("-diagram.md", include_str!("fixtures/mermaid.md"));
        s.command()
            .args([
                "--",
                "Some Docs/README.md",
                "Some Docs/Two.md",
                "-diagram.md",
            ])
            .assert()
            .success()
            .stdout("")
            .stderr("");
        assert_eq!(s.read("calls"), "call\n");
        let paths = s.paths();
        assert_eq!(paths.len(), 3);
        assert_eq!(paths[0].parent().unwrap(), s.root.join("mark"));
        let name = paths[0].file_name().unwrap().to_str().unwrap();
        assert!(name[..8].parse::<u32>().is_ok());
        assert_eq!(&name[8..], "-some-docs-readme.html");

        let first = s.read(&paths[0]);
        let metadata = Metadata::parse(&first).unwrap();
        assert_eq!(
            Path::new(&metadata.filename),
            s.root.join("Some Docs/README.md")
        );
        assert!(first.contains("<title>Hello, Markdown</title>"));
        assert!(first.contains("<table>"));
        assert!(first.contains("<code class=\"language-rust\">"));
        assert!(first.contains("id=\"theme\""));
        assert!(first.contains("prefers-color-scheme"));
        assert!(!first.contains("<script src="));
        assert!(!first.contains("mermaid.render("));
        assert!(!first.contains("DecompressionStream"));
        assert!(first.ends_with("</body>\n</html>\n"));
        let second = s.read(&paths[1]);
        assert!(second.contains("<title>Example &amp; notes</title>"));
        assert!(!second.contains("Hidden metadata"));
        assert!(second.contains("type=\"checkbox\""));
        let third = s.read(&paths[2]);
        assert!(third.contains("<code class=\"language-mermaid\">"));
        assert!(third.contains("mermaid.render("));
        assert!(third.contains("DecompressionStream"));
    }

    #[test]
    fn reuses_an_older_preview_and_preserves_its_timestamp_and_custom_template() {
        let s = Sandbox::new();
        s.write(
            ".mark/template.html",
            "<title>{{ title }}</title><article>{{ content }}</article>",
        );
        s.write("Docs/Note.md", "new content");
        let header = format!(
            "<!--\nfilename: {}/Docs/Note.md\ncreated_at: 2000-01-02T03:04:05Z\n-->\n",
            s.root.display()
        );
        s.write(
            "mark/20000102-docs-note.html",
            &format!("{header}old content"),
        );
        s.command().arg("./Docs/Note.md").assert().success();
        let path = s.root.join("mark/20000102-docs-note.html");
        assert_eq!(s.paths(), std::slice::from_ref(&path));
        assert_eq!(
            s.read(&path),
            format!("{header}<title>Note.md</title><article><p>new content</p>\n</article>")
        );
        s.write("Docs/Note.md", "# Changed");
        s.command()
            .arg(s.root.join("Docs/Note.md"))
            .assert()
            .success();
        assert_eq!(s.paths(), [path.clone(), path.clone()]);
        assert!(
            s.read(path)
                .starts_with(&format!("{header}<title>Changed</title>"))
        );
    }

    #[test]
    fn handles_collisions_in_one_invocation_and_on_subsequent_runs() {
        let s = Sandbox::new();
        s.write(".mark/template.html", "{{ content }}");
        s.write("one/docs/README.md", "first");
        s.write("two/docs/README.md", "second");
        s.command()
            .args(["one/docs/README.md", "two/docs/README.md"])
            .assert()
            .success();
        s.command().arg("two/docs/README.md").assert().success();
        let paths = s.paths();
        assert_ne!(paths[0], paths[1]);
        assert!(paths[1].to_string_lossy().ends_with("-docs-readme-2.html"));
        assert_eq!(paths[1], paths[2]);
        assert!(s.read(&paths[0]).contains("<p>first</p>"));
        assert!(s.read(&paths[1]).contains("<p>second</p>"));
    }

    #[test]
    fn never_reuses_a_symbolic_link_in_the_output_directory() {
        let s = Sandbox::new();
        s.write("doc.md", "original");
        s.command().arg("doc.md").assert().success();
        let path = &s.paths()[0];
        let backup = s.root.join("saved");
        fs::rename(path, &backup).unwrap();
        symlink(&backup, path).unwrap();
        s.write("doc.md", "replacement");
        s.command().arg("doc.md").assert().success();
        assert_ne!(*path, s.paths()[1]);
        assert!(path.is_symlink());
        assert!(s.read(backup).contains("<p>original</p>"));
    }

    #[test]
    fn reports_failed_inputs_but_still_opens_valid_files() {
        let s = Sandbox::new();
        s.write("good.md", "ok");
        s.command()
            .args(["missing.md", "good.md"])
            .assert()
            .code(1)
            .stderr(contains("missing.md"));
        assert_eq!(s.paths().len(), 1);
        s.command().arg("missing.md").assert().code(1);
        assert_eq!(s.read("calls"), "call\n");
    }

    #[test]
    fn invalid_configuration_and_templates_do_not_run_the_opener() {
        let s = Sandbox::new();
        s.write("doc.md", "ok");
        s.write(".mark/template.html", "{{ title }}");
        s.command()
            .arg("doc.md")
            .assert()
            .code(1)
            .stderr(contains("template.html"));
        s.write(".mark/config.toml", "[mark]\nopen = 1");
        s.command()
            .arg("doc.md")
            .assert()
            .code(1)
            .stderr(contains("config.toml"));
        assert!(!s.root.join("calls").exists());
    }

    #[test]
    fn reports_failure_from_the_configured_program() {
        let s = Sandbox::new();
        s.write("doc.md", "ok");
        s.write("bin/mock open", "#!/bin/sh\nexit 7\n");
        s.command()
            .arg("doc.md")
            .assert()
            .code(1)
            .stderr(contains("mock open"))
            .stderr(contains("7"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn default_mac_opener_receives_all_paths_without_configuration() {
        let s = Sandbox::new();
        fs::rename(s.root.join("bin/mock open"), s.root.join("bin/open")).unwrap();
        fs::remove_file(s.root.join(".mark/config.toml")).unwrap();
        s.write("a.md", "one");
        s.write("b.md", "two");
        s.command().args(["a.md", "b.md"]).assert().success();
        assert_eq!(s.read("calls"), "call\n");
        assert_eq!(s.paths().len(), 2);
    }
}
