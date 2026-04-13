# Proposal: port-sveltekit-routes-to-leptos

## Why
The source project uses SvelteKit 2.49 file-based routing. The target stack uses Leptos for WASM-first SSR with full Rust type safety end-to-end. Migrating routes to Leptos eliminates the JS runtime from the critical path and enables sharing types with the Loco.rs backend via the `shared/` crate. Svelte 5 islands are preserved for components where rune-based reactivity is genuinely superior (terminal emulator, interactive gallery, OS simulation).

## What
- Leptos router setup with all 17 route definitions (16 + `blog/[slug]`)
- One Leptos component per route, consuming `shared/` types via WASM bindings
- SSR hydration strategy: server renders HTML, WASM hydrates in-place
- Svelte 5 island adapter for `/terminal`, `/os`, and `/gallery` routes
- Accessibility pass on all routes: WCAG 2.2 AA (keyboard nav, focus management, ARIA)

## Scope
- `frontend/src/routes/` (Leptos route definitions)
- `frontend/src/components/` (per-route Leptos components)
- `frontend/src/islands/` (Svelte 5 island wrappers)
- `frontend/src/app.rs` (Leptos app shell + router)

## Non-goals
- Admin route UI (`/admin`) — tracked under `merge-theme-overhaul-branch`
- i18n / localization
- Service Worker / offline caching
