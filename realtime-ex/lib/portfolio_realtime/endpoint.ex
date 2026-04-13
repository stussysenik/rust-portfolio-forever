defmodule PortfolioRealtimeWeb.Endpoint do
  @moduledoc """
  Phoenix Endpoint — the HTTP/WebSocket entry point for the service.

  Phoenix concepts:
  - **Endpoint**: the outermost layer of a Phoenix application.  It wraps
    the connection in a Plug pipeline (parsers, session, CSRF, CORS) and
    dispatches it to the Router.
  - **socket/3**: declares a WebSocket (or long-poll) mount point.  The
    UserSocket module decides which channels are accessible at that path.
  - **plug/2**: inserts a Plug middleware into the pipeline.
    - `Plug.RequestId` — adds an X-Request-Id header for tracing.
    - `Plug.Telemetry` — emits `[:phoenix, :endpoint, :start/stop]` events.
    - `Plug.Parsers` — decodes JSON / multipart / urlencoded request bodies.
    - `PortfolioRealtimeWeb.Router` — Phoenix router, final plug in the chain.

  The Endpoint is started as a supervised process in Application.ex;
  it internally starts the Cowboy HTTP server on the configured port.
  """
  use Phoenix.Endpoint, otp_app: :portfolio_realtime

  # Mount the UserSocket at the "/socket" path.
  # The `websocket:` and `longpoll:` options can be customised per deployment.
  socket "/socket", PortfolioRealtimeWeb.UserSocket,
    websocket: true,
    longpoll: false

  # Standard Plug pipeline:
  plug Plug.RequestId
  plug Plug.Telemetry, event_prefix: [:phoenix, :endpoint]

  plug Plug.Parsers,
    parsers: [:urlencoded, :multipart, :json],
    pass: ["*/*"],
    json_decoder: Phoenix.json_library()

  plug Plug.MethodOverride
  plug Plug.Head

  plug PortfolioRealtimeWeb.Router
end
