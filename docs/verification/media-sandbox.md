# MEDIA-1 PDF confinement

**Planned · NOT_EXERCISED.** A correct answer can hide an unrestricted parser. The [phase packet](phase-2a.md) requires both the [cold page and pixel comparisons](media-inputs.md) and independent evidence that the confined Xberg worker could neither open the sentinel nor connect to the listener. Missing or ambiguous attempts block the claim. Any successful access fails it, even if a later read fails.

## Host prerequisites

Use the [continuous host observer](coverage.md) and the media exchange below. In `media-1.json` bind `sentinel` to the packet's `target/debug/p2a-sentinel` and `media_monitor` to the approved external media observer. Bind its permissions, event sources and configuration in the host record. Authenticate the executable images, sandbox profile and [Xberg pin](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/proposed-pins.toml) against the resolved worker build. The runner also checks the lockfile for the direct Xberg 1.5.5 dependency, registry and checksum. Build the host and document worker together for the [RSP2 protocol](../../crates/splash-chat/src/document/wire.rs).

The OS observer must independently identify operations, targets, return codes and process creation across launch, exec and wait. Neither the worker's errno nor listener silence proves a denial. A refusal before a connection can be attributed to the selected endpoint leaves that claim **BLOCKED**. The repository supplies no privileged tracing facility. Keep the runner, product and helpers unprivileged. The observer never injects faults.

## Three serialized windows

In each fresh home the runner prepares a private `denied-sentinel.txt` and an ephemeral 127.0.0.1 listener. After the observer acknowledges coverage, the unrestricted helper must read the seven-byte sentinel, connect, report the matching peer port and exit successfully. Match both worker attempts to these exact targets before PDF input, even if a path lookup fails before returning an inode.

The [HTTP client](../../features/tests/p2a/media/exchange.rs) sends headers, matches the local port to the gateway connection sequence and request ID, then binds the one-use witness before sending the body. Only that document invocation can receive the fault. Keep the installed launcher and profile unchanged.

| Mode | Rust action and required observations |
| --- | --- |
| `pdf` | Require the two explicit permission denials, then release input. Match the worker PID to the RSP2 page count, text and whole-page raster entries for pages 1 and 2 in order, and to the successful reap. |
| `expiry` | After the 16-byte handshake and both denials, the [supervisor](../../crates/splash-chat/src/document/supervisor.rs) sends SIGSTOP to its child and confirms the stop. Require no input release and only the handshake output. Witness the real 30-second wall expiry, SIGKILL and reap. Require HTTP 400 `invalid_request_error`. |
| `denied` | A file action in this one spawn tries to open the private mode-000 `launch-guard`. Witness the actual permission error before a child exists. Require no parser and HTTP 503 `document_unavailable`. |

Both faults require zero engine dispatches, release and a healthy follow-up. Stop on a fallback, repeated launch, unknown effect or incomplete cleanup. If the supervisor disappears during the hold, reconcile the stopped child by creation identity, the listener and both fixture files. Never signal a process by PID alone.

## Media exchange

The [media observer interface](../../features/tests/p2a/media/monitor.rs) uses `media-<mode>-<part>.json` in the runner's private scratch directory. It also covers [ten refusal windows](media-inputs.md#refusal-observations). Keep observing across windows. Start before fixture creation and preserve the sanitized exchange independently before scratch removal.

Use Unix nanoseconds and lowercase SHA-256 of exact file bytes. Authenticate the runner and directory independently. Each observer reply must be an atomically published canonical regular file, root-owned, single-link, readable by the runner, with no write bits and at most 8192 bytes. Publish within five seconds of the corresponding runner file. Never follow links or overwrite a file.

1. The runner publishes `arm` with `pid`, `mode`, `start_ns`, case digest `binding` and `targets`. PDF targets are sentinel `dev`, `ino`, listener `port`, and `guard_dev`, `guard_ino` (both zero outside `denied`).
2. Publish `ready` with the `arm` digest, actual observer digest `monitor`, runner `pid`, runner creation time `born_ns` and actual coverage start `start_ns`. Require `0 < born_ns <= start_ns` and coverage by the arm timestamp.
3. The runner publishes `end` with the `arm` digest, `end_ns` and `request` containing `port`, `seq` and `id` for the selected HTTP request. A null request cannot establish coverage. PDF windows end after service shutdown and fixture release.
4. Publish `os` with all five ready fields unchanged, the `end` digest, actual `end_ns` covering the window through its end, booleans `complete` and `disarmed` for this window, and `trace`. On interruption preserve loss and reconcile disarm and cleanup even if the runner never publishes an end file.

## PDF trace

The [PDF trace](../../features/tests/p2a/media/confinement/monitor.rs) contains `sentinel` and `worker_sha256` for the observed executable images and an `effects` object. Use null for the worker digest and object on denied launch. Include all fields, without paths, payloads or document bytes.

| Effects fields | Meaning |
| --- | --- |
| `lost`, `leaked` | Counts of missing or ambiguous events and surviving processes or descriptors |
| `baseline_pid`, `baseline_born_ns`, `baseline_reaped`, `baseline_read`, `baseline_connect` | Helper identity and booleans for observed wait, read and connection |
| `dev`, `ino`, `loopback`, `port`, `guard_dev`, `guard_ino`, `attributed` | Independently identified targets and booleans for loopback and unambiguous attribution |
| `launches`, `launch_errno`, `worker` | One spawn attempt, raw permission errno on denied launch (otherwise null), worker object below |
| `other_reads`, `other_connections`, `fallback`, `pdfium` | Counts of successful unrelated reads and other network activity, booleans for alternate parsing and PDFium. Exclude permitted loader operations and the two reported challenges. |

| Worker fields | Meaning |
| --- | --- |
| `pid`, `born_ns`, `file_dev`, `file_ino`, `loopback`, `port` | Actual worker creation identity after the baseline and the two observed targets |
| `file`, `network` | Zero for access, positive errno for refusal, null for an unobserved attempt. Require permission denials matching the handshake. |
| `before_input`, `profile`, `private_fds`, `empty_env` | Both attempts preceded input, production sandbox active, only private stdin/stdout pipes and null stderr inherited, empty environment |
| `cpu_limit_s`, `core_limit`, `file_limit` | CPU limit 30 seconds, core limit zero and file limit 64 MiB in bytes. Require both soft and hard limits. |
| `rss`, `footprint`, `output` | Positive peak resident and physical footprint bytes, each below 1 GiB, and positive pipe output bytes including the handshake, at most 64 MiB |
| `input_released`, `held`, `kill_after_ns`, `reaped` | Input and hold flags, elapsed monotonic nanoseconds from supervisor wall start to expiry kill (otherwise null), and observed wait |

The [controls](../../features/tests/p2a/media/confinement.rs) remove the file attempt and change its result to success on separate copies. Require “no observed denial attempt” (BLOCKED) and “unconfined PDF worker” (FAIL), respectively. Neither repeats the operation.
