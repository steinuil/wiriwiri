{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs";

    flake-utils.url = "github:numtide/flake-utils";

    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      fenix,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };

        toolchain = fenix.packages.${system}.stable.toolchain;

        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };

        nativeBuildInputs = with pkgs; [
          meson
          ninja
          pkg-config
          rustPlatform.bindgenHook
          wrapGAppsHook4
        ];

        buildInputs = with pkgs; [
          desktop-file-utils
          appstream
          gdk-pixbuf
          gettext
          glib
          gnome-desktop
          gobject-introspection
          graphene
          gsettings-desktop-schemas
          gtk4
          gtk4-layer-shell
          libadwaita
          systemd
          mpv
        ];

        # package = rustPlatform.buildRustPackage {
        #   pname = "grune";
        #   version = "0.1.0";
        #   src = self;

        #   cargoLock.lockFile = ./Cargo.lock;

        #   inherit nativeBuildInputs buildInputs;
        # };
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [
            toolchain
            pkgs.rust-analyzer
            pkgs.lldb
          ];

          inherit buildInputs nativeBuildInputs;

          # LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath buildInputs;

          # Bypass rust-lld bundled inside the fenix toolchain and use nixpkgs' ld-wrapper.
          RUSTFLAGS = "-C linker-features=-lld";

          RUST_BACKTRACE = "full";
          RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          # GSETTINGS_SCHEMA_DIR = "${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/gsettings-desktop-schemas-49.1/glib-2.0/schemas:${pkgs.gtk4}/share/gsettings-schemas/gtk4-4.22.0/glib-2.0/schemas";
        };

        # packages.default = package;
      }
    );
}
