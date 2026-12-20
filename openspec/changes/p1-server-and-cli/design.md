## Context

Plan Sections 5.4 and 7.9. Phase 1 serves one user on one Mac. Tailnet binding is Phase 5 and authentication is Phase 4.

## Goals / Non-Goals

**Goals:** Build the server and CLI binaries.

**Non-Goals:** anything the plan assigns to a later phase; any change under `vendor/splash`; any comparison with upstream's Python server.

## Decisions

- Configuration: a YAML file (`--config`), overridden by environment variables prefixed `RUSTYSPLASH_`, overridden by flags. Phase 1 keys: `[server] bind, port`; `[engine] binary, model, max_context, max_memory, extra_args`; `[privacy] log_content` (must be false; true is refused).
- `engine.model` is a path to an installed model directory in Phase 1. Model ids and downloads are Phase 3.
- Bind: `loopback` only in Phase 1. Any other value is refused at start-up with a message naming the phase that adds it. The listener binds `127.0.0.1` and `::1` is not opened.
- Sidecar mode (`--sidecar`): binds `127.0.0.1` on the given port or an ephemeral one, writes the discovery record with the bound address, prints one JSON line with the address on stdout, and exits when its parent goes away (stdin EOF) or on SIGTERM.
- Start-up order: read configuration, check the discovery record (a live record is a clear error naming the other process), start `Splash` in Managed mode with an exclusive engine, write the record, then listen. `/ready` turns 200 when the engine is Ready.
- Shutdown on SIGTERM or SIGINT: stop accepting, give in-flight requests 5 seconds, shut `Splash` down, remove the record.
- `rustysplash serve` runs the same server in the foreground with the same flags. `rustysplash status` reads the discovery record and prints the server's `/status`.
- Logs go to stderr through `tracing-subscriber`, one line per event, level from `RUSTYSPLASH_LOG` (default info).
- Both binaries share one library module for configuration and server start, kept inside `bins/rustysplashd` as a library target that `rustysplash` depends on.

## Risks / Trade-offs

- "A sidecar is local only" is tested from the same Mac by connecting to its non-loopback address, not from a second device.
- Exiting on stdin EOF means a sidecar started from a shell with stdin closed exits at once. The flag is for parent applications; `serve` is for people.
