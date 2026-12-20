Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-chat-minimal` / task ID.

## 1. Prepare prompts and decode output in Rust

- [x] 1.1 Write model directory loading: tokenizer, template, model.json family and sampling defaults
- [x] 1.2 Write template rendering and segment-wise prompt encoding with the head and generation-prompt counts
- [x] 1.3 Write the streaming decoder and stop-token handling
- [x] 1.4 Write request validation: sampling ranges and unsupported-field refusals
