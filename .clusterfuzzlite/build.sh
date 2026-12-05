#!/bin/bash -eu
cd "$SRC/kyberlib-cli/fuzz"
cargo fuzz build -O
cp target/x86_64-unknown-linux-gnu/release/fuzz_* "$OUT/" 2>/dev/null || true
