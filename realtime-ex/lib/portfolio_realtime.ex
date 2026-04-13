defmodule PortfolioRealtime do
  @moduledoc """
  Top-level namespace for the Portfolio Realtime sidecar service.

  This service provides real-time capabilities for the rust-portfolio-forever
  project via Phoenix Channels and Phoenix Presence:

  - **Channels**: bi-directional WebSocket communication between the browser
    and the server.  Each channel is identified by a topic string
    (e.g. `"presence:lobby"`).

  - **Presence**: tracks which users are connected to which topic,
    and distributes that state to all subscribers using a CRDT-based
    diff/join/leave mechanism built on top of PubSub.

  - **PubSub**: the distributed message bus that connects channel processes
    running on different BEAM nodes.  Within a single node it uses a local
    ETS-backed registry.

  Architecture:
      Browser ──WS──► Endpoint ──► UserSocket ──► PresenceChannel
                                                      │
                                               Phoenix.Presence
                                                      │
                                           Phoenix.PubSub (ETS)
  """
end
