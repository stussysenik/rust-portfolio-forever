defmodule PortfolioRealtimeWeb.Router do
  @moduledoc """
  Phoenix Router — maps HTTP paths to controller actions.

  Phoenix Router concepts:
  - **pipeline/2**: a named series of plugs applied to a group of routes.
    `:api` is the conventional pipeline for JSON API endpoints — it skips
    browser-specific plugs like CSRF and session cookies.
  - **scope/2**: a URL prefix namespace.  All routes inside `scope "/api"`
    are prefixed with `/api`.  Scopes can also specify which pipeline to use.
  - **get/3**: shorthand for `match :get, path, controller, action`.
  - **socket/3**: declared in the Endpoint, not here — the Router never sees
    WebSocket traffic directly; it only handles HTTP requests.
  """
  use Phoenix.Router

  import Plug.Conn
  import Phoenix.Controller

  pipeline :api do
    plug :accepts, ["json"]
  end

  # Health probe — no auth, no CORS, just a fast liveness check.
  scope "/", PortfolioRealtimeWeb do
    pipe_through :api

    get "/healthz", HealthController, :index
  end
end
