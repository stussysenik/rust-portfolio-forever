defmodule PortfolioRealtimeWeb.PortfolioChannel do
  @moduledoc """
  WebSocket Channel for real-time portfolio updates
  - Live content updates
  - Collaboration cursors
  - Animation sync
  - Section reordering
  """
  use Phoenix.Channel
  
  alias PortfolioRealtime.Presence

  def join("portfolio:lobby", _payload, socket) do
    send(self(), :after_join)
    {:ok, socket}
  end
  
  def join("portfolio:section:" <> _section_id, _payload, socket) do
    send(self(), :track_presence)
    {:ok, socket}
  end

  def handle_info(:after_join, socket) do
    {:ok, _} = Presence.track(socket, socket.id, %{
      online_at: System.system_time(:second)
    })
    push(socket, "presence_state", Presence.list(socket))
    {:noreply, socket}
  end

  # Handle cursor movement for collaboration
  def handle_in("cursor_move", %{"x" => x, "y" => y}, socket) do
    broadcast_from!(socket, "cursor_move", %{user_id: socket.id, x: x, y: y})
    {:noreply, socket}
  end
  
  # Handle section reordering in real-time
  def handle_in("reorder_sections", %{"section_ids" => section_ids}, socket) do
    broadcast!(socket, "sections_reordered", %{
      section_ids: section_ids,
      updated_at: DateTime.utc_now() |> DateTime.to_iso8601()
    })
    {:noreply, socket}
  end
  
  # Handle content updates
  def handle_in("update_content", %{"content_id" => id, "changes" => changes}, socket) do
    broadcast!(socket, "content_updated", %{content_id: id, changes: changes})
    {:reply, {:ok, %{status: "updated"}}, socket}
  end
  
  # Handle animation trigger
  def handle_in("trigger_animation", %{"element" => el, "animation" => anim}, socket) do
    broadcast_from!(socket, "animation_triggered", %{element: el, animation: anim})
    {:noreply, socket}
  end
end
