# AGENT-1 on the isolated Mac

**Planned · NOT_EXERCISED.** Use the [Phase 2a packet](phase-2a.md) only with separate boundary authority. A plausible answer and a healthy provider can hide a missing weather call. Each successful job needs both tool executions, dependent IDs, replay, answer facts and per-turn usage tied to engine output. The [adopted case](../../openspec/changes/p2a-agent-acceptance/verification.md#agent-1--dependent-local-tools) also requires both refusals before the jobs.

## Host preparation

The authorized host supplies the following prerequisites for the positive command. Keep the entire installation inside a fresh private temporary root. Protect it from other writers for the full attempt. Deny external network access and allow only loopback and the owned local pipes. Keep the sibling working tree and index untouched.

1. Stage a read-only UAR snapshot at commit `06c7a0e5083039d43e079e8719ebb05f1b8952ee` with its Liter checkout at `0c0376ba4c2be77703fb295dd5ca42f95b5e4c20`. Independently verify both trees, submodule identities, build provenance and the resolved dependency graph. The case cannot infer source provenance from an executable hash.
2. Supply the corresponding standalone `universal-agent-runtime` executable with the server, `in-memory-backend` and `cedar-governance` features and the pinned policy set. Use an isolated build root. Keep the matching model assets local. Supplying an external prerequisite grants no extra build or test command in the RustySplash packet.
3. Set `SPLASH_P2A_UAR_ROOT` to the canonical absolute path of a mode-0700 directory beneath the host temporary directory. Place the following entries directly under it.

| Entry | Required input |
|---|---|
| `uar/` | Read-only UAR tree with `vendor/git/liter-llm/`, `policies/` and `src/uar/runtime/matching/models/` |
| `universal-agent-runtime` | Executable from that installation, with no symlink |
| `runtime.json` | Immutable UTF-8 runtime identity manifest of at most 64 KiB. Bind its raw SHA-256 to the `runtime` field of the packet's `agent-1.json` |
| `credentials-0.json`, `credentials-1.json` | Private mode-0600 regular files of at most 16 KiB each. Supply separate credentials for the two job indexes and keep them out of all evidence |

In `runtime.json`, set `uar` and `liter` to the full commit IDs above. Set `uar_sha256` and `weather_sha256` to the lowercase SHA-256 of the standalone executable and the packet's actual `target/debug/p2a-weather` binary. Set `policies` to an object mapping `default.cedar`, `tool-approval.cedar` and `skill-mutation.cedar` to their respective raw lowercase SHA-256 digests from the approved snapshot. Include the host's remaining runtime identities and proofs per the shared guide. Bind the effective provider and catalog settings below in the configuration manifest. Keep secrets out of both manifests. Missing artifacts or uncertain provenance block the case.

Use the host's authorized credential issuer for each job. Each credentials file is a JSON object with string fields `jwt_secret`, `admin_key` and `bearer`. Use independent random 32-byte values encoded as 64 hex characters for each key. Issue a short-lived HS256 JWT using the UTF-8 bytes of the `jwt_secret` string as the signing key. Use a distinct local `sub`, ordinary `user` role in `roles`, and an `exp` Unix timestamp covering only the intended attempt. Omit audience and issuer restrictions for this isolated local configuration. Store the compact JWT alone in `bearer`. Never pass secrets via command arguments or place them in the checkout.

## What the case owns

At the pin, `src/server.rs` loads only a grant catalog in supervised mode. The case therefore starts standalone UAR with JWT required and administrator mutation protection. It clears inherited environment settings, disables logging, uses private home and scratch paths, and requests ephemeral ports on IPv4 loopback. UAR can also open an IPv6 loopback companion. Its lifecycle record must identify the actual child, configuration file and port.

Each job uses fresh in-memory persistence and a private administrator `mcp.json`. It launches the packet weather executable with the job index and absolute ledger path. Only `lookup_place` and `lookup_weather` are preapproved on `weather`. The client limits the run to those tools. Before admission the case reads the authenticated provider registry and requires a single enabled default `rustysplash` chat route, the discovered model and the exact loopback observer URL ending in `/v1`. The observer forwards the real turns to RustySplash. Failover and client retries are disabled. The administrator key is used only for the registry read. The run and stream use the job bearer.

After each job the case sends SIGTERM, waits for UAR to release its tools, checks process-group disappearance and the primary listener, and removes the private configuration and state. A forced shutdown cannot establish clean restoration. The outer runner removes the temporary ledger. The host must independently confirm all listeners, processes, reservations and temporary files are gone, destroy both staged credentials even on early interruption, and remove the isolated staging root. Retain only the content-free evidence allowed by the packet. On an incomplete shutdown, stop and reconcile before any authorized continuation. The paired negative command consumes the immutable observation without contacting UAR.
