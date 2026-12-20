# Confirm pinned call sites and enforce shared template safety

Require ChatTemplate to be Send and Sync at compile time. Read pinned futures, clap, streaming disconnect and lint behavior. Record all unresolved calls. Do not claim runtime disconnect or lint results by inspection.

Use the existing pinned dependencies. Confirm the review leads by reading before editing. Preserve the parent rule “no build or run before B4”. PROTO-1, CHAT-1 exercise the related path through the real service. These scenarios alone cannot establish every new edge case.
