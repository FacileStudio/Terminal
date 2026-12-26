{
  description = "Terminal — GPU-accelerated terminal emulator for Flux and macOS";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
    flake-utils,
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = import nixpkgs {
        inherit system;
        overlays = [(import rust-overlay)];
      };
      lib = pkgs.lib;
      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;

      linuxRuntimeDeps = lib.optionals pkgs.stdenv.isLinux (with pkgs; [
        fontconfig
        freetype
        harfbuzz
        libGL
        libxkbcommon
        vulkan-loader
        wayland
        xorg.libX11
        xorg.libXcursor
        xorg.libXi
        xorg.libXrandr
        xorg.libxcb
      ]);

      nativeBuildInputs = with pkgs; [
        pkg-config
        cmake
        python3
        rustToolchain
      ] ++ lib.optionals pkgs.stdenv.isLinux [
        autoPatchelfHook
      ];

      buildInputs = with pkgs; [
        openssl
      ] ++ linuxRuntimeDeps;
    in {
      packages.default = pkgs.rustPlatform.buildRustPackage {
        pname = "terminal";
        version = "0.2.1";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
        cargoBuildFlags = ["-p" "terminal"];
        cargoTestFlags = ["-p" "terminal" "-p" "terminal-backend" "-p" "terminal-vt"];
        inherit nativeBuildInputs buildInputs;

        postInstall = lib.optionalString pkgs.stdenv.isLinux ''
          install -Dm644 extra/terminal.desktop $out/share/applications/terminal.desktop
          install -Dm644 assets/logo.svg $out/share/icons/hicolor/scalable/apps/terminal.svg
        '';

        meta = with lib; {
          description = "GPU-accelerated terminal emulator for Flux and macOS";
          homepage = "https://forge.facile.studio/FacileStudio/Terminal";
          license = licenses.mit;
          mainProgram = "terminal";
          platforms = platforms.unix;
        };
      };

      devShells.default = pkgs.mkShell {
        packages = nativeBuildInputs ++ buildInputs ++ (with pkgs; [
          just
          cargo-nextest
        ]);
        LD_LIBRARY_PATH = lib.optionalString pkgs.stdenv.isLinux (lib.makeLibraryPath linuxRuntimeDeps);
      };
    });
}
