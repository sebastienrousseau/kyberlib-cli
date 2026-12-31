<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Architecture

`kyberlib-cli` is a binary, `src/main.rs`, over an unpublished library target, `src/lib.rs`, which holds all of the logic so the fuzz target can call it. `main` only calls `parse_mode` on the arguments and runs the chosen mode. It depends on `kyberlib` 0.0.27 for ML-KEM, `petitcarnets` 0.0.11 for the terminal UI, and `rand` 0.8 for `thread_rng`.

- **Default mode** (no arguments, or any first argument that is not named here): `default_round_trip` runs `MlKem768::generate`, then `encapsulate` and `decapsulate`, and compares the two shared secrets; `main` asserts the result and prints one line on standard output.
- **`tui` mode**: a `petitcarnets` model, `TuiModel`, holds the selected parameter set, the last result, the first 8 bytes of the last shared secret in hex, and a run counter. `run_handshake` runs the same round trip for `MlKem512`, `MlKem768` or `MlKem1024`. The key, ciphertext and decapsulation key sizes shown on the cards are constants in `ParamSet::sizes`.

`--help` and `--version` print their text and stop; `man/kyberlib-cli.1` is the manual page. No mode reads or writes files, or outputs key material. `fuzz/` holds one ClusterFuzzLite target, `fuzz_cli_parse`, which calls kyberlib-cli's own code: it splits each input into an argument list for `parse_mode`, and turns up to 64 of its bytes into key presses for `TuiModel::update`, failing if the screen ever shows `FAIL` or anything panics.

Tests: unit tests at the bottom of `src/lib.rs` drive `TuiModel::update` and `TuiModel::view` directly; `tests/cli.rs` runs the compiled binary. The security argument is in [ASSURANCE-CASE.md](ASSURANCE-CASE.md).
