import Config

# Configure Phoenix JSON library.
# Jason must be listed as a dependency in mix.exs.
config :phoenix, :json_library, Jason

# Configure the Endpoint (shared across all envs; overridden in dev/prod).
config :portfolio_realtime, PortfolioRealtimeWeb.Endpoint,
  url: [host: "localhost"],
  render_errors: [
    formats: [json: PortfolioRealtimeWeb.ErrorJSON],
    layout: false
  ],
  pubsub_server: PortfolioRealtime.PubSub,
  live_view: [signing_salt: "portfolio_realtime_lv_salt"]

# Configure logging — info level in all envs; override in dev.exs for debug.
config :logger, :console,
  format: "$time $metadata[$level] $message\n",
  metadata: [:request_id]

# Import environment-specific config last so it can override the above.
import_config "#{config_env()}.exs"
