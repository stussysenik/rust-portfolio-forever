# Proposal: add-nix-dev-envelope

## Why
The project spans Rust, Elixir, Python, Ruby, Bun, and GPU toolchains. Without a reproducible envelope, onboarding a new machine or CI runner requires manual toolchain installation and produces "works on my machine" failures. Nix flakes provide hermetic, content-addressed dev environments; Docker provides the runtime container layer inside Nix.

## What
- Add a `flake.nix` at project root with per-service devShells: `rust-wasm`, `elixir`, `python-ml`, `bun-frontend`, `ruby-dsl`, `shaders`
- A default devShell that composes all services
- `direnv` integration via `.envrc` so `cd`-ing into a service directory activates the correct toolchain
- Docker-from-inside-Nix: `nix build .#dockerImage` produces OCI images for each service
- `nix/` directory for per-service Nix expressions

## Scope
- `flake.nix`, `nix/`, `.envrc`, per-service `shell.nix` or flake outputs
- CI workflow stubs that invoke `nix develop` + `nix build`

## Non-goals
- Kubernetes / Helm configuration
- Production secrets management (handled separately)
- macOS-specific workarounds beyond nix-darwin compatibility
