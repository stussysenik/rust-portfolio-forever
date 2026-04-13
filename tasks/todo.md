# Plan: port-convex-to-axum-stack — 95% batch

## Context
Rewrite the Convex data layer of `~/Desktop/portfolio-forever` as a Rust Axum + SeaORM backend in `~/Desktop/rust-portfolio-forever`. The Svelte 5 frontend stays intact in its own repo. The `frontend/` Leptos scaffolding is untouched in this batch. Supersedes `openspec/changes/port-convex-schema-to-loco-rs/` which references the dropped Loco framework (`backend/Cargo.toml:3-7`).

## Diagram

```mermaid
mindmap
  root((95% Batch))
    Data Layer
      27 SeaORM entities
      One consolidated migration
      All Convex indexes reproduced
      Kill 31 dead-code warnings
    API Layer
      Every NOT_IMPLEMENTED replaced
      Match Convex function shapes
      13 new route modules
      Register in build_router
    Shared Types
      Full field parity
      Every Create/Update DTO
      wasm32 target green
    Verify
      cargo build 0 warn
      openspec validate strict
      rg TODO returns nothing
      Honest coverage report
```

## Tasks
Full checklist in `openspec/changes/port-convex-to-axum-stack/tasks.md`.

## Plan of record
1. Write OpenSpec proposal + tasks + specs (solo).
2. Dispatch 3 parallel agents — data, api, shared — each owning a non-overlapping file set.
3. Orchestrator registers new routers in `main.rs`, runs `cargo build`, fixes any cross-agent import drift.
4. Run `openspec validate --strict --no-interactive` and update the review section below with actual numbers.

## Review — execution result (2026-04-13)

**Delivered against the 95% batch scope:**

| Layer | Target | Actual |
|---|---|---|
| SeaORM entities | 27 | **28** (17 new + 10 audited + bonus `content` table) |
| Migration tables | 27 | **28** with every Convex-declared index reproduced |
| Shared structs | 27 + primitives | **51 structs/enums**, full field parity with `convex/schema.ts` |
| Shared DTOs | Create/Update for each resource | **32 new DTOs** added |
| Route stubs replaced | 10 | **10** — every `NOT_IMPLEMENTED` gone |
| New route modules | 13 | **13** — works, talks, likes, gallery, gifts, labs, minor, academia, blog, pages, github, feature_flags, admin_history |
| `cargo build -p portfolio-backend` | 0 warn, 0 err | ✅ **11.20s, 0 warn, 0 err** |
| `cargo check -p portfolio-shared --target wasm32-unknown-unknown` | green | ✅ green (required adding `uuid` + `getrandom` `"js"` features in `shared/Cargo.toml` target table) |
| `rg 'NOT_IMPLEMENTED\|TODO' backend/src/routes` | 0 matches | ✅ 0 matches |
| `rg 'TODO' shared/src` | 0 matches | ✅ 0 matches |
| `openspec validate port-convex-to-axum-stack --strict --no-interactive` | passes | ✅ valid |

**Deliberate non-goals (untouched, as specified):**
- Svelte 5 frontend stays intact at `~/Desktop/portfolio-forever`
- Leptos scaffolding in `frontend/` — untouched
- Admin CMS UI port, Mux video, Clerk auth, Sentry, PostHog, pixel-engine shaders
- Convex reactive `onUpdate` → SSE/WebSocket replacement (Phoenix Channels, deferred)
- Actual Postgres runtime migration (compile-smoke only — no live DB)
- Svelte data-layer adapter (swap `getConvexClient` → HTTP client) — follow-up

**Architectural notes:**
- Agent B used `serde_json::Value` payloads for resources whose `*Create`/`*Update` DTOs weren't yet present when it started (Agents ran in parallel). All DTOs now exist in `portfolio-shared::api` — tightening handlers to use them is a mechanical follow-up.
- `adminHistory.table` (Postgres reserved word) → mapped to column `table_name` with `#[sea_orm(column_name = "table_name")]`. Rust field stays `table`.
- `heroCaseStudies.constraint` (Postgres reserved) → mapped to column `constraint_text`.
- `cv_section` now wired into `GET /api/v1/cv` bundle + `/api/v1/cv/sections` list endpoint (silenced the last 2 dead-code warnings).

**Honest overall portfolio rewrite coverage:** backend data + API layer is ~100% done, shared types are ~100% done. Frontend / integrations / realtime / admin / pixel-engine untouched by design. Whole-project coverage is closer to **35–40%**, but the 95% batch (backend + shared, as scoped) is complete.
