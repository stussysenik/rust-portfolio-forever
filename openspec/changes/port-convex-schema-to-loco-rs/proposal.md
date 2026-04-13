# Proposal: port-convex-schema-to-loco-rs

## Why
The source project stores all portfolio data in Convex (a document-store BaaS). The target stack uses Rust/Loco.rs over PostgreSQL/SeaORM. Convex is not available in the Nix envelope and provides no offline-first story. All 27 Convex tables must be re-expressed as SeaORM entities with Loco.rs controllers, preserving existing field semantics and relationships.

## What
- SeaORM migration files for all 27 tables (see schema.ts for source of truth)
- Loco.rs controllers with JSON CRUD endpoints for each entity group
- Shared types in the `shared/` Rust crate, compiled to WASM bindings for the Leptos frontend
- Seed scripts (Ruby DSL layer) to populate a fresh Postgres instance with dev data

## Scope
- `backend/src/models/`, `backend/src/controllers/`, `backend/migration/`
- `shared/src/` (type definitions)
- `ruby-dsl/seeds/`

## Non-goals
- Real-time subscription semantics (Convex's reactive queries) — that moves to Elixir Phoenix Channels
- Admin UI — tracked separately under `merge-theme-overhaul-branch`
- Full-text search indexing
