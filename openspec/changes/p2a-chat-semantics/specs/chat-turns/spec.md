## ADDED Requirements

### Requirement: Render and replay typed tool calls

The service MUST support auto, none, required, named selection, strict tools and parallel control. Preserve declarations for rendering when calls are forbidden. Force the named function alone, refuse an unknown name with 400, admit no calls under none and at most one when parallel is false. Reassemble by index, preserve distinct IDs, coerce declared types and never execute a truncated argument. Return tool_calls on a completed call and preserve history on replay.

#### Scenario: TOOL-1 Execute the intended function with the right typed arguments and return its result to the right call

- **GIVEN** Chat Completions client using the isolated Phase 2a profile
- **WHEN** a reviewed two-tool conversation is sent with selection variants and a separate parallel request
- **THEN** rendered bytes and token IDs match the independent reference and reconstructed names, types and arguments agree in both modes
- **AND** Exact in-memory render and token equality. Compare object values and types, link IDs within each turn, reject crossed fragments and incorrect choice cardinality. Accept ordered live fragments and require a separate compatibility observation.

#### Scenario: No calls allowed

- **WHEN** tool_choice is none even though tools are declared
- **THEN** no executable call is produced and no tool result is inferred

#### Scenario: Independent calls preserve their indexes

- **WHEN** two place calls arrive in one live response and a separate Attach compatibility example alternates fragment indexes
- **THEN** each complete argument object retains its own type, index, name and ID even across UTF-8 splits
- **AND** the consumer refuses duplicate IDs, an unknown named choice and any unfinished call

#### Scenario: TOOL-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Use both the whole-response and streamed variant sets. Observe two independent lookup_place calls in one real response and the literal UTF-8 split on the original streamed bytes. Sequential delivery by index is valid. Separately feed fixtures/tool-interleaved.sse through the production Attach stream decoder and match both indexed results to fixtures/tool-expected.json. Record only fragment positions and type and linkage checks. Include a truncated call and an unknown forced name.
- **AND** Require actual observed transitions, type equality, correct forced name, strict constraints, no call under none, one or more under required, at most one when disabled, no completed invocation from a truncated argument and HTTP 400 for an unknown name. Require distinct live IDs, complete indexed arguments and correctly linked replay. The independent 0,1,0,1 compatibility stream must reconstruct both bindings exactly. A missing leg blocks TOOL-1. Wrong reconstruction fails. Fixture events cannot substitute for a live call or its UTF-8 split.

#### Scenario: TOOL-1 Reassemble UTF-8 at the receiving client

- **WHEN** a client receives a live parallel stream for Vale Orchard and Café Orchard and reads through C3 of é with A9 on the next read in original order
- **THEN** the client must reconstruct both indexed arguments from the original bytes
- **AND** An independent byte observer correlates both reads with the call index and the separately frozen parallel pair.
- **AND** Require the exact decoded Café Orchard at the original call index without a replacement character. Escaped-only output, a missing split or a fabricated stream leaves the split NOT_EXERCISED and blocks TOOL-1. Wrong reconstruction on a witnessed split is FAIL.

#### Scenario: TOOL-1 Identify completed live calls

- **WHEN** a live tool invocation completes in a full or streamed response
- **THEN** Every completed live invocation requires finish_reason tool_calls on the response or final streamed choice in its respective mode. Validate arguments, IDs and replay independently of that field.

Evidence is required through POST /v1/chat/completions at temperature zero, complete then streamed, with a follow-up tool result. Only the exact observed layouts qualify. Missing required live paths are BLOCKED. Missing independent references block this claim.

### Requirement: Reasoning and history separation

The service MUST separate reasoning_content, visible content and tool arguments across token and UTF-8 boundaries. Honor supported effort, enablement, thinking budget, preservation and template controls. Read string reasoning as a fallback for absent reasoning_content. Reject conflicting explicit enablement with 400. Match the pinned sampler and stop rules including max_completion_tokens precedence, tiny positive temperatures, top_k and seed limits.

#### Scenario: THINK-1 Display visible answers without confusing them with reasoning or tool arguments

- **GIVEN** Multi-turn client using the isolated Phase 2a profile
- **WHEN** the client supplies reviewed assistant history with independent visible, reasoning and tool fields
- **THEN** preservation affects only the intended history, explicit enablement takes precedence over effort and conflicting explicit flags fail before generation
- **AND** Compare expected history inclusion, sampling choices and field attribution exactly. Require no generation for conflicting flags. A response with empty reasoning everywhere cannot establish enabled reasoning.

#### Scenario: Contradictory thinking settings

- **WHEN** top-level enable_thinking is true and the template explicitly sets it false
- **THEN** the client receives HTTP 400 and no engine request is sent

#### Scenario: History and sampler precedence

- **WHEN** history preservation is toggled with explicit enablement and effort, max_completion_tokens 8, max_tokens 16, top_k -1 and seed -2
- **THEN** only the selected reasoning history enters the template, the completion cap is 8, top_k is 0 and the seed is 18446744073709551614
- **AND** a fragment belonging only to reasoning never enters visible content or tool arguments

#### Scenario: THINK-1 production evidence and controls

- **WHEN** the operator observes the full case through the production entry
- **THEN** Run enable and disable variants separately in complete and streaming mode. Associate independent reference delimiter offsets with visible, tool and reasoning channels, verifying visible text and the enabled reasoning transition per mode. Observe the real decoded closing delimiter across a read boundary before channel projection, plus history with and without preservation. The single-token delimiter must stay out of client-visible events. In each response mode hold enable_thinking true and history fixed while toggling preserve_thinking true then false. Place the earlier assistant reasoning marker before the final user turn. Repeat both preservation settings with thinking disabled.
- **AND** Require nonempty enabled reasoning in each mode, no suppressed history or reasoning leakage, correct effort, budget and sampler mapping, and zero inference for conflicting enablement. Missing required boundary observations are BLOCKED. Unexpected channel loss on observed transitions is FAIL. Compare the four history renders per mode against independent references. The earlier marker must be present only with preservation enabled regardless of current enablement.

#### Scenario: THINK-1 Preserve fallback history and isolate reasoning from arguments

- **WHEN** a client runs fallbackOnly, tinyTemperature and reasoningTool in both modes
- **THEN** Require fallback string history to match enabledKeep exactly, 0.0001 to clamp to 0.01, and a nonempty live reasoning span followed by a correctly typed lookup_place with no reasoning in its arguments. Require the actual transition in both modes. Absent activation blocks the claim.

Evidence is required through POST /v1/chat/completions with reasoning_effort, enable_thinking and preserve_thinking variants in both response modes. Does not establish private reasoning quality or support for unrelated model templates. Missing independent references block this claim.
