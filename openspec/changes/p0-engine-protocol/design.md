## Context

Engine: `vendor/splash`, submodule of `GQAdonis/splash`, branch `m1-1.8.2`, commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Target Mac: Apple M1 Max, 64 GB, macOS 26.7.4.

## Goals / Non-Goals

**Goals:** Rewrite the document from the source at the pinned commit.

**Non-Goals:** product code, any change under `vendor/splash`, work that belongs to a later phase.

## Decisions

- Read `runtime/engine/Protocol.hpp`, `Protocol.cpp`, `server/protocol.py` and `dev/tests/engine/protocol_golden.txt` in `vendor/splash`.
- Settle open items by observing upstream's own server and engine, not by writing a client.

## Risks / Trade-offs

- Some items may only be answerable by instrumenting the engine, which the project does not do. They stay unverified.
