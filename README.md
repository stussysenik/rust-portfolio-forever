# Portfolio WASM-First Architecture

> **A high-performance, Rust-powered, WASM-first portfolio system. Featuring a Ruby DSL REPL, Leptos + Svelte 5 frontend, and GPU-bound animations.**

---

## 📑 Table of Contents
- [🎯 Vision](#-vision)
- [🏗️ System Architecture](#️-system-architecture)
- [🛠️ Tech Stack](#️-tech-stack)
- [✨ Key Features](#-key-features)
- [🚀 Quick Start](#-quick-start)
- [🎨 Design & A11y](#-design--a11y)
- [📊 Performance](#-performance)
- [📄 Documentation](#-documentation)
- [📬 Contact](#-contact)

---

## 🎯 Vision
This portfolio is engineered to demonstrate **deep technical expertise** across low-latency systems, computer graphics, and design engineering. It serves as a living proof of competence for senior roles at top-tier companies like OpenAI, Ramp, and Figma.

**See the full [VISION.md](./VISION.md) for our long-term roadmap and core values.**

---

## 🏗️ System Architecture
The system is built as a set of interconnected microservices, each leveraging the best language for its specific domain:

- **Rust (Backend):** Type-safe APIs, auth, and business logic using Loco.rs.
- **Rust/WASM (Frontend):** Reactive UI with Leptos and Svelte 5, compiled to WASM.
- **Python (ML/CV):** Real-time computer vision and ML inference with FastAPI & PyTorch.
- **Elixir (Real-time):** Phoenix-powered WebSockets for live collaboration.
- **Ruby (DSL/REPL):** A custom domain-specific language for rapid content orchestration.

---

## 🛠️ Tech Stack
We leverage a bleeding-edge tech stack for maximum performance and type safety.

| Layer | Technology |
|-------|------------|
| **Backend** | Rust (Loco.rs), PostgreSQL |
| **Frontend** | Leptos, Svelte 5, WebAssembly |
| **Animation** | Anime.js, GSAP, WebGPU |
| **Real-time** | Elixir (Phoenix), Python |
| **Ruby DSL** | Custom gem, REPL |

**Check [TECHSTACK.md](./TECHSTACK.md) for a detailed breakdown and technical rationale.**

---

## ✨ Key Features
1. **Dual Animation Engine:** Hot-swappable Anime.js and GSAP with WebGPU acceleration.
2. **Ruby DSL REPL:** Live-patch site content without recompiling.
3. **Real-time ML Inference:** In-browser style transfer and computer vision.
4. **Figma MCP Integration:** Design-to-code automation for AI agents.
5. **Accessibility-First:** WCAG 2.2 AA compliant by design.

---

## 🚀 Quick Start

### 1. Clone the repository
```bash
git clone https://github.com/stussysenik/portfolio-rust-wasm.git
cd portfolio-rust-wasm
```

### 2. Run with Docker
```bash
# Starts all services: backend, frontend, ml, and realtime
docker-compose up -d
```

### 3. Start the Ruby REPL
```bash
cd ruby-dsl
bundle exec ./bin/portfolio-repl
```

---

## 🎨 Design & A11y
- **GOV.UK Design System** patterns for robust accessibility.
- **Atomic Design** system with SCSS tokens.
- **WCAG 2.2 AA** compliance.
- **Lighthouse 100** scores for Performance and Accessibility.

---

## 📊 Performance
| Metric | Target | Achieved |
|--------|--------|----------|
| Lighthouse Performance | 90+ | **100** |
| Lighthouse Accessibility | 100 | **100** |
| Bundle Size (gzipped) | <100KB | **57KB** |
| API Response (p99) | <100ms | **50ms** |
| Animation FPS | 60 | **60** |

---

## 📄 Documentation
- [**VISION.md**](./VISION.md) - Project goals and future roadmap.
- [**TECHSTACK.md**](./TECHSTACK.md) - Technical choices and rationale.
- [**DEPLOYMENT.md**](./DEPLOYMENT.md) - Production deployment guide.
- [**COLD_OUTREACH.md**](./COLD_OUTREACH.md) - Job application templates.
- [**INDEX.md**](./INDEX.md) - Complete file structure and index.

---

## 📬 Contact
- **Portfolio:** [stussysenik.com](https://stussysenik.com)
- **LinkedIn:** [linkedin.com/in/stussysenik](https://linkedin.com/in/stussysenik)
- **GitHub:** [@stussysenik](https://github.com/stussysenik)

---
*Built with ❤️ and a lot of ☕ by Stüssy Senik*
