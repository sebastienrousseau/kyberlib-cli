<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Governance

`kyberlib-cli` is an experimental preview in the
[kyberlib](https://github.com/sebastienrousseau/kyberlib) ecosystem. It
has one maintainer.

## Roles and responsibilities

| Role | Held by | Responsible for |
| :--- | :--- | :--- |
| Project lead | Sebastien Rousseau | Merging changes, cutting releases, responding to vulnerability reports, and deciding scope |
| Contributor | Anyone opening a pull request | The change they propose, its tests, and the `Signed-off-by` line on each commit ([DCO](DCO)) |

There is no separate reviewer, release-manager or security-officer
role today, because there is one maintainer. Where this document names
a responsibility, the project lead holds it.

## Decision making

Changes arrive as pull requests against `main` and are merged by the
project lead once CI is green and the change meets the review standards
in [CONTRIBUTING.md](CONTRIBUTING.md). Disagreements are settled in the
pull request or the issue that prompted it. There is no voting
procedure, because there is no second voter; see *Bus factor* below.

## Bus factor

**The bus factor of this project is one.** That is a statement of
fact: a single person has commit access, merges pull requests and cuts
releases. Pull requests are not reviewed by a second person.

The mitigations are the ones available to a single-maintainer project:

- Everything needed to build, test and release is in the repository:
  `make ci` runs the Rust checks CI runs, and
  `.github/workflows/release.yml` builds a release from a tag. Neither
  depends on a machine only one person has.
- The licence is MIT OR Apache-2.0, so a fork needs no permission.
- Commits and release tags (from `v0.0.25`) are signed with the SSH
  keys listed in [KEYS.asc](KEYS.asc), so a successor can establish
  who wrote what and what shipped when.

## Access continuity

| Asset | Who holds it | If they are unavailable |
| :--- | :--- | :--- |
| GitHub repository | Project lead | The repository is public; anyone may fork it and continue under the licence |
| Commit and tag signing keys | Project lead | A successor signs with their own key; signatures already made stay verifiable against [KEYS.asc](KEYS.asc) |
| Package registries | Nobody | The crate is `publish = false` and is not on crates.io or any other registry, so there is no registry ownership to hand over |

If the project lead becomes unavailable for an extended period, the
honest expectation is that this repository stops receiving updates.
The public history and documentation are enough for someone else to
take it up, and the licence permits it. When a second maintainer joins,
they will be added to `KEYS.asc`, `SECURITY.md` and this file in one
recorded change, as the kyberlib core library's
[GOVERNANCE.md](https://github.com/sebastienrousseau/kyberlib/blob/main/GOVERNANCE.md)
describes.

## Becoming a maintainer

The project would benefit from a second maintainer. A contributor who
lands several substantive changes and wants commit access should open
an issue asking for it.
