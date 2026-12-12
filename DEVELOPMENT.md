<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Development

The minimum Rust version is 1.89 (`rust-version` in `Cargo.toml`).

- `make ci` runs `cargo fmt --check`, `cargo clippy -D warnings` and `cargo test --locked`.
- `make check-docs` checks the README headings, the PR template copy and the version carriers.
- `make demo` renders `.github/demo.gif` from `.github/demo.tape` with [VHS](https://github.com/charmbracelet/vhs).
