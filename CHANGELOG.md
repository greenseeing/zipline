# Changelog

All notable changes to zipline are documented here.
The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Releases before 0.1.8 predate this file and are not documented here.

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

[0.2.0]: https://codeberg.org/greenseer/zipline/releases/tag/v0.2.0
[0.1.8]: https://codeberg.org/greenseer/zipline/releases/tag/v0.1.8
