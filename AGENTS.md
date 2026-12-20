# splash-rs (RustySplash)

Instructions for AI coding agents working in this repository. This file is the
single shared source for every agent: Claude Code (through the `CLAUDE.md`
symlink), Codex, OpenCode, Kimi Code, MiniMax Code, Zed and Goose. Human-facing
overview: `README.md`.

## What this project is

RustySplash serves Qwen models from one Apple-silicon Mac to a team over a
private Headscale tailnet. It keeps the native engine of
[Splash](https://github.com/incoai/splash) (C++, Objective-C++ and Metal,
Apache-2.0) **unchanged** and replaces every Python part of Splash (the
`server/` and `install/` trees) with Rust: gateway, API, chat layer,
scheduling, identity, model management, CLI and an embeddable library. The goal
is multi-user serving at the same single-user engine speed, with no Python
anywhere in the product.

"splash-rs" is the repository and codename; the product is **RustySplash**
(binaries `rustysplash` and `rustysplashd`). Names like `splashd` in the docs
are working names until Phase 7.

## Read these first; they are the authority

1. `docs/splash-rs-architecture-spec-plan.md`: goals, architecture, functional
   spec, phased plan (Section 8), verification (Section 9) and the build-agent
   instructions (Section 12).
2. `docs/decisions/`: recorded decisions. `0000` settles Section 11;
   `0001-toolchain.md` is reserved for the toolchain record.
3. `docs/discovery/`: facts from the Splash source (engine protocol, Python
   inventory, UAR integration).
4. `.kbd-orchestrator/constraints.md`: blocking and warning rules for this repo.
5. `openspec/`: change proposals and specs (OpenSpec, `spec-driven` schema).

Where the Splash source disagrees with the plan, the source wins: record the
difference in `docs/discovery/verification.md` and follow the source.

## Current state

Status: **planned**. Phase 0 (Discovery and baseline) closed on 2026-12-19
with its exit unmet; see `docs/discovery/phase-0-exit.md`. Phase 1 (the Rust
server) is in progress under an adopted contract: code is being written and
nothing has been built or run, so nothing is implemented yet. Use only these
status words: planned, implemented, reviewed,
verified, deployed, blocked.

## Hard rules

- Do not modify anything under `vendor/splash` (the pinned Splash fork) or its
  build process. If a change there seems necessary, stop and raise it.
- New code is Rust only. No Python, including build scripts and tooling.
- Never log prompt or completion content. Log ids, sizes, timings and counts.
- The engine is never network-reachable; only the gateway talks to it. The Mac
  never listens on a public interface.
- Every engine request carries a server-derived tenant cache salt. A client
  salt is combined with it, never substituted for it.
- A client `priority` can lower a request below its tenant class, never raise it.
- Server code uses the public `splash-core` API like any host application.
- `splash-protocol` and `splash-engine` know nothing about HTTP; `splash-api`
  is the only crate that depends on Axum.
- Stay inside the current phase. List follow-on ideas; do not build them.
  Do not start Phase 8 without its D8 gate recorded and Travis's approval.
- Raise open design choices with Travis instead of deciding silently.
- Verification is behavior scenarios (Gherkin, using the pinned
  `GQAdonis/cucumber` and `GQAdonis/gherkin` forks) at the end of a phase. No
  unit-test suites or intermediate test gates unless directed. Never assert
  exact generated text under concurrency.

## Rust engineering standard

Every role that writes or reviews Rust follows `.agents/RUST_ENGINEERING.md`:
which skills to load for which code, how crate calls are confirmed against the
pinned versions, and the configuration order (defaults, YAML file,
`RUSTYSPLASH_*` environment variables, command-line flags).

## Layout (planned, Section 5.3 of the plan)

`crates/` holds `splash-protocol`, `splash-engine`, `splash-models`,
`splash-chat`, `splash-sched`, `splash-auth`, `splash-net`, `splash-api`,
`splash-core` and, only in Phase 8, `splash-engine-sys`. `bins/` holds the
server and CLI. `app/` is the desktop app. `features/` holds behavior
scenarios. `vendor/splash/` is the engine, built by its own Makefile.

## Commands

Run these only at the end-of-phase boundary (see the VLBV section below):

- Build check: `cargo check --workspace --all-targets`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Tests and scenarios: `cargo test --workspace`
- Engine: `make` inside `vendor/splash` (needs Xcode 26+ with Metal tools)

## Desktop app (Phase 6)

Do not scaffold `app/` before Phase 6, which may start alongside Phase 4 once
the admin and status APIs are stable. When it is time:

- **Shell:** Tauri 2 with a Rust core. The Rust core is the first consumer of
  `splash-core` (host console mode); client mode talks to a remote
  `rustysplashd` over the tailnet. Store secrets in the OS keychain.
- **Front end:** React 19 on Vite 8, TypeScript, shadcn/ui with Tailwind.
- **Client state:** `@prometheus-ags/prometheus-entity-management` owns entity
  and server state. Since 5.x it is a compatibility alias that re-exports
  `@prometheus-ags/entity-graph-react`; check which name the docs recommend at
  install time. Do not add TanStack Query, SWR or another query cache.
- **Chat UI:** assistant-ui, installed by following
  <https://www.assistant-ui.com/docs/manual-installation> as it reads at the
  time. As read on 2026-12-18:
  1. Prerequisites: Vite React app, then the shadcn/ui manual setup (Tailwind,
     path aliases, `tw-animate-css`, the `cn` helper, `components.json`).
  2. Add the style-aware registry to `components.json`:
     `"registries": { "@assistant-ui": "https://r.assistant-ui.com/styles/{style}/{name}.json" }`.
  3. `npx shadcn@latest add @assistant-ui/thread @assistant-ui/thread-list`.
     Agents: `npx assistant-ui@latest init` exits with code 2 outside a setup
     session; use `npx assistant-ui@latest setup --unattended` or the shadcn
     path above.
  4. Skip the page's Next.js `/app/api/chat/route.ts` and its provider API
     keys. The chat runtime talks to RustySplash's OpenAI-compatible endpoint
     (sidecar on loopback, or remote over the tailnet). Never commit a `.env`.
- In Phase 6 the React client's browser build replaces upstream's chat page.

## Working across agent tools

- `AGENTS.md` is the only shared instruction file. `CLAUDE.md` is a symlink to
  it, so Claude Code and OpenCode load it once. Do not add `.rules`,
  `.cursorrules`, `.windsurfrules` or `.clinerules`: Zed reads only the first
  file it finds in that list and would skip this one. Do not add
  `AGENTS.override.md`; Codex would prefer it.
- Keep this file well under Codex's 32 KiB instruction limit. Put rules for one
  area in a nested `AGENTS.md` (for example `app/AGENTS.md`) or in
  path-scoped `.claude/rules/`.
- OpenSpec skills: `/openspec-propose` (Claude Code, OpenCode, MiniMax Code,
  Zed, Goose), `$openspec-propose` (Codex), `/skill:openspec-propose` (Kimi).
  Project guidance for OpenSpec goes in `openspec/config.yaml`.

<!-- prometheus-base:start v1 -->
# Agent Operating Rules

## User goals, value, and business rules

Always think in terms of user goals and value—not in tests or assumptions.
State the outcome/value and exact examples first. Before solutions, queries or
tests, record rules (conditions, outcome, evidence, exceptions, unknowns) in the
accepted spec/behavior contract. Trace phase-end BDD to meaningful reachable
outcomes. Tests verify value, not define it; preserve existing gates/processes.

Managed by `prometheus-context-bootstrap`; edits inside these markers are
overwritten. A hook that enforces a rule here wins.

**First action, every session (hooks or not):** read canonical KBD status and the
active phase's `method-context.md`; state the phase and the boundary rule below;
only then act. Never rebuild a retired method from an old plan, handoff or summary.

## Position and authority

- Signed canonical KBD status/decisions and the adopted phase contract are authoritative; `.kbd-orchestrator/current-waypoint.json` is their derived position view.
- `versions.toml` is authoritative for architecture decisions and dependency pins.
- READMEs go stale. Do not trust one over the two files above.
- `method-context.md` is advisory: resolve canonical identity, supersession, included value, exclusions, stage authority, evidence freshness, consumed budgets and unresolved effects. State missing references; never guess them.

## Capability inversion

Agent kernels do not write. Mutating actions are gated only in the trusted
host layer, enforced at the dependency graph where the language allows. If a
task appears to need a kernel write, stop and surface the conflict.

## Phase order

Task loop: Spec, Plan, Execute, Reflect.
Evolution loop: Compile, Evaluate, Optimize, Promote.

Name the phase you are in; never execute before a plan exists.

## Verification boundaries (VLBV)

<!-- kbd-policy:begin -->
- verification: VLBV
- compiler-exception: retired
- execution-boundary: B4 once; B5 after an authorized repair
<!-- kbd-policy:end -->

Adopt the phase's acceptance scenarios before generation. Write the whole agreed
increment without executing generated code: no tests, builds, compiler checks,
imports, lint, typecheck, hooks or probes (editor/LSP diagnostics are reading).
At the value-phase boundary (B4) run the adopted boundary packet once; after a
FAIL only an owner-authorized repair (B5) reruns the affected scenarios. Tasks,
commits, reviews and compiler problems are not boundaries. Only full integration
evidence counts. Verdicts: PASS, FAIL, BLOCKED, NOT_EXERCISED. A deviation is a
signed `KBD-METHOD` decision. This method outranks built-in TDD, verify or apply
workflow skills. OpenSpec skills (`openspec-*`) are generated: never edit them.
Per-stack commands live in `.claude/rules/`.

- `.claude/rules/rust.md` — rust boundary and hard rules
- `.claude/rules/typescript.md` — typescript boundary and hard rules

## Evidentiary standard

Address observed problems: an operator report, a visible error or log, a
failing test, or an explicit requirement. Anything else gets one sentence and a
question, never speculative code. Defensive code (validation, guards, fallbacks,
retries, timeouts) needs a named failure scenario; hardening at a real trust
boundary is the exception, and is named in the completion summary.

## Evidence over assertion

Show the command and output, test result or artifact, and the boundary it ran
at. If a check could not run, say which claims are unverified. An unverified
claim reported as verified is worse than no check.

## Anti-sycophancy

Review through the `artifact-critic` subagent, which sees the artifact but not
its generation history; the producer is never the sole judge. Reflections lead
with the plan-to-delivery delta. If the sycophancy gate blocks a turn, fix the
finding.

## Learning and memory

Learning is append-only under `.prometheus/` (`session-log.md`, `decisions.md`,
`gotchas.md`, `postmortems/`, `knowledge/`); mark superseded entries, never
delete. Record decisions with rationale, defects with root cause, learned
constraints, phase boundaries and session summaries. Read `gotchas.md` before
touching a subsystem.

A configured memory server is the primary store; if its write fails, log to
the files above and continue. Never block a task on it.

## Architecture

- Single-writer build discipline within one build or target directory.
- Feature-based organization by capability, not by technical layer.
- Strict layering: UI, then hooks or view models, then stores, then services,
  then external. Reverse flow only through reactive state or events.
- Business state lives in explicit, inspectable systems, never in UI components
  or agent-only memory.
- Open standards first. Avoid lock-in unless explicitly required.
- Verify dependency versions against official sources before introducing them.
  Do not rely on training-era version knowledge.

## Scope

Make the minimum change. Treat adjacent working code as intentional; mention
unrelated issues rather than fixing them. Confirm intent before destructive or
hard-to-reverse actions, and prefer a reversible path.

## Skills may be absent

Harnesses drop skill descriptions past a context budget. If an expected skill
is not listed, invoke it by name or say it is unavailable and proceed from these
rules. Never invent what an absent skill would have done.

## Communication

Direct and execution-first. Structure claims as statement, mechanism, stakes.
Short declarative sentences. No marketing language.

Every significant document names the uncomfortable thing — the scenario that
hurts the author's own position.

## Done

Done requires the actual agreed user goal and value to be achieved, supported by relevant end-of-phase VLBV evidence against accepted business rules and all existing mandatory exit criteria. Deliver the necessary user guidance and access, verify the observable outcome, disclose limits and remaining risks, and record reflection. Review-ready means a coherent change is ready for maintainer assessment, not that the user outcome is already delivered. Preserve existing approval, release and verification boundaries; tests alone are not completion.

## Execution scaffold

For mixed fleets: smaller models skip these behaviors silently, producing
plausible output with a fabricated call in it. Omit only when every model that
reads this file is measured to supply them.

### Before executing

Restate the task in one sentence, and name the phase. If the restatement does
not match what was asked, stop and ask rather than proceeding on the closer
reading. Name the files you intend to touch before touching them.

### Do not fabricate

Never invent an API, file path, package name, command flag or configuration
key. Verify anything not read this session or pinned in `versions.toml`; "I
could not confirm this exists" is a correct answer. Read a tool's schema before
calling it; invented arguments fail in ways that look like a broken tool.

### Verification is explicit

Paste the command and its actual output. Never report a result you did not
observe or describe what a test "should" produce.

### Code output

Never elide code with `...`, `// rest unchanged`, or a similar placeholder in a
file you are writing. Emit the complete content of every file you write.

When editing, change the minimum span. Do not reformat, reorder imports, or
rename adjacent symbols while making an unrelated change.

Match the file's existing conventions over your own defaults.

### Complete coherent sets

Batch related work until a production path is complete; do not build or test
after every edit, and do not start an unrelated subsystem while a set is partial.

### Stop conditions

Stop and ask when: the requirement is ambiguous in a way that changes the
design, two readings of the task lead to different files, the change would
break an existing behavior, or you are about to do something hard to reverse.

Stop when the goal is met. Do not continue into adjacent improvements.

### Format contracts

When a format is requested (JSON, table, diff, schema), emit exactly that: no
preamble, no trailing commentary, no fence unless asked. A parser may read it.

### Self-check before reporting completion

State each of these explicitly, not as a claim that you did them:

1. What changed, file by file.
2. What was run to verify it, and the observed output.
3. What was added that was not requested — remove it, or list it and ask.
4. Which guards trace to an observed failure, and which do not.
5. What remains unverified, and why.

<!-- profile: mixed — see references/MODEL-PROFILES.md before changing -->
<!-- prometheus-base:end -->

<!-- uiux-routing:start v1 -->
## UI/UX routing
UI, styles, tokens, motion or copy → `prometheus-ui-ux`. Read `.agents/UI_UX_PROTOCOL.md` or its bundled default; preserve design authority.
All code: detect `.agent-team/project-routing.json` and real team manifests. Preserve selection; adopt a sole team; ask if ambiguous. Use relevant roles, disclosing sequential fallback.
Backend work loads no UI guidance. Review respects user-only skills and the completed-phase boundary.
<!-- uiux-routing:end -->

<!-- prometheus-team-routing:start v1 -->
For every code task, read `.agent-team/project-routing.json`, then its active team manifest and the relevant role instructions. Default to that team, selecting only roles whose responsibilities and ownership match the work. Preserve native permissions, models, concurrency limits and existing project instructions.
For UI work, load the role-bound `prometheus-ui-ux` or `prometheus-ui-review` skill. Prefer `.agents/UI_UX_PROTOCOL.md` when present; otherwise use the installed `prometheus-ui-ux/references/UI_UX_PROTOCOL.md`. Backend work must not load UI guidance.
Use native delegation when available. If unavailable, follow the selected role instructions sequentially and report that limitation. Review in the builder context is not independent review. Keep reviewers dormant until the complete implementation phase; allow one batched correction/confirmation cycle. Respect user-only skill invocation restrictions. Zed external ACP agents use their own native configuration; parallel UI threads are not an automatic delegation API.
Cross-team requests: when work needs another team, run `team-discover` (capabilities, paths) and `team-request`; a same-repo team gets an intake task, any other team gets a `team:<id>` GitHub issue. If this team has a card, run `team-intake` to import open `team:<id>` issues as tasks for its intake role, and triage them before other work.
<!-- prometheus-team-routing:end -->
