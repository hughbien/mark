# `mark`

`mark` is a simple CLI tool to preview Markdown files in the browser. 

## Install

Clone the repository, build and install the CLI:

```sh
git clone https://github.com/hughbien/mark
cd mark
cargo build --release
cp target/release/mark path/to/bin/.
```

## Usage

```sh
mark path/to/file.md
```

| Short | Long | Action |
|-------|------|--------|
| `-h` | `--help` | Show usage and options. |
| `-V` | `--version` | Print the version. |

## Configure

Configure via `~/.mark/config.toml`:

```toml
[mark.config]
name = "mark"
version = "0.1.0"
```

Make your own template via `~/.mark/template.html`:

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

One Cargo package builds two crates. The `mark` binary parses arguments with clap and
handles terminal I/O. The `mark_core` library handles business
logic. Clippy checks the library against the restricted APIs in [clippy.toml](clippy.toml).

### Project structure

```text
mark/
├── Cargo.toml
├── Makefile
├── clippy.toml
├── src/
│   ├── core/
│   │   └── lib.rs     # Pure logic and unit tests
│   └── shell/
│       └── main.rs    # Argument parsing, output, and exit codes
└── tests/
    └── cli.rs         # End-to-end CLI tests
```
