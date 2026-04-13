defmodule PortfolioRealtime.MixProject do
  @moduledoc """
  Mix project definition for the Portfolio Realtime sidecar.

  Mix concepts:
  - `project/0`     — metadata used by Mix tasks (compile, test, release, etc.)
  - `application/0` — tells the BEAM which OTP application module to start
                       and which built-in apps to boot first (logger, runtime_tools)
  - `deps/0`        — hex.pm dependencies; each tuple is {name, version_req}
  - `aliases/0`     — shortcut tasks, e.g. `mix setup` runs `mix deps.get`
  """
  use Mix.Project

  def project do
    [
      app: :portfolio_realtime,
      version: "0.1.0",
      elixir: "~> 1.15",
      elixirc_paths: elixirc_paths(Mix.env()),
      start_permanent: Mix.env() == :prod,
      aliases: aliases(),
      deps: deps()
    ]
  end

  # `mod:` is the OTP application callback module.
  # extra_applications lists standard OTP apps that must start before ours.
  def application do
    [
      mod: {PortfolioRealtime.Application, []},
      extra_applications: [:logger, :runtime_tools]
    ]
  end

  # Include test/support only when running tests so support modules
  # (e.g. channel test helpers) are compiled only in :test env.
  defp elixirc_paths(:test), do: ["lib", "test/support"]
  defp elixirc_paths(_), do: ["lib"]

  defp deps do
    [
      # Phoenix web framework — Endpoint, Router, Channels, Presence
      {:phoenix, "~> 1.7"},

      # Phoenix LiveView — included as the standard companion to Phoenix 1.7
      # even if not actively used; provides HEEx and live-reload tooling
      {:phoenix_live_view, "~> 1.0"},

      # Phoenix PubSub — distributed message bus used by Presence + Channels
      {:phoenix_pubsub, "~> 2.1"},

      # Cowboy HTTP + WebSocket server adapter for Phoenix
      {:plug_cowboy, "~> 2.7"},

      # JSON encoding/decoding (Phoenix uses this for channel payloads)
      {:jason, "~> 1.4"},

      # Telemetry metrics — defines metric types (counter, gauge, summary)
      {:telemetry_metrics, "~> 1.0"},

      # Telemetry poller — periodically emits VM + app metrics
      {:telemetry_poller, "~> 1.0"}
    ]
  end

  defp aliases do
    [
      # `mix setup` is the canonical "get the project ready" command
      setup: ["deps.get"]
    ]
  end
end
