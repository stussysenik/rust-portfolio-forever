defmodule PortfolioRealtime.Application do
  @moduledoc """
  OTP Application entry point — defines the supervision tree.

  OTP concepts:
  - **Application**: an OTP app is a reusable component with its own
    supervision tree.  Mix compiles it; the BEAM starts it via `start/2`.
  - **Supervisor**: a process that monitors its children and restarts them
    according to a strategy if they crash.
    - `:one_for_one` — only the crashed child is restarted.
    - `:one_for_all` — all children are restarted if any one crashes.
    - `:rest_for_one` — crashed child + those started after it are restarted.
  - **Child spec**: a map (or `{module, args}` shorthand) describing how to
    start, stop, and restart a child process.

  Supervision tree:
      PortfolioRealtime.Supervisor (one_for_one)
      ├── Phoenix.PubSub          (named :portfolio_realtime_pubsub)
      ├── PortfolioRealtime.Presence
      └── PortfolioRealtimeWeb.Endpoint
  """
  use Application

  @impl true
  def start(_type, _args) do
    children = [
      # Phoenix PubSub — must start before Presence and the Endpoint so both
      # can register themselves as subscribers on startup.
      {Phoenix.PubSub, name: PortfolioRealtime.PubSub},

      # Presence — CRDT-based user tracking built on top of PubSub.
      # Defined below in the same file for colocation; in larger apps it lives
      # in its own module file.
      PortfolioRealtime.Presence,

      # Phoenix Endpoint — owns the HTTP listener (Cowboy) and the WebSocket
      # upgrade path.  It starts last because it depends on PubSub + Presence.
      PortfolioRealtimeWeb.Endpoint
    ]

    opts = [strategy: :one_for_one, name: PortfolioRealtime.Supervisor]
    Supervisor.start_link(children, opts)
  end

  # Phoenix Endpoint calls config_change/3 after a hot code upgrade when the
  # configuration has changed.  We delegate to the Endpoint's handler.
  @impl true
  def config_change(changed, _new, removed) do
    PortfolioRealtimeWeb.Endpoint.config_change(changed, removed)
    :ok
  end
end

defmodule PortfolioRealtime.Presence do
  @moduledoc """
  Phoenix Presence — tracks connected users across the cluster.

  Phoenix.Presence uses a CRDT (conflict-free replicated data type) to
  propagate join/leave events across all nodes without a central store.
  On a single node it still works via local PubSub.

  Usage in a channel:
      {:ok, _} = PortfolioRealtime.Presence.track(socket, user_id, %{
        online_at: System.system_time(:second),
        cursor: %{x: 0, y: 0}
      })
      push(socket, "presence_state", PortfolioRealtime.Presence.list(socket))

  When users join or leave, Phoenix automatically broadcasts a `"presence_diff"`
  event with `joins` and `leaves` maps so clients can update their local state.
  """
  use Phoenix.Presence,
    otp_app: :portfolio_realtime,
    pubsub_server: PortfolioRealtime.PubSub
end
