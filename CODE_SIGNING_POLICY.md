# Code Signing Policy

Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

## Overview

This policy describes how official **Minesweeper RS** (`https://github.com/sswizzz/minesweeper-rs`) Windows release binaries are built and code-signed for end users.

## Code Signing & Publisher Information

- **Signing Service:** [SignPath.io](https://signpath.io)
- **Certificate Holder / Displayed Publisher:** **SignPath Foundation**
- **Scope:** Official portable Windows x64 executables (`minesweeper-rs-v*-windows-x64.exe`) published through GitHub Releases.

## Build Provenance

- All official signed binaries are compiled and packaged strictly from public source code on **GitHub Actions** ([`.github/workflows/release.yml`](.github/workflows/release.yml)), never from local developer workstations.
- Every release build automatically runs unit tests (`cargo test`) and `cargo clippy --all-targets -- -D warnings` before packaging and submitting the artifact to SignPath for signing.

## Team Roles & Repository Security

- **Authors / Committers / Reviewers / Maintainer:** `@sswizzz` (Project owner and sole maintainer of `sswizzz/minesweeper-rs`).
- **Authentication:** Two-factor authentication (2FA) is enforced on the GitHub repository owner account and SignPath accounts with release approval permissions.
- **License:** Open source under the **GNU Affero General Public License v3.0 (AGPL-3.0)** — see [LICENSE](LICENSE).

## Privacy Policy

**Minesweeper RS** runs 100% offline. It does not transmit any telemetry, analytics, crash reports, or user data over the network. User preferences (theme, language) and local Best Times are stored only on the user's device.
