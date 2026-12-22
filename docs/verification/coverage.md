# Independent coverage for Phase 2a

**Blocked for live evidence.** The [one authorized exercise](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/monitoring-feasibility/report.md)
found no independently attributable denial events. A worker can report two
permission errors while the host sees neither attempt. A measured peak below
512 MiB can also occur without any hard limit. Either gap blocks acceptance.
This interface supplies no OS facility, installation procedure, elevated
permissions or authority to run B4.

## Host prerequisites

Follow the [packet guide](phase-2a.md) and the signed
[monitoring requirements](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/monitoring-requirements.md).
The four positive commands for SCHEMA-1, MEDIA-1, HOST-1 and WIRE-1 each
need one independently approved observer for the whole command. Before
authorizing dispatch, the operator must establish all of the following.

* Authenticate the adopted input bytes and their digest out of band.
  Bind `coverage_monitor` to the approved observer image,
  `coverage_config` to its resolved configuration and `coverage_privileges`
  to the exact approved permission set. Use lowercase SHA-256 hex. Bind the
  actual images named by the packet, including the runner, engine, validation
  worker and document worker. MEDIA-1 uses the same image for `media_monitor`.
* The independently managed host service must authenticate the runner's
  actual process creation, executable, permissions, inputs, directory and
  scratch identity through trusted host records. Check the observer's own
  executable and privileges independently of values in JSON. Reserve the
  response names for that service. Root ownership alone cannot identify
  which privileged program wrote a file. A self-reported image hash or a
  host copying supplied IDs without checking them gives no evidence.
* Restrict observation and containment to the authorized runner and owned
  descendants, including short-lived children, denied operations, process
  replacement and teardown. Keep the product and runner unprivileged. Use
  only approved host facilities, with no machine-wide changes. The observer
  must already cover the runner when it publishes its arm record.
* Keep a loss counter for every source. Detect gaps, overflow, ambiguous
  attribution, clock discontinuities, missing history and unknown effects.
  Aggregate all losses and unknowns into the final report. Establish a
  mapping to the clocks below with enough precision for every comparison.
  If the evidence cannot establish a bound, mark coverage incomplete.
* Never capture payloads. Never persist request or response bodies, errors,
  documents, pixels, credentials, private equality material or hashes of
  message content. Hash only approved identity inputs and sanitized protocol
  records. Any private comparison needed to detect disclosure stays in
  memory. Discard its temporary state before reporting.

## Transport and lifetime

All filenames below are relative to the **positive command directory**.
Use one JSON object per file. Times are unsigned nanoseconds since the Unix
epoch unless marked monotonic. PIDs are positive integers greater than one.
All hashes cover **exact file bytes**, including any trailing newline. Do
not normalize JSON. Host objects use the exact fields below. Use booleans
for coverage flags and unsigned integers for times, limits and counts.

The runner publishes read-only requests using a create-new partial file
and a hard link. The host publishes complete responses atomically, without
replacement. A response must be a regular file owned by UID 0, readable
by the runner, without any write bits, symlinks, other hard links or ACL
grants to untrusted writers. The runner binds the opened descriptor to the
canonical directory entry. Each response is limited to 1 MiB. The runner
waits up to five seconds for each file outside async workers. Never reuse
an interrupted directory. A missing, stale or partial reply requires
reconciliation before any new authorization.

### 1. Before dispatch

The runner publishes `coverage-arm.json` with `identity` (the complete
packet identity including the approved input digest, run, case and build),
`command`, a fresh `challenge`, `pid`, `start_ns`, `start_mono_ns` from
`CLOCK_MONOTONIC`, `scratch_dev` and `scratch_ino`. Identify scratch via
the runner's private directory creation, never a supplied arbitrary path.

The host publishes `coverage-ready.json`. Its `arm` is the request hash.
Its `source` is the following object, repeated identically in each host reply.

| Fields | Required evidence |
| --- | --- |
| `monitor`, `config`, `privileges` | Effective observer image, configuration and permission digests matching the authenticated packet |
| `observer_pid`, `observer_born_ns` | Distinct observer process and actual creation time |
| `pid`, `born_ns`, `target` | Actual runner process, creation time and executable digest |
| `start_ns` | Coverage began after both processes existed and no later than the runner's arm timestamp |

The remaining ready fields are mandatory.

| Fields | Required evidence |
| --- | --- |
| `authenticated_inputs`, `unprivileged_target`, `owned_tree`, `recipients_and_logs` | All true before dispatch |
| `lost` | Zero |
| `dns_and_denials` | True for SCHEMA-1, including resolver lookups and denied attempts |
| `media_denials` | True for MEDIA-1, including independently attributed file and network permission results |
| `hard_bytes`, `enforced_ns`, `independent_peak` | SCHEMA-1 and HOST-1 require 536870912, a positive monotonic installation time at or before `start_mono_ns`, and true |

Use zero or false for an unused capability. Before validation is possible,
the host must already enforce the per-worker hard limit from process
creation through exit and provide independent lifetime peak accounting.
Include startup and all overhead. A sampled RSS, a supervisor peak, Darwin
address-space settings or a subtraction from model usage cannot establish
containment. If safe per-child enforcement is unavailable, withhold
readiness. No request may be sent to find out.

### 2. Within the armed interval

**SCHEMA-1.** The runner records the policy start before launching the
watchdog and closes the window after that service returns. It publishes
`policy-end.json` containing `arm`, `ready` (hashes of the first two
files), `start_ns` and `end_ns`. The host publishes `policy-os.json` with
`source`, `arm`, `ready`, `end` (hash of `policy-end.json`), the covering
`start_ns` and `end_ns`, counts `connections`, `dns`, `denied`, `lost`,
`unknown` and flags `descendants`, `all_lookups`, `all_attempts` and
`all_denials`. Count attempts at external connections, lookups including
cached or intercepted DNS, and denied attempts, including those stopped
before packets leave. Exclude only authorized internal traffic. Each count
must be zero and every flag true. A witnessed attempt fails independently
of loss. The global observer remains armed. A missing report stops the
subsequent timing exercise.

**MEDIA-1.** Reconcile the three confinement windows and ten refusal
windows described in the [sandbox guide](media-sandbox.md) and
[input guide](media-inputs.md). Those exchanges use ephemeral scratch.
Bind their request IDs, runner creation identity, actual worker images,
targets, intervals, losses and disarm events to this same observer. Include
any breach or unresolved effect in the final totals even when a nested
exchange could not finish.

**HOST-1 and WIRE-1.** Independently track the native boundary, mapping,
recipient, other possible recipients and all log sinks, including deferred
writes through cleanup. The in-process comparison owns equality of private
fields. The separate observer must establish delivery attribution and detect
disclosure. Lack of visibility into a sink is a coverage gap. WIRE-1 observes
an actual engine loss. A native rejection in that window competes with the
required cause.

### 3. After runtime drain and attempted scratch removal

The runner publishes `coverage-end.json` with `arm`, `ready`, `end_ns`,
`end_mono_ns`, `scratch_removed`, `lost` (local dropped records) and
`ledger`. Missing admission or clock readings can produce null values.
Disarm and reconcile even after failure. A runner that dies before publishing
end requires independent host cleanup and leaves an incomplete attempt.

The ledger contains the following fields.

* `workers` maps each gateway request UUID or Managed `schema` identifier to
  `supervisor`, `worker` and `peak_bytes`. Each process object contains
  `pid`, `before_ns`, `after_ns` and `reaped_ns` on `CLOCK_MONOTONIC`.
  These are local creation brackets and upper bounds on reap time.
* `deliveries` lists `pid`, `id` (engine request ID), `begin_ns` and
  `end_ns` in actual invocation order.
* `policy` is the exact `policy-os.json` digest for SCHEMA-1 and null elsewhere.

### 4. Independent final record

Publish `coverage-os.json` only after draining observations, reconciling
descendants and resources, releasing temporary enforcement and disarming.
The host must produce its own measurements. Use ledger entries to select
and correlate independently collected process records.

| Fields | Meaning |
| --- | --- |
| `source`, `arm`, `ready`, `end` | Original source and hashes of the three global records |
| `end_ns` | Observed through at least the runner's end time, no later than readback |
| `complete`, `images_matched`, `descendants`, `logs`, `recipients` | Continuous complete observation, approved actual images, full process tree, log and recipient coverage |
| `lost`, `unknown` | Aggregate dropped observations and unresolved effects |
| `violations`, `unreaped`, `leaked` | Independently established violations, unreaped children and leaked resources, including listeners and reservations |
| `media_windows` | Thirteen reconciled MEDIA-1 windows, zero elsewhere |
| `containment_released`, `resources_restored`, `disarmed` | All temporary enforcement, owned resources and observers reconciled |
| `workers`, `deliveries` | Independent arrays described below. Send empty arrays for observed zero activity |

All flags must be true and loss, unknown, violation and leak counts zero.
Include confirmed breaches in `violations` even when another measurement
is unavailable. Preserve available rows and flag incompleteness on any
missing data. Never infer zero from missing evidence.

**Worker rows.** Supply one per actual validation, across the entire
command. All times here are on `CLOCK_MONOTONIC`. Each row contains
`request`, `supervisor`, `worker`, `hard_bytes`, `enforced_ns`,
`through_ns`, `independent_peak`, `peak_bytes`, `limit_breaches` and
`lost`. Each process contains `pid`, `parent`, `executable`, `born_ns` and
`reaped_ns`. Match both validation images to `validation_worker`, following
the sandbox launch through exec. Require the runner → supervisor → single
child relationship, distinct process incarnations, births inside the
corresponding launch brackets and actual reaps inside the local bounds.
The hard limit covers the worker from creation through reap. Independently
obtain the same lifetime peak in bytes as the supervisor observed for its
single child. Require no lost records or limit breaches. Match by request
and process identity, never by completion order. SCHEMA-1 includes the 50
cohort workers, the admitted policy object, all five timing validations and
any additional validations. HOST-1 includes both strict-schema turns.

**Delivery rows.** Use modes `managed`, `http`, `attach` in that order for
HOST-1, one `loss` for WIRE-1 and none otherwise. Each row contains
`mode`, `pid`, `parent`, `executable`, `born_ns`, `id`, `cause_ns`,
`delivered_ns`, `covered_from_ns`, `covered_through_ns`, `native_frames`,
`requester_deliveries`, `recipient_bound`, `all_recipients`,
`all_log_sinks`, `logged`, `other_recipients`, `discarded` and `lost`.
Bind the original engine process to the runner and approved image. Direct
HTTP and Attach share the second engine with distinct request IDs. Observe
the cause and delivery in order within the corresponding request window.
Report coverage from the runner arm time or later, beginning by invocation
and extending at least through runner cleanup. Require one original native
rejection for each HOST-1 window and none for engine loss. Require exactly
one delivery to the bound requester, zero disclosures or losses, complete
recipient and sink coverage, and disposal of temporary equality material.

## Receipts and stop conditions

The receipt's `coverage` object retains `arm`, `ready`, `end`, `os` and
`policy` digests, `lost`, `host_lost` and `disarmed`. Protect all
transcript files alongside the immutable positive receipt. The paired
control authenticates that receipt, reopens the same protected transcript
and checks its hashes and identity. It never arms another observer or
dispatches another request.

Missing, lost or ambiguous evidence is BLOCKED. An independently proven
violation is FAIL even when other observations are missing. Keep all
original records and reconcile partial arming, unresolved effects or
cleanup gaps before any separately authorized repair. No silent retry.
