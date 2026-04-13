# realtime-ex — Portfolio Realtime Service

Elixir + Phoenix sidecar providing WebSocket channels and presence tracking
for the rust-portfolio-forever project.  Runs on **port 4000**.

## Endpoints

| Method | Path       | Description                          |
|--------|------------|--------------------------------------|
| GET    | `/healthz` | Liveness probe → `{"status": "ok"}` |
| WS     | `/socket`  | Phoenix channel WebSocket mount      |

### Channel topics

| Topic               | Description                          |
|---------------------|--------------------------------------|
| `presence:lobby`    | Global presence room                 |
| `presence:<name>`   | Any named presence sub-room          |

### Client events (send to server)

| Event         | Payload                     | Description                    |
|---------------|-----------------------------|--------------------------------|
| `cursor:move` | `{x: float, y: float}`      | Broadcast cursor position      |

### Server events (received by client)

| Event            | Description                                        |
|------------------|----------------------------------------------------|
| `presence_state` | Full presence snapshot on join                     |
| `presence_diff`  | Join/leave delta (auto-broadcast by Phoenix)       |
| `cursor:moved`   | Another user's cursor position                     |

## Running locally

```bash
# Get dependencies
mix deps.get

# Start the server with an interactive shell
iex -S mix phx.server
```

The server starts at `http://localhost:4000`.

## Connecting via JavaScript

```js
import { Socket } from "phoenix";

const socket = new Socket("ws://localhost:4000/socket", { params: {} });
socket.connect();

const channel = socket.channel("presence:lobby", {});

channel.on("presence_state", state => console.log("initial state", state));
channel.on("presence_diff", diff => console.log("diff", diff));
channel.on("cursor:moved", ({ user_id, x, y }) => {
  console.log(`User ${user_id} moved to (${x}, ${y})`);
});

channel.join()
  .receive("ok", () => console.log("joined"))
  .receive("error", err => console.error("join failed", err));

// Send a cursor movement
channel.push("cursor:move", { x: 0.5, y: 0.3 });
```

## Project structure

```
realtime-ex/
├── config/
│   ├── config.exs      ← shared config
│   ├── dev.exs         ← port 4000, debug logging
│   ├── prod.exs        ← production flags
│   └── runtime.exs     ← env-var overrides for releases
├── lib/
│   ├── portfolio_realtime.ex
│   ├── portfolio_realtime/
│   │   ├── application.ex   ← supervision tree + Presence module
│   │   └── endpoint.ex      ← Phoenix.Endpoint
│   └── portfolio_realtime_web/
│       ├── channels/
│       │   ├── user_socket.ex       ← WebSocket auth + topic routing
│       │   └── presence_channel.ex  ← live cursors + presence tracking
│       ├── controllers/
│       │   └── health_controller.ex
│       ├── router.ex
│       └── telemetry.ex
└── priv/static/        ← static assets (empty, no asset pipeline needed)
```

## TODO

- Add JWT authentication in `UserSocket.connect/3` via Guardian or Joken
- Update Presence metadata on `cursor:move` so late joiners see last position
- Add a `/readyz` endpoint that verifies PubSub connectivity
- Wire up `PortfolioRealtimeWeb.Telemetry` as a child of the supervision tree
- Add Phoenix.Presence metadata fields: display_name, avatar_url, section
