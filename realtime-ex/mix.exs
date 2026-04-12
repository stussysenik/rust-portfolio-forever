defmodule PortfolioRealtime.MixProject do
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

  def application do
    [
      mod: {PortfolioRealtime.Application, []},
      extra_applications: [:logger, :runtime_tools]
    ]
  end

  defp elixirc_paths(:test), do: ["lib", "test/support"]
  defp elixirc_paths(_), do: ["lib"]

  defp deps do
    [
      # Web framework
      {:phoenix, "~> 1.7"},
      {:phoenix_live_view, "~> 0.20"},
      {:phoenix_pubsub, "~> 2.1"},
      
      # HTTP/WebSocket
      {:bandit, "~> 1.2"},
      {:websock_adapter, "~> 0.5"},
      
      # JSON
      {:jason, "~> 1.4"},
      
      # Real-time features
      {:phoenix_presence, "~> 0.3"},
      
      # Pub/Sub
      {:phoenix_pubsub_redis, "~> 3.0"},
      
      # Monitoring
      {:telemetry, "~> 1.2"},
      {:telemetry_metrics, "~> 0.6"},
      {:telemetry_poller, "~> 1.0"},
      
      # Development
      {:esbuild, "~> 0.8", runtime: Mix.env() == :dev},
      {:tailwind, "~> 0.2", runtime: Mix.env() == :dev},
      
      # Testing
      {:floki, "~> 0.35", only: :test}
    ]
  end

  defp aliases do
    [
      setup: ["deps.get"],
      "assets.setup": ["tailwind.install --if-missing", "esbuild.install --if-missing"],
      "assets.build": ["tailwind default", "esbuild default"],
      "assets.deploy": ["tailwind default --minify", "esbuild default --minify", "phx.digest"]
    ]
  end
end
