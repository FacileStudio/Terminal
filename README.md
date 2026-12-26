# Terminal

GPU-accelerated terminal emulator for Flux and macOS.

## Features

- Native Vulkan (Linux/Wayland) and Metal (macOS) GPU rendering, with optional WebGPU shader filters
- Inline images: Kitty graphics protocol (including virtual placements), Sixel, and iTerm2 image protocol
- Kitty keyboard protocol, font shaping and ligatures, 24-bit truecolor, OSC 8 hyperlinks, shell integration
- TOML configuration at `~/.config/terminal/config.toml` with live reload
- Native `palette` theme integration: set `theme = "palette"` to read `~/.palette.yml` and hot-reload on `palette sync`

## Build and install

```sh
just build          # debug build
just release        # release build
just install-macos  # build and install /Applications/Terminal.app + ~/.local/bin/terminal
just install-linux  # build and install ~/.local/bin/terminal + desktop entry
just test           # run tests
just check          # cargo check + filet check
```

## Environment variables

- `TERMINAL_CONFIG_HOME`: override the config directory (default `~/.config/terminal`)
- `TERMINAL_LOG_LEVEL`: set log verbosity (`off`, `error`, `warn`, `info`, `debug`, `trace`)
- `PALETTE_FILE`: override the palette YAML path (default `~/.palette.yml`)
