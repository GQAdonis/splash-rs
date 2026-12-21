# Phase 2a scenario candidates · 2026-12-21

**Proposal for Travis James.** The useful outcome is a weather answer from a real UAR agent that used both local results and recorded usage. [Owner directions and source limits](assessment.md#authority-and-evidence-limits) select the task, comparison method, revisions and ingress target. Tool names, data, controls, thresholds beyond the cited requirements and all candidate IDs below are proposals. No acceptance contract or reviewed Phase 2a calibration set exists yet.

The proposed limit is eight journeys. Stop once each §8 capability has a production observation and a way to detect misleading success. This is a coverage proposal, with no execution budget implied. Likelihood is **UNKNOWN for each case**. A–C cover the specific §9 goals. D–H cover distinct failures those three could hide. [Pinned source notes](../../../docs/discovery/verification.md#phase-2a-source-comparison--2026-12-21) supply expected semantics.

## A · Finish a dependent tool task

**UAR user, §8 and §9.** A real consumer can reject a stream that looks correct in isolation. In isolated UAR 06c7a0e5 with Liter 0c0376b, select only the loopback provider. Separately confirm anonymous model discovery and use the listed ID. A person initiates the scripted run. Two deterministic local tools supply synthetic data. Proposed example: `lookup_place` returns a canonical district and an opaque ID absent from the task. Only that ID unlocks `lookup_weather`, which returns a distinctive measurement. Require ordered executions, distinct valid IDs, matching replay references, both facts in the answer, no provider fallback or protocol errors, and per-turn usage reconciled with the run total. Compare facts locally without retaining text.

**Control and decision.** A wrong ID must fail the weather lookup. A plausible answer without both executions or usage must fail the observation. Requires real provider selection, stream parsing, tool registration, a model capable of the task and privacy-safe client settings. Decides whether this pinned agent can use RustySplash unchanged.

## B · Reproduce the reviewed tool exchange

**Chat client, FR-CHAT-1–5 and §9.** A permissive UAR parser can conceal a malformed wire response. Send the reviewed two-tool weather input through Chat Completions at temperature zero, isolated, in complete and streaming forms. Compare rendered bytes, token IDs/counts, selected names and typed argument values to expectations independently derived from the pinned source, exact template and tokenizer. Check auto, none, required, named, strict and parallel-disabled behavior. Include a parallel-allowed case with two independent calls and distinguish interleaved fragments by index and stable ID. Check finish reason and replay. A sequential weather lookup cannot prove parallel assembly.

**Control and decision.** Reject a changed argument type or swapped fragment index in the comparator. Distinguish incomplete arguments at cutoff from executable calls. Requires owner-reviewed fixtures, an observation of the real render path and real generation. If interleaving is only simulated, its production coverage remains unexercised. Decides which specific render and tool cases can support a match claim.

## C · Consume structured data at width four

**Application developer, §9 and FR-CHAT-4.** An HTTP success can contain incomplete JSON. Submit exactly 50 distinct identified requests for a supported strict schema through Chat Completions with four in flight while work remains. Require observed overlap, one natural completion per request, and 50 independently parsed and schema-valid results. Preserve the denominator including failures. Never replace a request or compare generated text across concurrent runs.

**Control and decision.** An independent validator must reject a deliberately wrong field type. Separately distinguish length and explicit stop, best effort and strict refusal, unsupported strict response keywords, depth beyond 64 and remote references. Refusals must precede generation or network access. Requires an independently checked schema, real masks and per-request isolation. Decides whether the supported subset is usable under contention. A passing run cannot promise every JSON Schema keyword.

## D · Keep reasoning separate

**Conversation client, FR-CHAT-1, 3 and 7.** With a supported model and reviewed multi-turn history, send effort, explicit thinking and preservation settings through both response modes. Observe rendered history, reasoning_content, visible content, tool fields and counts separately. Include explicit precedence, preservation disabled, stop behavior and selected sampling limits. Otherwise a client could display hidden reasoning or replay the wrong history.

**Control and decision.** Conflicting enablement settings must return 400 before inference. Detect a reasoning fragment incorrectly placed in visible content. Requires a reviewed template and channel-aware client. Decides which controls and replay cases are reliable.

## E · Account for completion and failure

**Streaming client, §8 and pinned OpenAI dialect.** Compare a complete response and streams with and without usage. Observe assistant start, deltas, finish with timings, optional empty-choice usage and metrics, and one terminator. Check cached and reasoning counts when applicable. Preserve totals and error semantics even if a parser tolerates extra fields.

**Control and decision.** Request an unknown model and inspect the 404 envelope. Distinguish null stream options from null include_usage. Cause a bounded failure after stream start and require a parseable error then one terminator, with no false successful finish. A consumer that counts [DONE] alone must fail. Requires a real stream, failure source and client parser. Decide which additive Rust error fields clients can rely on while retaining typed Attach failures.

## F · Read a figure and a page in order

**Multimodal client, FR-CHAT-2 and 6.** Through Chat Completions, interleave inline images and a synthetic two-page PDF with text and a visual-only marker. Check ordered placeholders, per-page text then raster, prepared dimensions and actual pixel exchange against reviewed expectations. Require recognition of the visual fact as well as the text. Requires compatible vision weights, supported image decoders and restricted document processing. A text-only answer can conceal dropped pixels.

**Rare critical control and decision.** Reject a remote URL, invalid document reference and over-limit image or PDF without network access or unsafe decoding. Check worker isolation, expiry and cleanup. Decide whether media is safe and useful on the selected host. Unavailable vision or isolation leaves the claim blocked.

## G · Remain reachable under bounded input

**Loopback operator, owner decision 591 and §8.** With the real daemon, distinguish a valid body at the 128 MiB limit from one byte over (413), confirm an override and the aggregate formula, and observe admission through response, idle and total upload limits, cancellation, capacity release and control access. Use valid bounded payloads so context overflow cannot masquerade as a body limit. Requires controlled concurrent clients and a safe resource budget.

**Rare critical control and decision.** Check malformed framing, invalid encoding, excessive nesting, disallowed Host and any Origin. Distinguish a 503 frontend_overloaded with Retry-After from a stalled request. Release pressure and observe recovery. A single successful upload proves no aggregate limit. Decides whether larger media requests preserve availability.

## H · Use the same public library journey in both modes

**Embedding host, §8 and public core contract.** Through public `Splash`, request one named place tool first in Managed, then in Attach against a separately owned daemon. Reassemble the call, return the result under its ID and consume the final answer. Compare typed arguments, channel separation, completion reasons, usage and presence of timings against the reviewed case. IDs must be consistent within each run. Neither timings nor generated IDs need match across runs. Requires real engine access, independent ownership and a usable public request and event surface.

**Control and decision.** Exercise a busy refusal and require typed EngineBusy. A lost terminal event, silently dropped tool or missing timings must invalidate the observation. Releasing Attach must leave the other host usable. Decides whether an embedding client can change modes without losing results or control of its daemon.

## Constraints and pending decision

Every candidate inherits the [mandatory constraints](assessment.md#conditions-for-a-defensible-claim), including no content in server, client or worker evidence. Preserve isolation, private pipes, tenant salt, priority ceilings and bounded cleanup irrespective of likelihood. Reject live Python capture, self-recorded golden answers and mock-only UAR success. Defer other client versions, broader compatibility, performance and Phase 2b endpoints. Missing independent evidence cannot become a pass.

The owner decision still needed at specification is which examples, rejection controls, exact fixtures and support limits to bind. Before generation the adopted contract must identify the real and substituted boundaries, safety checks, independent truth sources, stochastic criteria, budgets, invalidation and restoration rules, and the packet command for each control. This proposal records no verdicts.
