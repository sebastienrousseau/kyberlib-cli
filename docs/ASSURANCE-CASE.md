<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Assurance case

An assurance case is an argument, supported by evidence, that the
software is adequately secure for what it does. This one is short,
because the strongest claim this project makes is about what it
*cannot* do.

## What this software is

`kyberlib-cli` is an experimental preview: one binary, `src/main.rs`
over the logic in `src/lib.rs`, that runs a FIPS 203 ML-KEM round trip with the
[kyberlib](https://github.com/sebastienrousseau/kyberlib) crate. With no
arguments it runs ML-KEM-768 once and prints one line. As
`kyberlib-cli tui` it opens a terminal UI that runs the same round trip
for ML-KEM-512, -768 and -1024. See
[ARCHITECTURE.md](ARCHITECTURE.md).

## Threat model

### What it consumes

| Input | Source | How it is handled |
| :--- | :--- | :--- |
| Command-line arguments | The user | Only the first argument is read, and only compared for equality with `tui`, `-h`, `--help`, `-V` and `--version`; anything else selects the default mode |
| Key presses | The terminal, decoded by `petitcarnets` | Matched against a fixed list of key names; every other event is ignored |
| Randomness | `rand::thread_rng`, seeded from the operating system | Passed to kyberlib for key generation and encapsulation |

It reads no files, opens no network connections, takes no
configuration, has no options but `--help` and `--version`, and accepts no key, ciphertext or other data from
outside the process.

### What it produces

- Default mode: one fixed line on standard output, exit status 0. A
  shared-secret mismatch panics, with a non-zero exit status.
- `tui` mode: fixed text, the parameter-set sizes (constants), `PASS` or
  `FAIL`, a run counter, and the first 8 bytes of the last shared secret
  in hex.

Keys, ciphertexts and full shared secrets exist only in memory for the
length of one round trip and are never printed or written.

### Attacker goals considered

- Make the program corrupt memory or run attacker-chosen code through
  its arguments or key presses.
- Recover key material or a full shared secret from what the program
  shows or writes.
- Inject terminal escape sequences through rendered text.
- Ship a vulnerable or tampered dependency through the build.

## Trust boundaries

1. **User and terminal to process.** Arguments and key presses cross
   here. Both are compared against fixed strings; neither is parsed,
   stored, or echoed.
2. **Process to kyberlib.** kyberlib is trusted for the correctness and
   constant-time behaviour of ML-KEM. Its own assurance (NIST ACVP
   vectors, fuzzing, side-channel review) is documented in that
   repository, and its vulnerabilities are reported there.
3. **Process to the operating system.** The only system services used
   are the random-number source, standard output and the terminal.
4. **Build to dependencies.** `Cargo.lock` fixes every crate version,
   CI builds with `--locked`, and the dependency review job flags any
   new dependency with a known advisory.

## Secure design principles

- **Economy of mechanism.** One source file, no options but `--help`
  and `--version`, no configuration, and three runtime dependencies (`kyberlib`,
  `petitcarnets`, `rand`).
- **Fail-safe defaults.** An unknown argument selects the default
  round trip, which needs no input. A failed key generation or
  encapsulation panics instead of continuing with a partial result.
- **Least privilege.** The program needs no privileges, files, network
  or environment configuration to run.
- **Open design.** ML-KEM is a public standard (FIPS 203), and all of
  the code is public. Nothing depends on the secrecy of the design.
- **Minimise attack surface.** No data from outside the process reaches
  the cryptography: keys and ciphertexts are generated in the process
  and consumed there.
- **Psychological acceptability.** The 8-byte shared-secret preview in
  `tui` mode is called out in the README under "When not to use
  kyberlib-cli", so a user knows not to record the screen.

## Common weaknesses countered

| Weakness | Countermeasure |
| :--- | :--- |
| CWE-119, CWE-787: memory corruption | Safe Rust; `src/lib.rs` and `src/main.rs` are `#![forbid(unsafe_code)]`, checked in CI |
| CWE-20: improper input validation | Arguments and keys are only compared with fixed strings; nothing is parsed |
| CWE-200, CWE-532: exposure of sensitive information | Keys, ciphertexts and full shared secrets are never printed, logged or written; only an 8-byte prefix is shown, and that is documented |
| CWE-330, CWE-338: weak randomness | `rand::thread_rng`, a cryptographically secure generator seeded from the operating system |
| CWE-208: timing side channel | Delegated to kyberlib, which fixed GHSA-h7mh-pvcw-w44r in 0.0.19; this crate pins kyberlib 0.0.27 |
| CWE-150: escape-sequence injection | Rendered text is constant strings, numbers and hex digits; no user-supplied text is drawn |
| CWE-1395: vulnerable third-party component | `Cargo.lock` with `--locked`, Dependabot updates, and the dependency review job on every pull request |

## The evidence

- `#![forbid(unsafe_code)]` in `src/lib.rs` and `src/main.rs`, checked
  by the `Rust lint` CI job.
- 18 tests: 12 unit tests in `src/lib.rs` over argument dispatch, the
  round trip for all three parameter sets, every key binding, the
  parameter-set sizes and the rendered screen, 3 end-to-end tests in `tests/cli.rs` that run
  the compiled binary (default mode, ignored arguments, and `tui` mode
  without a terminal, which must exit 1 with an error), and 3 tests in
  `tests/man.rs` that compare the manual page with the program.
- Line coverage gated at 80% and branch coverage gated at 80% in CI
  (`cargo llvm-cov`).
- `cargo clippy --all-targets -- -D warnings` and
  `RUSTFLAGS="-D warnings"` on every pull request.
- ClusterFuzzLite on every pull request, with AddressSanitizer. Its one
  target, `fuzz_cli_parse`, feeds arbitrary bytes to kyberlib-cli's own
  input handling: as an argument list to `parse_mode`, and as up to 64
  key presses to `TuiModel::update`, failing on a panic or a `FAIL`
  result.

## What this case does *not* claim

- It does not claim that key material is wiped from memory after use.
- It does not claim the correctness or constant-time behaviour of
  kyberlib, `petitcarnets`, `rand` or the compiler; those are trusted.
- It does not cover the `tui` mode's main loop under a real terminal:
  the model's `update` and `view` are tested directly, and CI runs
  `kyberlib-cli tui` only without a terminal, where it must fail
  cleanly.
- It does not claim independent review. The project has one maintainer
  and no third party has audited it.

## Reporting a problem with this case

If you can make the program act against a claim above, that is a
vulnerability. See [SECURITY.md](../SECURITY.md).
