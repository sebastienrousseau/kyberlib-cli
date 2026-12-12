<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Architecture

`kyberlib-cli` is one binary, `src/main.rs`, with no library target. It depends on `kyberlib` 0.0.25 for ML-KEM, `petitcarnets` 0.0.11 for the terminal UI, and `rand` 0.8 for `thread_rng`.

- **Default mode** (no arguments, or any first argument other than `tui`): `MlKem768::generate`, then `encapsulate` and `decapsulate`, then an `assert_eq!` on the two shared secrets and one line on standard output.
- **`tui` mode**: a `petitcarnets` model, `TuiModel`, holds the selected parameter set, the last result, the first 8 bytes of the last shared secret in hex, and a run counter. `run_handshake` runs the same round trip for `MlKem512`, `MlKem768` or `MlKem1024`. The key, ciphertext and decapsulation key sizes shown on the cards are constants in `ParamSet::sizes`.

No mode reads or writes files, takes options, or outputs key material. `fuzz/` holds one ClusterFuzzLite target, `fuzz_cli_parse`, which calls kyberlib's `MlKem768EncapKey::try_from_slice`; it does not exercise kyberlib-cli code.
