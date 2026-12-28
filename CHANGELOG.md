# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- Nothing yet.

### Changed
- Nothing yet.

### Fixed
- Nothing yet.

---

## [0.2.0] - 2026-12-28

### Added
- Rust rewrite of `cxxpm` with zero external crate dependencies.
- `new` and `init` commands for creating projects and initializing existing directories.
- `build`, `run`, and `clean` commands.
- Debug and Release build profiles via `--debug` / `--release` (`-r`), with separate `build/debug` and `build/release` directories.
- Automatic CMake build mode when `CMakeLists.txt` is present in the project.
- CMake availability check with platform-specific installation hints.
- `--cmake` flag for `new` and `init` to generate a `CMakeLists.txt` while keeping `cxxpm.toml`.
- `run` builds the project before running and forwards arguments to the program.
- Data-driven command registry for `--help`, `--list`, and `help <command>`.
- Commands that are not implemented yet now exit with an error instead of silently succeeding.
- Default build profile setting (`profile = "debug" | "release"`) in `cxxpm.toml`, overridable by CLI flags.
- Strict, dependency-free `cxxpm.toml` parser with line-numbered errors, quoted `#` and escape handling, validation of names/standards/profile/cmake, and duplicate-key detection.
- Unit tests for manifest parsing and serialization.
- Cross-platform native compiler detection (GCC, Clang, MSVC, `clang-cl`, or `CXX`) with compiler-specific flags and C++ standard mapping.
- Cargo-style user-level installers: `install.sh` for Linux/macOS and `install.ps1` for Windows, installing into `~/.cxxpm/bin` and managing PATH entries in shell profiles/user PATH.
- Uninstallers clean up managed PATH entries and configuration files.
- Integration test suite for CLI help/list/version, project scaffolding, manifest errors, native and CMake Debug/Release builds, `run` arguments, and exit-code propagation.
- GitHub Actions CI running formatting, Clippy, tests, release build, and installer checks on Linux, macOS, and Windows.

### Changed
- Version is read from `Cargo.toml` via `CARGO_PKG_VERSION`.
- Installation scripts now build and install the Rust `cxxpm` binary instead of the legacy bash script.
- README and CHANGELOG updated for the Rust version.

### Fixed
- `run` now propagates non-zero exit codes and signal exits correctly.

---

## [0.1.0] - 2026-08-23

### Added
- Initial release of CPM (CMake Project Manager).
- Core commands: `new`, `build`, `run`, `test`, `clean`.
- Auto-installation script with PATH configuration.

---

## [TEMPLATE]

### Added
- [ ] Description

### Changed
- [ ] Description

### Fixed
- [ ] Description

### Security
-
