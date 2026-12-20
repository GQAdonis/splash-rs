## Context

Plan Sections 5.4 and 7.9. Phase 1 serves one user on one Mac. Tailnet binding is Phase 5 and authentication is Phase 4.

## Goals / Non-Goals

**Goals:** Build the server and CLI binaries.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Resolve defaults, then YAML (`--config` or `RUSTYSPLASH_CONFIG`), then `RUSTYSPLASH_*` variables, then explicit flags. YAML accepts top-level `home` and `log`. The `server` section controls binding, port, hosts, body size and shutdown. The `engine` section sets binary, model, context, memory, pending limit and extra arguments. Reject unknown keys and `privacy.log_content: true`.
- `--print-config` prints the effective settings as JSON and exits before serving. It hides engine argument values and custom log filters. `server.body_limit_bytes` defaults to 33554432 (32 MiB).
- `engine.model` is a path to an installed model directory in Phase 1. Model ids and downloads are Phase 3.
- `engine.pending_limit` caps outstanding requests at 64 by default. Set a positive integer in YAML, override it with `RUSTYSPLASH_ENGINE_PENDING_LIMIT`, or pass `--engine-pending-limit`. The server passes the resolved value directly to the managed engine builder.
- Bind: `loopback` only in Phase 1. Any other value is refused at start-up with a message naming the phase that adds it. The listener binds `127.0.0.1` and `::1` is not opened.
- The optional YAML list `server.allowed_hosts`, comma-separated `RUSTYSPLASH_SERVER_ALLOWED_HOSTS` and `--server-allowed-hosts` restrict HTTP host names without changing the bind address. Each source replaces the lower-priority list. The list must contain at least one entry and may only include `127.0.0.1`, `localhost` and `[::1]`.
- A sidecar (`--sidecar`) prints one JSON line on stdout announcing the bound loopback address. It uses the requested port or an ephemeral one. It exits when its parent goes away (stdin EOF) or on SIGTERM.
- After configuration, reserve exclusive ownership of `<home>/engine.lock` through `splash-core`. A second server refuses to start and names the current owner when its record is available. A stale PID cannot prevent a new reservation.
- Bind the listener while holding the reservation. A bind or announcement failure releases the reservation without starting an engine. Serve `/health` and `/ready` during model loading. Once the engine is ready, publish the address in discovery and return 200 from `/ready`.
- SIGTERM, SIGINT and SIGHUP initiate graceful shutdown. Stop accepting and drain requests for up to `server.grace_seconds` (default 5). A single `server.shutdown_timeout_seconds` budget (default 15) covers drain, engine stop, reaping and discovery cleanup. Reserve the final 10% of that budget, capped at one second, for forced cleanup. A second signal forces cleanup immediately. With the defaults, escalate at 14 seconds and return a runtime error at 15 seconds if cleanup remains unconfirmed.
- `rustysplash serve` runs the same server in the foreground with the same flags. `rustysplash status` reads the discovery record and prints the server's `/status`.
- For `status`, resolve the discovery home from the default, YAML `home`, `RUSTYSPLASH_HOME` and `--home` in that order. Accept the same configuration file selector. `status --print-config` shows the effective home without starting an engine or requiring a model.
- Logs go to stderr through `tracing-subscriber`. The default filter is `info`. YAML `log`, `RUSTYSPLASH_LOG` and `--log` follow normal precedence. Reject an invalid resolved filter even when printing the configuration.
- Send diagnostics to stderr. Exit 1 for runtime failures, 2 for invalid arguments or configuration, and 3 when `rustysplash status` finds no running server. A successful status request prints the result on stdout and displays unfamiliar states as `unknown`.
- Both binaries share one library module for configuration and server start, kept inside `bins/rustysplashd` as a library target that `rustysplash` depends on.
- The daemon reports a runtime failure if the supervisor cannot confirm shutdown or the discovery record cannot be removed. Keep 127.0.0.1 in the allowed hosts when using the built-in Attach client.

## Risks / Trade-offs

- "A sidecar is local only" is tested from the same Mac by connecting to its non-loopback address, not from a second device.
- Exiting on stdin EOF means a sidecar started from a shell with stdin closed exits at once. The flag is for parent applications; `serve` is for people.

## Phase 1 review repair

Discovery publishes 127.0.0.1. Reject an effective server.allowed_hosts list that omits that IP, including a localhost-only list, as invalid configuration before startup. Keep the current defaults and loopback restrictions. SIDE-1 exercises the published address with default settings. It does not inject an invalid list.
