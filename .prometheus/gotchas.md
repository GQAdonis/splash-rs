# gotchas

Append-only. Dated entries. Mark superseded entries; do not delete them.

## 2026-12-18
- Initialized by prometheus-context-bootstrap.

## 2026-12-19
- In the Claude Code shell, `python3` resolves to a plugin shim (`.claude/plugins/cache/trailofbits/modern-python/.../hooks/shims`) that refuses to run. Upstream's Makefile calls `python3` around every compile step, and the KBD hook `karpathy-progress-task-boundary` calls it too, so both fail from this shell. For the engine build, drop the `.claude/plugins/cache/` directories from `PATH`; the hook still fails (exit 1) and does not block the task transition.
- Adopting a phase contract unselects a `KBD-METHOD` deviation that was signed with `contractDigest: null`; method-context falls back to VLBV. Re-record the deviation with the bound digest and `--supersedes`. Seen at revisions 38 to 50 of phase-0-discovery.
- `make check-native-metal` stops at the first failing test group, so one failure hides the results of every later target.
- Operator exit (2026-12-19, phase-0-discovery): `phase validate-exit` refuses until the phase status is `in-progress`, the owner decision is recorded under the manifest's `operatorDecision.reference`, and every `functionalScope` item is referenced by an exercised entry's `scopeRefs` or withdrawn with kind `scope`. An exit with a non-empty `exercised` list closes as `CLOSED_SUPERSEDED` even when every verdict is FAIL; `CLOSED_UNMET` needs an empty list.
- Upstream's `test-real` oracle on Qwen4-35B-A3B-4bit fails on this Mac at "production B4 replay: prompt ended right after prefill" after 42 passing checks (measured 2026-12-19). Cause unverified.

## 2026-12-20 — Recovery

The historical handoff predates the branch commit and skill links. Its assessment command survived in operator intent after Execute began. Use canonical activePath and phase disposition. The method index at revision 181 still named the old contract until regenerated at revision 310.

## 2026-12-20 — Ownership and evidence

A discovery record is published after engine startup. Checking the PID before spawn cannot exclude concurrent loaders. A free ownership lock also handles stale PID reuse. An exit of 101 alone does not identify the intended rejection. Cancellation needs the engine counter because natural completion also drains the queue.

Phase activation replaces activePath with a phase-only value. At revision 346 it cleared the child stage pointer while correcting the outdated assessment note. Transitioning the existing Execute stage updates its status only. Inspect phases[phaseId].stages.execute and the registered task. The next stage entry will repopulate the pointer. Do not edit projections or create duplicate stages.

The earlier statement that Cargo.lock was untracked and predated YAML is superseded. git ls-files Cargo.lock printed Cargo.lock and the rustysplashd entry already contains serde-saphyr. The lockfile still references the direct dependencies removed in changes A and B. Leave regeneration to approved B4.

## 2026-12-20 — Independent review

Waiting on a process can return an I/O error. Mapping it to an absent status and calling that Exited loses the distinction between a reaped process and an unknown outcome. A URL validated as loopback still needs a no-redirect client. An explicit engine filename must be resolved before checking its adjacent library and spawning. Otherwise PATH can select different code. See the Phase 1 remediation review.

## 2026-12-20 — Nested exit validation

The adoption tool stored the frozen snapshot under phases/phase-1-rust-server/children/p1-review-remediation/adopted. The exit validator looked under phases/phase-1-rust-server::p1-review-remediation/adopted. A local relative link for the single digest filename points to the identical frozen file. The validator accepted the unsigned manifest with that link. The link is local to this checkout. Preserve the hash check and signature requirement.

## 2026-12-20 — Returning to the parent

The first-run reflection helper declined the registered nested phase ID even though phase disposition recognized it. Child exit consumed the signed terminal disposition and the written reflection. The parent method-context generator reads the historical adopted-contract.json regardless of the amended binding path. Resolve phase disposition and supply its binding.contractPath to the package readiness checker. Retain the old document and frozen snapshots.

## 2026-12-20 — B4 Clippy prerequisite

Comparing lint declarations by version did not predict diagnostics at the actual call sites. Clippy treats a closure around already available values and a fixed four-byte chunks_exact iterator as warnings, which this packet denies. Earlier assumptions about a warning-free build have no evidentiary value. Clippy stopped at splash-protocol, so later crates may have additional findings.

## 2026-12-20 — B5 attempt 1

The daemon exit_code method duplicates the must_use annotation on its return type ExitCode. The first Clippy run stopped in the protocol crate before reaching this method. Resolve the specific annotation without weakening warnings if authorized.

## 2026-12-20 — B5 attempt 2

KBD checks concurrent Cargo and rustc processes before launching a Cargo gate. It can block even when the other jobs use different targets. The wrapper can exit with a blocked receipt while the actual child has no exit code. Keep the raw process listing private and distinguish this from a product failure.

## 2026-12-20 · Phase 1 acceptance and review

A failed negative-control gate counts only when the receipt matches the adopted assertion, cause and cleanup requirements. A pre-launch resource block has no child exit. Preserve the prior successful receipts and resume only with owner authority.

The Attach timer starts after headers and Managed timing starts after preparation. The daemon can publish a loopback IP excluded by its own allowed host list. Both issues were identified by source review outside the eight exercised cases. No runtime reproduction was authorized.

The method index reads the historical adopted-contract.json after an amendment. Use the canonical binding and its frozen snapshot. The ordinary closure evaluator requires cumulative accounting. Keep unknown totals explicit and distinguish a signed operator exit from ordinary PASS closure.

## 2026-12-20 · B5 attempt 3

The scenario package compiles its own host but starts the daemon from target/debug/rustysplashd. A repaired daemon requires a fresh binary before exercising that path. A valid targeted verdict does not restore evidence invalidated by binding 3. Keep earlier signature drafts tied to their historical candidate.

A single deadline across setup and event delivery must release the response or engine stream before waiting to enqueue a terminal error. A blocking tokenizer already running can finish after expiry. Its result is discarded.

## 2026-12-21 · Supersedes the stale evidence hold at revision 568

All eight verdicts now cover a931b7a. The unsigned successor depends on the exact operator exit draft. Any change to that draft requires deriving a new predecessor key. Compare against the recorded key after signed closure. A complete scenario set does not supply missing historical budget totals.

## 2026-12-21 · Signed successor

The installed successor helper activated Phase 2a but left the historical project pointer and an empty proposal section. Read the canonical phase and successor, then inspect the generated goals before handing off. Never replay a signed transition to repair a stale view.

## 2026-12-21 · Phase 2a evidence

The committed UAR baseline lacks the discovery note's 750 ms probe. Check anonymous discovery separately from the actual agent run. Pinned Splash skips final schema validation for length, explicit stop and tool calls. Preserve all 50 scheduled results and distinguish natural completion from an HTTP success. Attach reads typed error details and timings that a change to the upstream envelope could drop. See docs/discovery/verification.md.

## 2026-12-21 · Phase 2a termination and media

An engine Done reason of Stop can follow a client Stop frame. A client sequence match also becomes wire stop in the pinned server. For the 50-request schema case correlate IDs, reason codes, control frames and the match flag before counting a natural completion. Compare no content in logs. A warm image run can omit pixel requests. A named tool's forced opening can exceed a reply frame unless each run is capped at Ready.maskRows minus one. See the engine findings and Phase 2a analysis.

## 2026-12-21 · Phase 2a specification

At UAR 06c7a0e5 the MCP server registers short names but the provider sees server-prefixed tool names. Match both identities, verify replay and isolate history. PDF support needs a whole-page raster as well as text. Embedded image extraction alone can lose vector drawings. Xberg’s Rust backend exposes both operations. Resource isolation and fixture fidelity remain unverified.
