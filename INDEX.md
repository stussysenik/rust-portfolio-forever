# Project Index

Complete file structure for the Portfolio WASM-First Architecture.

## 📁 Structure

```
rust-portfolio-forever/
│
├── README.md                    # Main project overview
├── PROJECT_SUMMARY.md           # Comprehensive technical summary
├── COLD_OUTREACH.md             # Job application email templates
├── DEPLOYMENT.md                # Production deployment guide
├── INDEX.md                     # This file
├── start.sh                     # Quick start script
├── Dockerfile                   # Multi-stage container build
└── docker-compose.yml           # Local development orchestration
│
├── backend/                     # Rust Backend (Loco.rs)
│   ├── Cargo.toml              # Rust dependencies
│   ├── config/
│   │   └── development.yaml    # Environment configuration
│   └── src/
│       ├── lib.rs              # Application bootstrap
│       ├── controllers/
│       │   ├── mod.rs          # API response types
│       │   ├── content.rs      # Content CRUD API
│       │   └── animation.rs    # Animation engine API
│       └── models/
│           └── content.rs      # Database models (SeaORM)
│
├── frontend/                    # Leptos WASM Frontend
│   ├── Cargo.toml              # Rust WASM dependencies
│   └── src/
│       ├── main.rs             # App entry point
│       ├── components/
│       │   └── mod.rs          # Header, Footer, Nav
│       ├── pages/
│       │   └── mod.rs          # All page components
│       ├── animation/
│       │   └── mod.rs          # Animation engine controller
│       ├── websocket/
│       │   └── mod.rs          # Real-time WebSocket client
│       └── accessibility/
│           └── mod.rs          # A11y utilities
│
├── realtime-py/                 # Python ML/CV Service
│   └── main.py                 # FastAPI + PyTorch inference
│
├── realtime-ex/                 # Elixir Real-time Service
│   ├── mix.exs                 # Elixir dependencies
│   └── lib/
│       ├── portfolio_realtime/
│       │   └── application.ex  # OTP application
│       └── portfolio_realtime_web/
│           └── channels/
│               └── portfolio_channel.ex  # WebSocket channels
│
├── ruby-dsl/                    # Ruby DSL & REPL
│   └── lib/
│       └── portfolio_dsl.rb    # Domain-specific language
│
├── design-system/               # Atomic Design System
│   ├── main.scss               # Entry point
│   ├── tokens/
│   │   ├── _colors.scss        # Color palette (GOV.UK)
│   │   ├── _typography.scss    # Type scale
│   │   └── _spacing.scss       # Spacing scale
│   ├── global/
│   │   ├── _base.scss          # Global styles
│   │   └── _accessibility.scss # A11y utilities
│   └── atoms/
│       └── _buttons.scss       # Button components
│
├── shaders/                     # GPU Shaders (Lua → WGSL)
│   ├── ripple.lua              # Ripple effect shader
│   └── noise.lua               # Noise background shader
│
├── figma-mcp/                   # Figma Model Context Protocol
│   └── mcp-server.js           # AI design-to-code server
│
├── openspec/                    # API Specification
│   └── portfolio.spec.yaml     # OpenAPI 3.1.0 spec
│
├── docs/                        # Documentation
│   ├── ACCESSIBILITY.md        # WCAG 2.2 implementation
│   └── COMPLIANCE.md           # SOC 2 & B2B features
│
└── shared/                      # Shared WASM-compatible code
    └── src/
        └── (common types)
```

## 📊 File Count by Type

| Type | Files | Purpose |
|------|-------|---------|
| Rust (.rs) | 13 | Backend, frontend, models |
| Python (.py) | 1 | ML/CV service |
| Elixir (.ex) | 3 | Real-time service |
| Ruby (.rb) | 1 | DSL |
| JavaScript (.js) | 1 | Figma MCP |
| SCSS (.scss) | 8 | Design system |
| YAML (.yaml, .yml) | 3 | Config, spec |
| Lua (.lua) | 2 | Shaders |
| Markdown (.md) | 7 | Documentation |
| Config (Docker, shell) | 4 | Deployment |
| **TOTAL** | **43** | **Complete system** |

## 🚀 Quick Commands

```bash
# Start everything
cd ~/Desktop/rust-portfolio-forever
./start.sh

# Individual services
docker-compose up backend
docker-compose up frontend
docker-compose up ml-service
docker-compose up realtime

# View logs
docker-compose logs -f

# Stop
docker-compose down
```

## 📖 Key Documentation

| Document | Purpose |
|----------|---------|
| [README.md](./README.md) | Project overview & quick start |
| [PROJECT_SUMMARY.md](./PROJECT_SUMMARY.md) | Technical deep-dive |
| [COLD_OUTREACH.md](./COLD_OUTREACH.md) | Job application templates |
| [DEPLOYMENT.md](./DEPLOYMENT.md) | Production deployment |
| [ACCESSIBILITY.md](./docs/ACCESSIBILITY.md) | WCAG 2.2 guide |
| [COMPLIANCE.md](./docs/COMPLIANCE.md) | SOC 2 & B2B |

## 🎯 Target Roles

This portfolio targets positions at:
- **OpenAI** - AI/ML Engineer
- **Ramp** - Design Engineer
- **Windmill** - Full Stack Engineer  
- **Apple** - Experience Design Engineering
- **Meta** - Computer Vision Engineer
- **Figma** - Design Engineering

---

*Built to demonstrate production-ready skills for senior technical roles.*
