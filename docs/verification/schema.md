# SCHEMA-1 validation supervision

**Planned · NOT_EXERCISED.** A worker's lifetime peak can show what it used. It cannot prevent an allocation. The [phase packet](phase-2a.md) requires [independent containment and observation](coverage.md) before dispatch. Missing host capability blocks B4.

## Worker and watchdog

Bind the packet-built `rustysplash-validation-worker` and `p2a-watchdog` by lowercase SHA-256 in `schema-1.json` under `validation_worker` and `watchdog`. Keep both in `target/debug`. Use the same binding for the control.

- For each final validation, a [dedicated supervisor](../../crates/splash-chat/src/validation/process.rs) launches one sandboxed child of the same executable. The host waits for its creation record before sending input. Include the validator's entire footprint and overhead. Never subtract a baseline or charge the parent model's history. Require independent hard containment at 512 MiB and peak evidence for the identified child from launch through reap. Neither Darwin address-space limits, samples nor the supervisor's post-wait child peak alone establish containment.
- The 15-second guard covers validation, including startup. Cancellation closes the input pipe. The supervisor kills and waits for an interrupted child. The [separate watchdog](../../features/src/bin/p2a-watchdog.rs) starts before each service and tracks one 20-second monotonic timer per validation from the validation hook. A timer clears only after Finalize, core capacity, input bytes and the admission slot are released. Expiry targets only the watchdog's original direct parent.
- Require watchdog shutdown and reap, complete loss accounting and release within two seconds of the validation decision, including IPC and waits. A forced supervisor or runner exit may leave children, listeners, scratch and incomplete evidence. Reconcile them independently before any authorized resumption. Intervention alone is BLOCKED. Preserve any proven violation as FAIL.

The [worker record](../../features/tests/p2a/schema/workers.rs) joins `supervisor`, child `pid`, monotonic creation bracket `launch`, positive child `peak` in bytes below 512 MiB, validation duration `worker_ns`, and release bounds `release_lower_ns` and `release_ns`. Match the worker report to the same request, process and matching thread. A lower bound above two seconds fails release. An interval straddling the limit cannot establish timely release.

Match every [host lifetime record](../../features/tests/p2a/coverage/ledger.rs) by request and process creation, never by completion order. Require a distinct supervisor and child, proof of the 536,870,912-byte hard limit from birth through reap, an independently observed peak equal to the child's reported peak, zero breaches and zero loss. SCHEMA-1 needs at least 56 validations across cohort, policy and timing. HOST-1 needs at least two.

## Cohort and policy

Keep all 50 scheduled strict requests in the denominator at concurrency four, including missing work on abort. Count only independently validated natural completions. Cross-check request identity, native reason, control frames and matched stops. A wire stop alone cannot distinguish an interrupted answer.

The eight policy cases and mask exercises follow separately. Cover the runner and owned descendants from before policy service startup through shutdown. Count all attempted external connections and lookups, including DNS and denied operations. Require zero attempts with no gaps or lost events. Use the [policy exchange](coverage.md) in `scn-schema-1` for `policy-end.json` and `policy-os.json`. The monitor must already be active. Neither HTTP rejection nor an empty log establishes absence.

## Pattern limits and recovery

The two operator sequences start from clean defaults. Retain eight effective pairs and 30 invalid startup results from the daemon's `--print-config` branch. Require zero dispatches for separate client attempts to set each pattern budget.

Use the [reviewed profiles](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/pattern-profiles.json) once in order A, B, D, C, D, outside the cohort. The output allowance is compact target bytes plus 2,048 tokens. Require the actual template, tokenizer and live context to fit each allowance. Compare prompt tokens, private commits, validation and search inputs and delivered answers in memory only.

| Profile | Required observation |
|---|---|
| A | HTTP 200 at defaults of 50 ms per search and 10 seconds matching-thread CPU per validation |
| B | 10 µs elapsed limit, 25 ms CPU budget. Prove progress across the deadline on the same cursor with input and CPU remaining. Bound the cancellation request within 10–16 µs after dispatch and the later effective interruption by 40 µs, before normal return. Include the full measurement bracket, two monotonic resolution ticks and other known uncertainty. |
| C | 50 ms per search and 3 µs cumulative matching-thread CPU. For the six-string input require the first crossing on search two, before search three. Each of the first two CPU intervals must lie strictly inside (0, 3000) ns with elapsed upper below 50 ms. First upper at most 2750 ns, sum of both lowers at least 3250 ns. |
| D after each overrun | Repeat A immediately on the same service under the preceding tight settings, with fresh request, worker and validation identities. Require in-budget HTTP 200. |

B and C require HTTP 500 `output_validation_failed`, no further search or success, and timely release. Missing activation, uncertain timing or a proven fresh D overrun correctly rejected leaves the claim BLOCKED. Wrong accounting, missed interruption after activation, late success or an in-budget D rejection is FAIL. Never repeat a sample.

The [grader](../../features/tests/p2a/schema/timing/grade.rs) compares the actual matching-thread clock, charges and running sums from zero. For C, use the full cost range of 80 live empty brackets for each clock pair and widen by four resolution ticks. Take the outer envelope across pairs and sum by search. The clocks share a source. Block attribution if other error is unbounded or the overhead range cannot be justified. Keep observer and nonmatching work out of the charges.

The six timing controls separately change B and C acceptance, change C's clock to monotonic, move each B interval late and remove B progress. Missing progress must block. Each other mutation must fail its own named predicate.
