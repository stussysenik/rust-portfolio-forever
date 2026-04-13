# Tasks: add-nix-dev-envelope

## Phase 1 — Flake skeleton
- [ ] Create `flake.nix` with `inputs` block (nixpkgs, flake-utils, rust-overlay, dream2nix)
- [ ] Define `devShells.default` that merges all per-service shells
- [ ] Add `nix flake check` to confirm flake is valid

## Phase 2 — Per-service devShells
- [ ] `devShells.rust-wasm`: rustup channel nightly + `wasm-pack` + `wasm-bindgen-cli` + `cargo-leptos`
- [ ] `devShells.elixir`: erlang + elixir + mix + hex + rebar3
- [ ] `devShells.python-ml`: python311 + pip + torch + onnxruntime + fastapi + uvicorn
- [ ] `devShells.bun-frontend`: bun + nodejs + svelte-check
- [ ] `devShells.ruby-dsl`: ruby + bundler + rubocop
- [ ] `devShells.shaders`: wgsl-analyzer + naga (WGSL validator)

## Phase 3 — direnv integration
- [ ] Add root `.envrc` with `use flake` invoking `devShells.default`
- [ ] Add per-service `.envrc` in `backend/`, `frontend/`, `realtime-ex/`, `realtime-py/`, `ruby-dsl/`, `shaders/`
- [ ] Verify `direnv allow` activates correct toolchain in each directory

## Phase 4 — Docker-from-Nix
- [ ] Add `nix/docker-backend.nix` producing OCI image for Loco.rs service
- [ ] Add `nix/docker-ml.nix` producing OCI image for Python FastAPI service
- [ ] Add `nix/docker-realtime.nix` producing OCI image for Elixir Phoenix service
- [ ] Wire `packages.dockerImages` flake output; verify `nix build .#dockerImages.backend`

## Phase 5 — CI stubs
- [ ] Add `.github/workflows/nix-check.yml` running `nix flake check --no-build`
- [ ] Add `.github/workflows/nix-build.yml` running `nix build` for each service image
- [ ] Verify CI passes on a clean ubuntu-latest runner with Nix installed via `install-nix-action`
