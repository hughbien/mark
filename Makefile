.PHONY: build release install run check test lint fmt md-lint md-fmt verify clean

build:
	cargo build

release:
	cargo build --release

install: release
	@mkdir -p "$${INSTALL_DIR:?Set INSTALL_DIR to the destination directory}"
	cp "$${CARGO_TARGET_DIR:-target}/release/mark" "$$INSTALL_DIR/"

run:
	@cargo run --quiet -- $(ARGS)

# make test                         # All tests
# make test ARGS=tests::            # Unit tests in tests module
# make test ARGS="--test cli"       # Integration tests in tests/cli.rs
# make test ARGS="--test cli single -- --exact"  # One integration test
test:
	cargo test $(ARGS)

# make check                    # Check all targets
# make check ARGS=--lib         # Library (src/core)
# make check ARGS="--bin mark"  # Binary (src/shell)
# make check ARGS="--test cli"  # Integration test (tests/cli.rs)
check:
	cargo check $(or $(ARGS),--all-targets)

# make lint                    # Lint all targets
# make lint ARGS=--lib         # Library (src/core)
# make lint ARGS="--bin mark"  # Binary (src/shell)
# make lint ARGS="--test cli"  # Integration test (tests/cli.rs)
lint:
	$(if $(ARGS),,cargo fmt --all --check)
	cargo clippy $(or $(ARGS),--all-targets) -- -D warnings

# make fmt                                       # Format all targets
# make fmt ARGS=src/core/lib.rs                  # One file
# make fmt ARGS="src/core/lib.rs tests/cli.rs"   # Multiple files
fmt:
ifeq ($(filter-out --check,$(ARGS)),)
	cargo fmt --all $(ARGS)
else
	rustfmt --edition 2024 --config skip_children=true $(ARGS)
endif

# make md-lint                              # Lint all Markdown files
# make md-lint ARGS=README.md               # One file
# make md-lint ARGS="README.md AGENTS.md"   # Multiple files
md-lint:
	rumdl check $(ARGS)

# make md-fmt                              # Format all Markdown files
# make md-fmt ARGS=README.md               # One file
# make md-fmt ARGS="README.md AGENTS.md"   # Multiple files
md-fmt:
	rumdl check --fix $(ARGS)

# Always run full lint and tests, even if ARGS is set.
verify: override ARGS :=
verify: lint test

clean:
	cargo clean
