# Changelog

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
