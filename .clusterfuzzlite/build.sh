#!/bin/bash -eu
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
cd "$SRC/kyberlib-cli/fuzz"
cargo fuzz build -O
cp target/x86_64-unknown-linux-gnu/release/fuzz_* "$OUT/" 2>/dev/null || true
