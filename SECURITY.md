<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Security Policy

## Supported versions

kyberlib-cli is an experimental preview. Only the latest `0.0.x` version receives security fixes.

| Version | Supported |
| :--- | :---: |
| `0.0.27` | Yes |
| `< 0.0.27` | No |

kyberlib-cli 0.0.18 depends on kyberlib 0.0.18, which is affected by GHSA-h7mh-pvcw-w44r (secret-dependent branches at some optimisation levels, fixed in kyberlib 0.0.19). kyberlib-cli 0.0.27 depends on kyberlib 0.0.26.

## Reporting a vulnerability

Do not open public issues for security bugs. Report them privately through [GitHub Security Advisories](https://github.com/sebastienrousseau/kyberlib-cli/security/advisories/new), with a description, the affected version or commit, and a reproducer if you have one. A vulnerability in the ML-KEM implementation itself belongs to [kyberlib](https://github.com/sebastienrousseau/kyberlib/blob/main/SECURITY.md).

## Response and disclosure

- Acknowledgement within 48 hours.
- Triage and severity within 7 days.
- Fix target within 30 days for critical issues.

Disclosure is coordinated: once a fix is available, a patched version and a GitHub security advisory are published.

## Credit

Reporters are credited by the name or handle they choose, in the GitHub security advisory's credits and in the `### Security` entry of [`CHANGELOG.md`](CHANGELOG.md) for the release with the fix. A reporter who prefers not to be named is not named. Credit is offered for every valid report, whatever its severity.
