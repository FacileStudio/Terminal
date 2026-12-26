# Changelog

All notable changes to this project are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-26

### Added

- DEC private mode `2031` color scheme update notifications (`CSI ? 2031 h/l/$p`, `CSI ? 996 n` -> `CSI ? 997 ; 1/2 n`) wired to terminal background luminance changes.

### Fixed

- Validated `1..=4` hex digits per component in `parse_legacy_color` to prevent shift overflows on malformed OSC color sequences.
- Decremented `total_bytes` in `delete_kitty_images` (`d=I` and siblings) and `clear_all_kitty_state` so live Kitty images are not evicted prematurely.
- Applied background-color-erase (BCE) on scrolled, inserted, deleted, and cleared blank lines so inverse/underline/strikethrough attributes no longer bleed onto blank rows.
- Preserved the active live config on hot-reload parse errors and preserved parsed `[renderer]`/fonts/bindings when a named or adaptive theme fails to load.
- Saved and restored primary-screen cursor style across alt-screen transitions so exiting `nvim` keeps the shell's cursor shape.
- Extended block cursor width to 2 cells on wide (CJK) characters across Metal, WGSL, GLSL, and CPU grid renderers.
- Bounded Vulkan `acquire_next_image` with a 16ms timeout so hidden Wayland windows never block main-thread terminal query replies.

## [0.2.1] - 2026-12-26

### Fixed

- Fixed `cargo test -p terminal` compilation (`Island::height()` test) and isolated zsh integration tests from inherited prompt env vars and ZLE.
- Fixed `env_vars` parsing with `split_once('=')` so values containing `=` are preserved, and guarded macOS cwd reset to only run when launched from `/`.
- Hardened quake Unix socket binding with ownership/symlink checks and `0600` permissions.

### Changed

- Eliminated all remaining `filet` findings in `src/` and `gen.comment.inline` across the workspace, updating `.filet-baseline.json`.
- Updated repository URLs to `https://forge.facile.studio/FacileStudio/Terminal`, listed workspace members explicitly, and added `-p terminal` to test targets in `justfile`, `flake.nix`, and CI.

### Removed

- Remaining dead Windows code (`platform_windows.rs`, `#[cfg(windows)]` guards), PowerShell integration (`rio.ps1`), and unused root dev-dependencies (`pretty_assertions`, `criterion`).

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
