defmodule PortfolioRealtimeWeb.HealthController do
  @moduledoc """
  Liveness probe controller — GET /healthz → HTTP 200.

  Phoenix Controller concepts:
  - **use Phoenix.Controller**: injects `action/2` dispatch, `render/2`,
    `json/2`, `text/2`, and other response helpers.
  - **action_fallback**: declares an error-handling controller that Phoenix
    calls automatically if an action returns `{:error, reason}`.  Not needed
    here because health checks are trivially simple.
  - **json/2**: serialises a map to JSON and sets Content-Type:
    application/json.  Under the hood it calls Jason.encode!/1 (or Poison if
    configured as the JSON library).

  Kubernetes/Docker liveness check usage:
      livenessProbe:
        httpGet:
          path: /healthz
          port: 4000
        initialDelaySeconds: 5
        periodSeconds: 10
  """
  use Phoenix.Controller, formats: [:json]

  @doc """
  Returns `{"status": "ok"}` with HTTP 200.

  This endpoint checks nothing except that the BEAM process is alive and the
  Endpoint plug pipeline is responsive.  For a readiness check that verifies
  downstream dependencies (PubSub, Presence), add a separate `/readyz`.
  """
  def index(conn, _params) do
    json(conn, %{status: "ok"})
  end
end
