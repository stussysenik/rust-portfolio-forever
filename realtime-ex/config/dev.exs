import Config

# Dev Endpoint: bind to loopback only, port 4000, with live-reload disabled
# (no assets pipeline in this sidecar).
config :portfolio_realtime, PortfolioRealtimeWeb.Endpoint,
  http: [ip: {127, 0, 0, 1}, port: 4000],
  check_origin: false,
  debug_errors: true,
  code_reloader: true,
  watchers: []

# Verbose logging in dev so you can see channel join/leave events.
config :logger, level: :debug

# Do not include metadata nor timestamps in development logs.
config :logger, :console, format: "[$level] $message\n"
