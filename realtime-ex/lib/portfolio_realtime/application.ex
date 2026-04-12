defmodule PortfolioRealtime.Application do
  @moduledoc """
  OTP Application for Portfolio Realtime Service
  
  Phoenix LiveView + PubSub + Presence for real-time collaboration
  """
  use Application

  @impl true
  def start(_type, _args) do
    children = [
      {Phoenix.PubSub, name: PortfolioRealtime.PubSub},
      PortfolioRealtime.Presence,
      PortfolioRealtimeWeb.Endpoint,
    ]

    opts = [strategy: :one_for_one, name: PortfolioRealtime.Supervisor]
    Supervisor.start_link(children, opts)
  end
end

defmodule PortfolioRealtime.Presence do
  use Phoenix.Presence,
    otp_app: :portfolio_realtime,
    pubsub_server: PortfolioRealtime.PubSub
end
