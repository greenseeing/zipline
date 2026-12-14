# Changelog

All notable changes to zipline are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases before 0.1.8 predate this file and are not documented here.

## [0.2.3] - 2026-12-14

### Security
- anyhow 1.0.102 → 1.0.105 (RUSTSEC-2026-0190)
- rustix 1.1.4 → 1.1.6 (RUSTSEC-2026-0486)
- lru 0.16.4 → 0.18.5 (RUSTSEC-2026-0253), via ratatui 0.30.2
- serde_json 1.0.150 → 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650, RUSTSEC-2026-0659)

### Changed
- Minimum supported Rust is 1.88. ratatui 0.30.2 requires it; 0.30.0 already required 1.86, so the old 1.76 floor was already too low.
- Locked dependencies updated within their current ranges (libc 0.2.186 → 0.2.191, zeroize 1.9.0 → 1.9.2, ratatui 0.30.0 → 0.30.2).
- nix 0.31.3 → 0.32.0. `openpty` and `termios` are unchanged; the breaking changes are `accept` returning `OwnedFd` and `vmsplice` becoming unsafe, neither of which this crate calls.

### Fixed
- README pin example shows the current release, 0.2.3.

## [0.2.2] - 2026-08-18

### Changed
- `zipline update` and the README one-liner fetch `install.sh` from the latest
  release's assets instead of `raw.githubusercontent.com`, which GitHub
  rate-limits per IP for unauthenticated fetches (HTTP 429).
- The installer resolves the latest version from the `/releases/latest`
  redirect instead of the GitHub API, whose unauthenticated 60-per-hour budget
  is shared by everything on the same IP.

### Fixed
- When the release tag cannot be resolved, the installer names the endpoint and
  suggests pinning (`ZIPLINE_VERSION=x.y.z`) instead of asking "is the network
  up?", and `zipline update` includes the updater's exit status in its error.

## [0.2.1] - 2026-07-24

No functional changes to zipline itself — this release moves where it lives.

### Changed
- zipline is now hosted at [github.com/greenseeing/zipline](https://github.com/greenseeing/zipline);
  Codeberg's July 2026 Terms of Use disallow projects mostly written with
  generative-AI tools, so the repo, releases, and CI moved. Releases are now
  built by GitHub Actions from the same pinned `cargo-zigbuild` image, with the
  same asset names and per-file SHA-256 sums.
- `install.sh` and `zipline update` resolve releases from GitHub. Existing
  installs upgrade normally while the Codeberg repo still answers: its final
  commit carries this installer, which already points at GitHub. An install
  that misses that window just re-runs the one-liner from the README.

## [0.2.0] - 2026-07-09

### Changed
- Fresh installs now land in `~/.local/bin` instead of `/usr/local/bin` — no
  sudo needed for the binary. Existing installs keep upgrading in place
  wherever they already are.
- `install_binary` stages the download inside the target directory so the final
  replace is an atomic rename, sidestepping `ETXTBSY` when `zipline update`
  replaces its own running binary.

## [0.1.8] - 2026-07-09

No functional changes to zipline itself — this release changes how the binaries
are produced.

### Changed
- Releases are now built and published by Woodpecker CI on Codeberg. Previous
  releases were compiled by hand and uploaded manually; the published binaries
  now come from a tagged commit, with their SHA-256 sums generated in the same
  run. `install.sh` verifies those sums before installing, as it always has.
- The release build pins its toolchain image (`cargo-zigbuild` 0.23.0, Rust
  1.93.0) so a moving `latest` tag cannot change what a tagged release compiles
  to, and caps cargo at `-j 4` per Codeberg's shared-runner request.

### Added
- `RELEASING.md` — the maintainer runbook for cutting a release.
- README: an **Uninstall** section.

[0.2.3]: https://github.com/greenseeing/zipline/releases/tag/v0.2.3
[0.2.2]: https://github.com/greenseeing/zipline/releases/tag/v0.2.2
[0.2.1]: https://github.com/greenseeing/zipline/releases/tag/v0.2.1
[0.2.0]: https://github.com/greenseeing/zipline/releases/tag/v0.2.0
[0.1.8]: https://github.com/greenseeing/zipline/releases/tag/v0.1.8
