# `mark`

`mark` is a CLI for previewing one or more Markdown files in your default web browser.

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

### How previews work

The default template uses JavaScript to highlight code and render Mermaid diagrams. It follows
your system's light or dark mode by default. Use the button on the page to switch modes.

On macOS, you can preview this README with a single command.

```sh
mark /Users/johndoe/Sandbox/mark/README.md
```

1. `mark` reads the Markdown file, including any frontmatter, and renders the body as HTML.
2. It scans the headings for an H1 to use as the page title. For example, `# Title goes here`
   becomes `<title>Title goes here</title>` in the HTML head.
3. It inserts the rendered content into the default HTML template or your custom template.
4. It saves the complete page to a temporary file such as `/tmp/mark/20261215-mark-readme.html`.
5. It runs `open /tmp/mark/20261215-mark-readme.html` to display the page in your default
   browser, such as Safari.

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

If Safari is your default browser, each preview should open in a separate tab.

### Preview filenames and reuse

The proposed filename format is `YYYYMMDD-directory-filename.html`. It combines the creation
date, the immediate parent directory's name, and the Markdown filename without its extension.
Lowercase kebab-case keeps the separators consistent and makes names like
`/tmp/mark/YYYYMMDD-mark-readme.html` easy to read.

Each HTML file starts with a comment containing only the absolute source path and the UTC time
when `mark` created the preview.

```html
<!--
filename: /Users/johndoe/Sandbox/mark/README.md
created_at: 2026-12-15T13:02:03Z
-->
```

When you run `mark` again, it uses `filename` to find the existing preview, rewrites it with the
latest content, and opens the same path. The goal is for Safari to refresh the existing tab
instead of opening a new one each time.

### Options

| Short | Long | Action |
|-------|------|--------|
| `-h` | `--help` | Show usage and options. |
| `-V` | `--version` | Print the version. |

## Configure

`mark` looks for configuration in `~/.mark/`. The default command for opening previews depends
on your operating system. To override it, set `open` in `~/.mark/config.toml`. This example
shows the macOS default.

```toml
[mark]
open = "open"
```

To replace the default template, save a single self-contained HTML file as
`~/.mark/template.html`. See [Templates](#templates) for the format.

## Development

The compiled CLI has no runtime dependencies to install.

### Development dependencies

- Rust and Cargo to build and test the CLI.
- `rustfmt` and Clippy to format and lint Rust code.
- `make` to run the targets below.
- `rumdl` on your `PATH` for `make md-fmt` and `make md-lint` only.

Cargo fetches required libraries. Commit the `Cargo.lock` file Cargo generates on the first build.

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

One Cargo package builds two crates. The planned preview workflow divides the work between them.

- The `mark` binary is the shell. It parses arguments with clap, reads files, gets the current
  time, writes previews, and runs the opener.
- The `mark_core` library renders pages and chooses preview paths using only values supplied by
  the shell. Clippy checks the library against the restricted APIs in [clippy.toml](clippy.toml).

### Project structure

The planned layout keeps the existing crate entry points in `src/core/lib.rs` and
`src/shell/main.rs`.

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
│       ├── main.rs      # Parse arguments, coordinate previews, and report errors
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

### Rendering and preview reuse

1. The shell loads the configuration and template once per invocation. It scans the preview
   directory once, reading just the opening metadata comments to index previews by absolute
   source path.
2. For each input, the shell reads the Markdown and passes it to the core. The core returns a
   `Document` with the rendered HTML and an optional title from the first H1.
3. The core selects a `Preview` with an output path and `Metadata` (`filename` and `created_at`).
   An existing preview keeps its path and original creation time, even on a later day. If a
   different source would produce the same filename, the core adds `-2`, `-3`, and so on before
   `.html` until the name is available.
4. The core fills the template and prepends the metadata comment. The shell writes the page
   and updates the index so later inputs in the same invocation see the new preview.
5. The shell calls the opener once with all preview paths in input order.

### Templates

Each template is a single HTML file. It loads no assets from other files or the network.
The binary embeds the default template, `assets/template.html`, with `include_str!`.

- Put all CSS in `<style>` blocks.
- Put all JavaScript in `<script>` blocks, including the syntax highlighting and Mermaid
  libraries so both work offline.
- Embed icons, images, fonts, and other assets as Base64-encoded data URLs.

Both the default and custom templates use `{{ title }}` for the page title and `{{ content }}`
for the rendered HTML. The metadata comment sits outside the template so custom templates need
no special markup for preview reuse.

### Testing

Keep unit tests alongside each core module. Cover title extraction, template rendering,
metadata parsing, filename collisions, and reuse across dates. In `tests/cli.rs`, use a
temporary directory and a fake opener that records its arguments. This lets tests check the
generated files and verify that a single call opens all previews without launching a browser.
