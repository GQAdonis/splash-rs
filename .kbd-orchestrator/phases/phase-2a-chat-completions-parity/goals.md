# Goals: phase-2a-chat-completions-parity

Seeded from: `phase-1-rust-server/reflection.md`
Created: 2026-12-21T14:35:20Z

## Reflection proposals — not adopted scope

These are suggestions carried forward from the previous reflection. They are
not requirements: blocking scope exists only once this phase's contract is
adopted (and any later change is a signed amendment).

Phase 2a · Chat Completions parity. Assess whether UAR agents and existing OpenAI Chat Completions clients can use RustySplash unchanged.

- Compare tool calls and streamed deltas, tool selection, parallel calls, strict tools and JSON schema responses against reference transcripts.
- Assess reasoning controls, image and PDF input, usage and timings, error shapes, ingress limits and unauthenticated loopback model discovery.
- Define the Section 8 UAR scripted tool task and a public library scenario. Keep Responses and Anthropic Messages in Phase 2b.

No Phase 1 scope was withdrawn. The signed successor authorizes assessment. Its behavior contract remains to be adopted.

---

## Instructions

Review and refine the goals above before running `/kbd-assess`.
Add, remove, or clarify as needed. When ready:

```
/kbd-assess phase-2a-chat-completions-parity
```
