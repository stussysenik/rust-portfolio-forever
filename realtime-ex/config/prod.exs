import Config

# Production Endpoint: port and host are overridden at runtime via
# environment variables in runtime.exs.  See that file for details.
config :portfolio_realtime, PortfolioRealtimeWeb.Endpoint,
  cache_static_manifest: "priv/static/cache_manifest.json",
  server: true

# Production logging: structured JSON logging would go here.
config :logger, level: :info
