# HOST-1 on the isolated Mac

**Planned. NOT_EXERCISED.** The [phase guide](phase-2a.md) governs both packet commands. This page describes the independent observation required for [host chat](../../openspec/changes/p2a-public-hosts/specs/host-chat/spec.md). It grants no execution authority.

## Before the boundary

Bind the approved privileged observer executable's lowercase SHA-256 as `host_monitor` in the authenticated `host-1.json` binding. The host must independently authenticate the running observer, system permissions, coverage and runtime configuration. Run the case as an unprivileged user with a fresh private directory on ephemeral storage. The observer is an external prerequisite. The repository does not provide or install it.

The uncomfortable case is a deadline raised by the client or gateway before the engine's own error arrives. A timeout with the right code can still have the wrong author. The production frame observer deliberately excludes engine error text. Without a timely independent observation of the private read, preservation is **BLOCKED**. Check that the approved monitor can observe this boundary before starting the packet. Never extend a window, substitute a recorded message, relax a timeout or resubmit a missing sample.

## Observed journeys

The [collector](../../features/tests/p2a/host.rs) runs Managed, shuts it down and reconciles its installation, then attaches to a separately owned foreground daemon in a fresh installation. Both owners use a pending limit of one. The daemon uses a 60-second service deadline. The six successful turns per mode cover the cold images and document, a named lookup and its linked local result, one strict object and an enabled reasoning stream. Compare every turn with its own engine frames and the approved references. A request for each client authority override must fail before dispatch. One new generation on the original owner must succeed after detach.

The busy case holds a real generation open. The attached set also observes a separate HTTP refusal while the same slot is still occupied. The five-second case reserves the caller runtime's sole blocking worker during setup and again during delivery. The timer and consumer keep running. Require actual committed tokens during the delivery stall. A missing stall blocks the timing claim.

## Private error observation

Monitor the exact test PID and its owned descendants from before startup through cleanup. Associate the sole native child with its executable, parent, model and private pipes. Reassemble the complete protocol v20 request error on the reader side and extract its request ID, code, actual message bytes, retryability and delay. Compare delivery only to the corresponding requesting application and, for Attach, the actual loopback response on its connection. Detect logging and unrelated recipients independently. Keep text in memory only. Never persist network or pipe captures, arguments containing model input, message text or its digest in evidence.

The host must cover three separate windows in this order.

| Name | Entry | Required observation |
|---|---|---|
| `managed` | Managed chat with a three-second deadline | A native rejection reaching the typed requester |
| `http` | Complete loopback chat with a three-second timeout | A native rejection and HTTP 504 with its error envelope |
| `attached` | Attached chat with a 70-second client budget | The owner's native rejection and the corresponding error in the HTTP 200 stream |

The [comparison](../../features/tests/p2a/host/failures.rs) uses the deadline mapping in [wire.json](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/wire.json). A missing native read cannot be repaired with the error from the five-second stall case.

### Monitor exchange

1. The runner publishes `host-<name>-window.json` in its private `p2a-<pid>-<timestamp>` scratch directory **after** the operation. It supplies `name`, numeric `runner` and `engine` PIDs, native `request_id` and Unix nanosecond timestamps `start_ns` and `end_ns`. Retain the independent observation in memory until this correlation is available.
2. Within five seconds publish `host-<name>-os.json` atomically in the same directory. Use a regular root-owned file readable by the runner, with no write bits, no links and at most 4096 bytes. Never follow paths or commands from the window. Check the PID, descendants and scratch directory independently before publication. The runner unlinks the reply on opening it. The host must reconcile any interrupted exchanges.
3. The reply contains only the fields below. Use lowercase hexadecimal SHA-256. Destroy all temporary equality references after comparison. The sanitized receipt retains counts, identities for requests, and comparison flags.

| Field | Required source |
|---|---|
| `monitor`, `window` | Digests of the approved running executable and the exact bytes of the window file |
| `runner`, `engine`, `request_id` | Independently correlated identifiers |
| `start_ns`, `end_ns` | Actual observation interval covering the entire published interval |
| `lost`, `logged`, `other_recipients`, `errors` | Counts of missing observations, message disclosures to logs, deliveries outside the requesting path and native request errors |
| `native` | Null if absent. Otherwise an object with `read_ns`, `code`, `message_sha256`, boolean `retryable` and numeric `retry_after_seconds`. Hash the actual UTF-8 message bytes without JSON quoting |
| `wire_status`, `wire_error` | Null for Managed. For Attach report the actual HTTP status and the streamed error object with `message` replaced by `message_sha256`. For the complete HTTP case the runner reads the envelope directly and these fields may be null |

Use the original binding and parent receipt for the control command. It performs no live operation. Each of the six copies must fail its own predicate for lost busy typing, substituted salt, raised priority, missing attached image, incorrect host counts or a deadline restarted after setup.
