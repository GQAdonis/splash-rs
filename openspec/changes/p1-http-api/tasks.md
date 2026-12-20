Model and worker assignments for these tasks are in `.kbd-orchestrator/phases/phase-1-rust-server/plan.md`, section "Task model assignments", keyed by `phase-1-rust-server` / `p1-http-api` / task ID.

## 1. Serve chat completions over HTTP

- [x] 1.1 Write the request and response types and the OpenAI error envelope
- [x] 1.2 Write the chat completions handler: validation, streaming and complete responses, cancel on disconnect
- [x] 1.3 Write the models, health, ready, status and memory release handlers and the router function
