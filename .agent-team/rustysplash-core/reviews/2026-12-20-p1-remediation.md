# Independent source review of the Phase 1 remediation

Reviewed diff a9f24a6..623e75f at child revision 391 on 2026-12-20. This is the lead’s record of the independent read-only reviewer’s findings in a fresh native context. The reviewer did not edit the tree. No generated code was run. This report covers the submitted diff only. It cannot establish correctness of the subsequent changes.

## High

1. **Unconfirmed exit treated as success.** In splash-engine/src/process.rs:242–249 the wait error was discarded with .ok(). Exited(None) allowed ownership release or relaunch without confirmed exit. Tokio 1.54.2 process/mod.rs:1384–1393 only records Done on success. Retain the child and ownership on failed wait and reconcile against try_wait. In shutdown.rs:38–47 the bounded waiter did not distinguish failed joins or delayed reaping. Core managed.rs:328–335 also discarded discovery cleanup errors. Report failures through daemon serve.rs:225–238.
2. **Attached requests can leave loopback.** Core attach.rs:104–107 and 259 validated the initial URL. The default reqwest 0.13.5 redirect policy can replay a request body on 307 or 308. Disable redirects in the attachment client and reject unexpected readiness responses. See async_impl/client.rs:311,1035,1392 and redirect.rs:350.
3. **A different engine may run.** Core locate.rs:31–46 checks a bare executable relative to the current directory. Command::new in process.rs:107 can instead select an executable on PATH. Resolve one absolute path before checking and launching.

## Medium

4. **Harness misses a failed shutdown.** In features/src/host.rs:175–181 a host panic following stdin EOF can look like a prior deliberate exit. Count unsuccessful, failed or timed-out waits distinct from the intentional LIB-3 kill. In features/tests/steps/world.rs:113–121 count intervention even when a remaining process was successfully killed.
5. **Control work can exhaust the queue.** In serving.rs:151–206 status and release callers can accumulate while the writer stalls. Bound their waiters independently, protect internal probes and cancellation, and propagate Busy through managed.rs:292–298.
6. **Rejected readiness can appear attached.** An operator can exclude 127.0.0.1. The client treated a resulting 403 as a successful attachment in attach.rs:123–131. Document the consequence in the example YAML and accept only the expected 200 and 503 responses.

## Lint and dependency limits

Router is already marked must_use in Axum 0.8.9 routing/mod.rs:67–68. The reviewer flagged the additional bare annotations on the two router functions as a double_must_use risk. No compiler finding is claimed. The reviewer reported all 17 direct registry versions matched cached metadata. No specific unknown external symbol was found. The lockfile still lists two obsolete direct dependencies and must be regenerated at authorized B4.
