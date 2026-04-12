# Tech Stack Deep Dive: Portfolio WASM-First

This document outlines the specific technologies, libraries, and frameworks powering the portfolio, including the rationale for each choice.

## 🏗️ Core Architecture

### 1. Backend: Rust (Loco.rs)
- **Why?** Loco is the "Rails of Rust." It provides a standard MVC structure while maintaining the performance and safety of Rust.
- **Key Crates:**
  - `axum`: High-performance web framework.
  - `sea-orm`: Async ORM for Postgres.
  - `tokio`: Industry-standard async runtime.
  - `jsonwebtoken`: Secure JWT handling.

### 2. Frontend: Leptos + Svelte 5 (WASM)
- **Why?** A hybrid approach leveraging **Leptos** for its Rust-based reactivity and **Svelte 5** for its modern, lightweight component model. All compiled to WASM.
- **Benefits:**
  - **Shared Types:** Share Rust structs between backend and frontend.
  - **Performance:** Near-native execution speed for complex state management.
  - **Bundle Size:** Highly optimized, sub-100KB gzipped.

### 3. Content Orchestration: Ruby DSL
- **Why?** Demonstrates Developer Experience (DX) and tooling expertise. A custom Ruby DSL allows for rapid content management without recompiling the entire Rust app.
- **Feature:** A custom REPL built in Ruby to "live-patch" the site structure.

---

## 🎨 Design & Animation

### 1. Dual Animation Engine
- **Engines:** [Anime.js](https://animejs.com/) & [GSAP](https://gsap.com/).
- **Rationale:** Demonstrates flexibility. Some UIs benefit from the precision of GSAP, while others thrive on the simplicity of Anime.js. We toggle between them at runtime.

### 2. Shaders: Lua → WGSL
- **Why?** Using Lua as an intermediate representation for shaders allows for easier scripting of complex GPU logic, which is then transpiled to WGSL for WebGPU.

### 3. Atomic Design System (SCSS)
- **Guidelines:** [GOV.UK Design System](https://design-system.service.gov.uk/) and [Carbon Design System](https://carbondesignsystem.com/).
- **A11y:** WCAG 2.2 AA compliant.

---

## ⚡ Specialized Services

### 1. ML Service: Python (FastAPI + PyTorch)
- **Why?** Python remains the gold standard for ML research and inference. FastAPI provides a low-overhead interface for real-time computer vision tasks.
- **Models:** PyTorch for training, ONNX for optimized browser inference.

### 2. Real-time: Elixir (Phoenix)
- **Why?** Phoenix Channels and the BEAM VM provide unmatched reliability for WebSockets and massive concurrency.
- **Use Case:** Live cursor tracking and multi-user collaboration.

---

## 🛠️ Tooling & Infrastructure

### 1. Figma MCP Server
- **Why?** Bridges the gap between designers and developers. Using the Model Context Protocol (MCP) to allow AI agents to understand and generate code directly from Figma designs.

### 2. Infrastructure
- **Containerization:** Docker & Docker Compose.
- **Orchestration:** Kubernetes (K8s).
- **CI/CD:** GitHub Actions.
- **Database:** PostgreSQL (Primary), Redis (Caching/PubSub).

---

## 📊 Technical Comparison

| Layer | Technology | Alternative Considered | Why we chose it |
|-------|------------|------------------------|-----------------|
| **Backend** | Rust (Loco.rs) | Go (Fiber) | Superior type safety and WASM ecosystem. |
| **Frontend** | Leptos (WASM) | React (Next.js) | Performance and native shared logic. |
| **Animation** | WebGPU | WebGL | Next-gen performance and compute shaders. |
| **Real-time** | Elixir | Node.js (Socket.io) | Fault tolerance and the BEAM VM. |
| **ML** | Python | Rust (Burn) | Ecosystem maturity and model availability. |

---
*Built for the next generation of visual interaction.*
