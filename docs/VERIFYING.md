<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Verifying Releases and Commits

`kyberlib-cli` is not published to crates.io or any other registry. A
release is a GitHub release that
[`.github/workflows/release.yml`](../.github/workflows/release.yml)
creates when a signed `v<VERSION>` tag is pushed. It attaches two assets:

- `kyberlib-cli-v<VERSION>.tar.gz`: the source tree at the tag, written by
  `git archive`.
- `SHA256SUMS`: the SHA-256 of that archive.

There are no prebuilt binaries, SBOMs, SLSA provenance or Cosign
signatures, and the two assets are not signed themselves. What is signed
is the release tag: an annotated tag signed with one of the SSH keys in
[`KEYS.asc`](../KEYS.asc). The steps below check the download, check the
tag's signature, and then check that the archive holds exactly the
signed tag's tree.

Replace `0.0.26` with the version you are verifying.

## 1. Download the release assets

```bash
mkdir kyberlib-cli-release && cd kyberlib-cli-release
gh release download v0.0.26 -R sebastienrousseau/kyberlib-cli
```

## 2. Verify the SHA-256 checksum

```bash
shasum -a 256 -c SHA256SUMS
```

`SHA256SUMS` comes from the same release as the archive, so this step
catches a corrupted download, not a replaced release. Steps 3 and 4
cover that.

## 3. Verify the signed tag

```bash
git clone https://github.com/sebastienrousseau/kyberlib-cli.git
cd kyberlib-cli
git -c gpg.ssh.allowedSignersFile=KEYS.asc verify-tag v0.0.26
```

A good tag prints
`Good "git" signature for sebastienrousseau@users.noreply.github.com`
and the ED25519 key fingerprint. The keys in `KEYS.asc` are the SSH
signing keys registered on the maintainer's GitHub account; to check
that against GitHub rather than the repository, list them with:

```bash
gh api users/sebastienrousseau/ssh_signing_keys --jq '.[].key'
```

## 4. Check the archive against the signed tag

From the clone, rebuild the archive's tar stream from the tag and
compare it with the downloaded one:

```bash
git archive --format=tar --prefix=kyberlib-cli-v0.0.26/ v0.0.26 | shasum -a 256
gzip -dc ../kyberlib-cli-v0.0.26.tar.gz | shasum -a 256
```

The two hashes are the same. Another Git version can write a different
tar stream for the same tree; if the hashes differ, compare the files
instead:

```bash
mkdir ../from-tag ../from-release
git archive --prefix=kyberlib-cli-v0.0.26/ v0.0.26 | tar -x -C ../from-tag
tar -xzf ../kyberlib-cli-v0.0.26.tar.gz -C ../from-release
diff -r ../from-tag ../from-release && echo identical
```

The archive includes `Cargo.lock`, so `cargo build --release --locked`
in the extracted tree builds with the dependency versions CI tested.

## 5. Verify Git commits

Changes reach `main` through pull requests merged on GitHub, so the
commits on `main`, including the one each release tag points to, are
signed by GitHub's web-flow key (GPG key ID `B5690EEEBB952194`), not by
a key in `KEYS.asc`. To check them, import GitHub's public key and
verify:

```bash
curl -fsSL https://github.com/web-flow.gpg | gpg --import
git verify-commit 'v0.0.26^{commit}'
git log --show-signature -n 5
```

`gpg` warns that the key is not certified with a trusted signature
until you certify it; the signature is good when it reports
`Good signature from "GitHub <noreply@github.com>"` from the key ending
in `B5690EEEBB952194`.

The release tag is the maintainer's signature over the released commit;
step 3 is the check that ties a release to `KEYS.asc`.
