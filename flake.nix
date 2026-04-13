{
  description = "rust-portfolio-forever — polyglot dev shell (Rust/Leptos, Elixir, Python, Ruby)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    flake-utils.url = "github:numtide/flake-utils";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        # Rust toolchain: stable + rust-src + rust-analyzer + WASM target
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
          targets     = [ "wasm32-unknown-unknown" ];
        };

        # All dev-shell packages
        devPackages = with pkgs; [
          # ── Rust ──────────────────────────────────────────────────────────
          rustToolchain
          trunk               # Leptos / WASM bundler
          wasm-bindgen-cli
          cargo-watch
          cargo-edit

          # ── Elixir / Erlang ───────────────────────────────────────────────
          # elixir_1_16 / erlang_26 are EOL and removed from nixos-unstable;
          # using elixir_1_17 (pinned to Erlang/OTP 27) instead.
          elixir_1_17
          erlang

          # ── Python ────────────────────────────────────────────────────────
          # python311 conflicts with sphinx in nixos-unstable; using 3.12 instead.
          python312
          python312Packages.pip
          python312Packages.virtualenv

          # ── Ruby ──────────────────────────────────────────────────────────
          ruby_3_3

          # ── JavaScript ────────────────────────────────────────────────────
          bun
          nodejs_20

          # ── Docker (client only — daemon stays on host) ───────────────────
          docker-client
          docker-compose

          # ── Databases / caches ────────────────────────────────────────────
          postgresql_16
          redis

          # ── Build essentials for Rust crates ──────────────────────────────
          openssl
          pkg-config

          # ── General ───────────────────────────────────────────────────────
          git
        ];

        # Darwin-specific library paths needed by OpenSSL / ring / other crates
        darwinLibPath = pkgs.lib.optionalString pkgs.stdenv.isDarwin ''
          export LIBRARY_PATH="${pkgs.lib.makeLibraryPath [
            pkgs.openssl
            pkgs.libiconv
          ]}:''${LIBRARY_PATH:-}"
          export PKG_CONFIG_PATH="${pkgs.lib.makeSearchPathOutput "dev" "lib/pkgconfig" [
            pkgs.openssl
          ]}:''${PKG_CONFIG_PATH:-}"
        '';

      in
      {
        devShells.default = pkgs.mkShell {
          packages = devPackages;

          shellHook = ''
            echo ""
            echo "  🚀  rust-portfolio-forever dev shell"
            echo "  ─────────────────────────────────────────────────────"
            printf "  %-22s %s\n" "rustc"    "$(rustc --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "trunk"    "$(trunk --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "elixir"   "$(elixir --version 2>/dev/null | head -1 || echo n/a)"
            printf "  %-22s %s\n" "python"   "$(python3 --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "ruby"     "$(ruby --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "bun"      "$(bun --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "node"     "$(node --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "docker"   "$(docker --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "postgres" "$(postgres --version 2>/dev/null || echo n/a)"
            printf "  %-22s %s\n" "redis"    "$(redis-server --version 2>/dev/null || echo n/a)"
            echo "  ─────────────────────────────────────────────────────"
            echo "  Tip: run 'docker-compose up' from here to start all services."
            echo ""

            ${darwinLibPath}
          '';
        };

        # packages.default intentionally omitted:
        # devShells are not derivations and cannot be exposed as packages.
      }
    );
}
