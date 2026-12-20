---
type: SessionRecord
id: karpathy-session-2a7cbdcc7d2aa4c3
title: Karpathy session 2a7cbdcc7d2a
tags:
- karpathy
- session-learning
sources:
- resource: session:b728e010-b261-4280-a721-1658b54ca77a
generated:
  by: pk/1.11.0
  at: 2026-12-19T23:10:56.457869+00:00
created_at: 2026-12-19T23:10:56.457869+00:00
updated_at: 2026-12-19T23:10:56.457869+00:00
revision: 0
---

## Delta

The core library is written (about 2,500 lines), so five of eight changes are done. The HTTP API and both binaries are now being written in the background; nothing has been built or run.

Three things from the library work need your ruling, and one is a gap against the plan:

- **A second engine with a memory cap isn't available.** FR-LIB-9 lets a host insist on its own engine alongside a running one. I specified the builder option to mean "never attach; fail if an engine is already running", which is what the server needs. A host can't start a capped second engine in Phase 1.
- **Attaching ignores the model.** A host that asks for model A while a server is serving model B attaches anyway; only `model_id()` reveals the difference. The choice is to refuse or to attach.
- **Start race.** Two managed hosts starting at the same instant can both find no discovery record and both start an engine. There is no lock file.

One risk I've asked the next writer to check by reading: the library assumes the tokenizer and template objects can be shared across threads. If they can't, the build fails at the boundary until the code is restructured.

I also corrected the dependency record: `reqwest` is used by the library's Attach mode and the CLI, not only by the scenarios.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: unknown
- Session: b728e010-b261-4280-a721-1658b54ca77a
- Captured: 2026-12-19T22:47:06.154068Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- No changed paths detected.
