# Project Context

## Purpose
Staff-level creative technologist portfolio showcasing design, engineering, and art work. Targets senior positions at studios like OpenAI, Apple, Figma, Pixar/ILM. The medium is the message — the portfolio itself demonstrates craft at the polyglot full-stack level.

## Tech Stack

### Backend — Rust
- Loco.rs (Rails-style Rust framework) over Axum + SeaORM
- PostgreSQL as primary data store
- Redis for caching + session management
- Shared types crate (`shared/`) serialized via `serde` for frontend/backend type safety

### Frontend — WASM-first
- Leptos (Rust/WASM) as primary component framework with SSR + hydration
- Svelte 5 islands for components where rune-based reactivity excels (e.g. terminal, interactive galleries)
- Pure SCSS with CSS custom properties (OKLCH color space)
- Bun as JS toolchain for Svelte compilation

### ML / CV Sidecar — Python
- FastAPI service for real-time inference (PyTorch / ONNX)
- Endpoints: style transfer, object detection, pose estimation, depth estimation

### Realtime Sidecar — Elixir
- Phoenix Channels + PubSub for presence, live collaboration, streaming results
- LiveView optional for admin panels

### Content Layer — Ruby DSL
- Ruby scripts for seeding / migrating content data
- YAML-front-matter blog pipeline

### GPU Shaders
- WGSL shaders for WebGPU (particle systems, distortion effects)
- Compiled from Lua-like DSL at build time

### Environment
- Nix flake as outer envelope: reproducible devShell per service
- Docker for containerised runtime (Nix builds Docker images)
- direnv + `.envrc` for per-directory environment activation

## Project Conventions

### Code Style
- SRP, modular code with educational doc comments (Rust `///`, TS `/** */`)
- CSS custom properties for all design tokens
- OKLCH color space for perceptual uniformity
- 60/30/10 color rule across all 4 themes

### Architecture Patterns
- Feature-flag driven rollout via `featureFlags` table / Loco.rs controller
- Design tokens in `design-system/tokens/` + CSS variables in `design-system/base.scss`
- 4 themes: minimal (default), studio, darkroom, accessible
- 5 switchable typefaces via FontSwitcher component
- Component library in `frontend/src/components/`
- Shared type definitions in `shared/` Rust crate (compiled to WASM bindings)

### Testing Strategy
- Rust: `cargo test` unit + integration; `cargo nextest` for parallel runs
- Leptos: `wasm-bindgen-test` for component tests
- E2E: Playwright against local Loco.rs dev server
- Accessibility: `@axe-core/playwright` scanning on all 16 routes
- Python: `pytest` + `httpx` for FastAPI service
- Elixir: `ExUnit` for Phoenix channels

### Git Workflow
- Feature branches (`feat/*`, `fix/*`) off `main`
- `feat/theme-overhaul` branch from source project must be captured as proposals before porting
- Descriptive conventional commit messages

## Domain Context

### Routes (16 target routes)
`/`, `/works`, `/talks`, `/likes`, `/blog`, `/blog/[slug]`, `/gifts`, `/cv`, `/terminal`, `/process`, `/gallery`, `/labs`, `/os`, `/minor`, `/scratchpad`, `/academia`, `/admin`

### Data Tables (ported from Convex)
`cvEntries`, `cvLanguages`, `cvProfile`, `academicEntries`, `cvSections`, `worksEntries`, `talksEntries`, `siteConfig`, `featureFlags`, `likesCategories`, `processConfig`, `osConfig`, `giftsConfig`, `thumbnailConfig`, `displayConfig`, `heroConfig`, `galleryItems`, `minorEntries`, `labEntries`, `heroCaseStudies`, `blogPosts`, `sectionRegistry`, `pages`, `themes`, `adminHistory`, `terminalConfig`, `githubProjects`

### Design System
- OKLCH-native color system, perceptually uniform
- 4 themes: minimal, studio, darkroom, accessible (AAA contrast)
- 5 typefaces: Inter, JetBrains Mono, Crimson Pro, Fira Code, Space Grotesk
- Keyboard shortcuts: T (theme), F (font), / (command palette), ? (help)

## Important Constraints
- WCAG 2.2 AA minimum; accessible theme targets AAA
- Responsive: mobile-first, 320px → 3840px
- Must work without JS (SSR fallback via Leptos)
- Dev server: `portfolio.localhost:1355` (portless convention)
- Nix flake must fully reproduce the environment on any NixOS or macOS machine
