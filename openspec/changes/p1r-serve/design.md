# Keep Axum serving inside splash-api

The daemon SHALL pass its listener and shutdown signal to splash-api. Only splash-api depends on Axum. Preserve graceful shutdown and error propagation.

Use the existing pinned dependencies. Confirm the review leads by reading before editing. Preserve the parent rule “no build or run before B4”. CHAT-1 exercise the related path through the real service. These scenarios alone cannot establish every new edge case.
