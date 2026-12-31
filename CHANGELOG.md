<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Changelog

## [Unreleased]

### Added

- **Manual page**: `man kyberlib-cli`, installed by `make install`. It is
  written by hand, because the program reads its own arguments;
  `tests/man.rs` compares it with `--help` both ways, and `make
  man-check`, which CI runs, fails when the page is missing or `man`
  warns.
- **`--help` (`-h`) and `--version` (`-V`)**. They ran the round trip
  before, like any other argument.

### Changed

- CI: `github/codeql-action/upload-sarif` 4.39.7, from Dependabot
  (#17).
- `taiki-e/install-action` 2.91.3 in CI and the OSS-Fuzz Rust base
  image digest, from Dependabot (#20, #22).

### Fixed

- `KEYS.asc` lists the two ECDSA signing keys registered on GitHub.
  It lacked the one that signs `v0.0.26` and `v0.0.27`, so
  `git verify-tag` against it failed for both tags.

## [0.0.27] - 2026-12-17

### Fixed

- Release notes list every pull request merged since the previous tag
  (title, author and link, from the GitHub API) instead of one
  "Lockstep release" line, and the checksums include `SHA256SUMS`
  itself, as the release standard requires. `make check-docs` and CI
  run `scripts/test_release_notes.py`. The 0.0.25 and 0.0.26 release
  notes were corrected by hand.

### Changed

- Version 0.0.27, in lockstep with the kyberlib family, built on
  kyberlib 0.0.27.
- Dependencies, from Dependabot: the OSS-Fuzz Rust base image digest
  (#13), and `dtolnay/rust-toolchain` (new `master` pin) and
  `taiki-e/install-action` 2.91.1 in CI (#14).

## [0.0.26] - 2026-12-17

### Changed

- **kyberlib 0.0.26**: depend on `kyberlib` 0.0.26 (was 0.0.25), in the crate and in the fuzz target. `Cargo.lock` gains `kyberlib-simd` 0.0.26, kyberlib's new SIMD kernel crate, on by default. The release workflow's dry-run version is 0.0.26.

### Added

- **CI builds and tests the Rust code**: new jobs build and test with `RUSTFLAGS="-D warnings"`, run rustfmt and clippy with `-D warnings`, test on the MSRV (1.89), gate line and branch coverage at 80% with `cargo llvm-cov`, and check DCO sign-off on pull requests.
- **Tests**: 10 more unit tests (argument dispatch, key bindings, rendered screen, parameter-set sizes) and 3 end-to-end tests in `tests/cli.rs`.
- **Project documents**: `DCO`, `docs/ASSURANCE-CASE.md`, `docs/ROADMAP.md`; `GOVERNANCE.md` states roles, access continuity and the bus factor; `CONTRIBUTING.md` states the test policy, code review standards and DCO sign-off; `SECURITY.md` states how reporters are credited.
- **Make targets**: `build`, `test`, `lint`, `fmt-check`, `clippy`, `coverage`, `install` and `uninstall`, with overridable `CARGO`, `INSTALL`, `PREFIX`, `BINDIR` and `DESTDIR`.
- **`docs/VERIFYING.md`**: how to check a release's source archive against `SHA256SUMS` and against the SSH-signed release tag, using the keys in `KEYS.asc`.

### Fixed

- **Space in `tui` mode**: Space now runs a round trip. The key was matched as `" "`, which a `petitcarnets` key never equals (it is written `"space"`), so the binding never fired.
- **`make install`** installs the binary; it created the directory only.
- **Pre-commit hooks**: `make fmt-check` and `make clippy` exist; the `kyberslash-guard` and `non-exhaustive-guard` hooks, which called targets this repository does not have, are removed.

### Security

- **`#![forbid(unsafe_code)]`** in `src/lib.rs` and `src/main.rs`, checked in CI.
- **Fuzzing covers kyberlib-cli's own code**: the logic moved from `src/main.rs` into an unpublished library target, `src/lib.rs`, and `fuzz_cli_parse` now feeds arbitrary bytes to `parse_mode` and, as key presses, to the TUI model. It used to call only kyberlib's `MlKem768EncapKey::try_from_slice`.

## [0.0.25] - 2026-12-12

### Changed

- **Experimental preview**: the README now describes what the code does: an ML-KEM-768 round trip with no arguments, and the same round trip for all three parameter sets in `kyberlib-cli tui`. It is marked as an experimental preview, built from source and not published to any registry.
- **Ecosystem section**: replaced with the shared "The kyberlib ecosystem" text; `scripts/check_docs.py` expects the new heading.
- **Manifest**: `rust-version = "1.89"` and `publish = false` are declared in `Cargo.toml`.
- **Release workflow**: the dry-run version is 0.0.25.

### Removed

- **README claims**: the key-generation, encapsulation, decapsulation and PKCS#8 inspection the README described (the code has none of them; they are now listed as planned), the `cargo install kyberlib-cli` instructions, the crates.io and docs.rs badges, and the demo GIF served from `raw.githubusercontent.com`.

### Fixed

- **`make ci` and `make check-docs`**: GNU make read `GNUmakefile`, which has no `ci` or `check-docs` target; `GNUmakefile` now includes `Makefile`.
- **Formatting**: `src/main.rs` passes `cargo fmt --check` with the default rustfmt configuration.

### Security

- **kyberlib 0.0.25**: `kyberlib` is pinned to 0.0.25 (was 0.0.18), in the binary and in the fuzz crate. kyberlib 0.0.18 is affected by GHSA-h7mh-pvcw-w44r (secret-dependent branches at some optimisation levels, fixed in kyberlib 0.0.19).
- **Hygiene**: Dependabot version updates are configured for Cargo, GitHub Actions and Docker, the devcontainer base image is pinned by digest, and `SECURITY.md` states the supported version, response times and disclosure process.

## [0.0.18] - 2026-12-04

### Added

- **In lockstep with kyberlib 0.0.18**: Initial kyberlib-cli release aligned with the kyberlib FIPS 203 ML-KEM family.
- **ClusterFuzzLite & compliance**: Added continuous fuzzing, OpenSSF Scorecard, and sebastienrousseau/standards L2 gates.
