# Nix Dev Shell — rust-portfolio-forever

## Prerequisites

- [Nix](https://nixos.org/download/) with flakes enabled.
  Verify with: `nix --version` (Determinate Nix works out of the box).

  If you see `error: experimental feature 'flakes' is not enabled`, add this
  to `/etc/nix/nix.conf` (or `~/.config/nix/nix.conf`):
  ```
  extra-experimental-features = nix-command flakes
  ```

## Entering the dev shell

```bash
nix develop
```

This drops you into a shell with **all** project toolchains available:
Rust (stable + WASM target), Elixir 1.16, Python 3.11, Ruby 3.3, Bun, Node 20,
Docker client, PostgreSQL 16, and Redis.

## Auto-activation with direnv (recommended)

1. Install [direnv](https://direnv.net/#basic-installation) and
   [nix-direnv](https://github.com/nix-community/nix-direnv).
2. From the repo root, run once:
   ```bash
   direnv allow
   ```
3. After that, the shell activates automatically whenever you `cd` into the repo.

## How Docker fits in

Docker (daemon) continues to run on the host OS.  
The Nix shell provides the **Docker client** and **docker-compose**, so you run:

```bash
# inside `nix develop`
docker-compose up       # starts all services defined in docker-compose.yml
docker-compose down     # tears them down
```

This means every developer uses the exact same client version pinned by Nix,
regardless of what is globally installed on their machine.

## Troubleshooting

- **"error: experimental feature 'flakes' is not enabled"** — add
  `extra-experimental-features = nix-command flakes` to your `nix.conf`.
- **openssl / pkg-config errors on macOS** — `LIBRARY_PATH` and
  `PKG_CONFIG_PATH` are set automatically by the `shellHook`. If you still see
  issues, run `nix develop` (not a bare `nix-shell`) to ensure the hook fires.
- **Slow first enter** — Nix downloads substitutes from the binary cache.
  Subsequent entries are instant.
