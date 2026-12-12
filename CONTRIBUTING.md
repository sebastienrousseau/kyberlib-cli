<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Contributing to kyberlib-cli

Contributions follow [`AGENTS.md`](AGENTS.md) and
[`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md). Open an issue to discuss a
larger change before starting it. Security bugs go through
[`SECURITY.md`](SECURITY.md), never a public issue.

## Getting set up

```sh
git clone https://github.com/sebastienrousseau/kyberlib-cli.git
cd kyberlib-cli
make test
```

You need Rust 1.89 or later. `make coverage` also needs
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov).

## Ground rules

- **No `unsafe`.** `src/lib.rs` and `src/main.rs` are `#![forbid(unsafe_code)]`,
  and CI checks that the attribute is there.
- **No new dependency without approval.** A new crate in `Cargo.toml`
  or `Cargo.lock` needs the maintainer's explicit approval in the pull
  request.
- **No warnings.** CI builds with `RUSTFLAGS="-D warnings"` and runs
  `cargo clippy --all-targets -- -D warnings`.

## Test policy

New or changed behaviour needs a test in the same pull request. A bug
fix comes with a test that fails before the fix and passes after it.

- Unit tests live in the `tests` module at the bottom of `src/lib.rs`.
  They drive `TuiModel` directly: key presses through `update`, the
  rendered screen through `view`.
- End-to-end tests live in `tests/cli.rs` and run the compiled binary.
- `make test` (`cargo test --locked`) runs both.
- Logic belongs in `src/lib.rs`, where the unit tests and the fuzz
  target `fuzz/fuzz_targets/fuzz_cli_parse.rs` can reach it; `src/main.rs`
  only dispatches.
- `make coverage` fails below 80% line coverage. CI runs the same gate,
  and a second job fails below 80% branch coverage (nightly
  `cargo llvm-cov --branch`).

## Before opening a pull request

```sh
make ci          # cargo fmt --check, cargo clippy -D warnings, cargo test --locked
make coverage    # line coverage of at least 80%
make check-docs  # README headings, PR template sync, version carriers
```

CI runs the same commands on every pull request.

## Signing off your work

Every commit must carry a `Signed-off-by` line:

```sh
git commit -s
```

The line certifies the [Developer Certificate of Origin](DCO): that you
wrote the change or have the right to submit it under this project's
licence (MIT OR Apache-2.0), and that your sign-off is part of a public
record. The `DCO sign-off` CI job checks every commit a pull request
adds; Dependabot commits are exempt.

## Commit messages

Use [Conventional Commits](https://www.conventionalcommits.org/), such
as `fix(tui): run a handshake on Space`. The body explains what was
wrong and why the change is right.

## Code review standards

Every change reaches `main` through a pull request. Before merging, the
maintainer checks that:

- every CI job is green: build and test, Rust lint, MSRV, coverage,
  branch coverage, DCO sign-off, docs and compliance lint, REUSE lint,
  dependency review and fuzzing;
- new or changed behaviour has a test in the same pull request;
- the change adds no `unsafe`, no unapproved dependency and no lint
  suppression without a written reason;
- no key material or shared secret beyond the documented 8-byte preview
  reaches the terminal, a file or a log;
- the README, `docs/` and `CHANGELOG.md` still describe what the code
  does.

The project has one maintainer, so the maintainer's own pull requests
are checked against the same list by the same person; there is no
second reviewer (see [GOVERNANCE.md](GOVERNANCE.md)).
