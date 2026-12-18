---
type: SessionRecord
id: karpathy-session-1eecaba9d83da7c1
title: Karpathy session 1eecaba9d83d
tags:
- karpathy
- session-learning
sources:
- resource: session:0755c595-16d3-40b7-8ce8-d98692a50280
generated:
  by: pk/1.11.0
  at: 2026-12-18T18:12:28.985992+00:00
created_at: 2026-12-18T18:12:28.985992+00:00
updated_at: 2026-12-18T18:12:28.985992+00:00
revision: 0
---

## Delta

I've created `README.md`, `AGENTS.md` and `CLAUDE.md`. `verify.sh` gives 14 passes, no failures and 2 warnings; both warnings are machine-wide and covered below. Nothing is committed yet.

**What the research showed about the tools**
- **Codex, OpenCode, Zed, Goose and Kimi Code** all read `AGENTS.md`.
  - Codex stops reading instruction files at 32 KiB in total.
  - Zed uses only the first file it finds from a list where `.rules`, `.cursorrules` and similar names come before `AGENTS.md`.
- **Claude Code** reads `AGENTS.md` only when there's no `CLAUDE.md`, and only from v2.1.277. A `CLAUDE.md` that is a symlink to `AGENTS.md` makes it read the content once.
- **MiniMax Code:** I couldn't find docs saying which file it reads. Treat its support as unconfirmed.

So `AGENTS.md` is the one shared file, `CLAUDE.md` is a symlink to it, and there are no `.rules` or `AGENTS.override.md` files that would shadow it. `AGENTS.md` is 15.9 KB, well under the Codex limit.

**`AGENTS.md`**
My project section sits above the bootstrap's managed rules and covers:
- **What it is:** the Splash engine stays unchanged in C++ and Metal. All of Splash's Python (`server/` and `install/`) is rebuilt in Rust. So it's "no Python", not "engine rewritten in Rust", which is what your plan says.
- **Where to look:** which documents are the authority, current status (planned; Phase 0 first), the hard rules from Section 12, the planned layout and the Cargo commands.
- **Desktop app, for Phase 6 only:** Tauri 2 with React 19 and Vite 8.
  - Client state uses `@prometheus-ags/prometheus-entity-management`. Since 5.x it is just an alias for `@prometheus-ags/entity-graph-react`, so the file says to check which name its docs recommend at install time. It also rules out TanStack Query and SWR.
  - The chat UI follows the assistant-ui manual-installation page: shadcn setup, the registry entry in `components.json`, then `npx shadcn@latest add @assistant-ui/thread @assistant-ui/thread-list`.
  - That page notes `assistant-ui init` exits with code 2 for coding agents outside a setup session, so the file says to use `setup --unattended` or the shadcn route instead.
  - The page's Next.js API route and provider keys are skipped; the chat talks to RustySplash's OpenAI-compatible endpoint instead.
- **Cross-tool rules:** the file-naming points above, plus the OpenSpec command for each tool.

**`README.md`**
For people rather than agents: why the project exists, how it relates to Splash (with Apache-2.0 credit), the planned architecture, the roadmap and the repo layout. It says the license for your own code hasn't been chosen, because there's no LICENSE file.

**Things you should decide on**
- **The bootstrap installed 40 UI skills into the repo.** That's 812 files, about 11 MB, copied into both `.agents/skills/` and `.claude/skills/`. Many are for Android, Expo, Flutter and SwiftUI, which this project will never use. The skill installs them by design, so I left them. I can keep them, keep only the React and web ones, or add them to `.gitignore`.
- **The conflict audit reported 2 conflicts, both false.** Both point at the same line in the generated rules, line 180 (one hit through the `CLAUDE.md` symlink). That line says VLBV takes precedence over test-first workflows; it doesn't ask for test-first.
- **Your global rules contradict the project.** Your global rules in `~/.claude/rules/common/` require test-first development and 80% coverage. This project forbids intermediate test gates. The audit only checks files inside the repo, so it didn't flag this.
- **The skill-listing warnings come from this machine, not the repo.** About 2,568 skills are installed across all scopes, roughly 50 times what Claude Code has room to list, so some may not trigger automatically. Removing skills from the repo won't fix that.
- **`versions.toml` is an empty stub, and agents are blocked from editing it.** Fill it in by hand. For reference, I saw `@assistant-ui/react` 0.15.42 and Splash 1.8.2 to

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: 0755c595-16d3-40b7-8ce8-d98692a50280
- Captured: 2026-12-18T18:12:26.071681Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- .gitignore
- .agents/
- .claude/
- .kbd-orchestrator/
- AGENTS.md
- CLAUDE.md
- README.md
- versions.toml
