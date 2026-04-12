# Multi-stage Dockerfile for Portfolio Application

# Stage 1: Rust backend builder
FROM rust:1.75-slim as backend-builder
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src
COPY shared ../shared
RUN cargo build --release

# Stage 2: Frontend builder (with WASM)
FROM rust:1.75-slim as frontend-builder
RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk wasm-bindgen-cli
WORKDIR /app/frontend
COPY frontend/Cargo.toml ./
COPY frontend/src ./src
COPY frontend/index.html ./
COPY shared ../shared
RUN trunk build --release

# Stage 3: Python ML service
FROM python:3.11-slim as ml-service
WORKDIR /app/realtime-py
COPY realtime-py/requirements.txt ./
RUN pip install --no-cache-dir -r requirements.txt
COPY realtime-py/main.py ./

# Stage 4: Elixir real-time service
FROM elixir:1.16-slim as elixir-builder
WORKDIR /app/realtime-ex
COPY realtime-ex/mix.exs realtime-ex/mix.lock ./
RUN mix deps.get
COPY realtime-ex/lib ./lib
RUN mix compile

# Stage 5: Production runtime
FROM debian:bookworm-slim as production
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy backend binary
COPY --from=backend-builder /app/backend/target/release/portfolio-cli /usr/local/bin/

# Copy frontend static files
COPY --from=frontend-builder /app/frontend/dist ./static

# Copy Python service
COPY --from=ml-service /app/realtime-py ./ml-service

# Copy Elixir service
COPY --from=elixir-builder /app/realtime-ex ./realtime-ex

# Copy configuration
COPY backend/config ./config

EXPOSE 3000 8001 4000

CMD ["portfolio-cli", "start"]
