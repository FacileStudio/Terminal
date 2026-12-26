set shell := ["bash", "-euo", "pipefail", "-c"]

default:
    @just --list

build:
    cargo build -p terminal

release:
    cargo build --release -p terminal

run *args:
    cargo run -p terminal -- {{args}}

test:
    cargo test -p terminal -p terminal-backend -p terminal-vt

check:
    cargo check --workspace
    filet check

fmt:
    cargo fmt --all

bundle-macos: release
    #!/usr/bin/env bash
    set -euo pipefail
    app="target/release/Terminal.app"
    rm -rf "$app"
    mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
    cp target/release/terminal "$app/Contents/MacOS/terminal"
    cp extra/macos/Info.plist "$app/Contents/Info.plist"
    cp assets/Terminal.icns "$app/Contents/Resources/Terminal.icns"
    codesign --force --deep --sign - "$app"

install-macos: bundle-macos
    #!/usr/bin/env bash
    set -euo pipefail
    mkdir -p "$HOME/.local/bin"
    cp target/release/terminal "$HOME/.local/bin/terminal"
    rm -rf /Applications/Terminal.app
    cp -R target/release/Terminal.app /Applications/Terminal.app
    codesign --force --deep --sign - /Applications/Terminal.app
    /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f /Applications/Terminal.app
    echo "Installed /Applications/Terminal.app and $HOME/.local/bin/terminal"

install-linux: release
    #!/usr/bin/env bash
    set -euo pipefail
    install -Dm755 target/release/terminal "$HOME/.local/bin/terminal"
    install -Dm644 extra/terminal.desktop "$HOME/.local/share/applications/terminal.desktop"
    install -Dm644 assets/logo.svg "$HOME/.local/share/icons/hicolor/scalable/apps/terminal.svg"
    echo "Installed $HOME/.local/bin/terminal"
