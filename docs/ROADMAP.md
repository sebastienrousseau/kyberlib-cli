<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Roadmap

## Where this is

kyberlib-cli 0.0.26 is an experimental preview. It runs an ML-KEM-768
round trip with no arguments, and the same round trip for all three
parameter sets in `kyberlib-cli tui`. It reads and writes no files,
outputs no keys, and is not published to any registry. The version
tracks the [kyberlib](https://github.com/sebastienrousseau/kyberlib)
library it is built on.

## The order

These are the items marked "Planned" in the README's capability table,
in the order they are expected to land. None has a date.

**1. Fix the stale `tui` result line.** After you select another
parameter set, the result line names the new set but still shows the
previous run's result. It is listed under "When not to use
kyberlib-cli" until it is fixed.

**2. `keygen`, `encaps` and `decaps` subcommands.** Read and write key
and ciphertext files, so the tool can do real work rather than only
demonstrate a round trip. This is the change that adds file input, so
it also adds fuzz targets for the CLI's own parsing and updates the
[assurance case](ASSURANCE-CASE.md), whose threat model today assumes no
external data.

**3. PKCS#8, SubjectPublicKeyInfo and PEM inspection.** Built on
[`kyberlib-pkcs8`](https://github.com/sebastienrousseau/kyberlib/tree/main/crates/kyberlib-pkcs8),
which stays unpublished until the kyberlib third-party audit; this item
waits for it.

## What is deliberately absent

- **Key storage or management.** The tool will write key files when it
  has subcommands; keeping them safe is the caller's job.
- **Network protocols.** Hybrid TLS groups and X-Wing live in
  `kyberlib-hybrid`; a command-line tool is not the place to run a
  handshake with a peer.
- **Publishing to a registry** while the tool is a preview
  (`publish = false`).
