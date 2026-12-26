# Terminal Implementation Plan (v0.1.0 -> v0.3.0)

## Goal

Turn `FacileStudio/Terminal` from a working local macOS app into the default GPU-accelerated terminal emulator for Flux (replacing Ghostty) and a first-class Facile Suite desktop tool on both Flux Linux (Wayland/Vulkan) and macOS (Metal), with native Flux theming, CI/kit distribution, a leaner codebase, Wayland layer-shell quake mode, and `rayon` integration.

## Current state (local repo at `~/Code/Facile/Terminal`, uncommitted)

- Rebranded pure-Rust workspace with root `Cargo.toml` + `src/` + `build.rs` and 11 engine crates under `crates/`.
- Native Vulkan (Linux/Wayland) and Metal (macOS) GPU rendering, inline images (Kitty graphics + virtual placements, Sixel, iTerm2), Kitty keyboard protocol, ligatures, OSC 8 hyperlinks, shell integration.
- Logo and icon assets in `assets/` (`logo.svg`, `logo.png`, `Terminal.icns`, `terminal.ico`).
- TOML config at `~/.config/terminal/config.toml` with live reload and native `theme = "palette"` support reading `~/.config/palette/config.yml` (fallback `~/.palette.yml`) with live watching.
- Chromeless top-margin fix for `decorations = "buttonless" | "disabled"`.
- `flake.nix`, `justfile`, `filet.yml` (`.filet-baseline.json`), `extra/terminal.desktop`, and macOS `extra/macos/Info.plist`.
- Installed and verified on macOS (`/Applications/Terminal.app` + `~/.local/bin/terminal`).

---

## Phase 1: Initial commit, repository publish, and Flux integration

### 1.1 Commit and publish `FacileStudio/Terminal`
Files:
- `~/Code/Facile/Terminal/` (all tracked files, verify `.gitignore` excludes `target/` and `.DS_Store`)

Details:
- Create `FacileStudio/Terminal` on Forgejo / GitHub.
- Commit initial clean tree (`feat: initialize terminal emulator for flux and macos`) without upstream noise.
- Push `main` and verify `nix flake check --no-build` / `nix eval .#packages.x86_64-linux.default.name`.

Verify:
- `git status` clean, `filet check -q .`, `nix eval .#packages.x86_64-linux.default.name` -> `"terminal-0.1.0"`.

### 1.2 Replace Ghostty with Terminal in `FacileStudio/Flux`
Files:
- `~/Code/Facile/Flux/flake.nix` (add `terminal` flake input)
- `~/Code/Facile/Flux/modules/desktop.nix` (swap `ghostty` -> `inputs.terminal.packages.${pkgs.system}.default`)
- `~/Code/Facile/Flux/modules/apps.nix` (swap `terminal = "com.mitchellh.ghostty.desktop"` -> `"terminal.desktop"`)
- `~/Code/Facile/Flux/modules/niri.kdl` (swap `spawn "ghostty"` -> `spawn "terminal"`)
- `~/Code/Facile/Flux/modules/shell.nix` (add `xterm-terminal` / `xterm-256color` truecolor override if needed)
- `~/Code/Facile/Flux/apps/shell/crates/launcher/src/exec.rs` & `exec/tests.rs` (swap `["ghostty", "-e"]` -> `["terminal", "-e"]`)
- `~/Code/Facile/Flux/apps/shell/crates/statusbar/src/niri/tests.rs` (update fixture `app_id` to `studio.facile.Terminal`)
- `~/Code/Facile/Flux/hosts/iso/boot-test/drive.py` (update launch command from `ghostty` to `terminal`)

Details:
- Verify `terminal -e <cmd> <args...>` CLI flag behavior in `src/cli.rs` matches launcher expectations before swapping `exec.rs`.
- Keep `nix eval` local; let Flux GitHub CI build the Linux image (never build full NixOS images on `ruche`).

Verify:
- `cd ~/Code/Facile/Flux && nix flake check --no-build` and `cargo test -p launcher -p statusbar` -> exit 0.

---

## Phase 2: Zero-glue Flux theming (XDG portal + muse palette)

Files:
- `~/Code/Facile/Flux/pkgs/flux-theme/generate.py`
- `~/Code/Facile/Flux/modules/theme.nix`
- `~/Code/Facile/Flux/theme/README.md`
- `~/Code/Facile/Terminal/crates/backend/src/config/palette.rs`
- `~/Code/Facile/Terminal/crates/backend/src/config/mod.rs`
- `~/Code/Facile/Terminal/src/watcher.rs`

Details:
- In `Flux`: generate `share/flux/terminal/themes/flux-light.toml` and `share/flux/terminal/themes/flux-dark.toml` in `generate.py`, and install `/etc/flux/terminal/config.toml` using `[adaptive-theme] light = "flux-light" / dark = "flux-dark"` (linked via `systemd.user.tmpfiles` `L` rule into `~/.config/terminal/config.toml` only when the user has no custom config, never clobbering).
- In `Terminal`: support `theme = "flux"` (and `adaptive-theme` resolving `/etc/flux/terminal/themes/<name>.toml` as a system theme fallback after `~/.config/terminal/themes/<name>.toml`).
- Watch `/etc/flux/terminal/themes/` alongside `~/.config/terminal/` and `~/.config/palette/` so theme updates reload live.
- Verify XDG Desktop Portal `org.freedesktop.appearance color-scheme` events trigger `update_colors_based_on_theme` live in all open windows on Flux Wayland.

Verify:
- `cargo test -p terminal-backend -- palette` and `filet check -q .` -> exit 0.
- Switching Flux color-scheme between dark and light updates open Terminal windows immediately.

---

## Phase 3: CI, releases, and `kit` / Homebrew packaging

Files:
- `~/Code/Facile/Terminal/.github/workflows/ci.yml` (new)
- `~/Code/Facile/Terminal/.github/workflows/release.yml` (new)
- `~/Code/Facile/kit-catalog-rust/` (add `terminal` package entry)
- Forgejo Homebrew tap repo (add `terminal` cask pointing to Forgejo release assets)

Details:
- `ci.yml`: run `cargo check --workspace`, `cargo test -p terminal-backend -p terminal-vt`, `filet check`, and `nix build` on Linux x86_64 + macOS arm64.
- `release.yml`: on `v*` tag, build and attach:
  - `terminal-<ver>-linux-x86_64.tar.gz` and `terminal-<ver>-linux-aarch64.tar.gz` (binary + `terminal.desktop` + `logo.svg`)
  - `Terminal-<ver>-macos-arm64.dmg` (signed `.app` bundle with `Info.plist` + `Terminal.icns`)
  - `SHA256SUMS`
- Publish to `kit` catalog and Homebrew tap so `kit add terminal` and `brew install --cask terminal` work out of the box.

Verify:
- Tag `v0.1.0`, confirm CI green and release assets downloadable with matching SHA-256 checksums.

---

## Phase 4: Codebase diet pass and `filet` cleanup

Files:
- `~/Code/Facile/Terminal/Cargo.toml`
- `~/Code/Facile/Terminal/crates/sugarloaf/Cargo.toml`
- `~/Code/Facile/Terminal/crates/backend/Cargo.toml`
- `~/Code/Facile/Terminal/crates/window/src/platform_impl/`
- `~/Code/Facile/Terminal/.filet-baseline.json`

Details:
- Remove unused dependencies flagged by Cargo (`approx`, `futures`, `guillotiere`, `halfbrown`, `lru`, `rayon`, `thiserror` in `crates/sugarloaf/Cargo.toml`, `onig` in `crates/backend/Cargo.toml`).
- Drop dead Windows / WASM / iOS / Android platform code paths if Flux Linux + macOS are the only supported targets (reduces compile time and codebase size significantly).
- Burn down `.filet-baseline.json` in `src/` and `crates/backend/` by splitting the oversized files (`src/watcher.rs`, `crates/backend/src/config/mod.rs`) and running `filet check --baseline update .`.

Verify:
- `cargo check --workspace` with 0 manifest warnings, `cargo test -p terminal-backend -p terminal-vt`, `filet check -q .`.

---

## Phase 5: Terminfo and SSH ergonomics

Files:
- `~/Code/Facile/Terminal/extra/terminal.terminfo` (new, optional)
- `~/Code/Facile/Terminal/src/main.rs`
- `~/Code/Facile/Terminal/src/shell_integration/`

Details:
- Keep `TERM=xterm-256color` as default when no custom terminfo is installed so SSH into arbitrary servers never breaks keys or colors.
- Ship `extra/terminal.terminfo` (`xterm-terminal`) declaring truecolor (`Tc`/`RGB`), styled/colored underlines (`Smulx`/`Setulc`), synchronized output (`Sync`), and Kitty keyboard capability for local Linux/macOS installs.
- Add an optional `ssh-terminfo-fallback` helper in shell integration (`TERM=xterm-256color ssh ...` when `TERM=xterm-terminal`) so remote hosts never complain about unknown `TERM`.

Verify:
- `tic -x extra/terminal.terminfo && infocmp xterm-terminal` -> exit 0.
- `ssh` to a remote host without `xterm-terminal` installed preserves colors, backspace, and Home/End keys.

---

## Phase 6: Native Wayland `wlr-layer-shell` quake / drop-down terminal for Flux

Files:
- `~/Code/Facile/Terminal/crates/window/Cargo.toml` (enable/wire `smithay-client-toolkit` layer-shell support)
- `~/Code/Facile/Terminal/crates/window/src/platform_impl/linux/wayland/window/` (layer-shell surface creation: top anchor, exclusive zone 0, keyboard interactivity `OnDemand`/`Exclusive`, configurable height %)
- `~/Code/Facile/Terminal/crates/backend/src/config/window.rs` (quake config: height ratio, top/bottom anchor, monitor selection, hide-on-focus-loss)
- `~/Code/Facile/Terminal/src/cli.rs` & `src/router/window.rs` (`terminal --quake` toggle / daemon socket or IPC so a compositor keybind toggles visibility instantly without respawning the shell)
- `~/Code/Facile/Flux/modules/niri.kdl` (bind e.g. `Mod+Grave` to `spawn "terminal" "--quake"`)

Details:
- Use `zwlr_layer_shell_v1` on Wayland (`Layer::Overlay` or `Layer::Top`, anchored `TOP | LEFT | RIGHT`, configurable height e.g. 45% of screen).
- Add a lightweight Unix socket at `$XDG_RUNTIME_DIR/terminal-quake.sock` so invoking `terminal --quake` toggles the existing quake surface (show/hide) in <10ms rather than spawning a new process.
- On macOS, keep the existing floating NSPanel quake path wired to the same `--quake` flag.

Verify:
- `cargo check --workspace` on Linux Wayland target.
- In Flux/niri, pressing the quake hotkey slides/toggles the top-anchored Terminal overlay and preserves running shell state across hides.

---

## Phase 7: `rayon` "Open in Terminal" action for folders and files

Files:
- `~/Code/Facile/rayon/crates/rayon-platform/src/lib.rs` (add `open_in_terminal(&self, dir: &Path) -> Result<(), PlatformError>`)
- `~/Code/Facile/rayon/crates/rayon-platform/src/native.rs`
- `~/Code/Facile/rayon/crates/rayon-platform/src/macos.rs` (spawn `open -a /Applications/Terminal.app --args --working-dir <dir>` or `terminal --working-dir <dir>`, falling back to `/System/Applications/Utilities/Terminal.app`)
- `~/Code/Facile/rayon/crates/rayon-platform/src/linux.rs` (spawn `terminal --working-dir <dir>`, falling back to `$TERMINAL` / `xdg-terminal-exec`)
- `~/Code/Facile/rayon/crates/rayon-core/src/providers/files.rs` (add `ItemAction { id: "open_in_terminal", title: "Open in Terminal", shortcut: Some("⌥↵") }` on file and directory results; for files, resolve `path.parent()`)
- `~/Code/Facile/rayon/crates/rayon-core/tests/` (add unit test verifying `open_in_terminal` resolves parent dir for files and directory itself for folders)

Details:
- Verify `terminal --working-dir <dir>` works on both macOS (via `open -a /Applications/Terminal.app --args --working-dir <dir>` and direct binary) and Flux Linux.
- Keep `rayon`'s `filet check` completely clean (0 findings).

Verify:
- `cd ~/Code/Facile/rayon && cargo test --workspace && filet check` -> exit 0.
- In Rayon on macOS, selecting any file or folder and triggering `Open in Terminal` (`⌥↵` or via `⌘K`) opens `/Applications/Terminal.app` directly in that directory.
