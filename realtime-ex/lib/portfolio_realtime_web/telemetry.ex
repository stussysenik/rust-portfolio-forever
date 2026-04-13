defmodule PortfolioRealtimeWeb.Telemetry do
  @moduledoc """
  Telemetry supervisor stub — wires up metrics and periodic measurements.

  Phoenix Telemetry concepts:
  - **:telemetry** (the library): a lightweight event bus built into Erlang/OTP.
    Modules call `:telemetry.execute/3` to emit named events; handlers
    subscribed via `:telemetry.attach/4` receive them synchronously.
  - **Telemetry.Metrics**: defines *what* to measure (counter, gauge, summary).
    The definitions here are passed to a reporter (e.g. Prometheus, StatsD)
    that actually publishes the numbers.
  - **:telemetry_poller**: a GenServer that fires periodic events so you can
    measure things that don't have natural event hooks (memory usage, queue
    lengths, etc.).

  TODO: attach a reporter (e.g. `telemetry_metrics_prometheus`) to actually
  export these metrics to a scrape endpoint or StatsD sink.
  """
  use Supervisor

  import Telemetry.Metrics

  def start_link(arg) do
    Supervisor.start_link(__MODULE__, arg, name: __MODULE__)
  end

  @impl true
  def init(_arg) do
    children = [
      # Periodic BEAM VM measurements emitted every 10 seconds.
      {:telemetry_poller,
       measurements: periodic_measurements(),
       period: :timer.seconds(10),
       name: :portfolio_realtime_poller}
    ]

    Supervisor.init(children, strategy: :one_for_one)
  end

  @doc "Metric definitions passed to a reporter."
  def metrics do
    [
      # Phoenix HTTP request metrics (emitted by the Endpoint plug)
      summary("phoenix.endpoint.stop.duration",
        unit: {:native, :millisecond},
        tags: [:method, :status]
      ),

      # Phoenix channel join/message metrics
      counter("phoenix.channel_joined.count"),
      counter("phoenix.channel_handled_in.count", tags: [:event]),

      # BEAM VM metrics
      last_value("vm.memory.total", unit: :byte),
      last_value("vm.total_run_queue_lengths.total"),
      last_value("vm.total_run_queue_lengths.cpu")
    ]
  end

  defp periodic_measurements do
    [
      # Emit BEAM memory + run-queue measurements
      {__MODULE__, :emit_vm_measurements, []}
    ]
  end

  @doc false
  def emit_vm_measurements do
    memory = :erlang.memory()

    :telemetry.execute([:vm, :memory], %{total: memory[:total]}, %{})

    lengths = :erlang.statistics(:run_queue_lengths)

    :telemetry.execute(
      [:vm, :total_run_queue_lengths],
      %{total: Enum.sum(lengths), cpu: Enum.sum(Enum.drop(lengths, -1))},
      %{}
    )
  end
end
