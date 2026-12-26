# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-26

### Changed

- Split `crates/backend`, `src/renderer`, `src/router`, `src/context`, `src/layout`, `src/bindings`, `src/hints`, `src/screen`, and `src/application` into focused submodules, cutting the filet baseline by 355 findings.

### Removed

- Dead Windows and WASM manifest sections, orphaned `src/renderer/font_cache.rs`, and unused helper methods and re-exports.

## [0.1.0] - 2026-12-26

### Added

- GPU-accelerated terminal emulator for Flux (Wayland/Vulkan) and macOS (Metal).
- Adaptive Flux and palette theming.
- OSC 9;4 progress bar indicator.
- Click-to-open in editor and shell prompt jump navigation.
- Quake drop-down mode with Unix socket IPC via `--quake`.
- Terminfo definitions and shell integration scripts.

### Changed

- Split backend configuration and renderer modules into smaller files and updated the filet baseline.

### Removed

- Unsupported Windows, Web, and Orbital platform backends.
