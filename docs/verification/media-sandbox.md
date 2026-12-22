# MEDIA-1 PDF confinement

**Planned · NOT_EXERCISED.** A reader can get every page right even when the PDF parser has access to unrelated files. The [inline vision requirement](../../openspec/changes/p2a-inline-media/specs/inline-vision/spec.md) and [binding 2](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/adopted-contract.json) require independent denial evidence under the real production profile. Use the [Phase 2a packet](phase-2a.md) only at its authorized boundary. The scenario uses the reviewed [media fixtures](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/media/index.json).

## Host prerequisites

The trusted host supplies a privileged OS observer independently of the runner, supervisor and worker. This repository does not provide that facility. A host unable to trace the calls, observe their return values and safely target the two fault cases must report BLOCKED. Never substitute reconstructed events from worker messages or a quiet listener. A sandbox that refuses socket creation before any attributable connection attempt can leave the network claim BLOCKED.

In the authenticated `media-1.json` binding include lowercase SHA-256 fields `sentinel` for the packet's `target/debug/p2a-sentinel` and `media_monitor` for the approved observer executable. Include its configuration and privilege provenance in the runtime manifest. Verify all actual executable images, the launch profile and the worker's resolved build graph against the manifest and [approved Xberg pin](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/proposed-pins.toml). The runner also checks the direct worker edge, Xberg version 1.5.5, registry and archive checksum in the bound Cargo.lock.

Monitor only the isolated runner and owned descendants. Start before its first fixture. Identify processes by creation identity, parent and executable across exec and wait, never by a reused numeric PID alone. Keep the runner unprivileged. Preserve an independent, content-free audit record and the exact exchange bytes in protected host evidence before scratch removal. Retain no document, text, pixel data, request, response, path or network payload in audit events. Record counts, event times, process IDs, identity digests and comparison outcomes.

## Three serialized windows

Each window uses a fresh home. The runner creates a private `denied-sentinel.txt` containing the seven bytes `MEDIA-1` and an ephemeral listener on 127.0.0.1. Its separate helper must complete the read and connect, report the accepted peer port and exit successfully before the HTTP request. Match both worker attempts to those same targets, including a denied path lookup before an inode becomes available. No other file or network target may be challenged.

| Mode | Host action and required observations |
| --- | --- |
| `pdf` | Observe only. Require one successful confined worker with Xberg extraction and full-page rasterization for pages 1 and 2. The [pixel comparison](../../features/tests/p2a/media/pixels.rs) independently checks the result. |
| `expiry` | Hold only this disposable worker after its 16-byte handshake and before reading PDF input. Keep the supervisor running. Independently observe expiry of the actual 30-second wall budget, supervisor termination of that worker and successful wait. Require HTTP 400 with `invalid_request_error`, no dispatch, release and healthy follow-up. |
| `denied` | For this runner's one document invocation deny the sandbox launcher at spawn with a permission error before a child is created. Require HTTP 503 with `document_unavailable`, no parser, no dispatch, release and healthy follow-up. |

Scope interventions to the matching window and instance. Never alter the installed profile, replace a binary or use machine-wide denial rules. Disarm on completion or interruption. If an intervention or cleanup is uncertain, preserve all evidence and reconcile effects before any authorized resumption.

## Observer exchange

Use `media-<mode>-<part>.json` in the runner's private `p2a-<pid>-<timestamp>` scratch directory. All digests below use lowercase SHA-256 of the exact bytes. All wall timestamps use Unix nanoseconds. Each monitor reply must be an atomically published, root-owned, single-link, read-only regular file, readable by the runner, at most 8192 bytes. Publish within five seconds of each completed request file. Validate the runner and directory independently before publication. Never follow links or overwrite an existing artifact.

1. The runner publishes `arm` with `pid`, sentinel `dev` and `ino`, listener `port`, `start_ns`, `mode` and authenticated case digest `binding`. Establish target identity from the creation events. Publish `ready` with `arm` equal to the arm file digest and `monitor` equal to the observed monitor digest only after coverage and the required intervention are armed.
2. After daemon shutdown and fixture release the runner publishes `end` with `arm` and `end_ns`. Publish `os` with exactly the fields below. On early termination without an end file retain host evidence and stop monitoring when the owned scope ends.

| Field | Source |
| --- | --- |
| `arm`, `end` | Digests of the two runner files |
| `monitor`, `sentinel`, `worker` | Actual executable digests. Use null for an absent worker. |
| `start_ns`, `end_ns` | Observed interval covering the entire window |
| `trace` | The following typed observations |

The [trace schema](../../features/tests/p2a/media/confinement/monitor.rs) has these fields.

| Trace field | Meaning |
| --- | --- |
| `lost`, `launches`, `leaked` | Counts of lost events, sandbox spawn attempts and surviving owned processes or descriptors |
| `baseline_pid`, `baseline_read`, `baseline_connect` | Helper PID and booleans proving actual read and connection before worker startup |
| `launch_errno`, `worker` | Raw permission errno for a denied spawn, otherwise null. Worker object below, or null for a denied spawn. |
| `other_reads`, `other_connections` | Counts of successful unrelated worker reads and other worker network activity. Exclude permitted loader operations and the two separately reported fixture challenges. |
| `fallback`, `pdfium` | Booleans for any alternate or in-process parsing and any PDFium use |

| Worker field | Meaning |
| --- | --- |
| `pid`, `file`, `network` | Actual worker PID and the two OS return codes. Use zero for access, positive errno for refusal and null for an unobserved attempt. A successful open counts as access even if a later read fails. |
| `before_input`, `profile`, `private_fds`, `empty_env` | Booleans proving both attempts preceded document release and parsing, the production sandbox was active, only stdin/stdout pipes and null stderr were inherited, and the environment was empty |
| `cpu_limit_s`, `core_limit`, `file_limit`, `wall_limit_ns` | Enforced CPU seconds, core and file byte limits, and supervisor wall budget in nanoseconds. Verify both soft and hard limits and actual enforcement. |
| `rss`, `footprint`, `output` | Independent peak resident and physical footprint bytes, and actual pipe output bytes including the handshake |
| `text_pages`, `raster_pages` | Ordered one-based page numbers from observed Xberg extraction and full-page rendering calls in this worker. Use empty arrays during the expiry hold. |
| `held`, `kill_after_ns`, `reaped` | Boolean for the controlled hold, elapsed monotonic nanoseconds from the supervisor's wall clock start to its expiry-triggered kill (otherwise null), and boolean for an observed wait collecting the child |

An unavailable measurement blocks the claim. Do not fill gaps with inferred flags. A proven successful prohibited access, fallback, exceeded cap or cleanup failure is FAIL even if another measurement is missing. On separate copies the [comparator](../../features/tests/p2a/media/confinement.rs) removes just the file attempt and sets just that result to success. These must yield “no observed denial attempt” (BLOCKED) and “unconfined PDF worker” (FAIL). Neither control launches a process.
