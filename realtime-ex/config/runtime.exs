import Config

# runtime.exs is evaluated at *runtime* (not compile time) for releases.
# Use it to read environment variables so the same binary can be configured
# differently across staging / production without a recompile.

if config_env() == :prod do
  host = System.get_env("PHX_HOST") || "localhost"
  port = String.to_integer(System.get_env("PORT") || "4000")

  config :portfolio_realtime, PortfolioRealtimeWeb.Endpoint,
    url: [host: host, port: 443, scheme: "https"],
    http: [
      ip: {0, 0, 0, 0, 0, 0, 0, 0},
      port: port
    ],
    secret_key_base:
      System.get_env("SECRET_KEY_BASE") ||
        raise("""
        Environment variable SECRET_KEY_BASE is missing.
        You can generate one by calling: mix phx.gen.secret
        """)
end
