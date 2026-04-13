## ADDED Requirements

### Requirement: Flake-based devShell
The project root SHALL expose a `flake.nix` with a `devShells.default` output that provides all tools needed to build and run every service locally. Running `nix develop` in the project root MUST succeed without any additional manual tool installation.

#### Scenario: Fresh machine onboard
- **WHEN** a developer runs `nix develop` on a machine that has only Nix installed (no Rust, Elixir, Python, Bun, or Ruby)
- **THEN** the shell activates with `cargo`, `rustc`, `elixir`, `mix`, `python3`, `bun`, `ruby`, and `wasm-pack` all on `$PATH`

#### Scenario: Flake reproducibility across OS
- **WHEN** two machines (macOS 14 and NixOS 24.11) run `nix develop` from the same flake lock
- **THEN** both shells report identical tool versions via `rustc --version`, `elixir --version`, and `python3 --version`

#### Scenario: Flake validity check passes CI
- **WHEN** `nix flake check --no-build` is run after any modification to `flake.nix`
- **THEN** the command exits with code 0 and produces no evaluation errors

### Requirement: Docker images built from Nix
Each service SHALL have a `nix build .#dockerImages.<service>` target that produces a reproducible OCI image without requiring the Docker daemon during the Nix build step.

#### Scenario: Backend Docker image build
- **WHEN** `nix build .#dockerImages.backend` is run with only Nix installed
- **THEN** a `result` symlink appears; running `docker load < result` succeeds and the image starts the Loco.rs server on port 3000

#### Scenario: Reproducible image hashes
- **WHEN** `nix build .#dockerImages.backend` is run twice in a row on the same flake lock
- **THEN** both build outputs produce byte-identical OCI archives (verified by comparing sha256 hashes)

### Requirement: direnv per-service devShell activation
Each service subdirectory SHALL contain an `.envrc` file that activates the correct per-service Nix devShell automatically when a developer changes into that directory. Cross-service tool contamination MUST NOT occur.

#### Scenario: Backend directory activates Rust toolchain only
- **WHEN** the developer runs `cd backend/` after `direnv allow` has been granted
- **THEN** `cargo` and `rustc` (nightly) are on `$PATH`, and `python3` and `elixir` are NOT

#### Scenario: Python ML directory activates Python toolchain only
- **WHEN** the developer runs `cd realtime-py/` after `direnv allow` has been granted
- **THEN** `python3`, `uvicorn`, and `fastapi` (importable) are on `$PATH`, and `cargo` is NOT

#### Scenario: Root devShell composes all services
- **WHEN** the developer runs `nix develop` in the project root without changing directories
- **THEN** all service tools (`cargo`, `elixir`, `python3`, `bun`, `ruby`, `wasm-pack`) are available simultaneously

### Requirement: Per-service toolchain isolation with fast startup
Each per-service devShell MUST include exactly the tools required for that service and no others. Shell activation time MUST be under 5 seconds on a warm Nix store.

#### Scenario: Rust WASM toolchain builds frontend
- **WHEN** `wasm-pack build` is run in `frontend/` inside the `devShells.rust-wasm` shell
- **THEN** the build completes successfully producing a `pkg/` directory with WASM bindings

#### Scenario: Elixir toolchain compiles Phoenix app
- **WHEN** `mix deps.get && mix compile` is run in `realtime-ex/` inside the `devShells.elixir` shell
- **THEN** all dependencies compile without errors
