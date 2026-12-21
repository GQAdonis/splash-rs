# Phase 1 reflection · 2026-12-21

## Delta

The plan expected one acceptance run. The first build passed but Clippy stopped execution before any scenario ran. Two lint repairs and one resource pause preceded the first eight passing results. The independent boundary review then found two reachable defects outside the eight scenarios. The final repair invalidated those results. Five cases ran on December 20 and three on December 21 on the same repaired candidate, a931b7a.

## Root Cause

1. The codec and daemon contained lint violations. The adopted method reserved compiler feedback for the boundary. Another Cargo job prevented the LIB-1 launch until isolation returned.
2. Attach started its timer after response headers. Managed omitted preparation time. Separately, a permitted host list could exclude the IP in discovery. None of the eight oracles injected these conditions.
3. Incomplete historical metering left no support for certifying cumulative time, tool calls or no-progress cycles. All three authorized repairs were consumed.

## Corrective Actions

1. Preserve raw failures and distinguish a pre-launch refusal from a failed scenario. Keep command receipts across authorized resumptions.
2. Commit 91d4302 enforced one deadline and bounded control calls. Commit a931b7a required the published IP. Independent source confirmation covered both repairs. The edge conditions remain unexercised at runtime.
3. Record cumulative usage from the first task in subsequent work. The signed [operator exit](amendments/phase-1-closure.json) acknowledges incomplete accounting. KBD recorded CLOSED_SUPERSEDED at revision 586 without withdrawals.

## Recalled Lessons

The original plan in prior-context.md counted 29 tasks. Reconciliation after amendments and repairs counted 34. The Phase 0 seed called for measured service behavior. CHAT-1 measured one 4-bit stream. The lack of a comparable native decode measurement recurred, so the baseline does not establish speed parity.

## Goals

All eight adopted outcomes were met (8/8, 100%). The [closure packet](closure-packet.md) binds the individual verdicts and controls to the [combined evidence](boundary-results-b5-3-refreshed.json).

| Outcome | Verdict |
| --- | --- |
| PROTO-1 reproduces the golden frames | PASS |
| CHAT-1 streams through the Rust service without Python | PASS |
| ENG-1 recovers from engine loss | PASS |
| LIB-1 generates without TCP listeners | PASS |
| LIB-2 cancels on stream drop | PASS |
| LIB-3 ends the managed engine with its host | PASS |
| SIDE-1 attaches to a single engine | PASS |
| SIDE-2 limits sidecar connections to loopback | PASS |

## Delivered Changes

KBD, OpenSpec and the progress projection agreed on 34/34 tasks in eight changes covering the workspace, codec, supervisor, chat, core library, HTTP API, server and CLI, and behavior scenarios. The changes remain in OpenSpec. No certification, deployment or publication occurred.

## Contract accuracy

Two signed amendments followed adoption. There were zero contract-caused blocks and zero outstanding scenarios or controls. Three of three repairs were used. No post-closure escapes were known at closure. The independent review recorded one high and one medium finding. A separate artifact-refiner count is unavailable. See [accuracy.json](accuracy.json).

## Technical Debt

A stalled peer, consumer backpressure and localhost-only configuration still lack direct runtime observations. Full workspace lint and safety checks were not repeated on the last candidate. The evidence does not establish client latency, memory pressure or concurrent throughput.

## Architecture Integrity

The gateway used the public core API. The unchanged engine was pinned to 4e1b206c. Managed mode and sidecar attachment retained distinct ownership and listener behavior.

## Cross-Tool Coordination Notes

The canonical contract was binding 3, digest 016f4a8f. The historical method index still consulted the earlier contract file. The bound snapshot, signed disposition and recorded key govern the handoff.

## Lessons Learned

- A guest process can use an old daemon even when the scenario package has rebuilt. Record which binary each scenario launches.
- Record the source hashes on both sides of a split run before combining observations.

## Recommended Next Phase

Phase 2a · Chat Completions parity. Assess whether UAR agents and existing OpenAI Chat Completions clients can use RustySplash unchanged.

- Compare tool calls and streamed deltas, tool selection, parallel calls, strict tools and JSON schema responses against reference transcripts.
- Assess reasoning controls, image and PDF input, usage and timings, error shapes, ingress limits and unauthenticated loopback model discovery.
- Define the Section 8 UAR scripted tool task and a public library scenario. Keep Responses and Anthropic Messages in Phase 2b.

No Phase 1 scope was withdrawn. The signed successor authorizes assessment. Its behavior contract remains to be adopted.

## Codify as Skill?

None proposed.

## Context for Next Phase

Use Section 8 of the architecture plan, the signed successor and the recorded Phase 1 limits during assessment.

<!-- kbd:first-run-failures:begin -->
## First-run failures

Phase <code>phase-1-rust-server</code> recorded **0** distinct first-run failures.
Adopted ceiling: 4.

Scenarios blocked by a failed build: 0.
<!-- kbd:first-run-failures:end -->
