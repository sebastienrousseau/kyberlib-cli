<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->
<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->

<p align="center">
  <img src="https://cloudcdn.pro/kyberlib/v1/logos/kyberlib.svg" alt="kyberlib-cli logo" width="128" />
</p>

<h1 align="center">kyberlib-cli</h1>

<p align="center">
  Experimental preview: a terminal program that runs a FIPS 203 ML-KEM round trip with kyberlib. Built from source; not published to any registry.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/kyberlib-cli/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/kyberlib-cli/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/kyberlib-cli"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/kyberlib-cli?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/MSRV-1.89-93450a.svg?style=for-the-badge&logo=rust" alt="Minimum Rust version: 1.89" height="28" /></a>
</p>

---

kyberlib-cli 0.0.27 is an experimental preview built on [kyberlib](https://github.com/sebastienrousseau/kyberlib) 0.0.27. Run with no arguments, it generates an ML-KEM-768 key pair, encapsulates a shared secret to the encapsulation key, decapsulates it with the decapsulation key, checks that both shared secrets match, and prints one line. Run as `kyberlib-cli tui`, it opens an interactive terminal UI that runs the same round trip for ML-KEM-512, ML-KEM-768 and ML-KEM-1024. Its only options are `--help` and `--version`. It reads and writes no files, and does not output keys. It is not published to crates.io or any other registry: build it from source.

---

## Contents

**Getting started**

- [Install](#install): build from source
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): the two ways to run it

**The kyberlib ecosystem**

- [The kyberlib ecosystem](#the-kyberlib-ecosystem): the library and the tools built around it

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): what the preview does, and what is planned
- [Ecosystem comparison](#ecosystem-comparison): none for this preview
- [Benchmarks](#benchmarks): none for this preview
- [Features](#features): the two modes in detail
- [Configuration](#configuration): none
- [Examples](#examples): sample runs

**Operational**

- [When not to use kyberlib-cli](#when-not-to-use-kyberlib-cli): limitations
- [Development](#development): make targets and CI
- [Security](#security): reporting and posture
- [Documentation](#documentation): reference docs
- [Stability guarantees](#stability-guarantees): SemVer policy
- [License](#license)

---

## Install

### From source

kyberlib-cli is not on crates.io. Build it from a clone:

```sh
git clone https://github.com/sebastienrousseau/kyberlib-cli.git
cd kyberlib-cli
cargo build --release
```

The binary is `target/release/kyberlib-cli`. `cargo run --release` builds and runs it in one step. `make install` installs the binary and its manual page (`man kyberlib-cli`) under `/usr/local`, or under `PREFIX` if you set it.

To check a downloaded release's source archive against its signed tag, see [`docs/VERIFYING.md`](docs/VERIFYING.md).

---

## Requirements

- Rust 1.89 or later. Built and tested with Rust 1.89.0 and 1.100.1 on Linux (x86_64); other platforms have not been tested.
- A terminal that handles ANSI escape sequences, for the `tui` mode.

---

## Quick Start

```sh
cargo run --release
```

Prints:

```text
ML-KEM-768 keypair + handshake verified (run `kyberlib-cli tui` for interactive TUI)
```

```sh
cargo run --release -- tui
```

Opens the terminal UI. Press Enter to run a round trip for the selected parameter set, Tab to move to the next set, and q to quit.

---

## The kyberlib ecosystem

kyberlib is one library and the tools built around it, all at version
0.0.27. `kyberlib`, `kyberlib-simd` and `kyberlib-wasm` are on crates.io.
`kyberlib-hybrid` and `kyberlib-pkcs8` are complete but stay
unpublished until the third-party audit. The CLI, the C library and the
two SDKs are experimental previews: built from source, not published,
and smaller than the library, as each row says.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [`kyberlib`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib) | FIPS 203 ML-KEM-512, -768 and -1024; typed `KemCore` API; optional `fips` backend. On crates.io | Any Rust program that needs post-quantum key exchange |
| [`kyberlib-wasm`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-wasm) | `wasm-bindgen` bindings for ML-KEM-768. On crates.io; no npm package | Browsers, Node.js, Deno, Cloudflare Workers |
| [`kyberlib-hybrid`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-hybrid) | RFC 10024 TLS hybrid groups X25519MLKEM768, SecP256r1MLKEM768 and SecP384r1MLKEM1024, and the X-Wing KEM. Unpublished until the audit | TLS stacks; HPKE-style protocols that need one hybrid secret |
| [`kyberlib-pkcs8`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-pkcs8) | RFC 9935 PKCS#8, SubjectPublicKeyInfo and PEM, including encrypted PKCS#8. Unpublished until the audit | Key files that OpenSSL 3.5 reads and writes |
| [`kyberlib-cli`](https://github.com/sebastienrousseau/kyberlib-cli) | Experimental preview: runs an ML-KEM-768 round trip, and all three parameter sets in an interactive terminal UI. Build from source | Trying kyberlib from a terminal |
| [`kyberlib-c`](https://github.com/sebastienrousseau/kyberlib-c) | Experimental preview: a C ABI with one function, which checks that an ML-KEM-768 encapsulation key is 1,184 bytes long (no FIPS 203 modulus check yet). Build from source | Early C integration testing |
| [`kyberlib-sdk-python`](https://github.com/sebastienrousseau/kyberlib-sdk-python) | Experimental preview: checks ML-KEM-768 key lengths in pure Python; it does not call kyberlib yet. Build from source | Following the Python API as it takes shape |
| [`kyberlib-sdk-typescript`](https://github.com/sebastienrousseau/kyberlib-sdk-typescript) | Experimental preview: checks ML-KEM-768 key lengths in TypeScript; it does not call `kyberlib-wasm` yet. Build from source | Following the TypeScript API as it takes shape |
| [kyberlib.com](https://kyberlib.com/) | Project website ([source](https://github.com/sebastienrousseau/kyberlib.github.io)) | Guides, security notes and the changelog |
| [docs.kyberlib.com](https://docs.kyberlib.com/kyberlib/index.html) | API reference for every crate in the workspace | Looking up types and functions |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Round trip | ML-KEM-768 key generation, encapsulation, decapsulation and shared-secret check, run with no arguments | Available |
| Terminal UI | The same round trip for ML-KEM-512, -768 and -1024, chosen interactively (`kyberlib-cli tui`) | Available |
| Subcommands | `keygen`, `encaps` and `decaps` that read and write key and ciphertext files | Planned |
| Key formats | PKCS#8, SubjectPublicKeyInfo and PEM inspection | Planned |

---

## Ecosystem comparison

kyberlib-cli is a preview that demonstrates kyberlib, and it has not been compared with other ML-KEM command-line tools. For how the kyberlib library compares with other ML-KEM implementations, see [kyberlib docs/COMPARISON.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/COMPARISON.md).

---

## Benchmarks

kyberlib-cli has no benchmarks of its own. The library's measurements are in [kyberlib docs/BENCHMARKS.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/BENCHMARKS.md).

---

## Features

- **Default mode** (no arguments): generates an ML-KEM-768 key pair with the operating-system-seeded `rand::thread_rng`, encapsulates, decapsulates, and checks that both shared secrets are equal. On success it prints one line and exits with status 0; on a mismatch it panics. `--help` and `--version` print their text and stop. Other arguments are ignored.
- **`tui` mode**: three cards show ML-KEM-512, -768 and -1024 with their encapsulation key, ciphertext and decapsulation key sizes. Enter, g or Space runs a round trip for the selected set and shows `PASS` or `FAIL`, the first 8 bytes of the shared secret in hex, and a run counter. Tab, Right or l selects the next set; Left or h the previous one; q, Esc or Ctrl+C quits.
- Keys and shared secrets exist only in memory for one round trip; nothing is written to disk.

---

## Configuration

None. kyberlib-cli has no environment variables or configuration files, and its only options are `--help` and `--version`.

---

## Examples

There is no `examples/` directory. The two runs under [Quick Start](#quick-start) are the examples. A sample `tui` screen after one run:

```text
  kyberlib-cli · FIPS 203 ML-KEM Workbench

┌──────────────────┐╭──────────────────╮┌──────────────────┐
│ML-KEM-512        ││ML-KEM-768        ││ML-KEM-1024       │
│ek:800B  ct:768B  ││ek:1184B  ct:1088B││ek:1568B  ct:1568B│
│dk:1632B          ││dk:2400B          ││dk:3168B          │
└──────────────────┘╰──────────────────╯└──────────────────┘

╭────────────────────────────────────────────────────────────╮
│PASS  ML-KEM-768  ss[0..8]=16b2a3b424e5af24…  (run #1)      │
╰────────────────────────────────────────────────────────────╯

  tab / ← / →  parameter set   ·   enter / g  run handshake   ·   q  quit
```

---

## When not to use kyberlib-cli

- To generate, store or exchange real keys. It cannot: it has no subcommands, does not output keys, and reads and writes no files. Use the [kyberlib](https://github.com/sebastienrousseau/kyberlib) library directly.
- When you need PKCS#8 or PEM key files. That support is planned, not present; the library side is [`kyberlib-pkcs8`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-pkcs8).
- When the screen may be recorded or shared: `tui` mode shows the first 8 bytes of each shared secret.
- When you need a supported tool. This is a pre-1.0 (`0.0.27`) experimental preview with one maintainer, and it has not been audited.
- In `tui` mode, after you select another parameter set, the result line names the new set but still shows the previous run's result until you run again.

---

## Development

```bash
make ci          # cargo fmt --check, cargo clippy -D warnings, cargo test --locked
make coverage    # cargo llvm-cov, fails below 80% line coverage
make check-docs  # README headings, PR template sync, version carriers
```

The tests are 12 unit tests in `src/lib.rs` (argument dispatch, the round trip for all three parameter sets, every key binding, the rendered screen) and 3 end-to-end tests in `tests/cli.rs` that run the binary (default mode, ignored arguments, and `tui` with no terminal), and 3 in `tests/man.rs` that compare the manual page with the program. CI (`.github/workflows/ci.yml`) builds and tests with warnings denied, runs clippy, tests on the MSRV, gates line and branch coverage at 80%, checks DCO sign-off, and runs the docs check, markdownlint, REUSE lint and, on pull requests, dependency review. [`DEVELOPMENT.md`](DEVELOPMENT.md) lists every job and make target. ClusterFuzzLite runs on pull requests with one target, `fuzz_cli_parse`, which feeds arbitrary bytes to kyberlib-cli's argument dispatch and, as key presses, to the TUI model.

---

## Security

kyberlib-cli 0.0.18 depended on kyberlib 0.0.18, which is affected by GHSA-h7mh-pvcw-w44r (secret-dependent branches at some optimisation levels, fixed in kyberlib 0.0.19). kyberlib-cli 0.0.27 depends on kyberlib 0.0.27.

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [`DEVELOPMENT.md`](DEVELOPMENT.md)
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- [`docs/ASSURANCE-CASE.md`](docs/ASSURANCE-CASE.md): threat model and security argument
- [`docs/VERIFYING.md`](docs/VERIFYING.md): check a release against its signed tag
- [`docs/ROADMAP.md`](docs/ROADMAP.md)
- [`GOVERNANCE.md`](GOVERNANCE.md)
- [`CHANGELOG.md`](CHANGELOG.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

---

## Stability guarantees

`0.0.x` SemVer: the patch version is the breaking axis until `1.0.0`. The preview has no stable interface yet: its output text, key bindings and modes may change in any release.

---

## License

Dual-licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT).

### Independence disclaimer

kyberlib is an independent open-source project maintained in a personal capacity. It is not affiliated with or endorsed by any employer.
