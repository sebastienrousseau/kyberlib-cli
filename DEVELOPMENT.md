<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

The minimum Rust version is 1.89 (`rust-version` in `Cargo.toml`).

| Target | Runs |
| :--- | :--- |
| `make` / `make build` | `cargo build --release --locked` |
| `make test` | `cargo test --locked`: unit tests in `src/lib.rs` and end-to-end tests in `tests/cli.rs` and `tests/man.rs` |
| `make lint` | `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -- -D warnings` |
| `make ci` | `make lint`, then `make test` |
| `make coverage` | `cargo llvm-cov --locked --summary-only --fail-under-lines 80` (needs cargo-llvm-cov) |
| `make check-docs` | README headings, PR template copy and version carriers |
| `make man` | Compares `man/kyberlib-cli.1` with `kyberlib-cli --help` |
| `make man-check` | Installs into `target/stage` and fails when the page is missing or `man` warns |
| `make install` | Builds, then installs the binary to `$(DESTDIR)$(BINDIR)` (default `/usr/local/bin`) and the manual page to `$(DESTDIR)$(MANDIR)` |
| `make uninstall` | Removes the installed binary and the manual page |
| `make demo` | Renders `.github/demo.gif` from `.github/demo.tape` with [VHS](https://github.com/charmbracelet/vhs) |

`CARGO`, `INSTALL`, `PREFIX`, `BINDIR`, `MANDIR` and `DESTDIR` can be overridden on the command line.

## CI

`.github/workflows/ci.yml` runs on every pull request to `main` and every push to `main` and `feat/**`:

- **Build and test**: `cargo build --locked` and `cargo test --locked` with `RUSTFLAGS="-D warnings"`.
- **Rust lint**: rustfmt, clippy with `-D warnings`, and a check that `src/lib.rs` and `src/main.rs` keep `#![forbid(unsafe_code)]`.
- **Manual page**: `make man-check`.
- **MSRV**: `cargo test --locked` on the `rust-version` in `Cargo.toml`.
- **Coverage**: `cargo llvm-cov`, failing below 80% line coverage.
- **Branch coverage**: `cargo llvm-cov --branch` on nightly, failing below 80% branch coverage.
- **DCO sign-off** (pull requests): every non-bot commit carries `Signed-off-by`.
- **Docs & compliance lint**, **REUSE 3.3 lint** and, on pull requests, **Dependency review**.

`.github/workflows/cifuzz.yml` runs ClusterFuzzLite on pull requests. Its target, `fuzz_cli_parse`, feeds arbitrary bytes to `parse_mode` and, as key presses, to `TuiModel::update`.
