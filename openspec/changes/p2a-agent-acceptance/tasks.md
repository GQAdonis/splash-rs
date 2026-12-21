## 1. Demonstrate the real agent and host journeys

scope: features/**, docs/verification/**, docs/discovery/reference-transcripts/**, docs/discovery/evidence/**, Cargo.lock

Predecessor: p2a-chat-gateway. Executable behavior authoring begins only after complete phase production.

- [ ] 1.1 After all production work, author the pinned BDD runner, isolated fixture loading, independent observers, evidence redaction and cleanup (AGENT-1, TOOL-1, SCHEMA-1, THINK-1, WIRE-1, MEDIA-1, LIMIT-1, HOST-1)
- [ ] 1.2 Author the real UAR journey and its wrong-result control (AGENT-1)
- [ ] 1.3 Author the reviewed template, call and replay journey and its identity control (TOOL-1)
- [ ] 1.4 Author the 50-request schema journey and its false-completion control (SCHEMA-1)
- [ ] 1.5 Author the reasoning and sampling journey and its channel control (THINK-1)
- [ ] 1.6 Author the usage and error journey and its terminal-event control (WIRE-1)
- [ ] 1.7 Author the cold media and sandbox journey and its missing-pixels control (MEDIA-1)
- [ ] 1.8 Author the admission and recovery journey and its leaked-capacity control (LIMIT-1)
- [ ] 1.9 Author the two public host journeys and their typed-failure control (HOST-1)

## Required coverage within the listed tasks

Task 1.1 binds the immutable case observation to the canonical contract, adoption revision, build, plan, run and assertion identities. Each negative command attempts every listed mutation independently against a fresh copy and names every expected rejection. Any missing rejection fails verification. No model rerun for an observation mutation.

**1.2 · AGENT-1** — Record actual engine Done input and output for every turn independently over the private pipe and correlate request IDs with provider calls, usage chunks and the AG-UI terminal record. Before the two successful jobs run one separate call through the same local MCP server using invalid ID wx-invalid. Require explicit refusal, zero weather data and no change to job state. Add one separate isolated cross-job refusal before the valid runs. Establish Vale Orchard then supply the valid Cedar ID wx-582k to the real weather tool in that same session.

**1.3 · TOOL-1** — Use both the whole-response and streamed variant sets. Observe a real parallel multi-call response, separate argument fragments including a split multibyte character at the transport boundary and indexed interleaving at the receiving parser. Record only fragment positions and type and linkage checks. Include a truncated call and an unknown forced name.

**1.4 · SCHEMA-1** — Observe all 50 user request IDs from ingress through the matching engine token stream to the actual wire response. In memory independently decode the committed visible bytes per request using the pinned token table, removing only the reviewed boundaries. Outside the 50 schedule one case per listed policy and two divergent branches plus one overlong forced prefix. Bind a preselected child with an independently known allowed set different from its parent. Require both expected and observed inequality before the challenge.

**1.5 · THINK-1** — Run enable and disable variants separately in complete and streaming mode. Associate independent reference delimiter offsets with visible, tool and reasoning channels, verifying visible text and the enabled reasoning transition per mode. Require a real streamed delimiter split and history with and without preservation. In each response mode hold enable_thinking true and history fixed while toggling preserve_thinking true then false. Place the earlier assistant reasoning marker before the final user turn. Repeat both preservation settings with thinking disabled.

**1.6 · WIRE-1** — Require a credential-free GET returning 200, object list and exactly one model with ID mlx-community/Qwen4-35B-A3B-4bit from the independently identified model directory. Use that returned value directly on subsequent valid requests. Record provenance and confirm no fallback. Exercise unknown model, null options and null include_usage separately.

**1.7 · MEDIA-1** — Use a new cold cache for each of the image and two-page PDF sets. Before document parsing a separate test-owned process must read a nonsecret scratch sentinel and connect to an isolated loopback listener. Require the actual worker under its production profile to attempt those same operations and independently witness both explicit permission denials. Only fixture resources may be targeted.

**1.8 · LIMIT-1** — Run two fixed pressure profiles sequentially. First use the 128 MiB default then a 1 MiB edge override. Second use an approved 320 MiB cap with a 640 MiB aggregate. Synchronize declared-length uploads after reservation before body delivery. From 512 MiB held, the second profile must admit a further 128 MiB. Refuse one more byte at the applicable ceiling with 503 and release all on disconnect. No large prompt reaches inference. In a separate default-profile subcase hold a real decoded structured job before completion and observe its nonzero retained charge R independently from the compact encoding of its retained response schema and other nonempty components under server/connections.py:530–559. Use no images here. With the job alive reserve 512 MiB minus R in legal chunks on other connections, then request one further byte.

**1.9 · HOST-1** — In each real mode exercise the named tool round trip plus one strict-schema object, an enabled reasoning stream and the cold image and two-page PDF fixture. Compare structured types, channel offsets, figures and page facts using C, D and F references. Independently record actual engine counters per turn and compare host usage. Use distinct fresh server homes for Managed and the daemon. In each mode time one real streamed request from public invocation with a five-second budget. Use controlled resource contention during actual setup for 1–2 seconds, then withhold further delivery past the original deadline while keeping the consumer connected. Use independent monotonic setup and delivery observations and no replacement backend.
