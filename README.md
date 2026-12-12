<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

<p align="center">
  <img src="https://cloudcdn.pro/kyberlib/v1/logos/kyberlib.svg" alt="kyberlib-cli logo" width="128" />
</p>

<h1 align="center">kyberlib-cli</h1>

<p align="center">
  Command-line tool for FIPS 203 ML-KEM key generation, encapsulation, decapsulation, and PKCS#8 inspection.
</p>

<p align="center">
  <a href="https://github.com/sebastienrousseau/kyberlib-cli/actions"><img src="https://img.shields.io/github/actions/workflow/status/sebastienrousseau/kyberlib-cli/ci.yml?style=for-the-badge&logo=github" alt="Build" height="28" /></a>
  <a href="https://crates.io/crates/kyberlib-cli"><img src="https://img.shields.io/crates/v/kyberlib-cli.svg?style=for-the-badge&color=fc8d62&logo=rust" alt="Registry" height="28" /></a>
  <a href="https://docs.rs/kyberlib-cli"><img src="https://img.shields.io/docsrs/kyberlib-cli?style=for-the-badge&labelColor=555555" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/sebastienrousseau/kyberlib-cli"><img src="https://img.shields.io/ossf-scorecard/github.com/sebastienrousseau/kyberlib-cli?style=for-the-badge&label=OpenSSF%20Scorecard&logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-Apache--2.0%20OR%20MIT-blue.svg?style=for-the-badge" alt="License: Apache-2.0 OR MIT" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/MSRV-1.89-93450a.svg?style=for-the-badge&logo=rust" alt="Minimum Rust version: 1.89" height="28" /></a>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/sebastienrousseau/kyberlib-cli/main/.github/demo.gif" alt="kyberlib-cli terminal demo" width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install): package installation
- [Requirements](#requirements): toolchain floor, platforms
- [Quick Start](#quick-start): minimal runnable example

**The kyberlib-cli ecosystem**

- [The kyberlib-cli ecosystem](#the-kyberlib-cli-ecosystem): sibling crates and SDKs

**Library reference**

- [Capabilities at a glance](#capabilities-at-a-glance): supported operations
- [Ecosystem comparison](#ecosystem-comparison): comparison matrix
- [Benchmarks](#benchmarks): reference performance
- [Features](#features): capability list
- [Configuration](#configuration): toolchain and build options
- [Examples](#examples): runnable examples

**Operational**

- [When not to use kyberlib-cli](#when-not-to-use-kyberlib-cli): limitations
- [Development](#development): make targets and CI
- [Security](#security): reporting and posture
- [Documentation](#documentation): reference docs
- [Stability guarantees](#stability-guarantees): SemVer policy
- [License](#license)

---

## Install

### As a library

```sh
cargo install kyberlib-cli --locked
```

---

## Requirements

Minimum Rust version: 1.89 on Linux, macOS, and Windows.

---

## Quick Start

```sh
kyberlib-cli keygen --param ml-kem-768 --out key.pem
```

---

## The kyberlib-cli ecosystem

Part of the [kyberlib](https://github.com/sebastienrousseau/kyberlib) FIPS 203 ML-KEM family.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [kyberlib](https://github.com/sebastienrousseau/kyberlib) | Pure-Rust FIPS 203 ML-KEM core | Rust applications and libraries |
| [kyberlib-cli](https://github.com/sebastienrousseau/kyberlib-cli) | FIPS 203 ML-KEM CLI | Terminal and CI workflows |
| [kyberlib-c](https://github.com/sebastienrousseau/kyberlib-c) | C-FFI `cdylib` and headers | C/C++ and system libraries |
| [kyberlib-sdk-python](https://github.com/sebastienrousseau/kyberlib-sdk-python) | Python SDK | Python services |
| [kyberlib-sdk-typescript](https://github.com/sebastienrousseau/kyberlib-sdk-typescript) | TypeScript SDK | Node.js and browser apps |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| FIPS 203 ML-KEM | ML-KEM-512, -768, -1024 | Supported |
| Fuzzing | ClusterFuzzLite PR gate | Active |

---

## Ecosystem comparison

See [kyberlib docs/COMPARISON.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/COMPARISON.md).

---

## Benchmarks

See [kyberlib docs/BENCHMARKS.md](https://github.com/sebastienrousseau/kyberlib/blob/main/docs/BENCHMARKS.md).

---

## Features

Pure-Rust FIPS 203 ML-KEM interoperability across targets.

---

## Configuration

Standard toolchain configuration via manifest and `Makefile`.

---

## Examples

See tests and `fuzz/` targets in this repository.

---

## When not to use kyberlib-cli

Pre-1.0 (`0.0.18`); not yet independently audited.

---

## Development

```bash
make ci
make check-docs
```

---

## Security

Report vulnerabilities according to [`SECURITY.md`](SECURITY.md).

---

## Documentation

- [`DEVELOPMENT.md`](DEVELOPMENT.md)
- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- [`CHANGELOG.md`](CHANGELOG.md)
- [`CONTRIBUTING.md`](CONTRIBUTING.md)

---

## Stability guarantees

`0.0.x` SemVer: the patch version is the breaking axis until `1.0.0`.

---

## License

Dual-licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT).

### Independence disclaimer

kyberlib is an independent open-source project maintained in a personal capacity. It is not affiliated with or endorsed by any employer.
