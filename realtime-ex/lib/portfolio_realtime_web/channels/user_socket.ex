defmodule PortfolioRealtimeWeb.UserSocket do
  @moduledoc """
  Phoenix UserSocket — authenticates WebSocket connections and routes topics.

  Phoenix Channel concepts:
  - **UserSocket**: the single WebSocket connection from a client.  Many
    channels (topics) can be multiplexed over one socket, which means the
    client only opens one TCP connection regardless of how many topics it
    subscribes to.
  - **channel/2**: declares which topic patterns are handled by which channel
    module.  Wildcards (`*`) match any suffix after the colon.
  - **connect/3**: called once per WebSocket handshake.  Return `{:ok, socket}`
    to allow the connection or `:error` to reject it.  This is the right place
    to authenticate JWT tokens or API keys.
  - **id/1**: returns a string that uniquely identifies this socket, used by
    Presence to namespace metadata and by `disconnect_socket/1` to boot a user.

  Topic format:  `"presence:<subtopic>"`
    - `"presence:lobby"` — the global presence room
    - `"presence:section:hero"` — a per-section presence room

  TODO: implement JWT authentication in connect/3 before going to production.
  """
  use Phoenix.Socket

  # Route all "presence:*" topics to PresenceChannel.
  # The `*` wildcard captures anything after the colon and is available
  # inside the channel as `socket.topic`.
  channel "presence:*", PortfolioRealtimeWeb.PresenceChannel

  @impl true
  def connect(_params, socket, _connect_info) do
    # TODO: authenticate params["token"] via Guardian or Joken before
    # assigning the user_id.  For now, accept all connections.
    {:ok, assign(socket, :user_id, generate_guest_id())}
  end

  @impl true
  def id(socket), do: "user_socket:#{socket.assigns.user_id}"

  # Generates a short random guest identifier for anonymous users.
  # Replace with a real user ID from your auth system.
  defp generate_guest_id do
    :crypto.strong_rand_bytes(8) |> Base.url_encode64(padding: false)
  end
end
