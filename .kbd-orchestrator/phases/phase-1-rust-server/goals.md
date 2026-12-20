# Goals: phase-1-rust-server

Title: A Rust server drives the engine (plan Section 8, Phase 1).
Created: 2026-12-19. Authorized by the owner's signed start-successor manifest.

## Value

One user chats with Qwen4 through a Rust server on the target Mac, with no Python process running.

## Goals (from the plan; scope is binding only once this phase's contract is adopted)

- Cargo workspace scaffold in the Section 5.3 layout.
- `splash-protocol`: frame codec and message types for the engine, protocol version 20.
- `splash-engine`: Engine trait, child-process supervisor, restart, status model.
- `splash-chat`, minimal: chat template render, tokenize, plain output parsing.
- `splash-api`: chat completions (streaming and complete), models, health, ready, status.
- The server binary, including sidecar mode and the discovery record; `serve` in the CLI.
- First cut of `splash-core`: Managed and Attach modes, lifecycle, streamed text generation, cancellation, status.
- Exit: the P1 scenario set in Section 9.3, run against the Rust service at the phase boundary.

## Carried from Phase 0

- Withdrawn scope: "Four discovery documents and the toolchain record"; the owner's review is still owed.
- Baseline speed (decode, prefill, concurrency, time to first token) measured through the Rust service.
- 6-bit against 4-bit for Decision 2.
- Protocol open items (`docs/discovery/engine-protocol.md` section 16) and four unverified [V] items.
- First scenario: a chat completion that returns more than one token.

## Reflection proposals, not adopted scope

See `../phase-0-discovery/reflection.md`, Corrective Actions and Next Phase Seed.
