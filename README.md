# `mark`

`mark` previews Markdown files in your web browser or exports to HTML.

![Mark example](https://github.com/user-attachments/assets/b4dfb4a0-c81e-443a-8f89-e95842f71803)

## Install

Clone the repository, build the CLI, and copy it to a directory on your `PATH`.

```sh
git clone https://github.com/hughbien/mark
cd mark
cargo build --release
cp target/release/mark path/to/bin/.
```

## Usage

Pass the path to a Markdown file to preview it in your browser.

```sh
mark path/to/markdownfile.md
```

### Options

| Short | Long | Action |
|-------|------|--------|
| `-o` | `--output <FILE>` | Export one HTML page. Use `-` for stdout. |
| `-h` | `--help` | Show usage and options. |
| `-V` | `--version` | Print the version. |

### Export HTML

Use `-o` with one Markdown file to save HTML without opening a browser.

```sh
mark README.md -o README.html
```

`mark` replaces an existing output file after rendering succeeds. It refuses to replace the input
file or a symbolic link. Use `-o -` to write the same HTML to stdout for a pipe or redirection.

```sh
mark README.md -o - > README.html
```

Exports use the same template as previews, skip the temporary preview directory, and omit the
preview metadata comment. Links and images keep their relative paths, so save the HTML alongside
the Markdown or preserve the same directory structure. Errors go to stderr.

To export several files, run `mark` once per input.

```sh
for file in ./*.md; do
    mark "$file" -o "${file%.md}.html"
done
```

## Configure

`mark` uses `open` on macOS, `xdg-open` on Linux, and the system file association on Windows.
To override the default, set `open` in `~/.mark/config.toml`. This example shows the macOS default.

```toml
[mark]
open = "open"
```

Use an executable name or path. The program receives all preview paths as separate arguments
in a single call. For additional flags, point `open` at a wrapper script.

To replace the default template, save a single self-contained HTML file as
`~/.mark/template.html`. See [Templates](#templates) for the format.

## Development

The executable includes the default template and its JavaScript libraries.

### Development dependencies

- Rust and Cargo to build and test the CLI.
- `rustfmt` and Clippy to format and lint Rust code.
- `make` to run the targets below.
- `rumdl` on your `PATH` for `make md-fmt` and `make md-lint` only.

Cargo fetches the Rust dependencies listed in `Cargo.lock`.

### Make targets

Run the CLI directly from the checkout with `make run ARGS=--help`.

| Make | Action |
|------|--------|
| `make build` | Build the debug binary. |
| `make release` | Build the release binary. |
| `make install` | Build and copy the release binary to `$INSTALL_DIR/mark`. |
| `make run` | Run the CLI. |
| `make test` | Run all tests. |
| `make check` | Run `cargo check --all-targets` by default. |
| `make fmt` | Format source and tests. |
| `make lint` | Check formatting and run Clippy with warnings treated as errors. |
| `make md-lint` | Run `rumdl check` to report Markdown issues without editing files. |
| `make md-fmt` | Run `rumdl check --fix` to fix Markdown issues in place. |
| `make verify` | Run `make lint` and `make test` for the entire project. |
| `make clean` | Remove build artifacts. |

Use `ARGS` to narrow the scope of `run`, `check`, `test`, `lint`, `fmt`, `md-lint`, and `md-fmt`.

## Architecture

One Cargo package builds two crates.

- The `mark` binary is the shell. It parses arguments with clap, reads files, and writes HTML.
  For previews, it also gets the current time and runs the opener.
- The `mark_core` library renders pages and chooses preview paths using only values supplied by
  the shell. Clippy checks the library against the restricted APIs in [clippy.toml](clippy.toml).

### Project structure

```text
mark/
├── Cargo.lock
├── Cargo.toml
├── Makefile
├── README.md
├── assets/
│   └── template.html    # Self-contained default template
├── clippy.toml
├── src/
│   ├── core/
│   │   ├── lib.rs       # Public API
│   │   ├── markdown.rs  # Parse frontmatter, extract the first H1, and render HTML
│   │   ├── preview.rs   # Parse and format metadata, choose filenames, and decide reuse
│   │   └── template.rs  # Insert the title and rendered content into the template
│   └── shell/
│       ├── main.rs      # Parse arguments, select preview or export, and report errors
│       ├── config.rs    # Load settings and the custom or default template
│       ├── open.rs      # Select the platform default or configured opener and run it
│       └── storage.rs   # Read source files, discover previews, and write HTML
└── tests/
    ├── cli.rs           # End-to-end CLI tests
    └── fixtures/
        ├── basic.md
        ├── frontmatter.md
        └── mermaid.md
```

### Rendering and preview flow

On macOS, `mark README.md docs/guide.md` renders each file separately, then passes both previews
to `open` in one call.

```mermaid
sequenceDiagram
    participant CLI as mark
    participant Core as mark_core
    participant FS as File system
    participant Browser

    Note over CLI,Core: mark README.md docs/guide.md
    CLI->>FS: Read settings and template overrides
    CLI->>FS: Lock preview directory and scan headers
    CLI->>Core: Index existing previews
    loop Each Markdown file
        CLI->>FS: Read source file
        FS-->>CLI: Absolute path and Markdown
        CLI->>Core: Render Markdown
        Core-->>CLI: HTML and optional title
        CLI->>Core: Choose or reuse a path
        Core-->>CLI: Output path and metadata
        CLI->>Core: Fill template and add metadata
        Core-->>CLI: Complete HTML page
        CLI->>FS: Write preview
        CLI->>Core: Update preview index
    end
    CLI->>FS: Release lock
    CLI->>Browser: Run open with both HTML paths in input order
    Browser->>FS: Read preview files
    FS-->>Browser: HTML, CSS, and JavaScript
    Note over Browser: Display previews
```

1. The shell loads the configuration and template once per invocation. It scans the preview
   directory once, reading just the opening metadata comments to index previews by absolute
   source path.
2. For each input, the shell reads the Markdown and passes it to the core. The core returns a
   `Document` with the rendered HTML, an optional title from the first H1, and a flag indicating
   whether the Markdown contains a `mermaid` code block.
3. The core selects a `Preview` with an output path and `Metadata` (`filename` and `created_at`).
   An existing preview keeps its path and original creation time, even on a later day. If a
   different source would produce the same filename, the core adds `-2`, `-3`, and so on before
   `.html` until the name is available.
4. The core fills the template and prepends the metadata comment. The shell writes the page
   and updates the index so later inputs in the same invocation see the new preview.
5. The shell releases the preview directory lock and opens the pages in input order. The macOS
   default and custom openers accept all paths at once. The Linux and Windows defaults take
   one path per call.

### How previews work

The default template includes highlight.js for syntax highlighting and Mermaid for diagrams.
Both work offline. Label fenced code blocks with a language such as `rust` or use `mermaid`
for a diagram. Click a diagram to expand it to the full browser width. Click again to restore
its original size. You can also focus a diagram with Tab and press Enter or Space.

The page follows your system's light or dark mode until you use the button in the top right
to switch modes.

On macOS, you can preview this README with a single command.

```sh
mark /Users/johndoe/Sandbox/mark/README.md
```

1. `mark` reads the Markdown as UTF-8 and renders it as HTML. It skips YAML (`---`) and TOML
   (`+++`) frontmatter and displays raw HTML as text.
2. It uses the first H1 as the page title. For example, `# Title goes here` becomes
   `<title>Title goes here</title>`. If there's no H1, it uses the source filename.
3. It inserts the rendered content into the default HTML template or your custom template.
4. It saves the complete page to a temporary file such as `/tmp/mark/20261215-mark-readme.html`.
5. It runs `open /tmp/mark/20261215-mark-readme.html` to display the page in your default
   browser, such as Safari.

Relative links and images resolve from the Markdown file's directory. Images referenced in
the Markdown still need to be available at their original locations.

### Multiple files

Pass several paths in one command to preview multiple files.

```sh
mark docs/file1.md docs/file2.md
```

`mark` renders a separate HTML file for each input. On macOS, it passes both paths to `open`
in a single call.

```sh
open /tmp/mark/20261215-docs-file1.html /tmp/mark/20261215-docs-file2.html
```

Your browser controls whether previews open in tabs or windows. If an input fails, `mark`
reports the error, opens the successful previews, and exits with status 1.

### Preview filenames and reuse

Previews live under `mark/` in the system temporary directory. The filename combines the UTC
creation date, parent directory, and source filename without its extension. For example,
`mark/README.md` becomes `YYYYMMDD-mark-readme.html`. Names use lowercase letters and digits
with a hyphen for each run of separators.

Each preview starts with a comment containing only the absolute source path and the UTC time
when `mark` created the preview.

```html
<!--
filename: /Users/johndoe/Sandbox/mark/README.md
created_at: 2026-12-15T13:02:03Z
-->
```

When you run `mark` again, it uses `filename` to find the existing preview, rewrites it with the
latest content, and opens the same path. Safari decides whether to reuse or refresh an open tab.

### Templates

Each template is a single HTML file. It loads no assets from other files or the network.
The binary embeds the default template, `assets/template.html`, with `include_str!`.
When a document has no `mermaid` code blocks, `mark` omits the Mermaid script from the HTML.
This optimization applies only to the default template.

- Put all CSS in `<style>` blocks.
- Put all JavaScript in `<script>` blocks, including the syntax highlighting and Mermaid
  libraries so both work offline.
- Embed icons, images, fonts, and other assets as Base64-encoded data URLs.

Include `{{ content }}` where the rendered HTML should go. Use `{{ title }}` for the HTML-escaped
page title. The metadata comment sits outside the template so custom templates need no special
markup for preview reuse.

### Testing

Keep unit tests alongside each core module. Cover title extraction, template rendering,
metadata parsing, filename collisions, and reuse across dates. In `tests/cli.rs`, use a
temporary directory and a fake opener that records its arguments. This lets tests check the
generated files and verify that a single call opens all previews without launching a browser.
