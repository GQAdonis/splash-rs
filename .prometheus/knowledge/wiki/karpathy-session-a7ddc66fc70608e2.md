---
type: SessionRecord
id: karpathy-session-a7ddc66fc70608e2
title: Karpathy session a7ddc66fc706
tags:
- karpathy
- session-learning
sources:
- resource: session:0755c595-16d3-40b7-8ce8-d98692a50280
generated:
  by: pk/1.11.0
  at: 2026-12-18T18:42:33.767306+00:00
created_at: 2026-12-18T18:42:33.767306+00:00
updated_at: 2026-12-18T18:42:33.767306+00:00
revision: 0
---

## Delta

Both PRs are open and everything is committed, with `.prometheus/` tracked as you asked.

- **PR #3, project foundation:** https://github.com/GQAdonis/splash-rs/pull/3 (commit `22f81da`, 41 files, against `main`). It has the README, `AGENTS.md` without the team block, the `CLAUDE.md` symlink, the KBD config, the bootstrap hooks, rules and settings, `versions.toml`, and all of `.prometheus/`.
- **PR #4, agent team:** https://github.com/GQAdonis/splash-rs/pull/4 (commit `fcb7a8a`, 51 files). It has the team manifest, the 12 agents for each of Claude Code, Codex, OpenCode and Kimi Code, and the routing block added to `AGENTS.md`. It targets PR #3's branch, so merge #3 first. If GitHub deletes that branch when #3 merges, it moves #4 onto `main` automatically.

All of `.prometheus/` is in PR #3, including the knowledge wiki, prompt snapshots and session logs; I scanned it for secrets first and found none. These are excluded through `.gitignore`:
- **The 40 UI skills** in `.agents/skills/` and `.claude/skills/`: they're already installed on this machine under your home directory. On another machine they'd need reinstalling, for example by re-running the bootstrap.
- **The team's runtime state** (`.agent-team/rustysplash-core/state.json`) and the installer's recovery copies. Your instruction covered `.prometheus/`, so I kept these out as recommended. If you want the team state available on other machines too, say so and I'll track it.
- **Lock files:** the wiki's `.index.lock` and the bootstrap's own lock files, which the bootstrap already ignored.

## Root Cause

No explicit root-cause section was captured; preserve this as a session record, not an inferred diagnosis.

## Corrective Actions

Review and promote only reusable findings.

## Session Metadata

- Harness: claude-code
- Session: 0755c595-16d3-40b7-8ce8-d98692a50280
- Captured: 2026-12-18T18:31:01.045745Z
- Project: /Volumes/T7/Projects/prometheus/splash-rs

## Changed Paths

- No changed paths detected.
