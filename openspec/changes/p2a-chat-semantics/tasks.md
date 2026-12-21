## 1. Render conversations and preserve tool identity

scope: crates/splash-chat/**

Predecessor: None. Production work only after plan and adoption. Do not execute during generation.

- [ ] 1.1 Represent tool declarations, assistant calls, tool results, template controls and reasoning history without a dependency on HTTP (TOOL-1, THINK-1)
- [ ] 1.2 Apply the selected template and tokenizer with pinned defaults, sampling precedence, added tokens and input validation (TOOL-1, THINK-1)
- [ ] 1.3 Project visible text, reasoning and typed calls incrementally and completely, preserving index, ID, termination and replay (TOOL-1, THINK-1)
