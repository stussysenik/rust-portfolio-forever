defmodule PortfolioRealtimeWeb.PresenceChannel do
  @moduledoc """
  Presence Channel — live cursors and user presence tracking.

  Phoenix Channel concepts:
  - **join/3**: called when a client subscribes to a topic.  Must return
    `{:ok, socket}` (or `{:ok, reply, socket}` to send an initial payload).
    Sending `:after_join` to self() defers presence tracking until after the
    join reply is sent, which avoids a race where the client receives a
    `presence_state` before its join is confirmed.
  - **handle_in/3**: handles an incoming message from the client.
    Return `{:noreply, socket}` to acknowledge without a reply, or
    `{:reply, {:ok, payload}, socket}` to send a reply back to the sender only.
  - **broadcast!/3**: sends a message to ALL subscribers of this topic,
    including the sender.
  - **broadcast_from!/3**: sends to all subscribers EXCEPT the sender.
    Preferred for cursor updates to avoid the client echoing its own cursor.

  Presence concepts:
  - `Presence.track/3`: registers the socket in the CRDT map for this topic.
    Internally this calls `Phoenix.Tracker` which uses a gossip protocol to
    replicate state across BEAM nodes.
  - `Presence.list/1`: returns the current presence map for the socket's topic.
    Keys are the `user_id` strings; values are `%{metas: [%{...}]}` maps.
  - `"presence_state"` push: the full presence snapshot sent to a new joiner.
  - `"presence_diff"`: automatically broadcast by Phoenix when any tracked
    process joins or leaves; contains `%{joins: %{}, leaves: %{}}`.

  Topic format: `"presence:<subtopic>"`
  Channel message events:
    - Client → Server: `"cursor:move"` with `%{"x" => float, "y" => float}`
    - Server → Client: `"cursor:moved"` with cursor + user_id
    - Server → Client: `"presence_state"` on join
    - Server → Client: `"presence_diff"` on any join/leave (auto by Phoenix)
  """
  use Phoenix.Channel

  alias PortfolioRealtime.Presence

  # ---------------------------------------------------------------------------
  # Join
  # ---------------------------------------------------------------------------

  @impl true
  def join("presence:" <> _subtopic, _payload, socket) do
    # Defer presence tracking until after the join ack is sent to the client.
    # This prevents a race condition where presence_state arrives before the
    # join confirmation.
    send(self(), :after_join)
    {:ok, socket}
  end

  # ---------------------------------------------------------------------------
  # Internal messages
  # ---------------------------------------------------------------------------

  @impl true
  def handle_info(:after_join, socket) do
    user_id = socket.assigns.user_id

    # Track this user in Presence for the current topic.
    # The metadata map can include anything the UI needs: display name,
    # avatar URL, cursor colour, current section, etc.
    {:ok, _ref} =
      Presence.track(socket, user_id, %{
        online_at: System.system_time(:second),
        cursor: %{x: 0.0, y: 0.0}
      })

    # Push the full current presence state to the newly joined client.
    # Other clients already connected will receive a `presence_diff` event
    # automatically via Phoenix.Tracker gossip.
    push(socket, "presence_state", Presence.list(socket))

    {:noreply, socket}
  end

  # ---------------------------------------------------------------------------
  # Client events
  # ---------------------------------------------------------------------------

  @doc """
  Handle a cursor movement event from the client.

  Payload: `%{"x" => float, "y" => float}`
    - `x`, `y` — normalised viewport coordinates in the range [0.0, 1.0]
                  so they're resolution-independent.

  Broadcasts `"cursor:moved"` to all OTHER subscribers (not back to sender).

  The second clause is a fallback that silently drops unknown events.
  In production, log or meter unexpected client events in the fallback.

  TODO: update the Presence metadata so late-joining clients see the last
  known cursor position in their initial `presence_state`.
  """
  # Attach @doc to the function head so it covers both clauses without
  # triggering the "redefining @doc" compiler warning.
  @impl true
  def handle_in(event, payload, socket)

  def handle_in("cursor:move", %{"x" => x, "y" => y}, socket) do
    broadcast_from!(socket, "cursor:moved", %{
      user_id: socket.assigns.user_id,
      x: x,
      y: y
    })

    {:noreply, socket}
  end

  # Fallback — silently ignore unknown events.
  def handle_in(_event, _payload, socket) do
    {:noreply, socket}
  end
end
