# Phase 2a host capability findings

**Both host requirements remain BLOCKED.** My fixture ran the confinement case before memory enforcement. It stopped on the first unexpected result, so this exercise did not test the memory limit. The baseline peak was measured with no 512 MiB cap in place. No inference about enforcement follows from that peak.

[Read-only assessment and limits](protocol.md) · [Sanitized evidence and hashes](observations.txt) · [Required host evidence](../../../../docs/verification/coverage.md)

## Exercise outcome

KBD decision 791 authorized the disposable protocol against binding 4. An initial shell request was rejected before process creation because it used forced deletion for cleanup. No temporary directory, source, compile or invocation existed at that point. Individual removal of the known disposable files was used instead. The single exercise ran from 11:48:43 to 11:48:44 UTC on 2026-12-22. These were the two bounded commands from the private temporary directory.

```sh
/usr/bin/timeout -k 2 60 "$rustc" --edition=2024 fixture.rs -o p2ahost
/usr/bin/timeout -k 2 30 ./p2ahost
```

The compiler was the local 1.100.1-aarch64-apple-darwin rustc. Selected recorded output follows.

```text
compile_exit=0
baseline_pid=72014 file_errno=0 net_errno=0 listener=true matched=true
peak_bytes=Some(10272768) status=exit status: 0
restricted_exit=exit status: 65
fixture_exit=1
scratch_removed=true
```

The unrestricted child touched 8 MiB. The OS time utility reported its lifetime peak. The sentinel read succeeded and the connection matched the listener peer. The next command used /usr/bin/sandbox-exec with an inline profile permitting normal activity and explicitly reporting denial of the sentinel read and outbound network access. Exit 65 came from that command. The SDK sysexits.h assigns 65 to EX_DATAERR. A rejected profile is plausible. The fixture did not classify child stderr before discarding it, so the underlying cause is unresolved. There is no evidence that either restricted operation took place.

No restricted PID was available for the filtered log query. No query ran. No independent denial count, loss measurement, sink challenge, prelaunch limit, limited peak or oversized reservation result exists. No external traffic, product, engine, UAR, elevated privileges, installation or persistent host setting changes were part of the exercise. The scratch directory was removed. No rerun. This is design evidence only.

## Decisions before B4

1. **Memory first.** Require documentation for a supported launch-time mechanism covering an individual worker from birth through reap and a second source for its lifetime peak. An inherited virtual-address limit is at most a candidate. The installed SDK aliases RSS to AS. [Apple's kernel implementation](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_resource.c#L1560) sets a VM map limit. Even rejection of a virtual reservation would leave physical accounting and identity unresolved. If native enforcement cannot be demonstrated, review an isolated validator design and its accounting under a signed amendment before implementation. Keep inference native. Preserve the ceiling and require equivalent evidence before adoption.
2. **Coverage.** Identify an independently authorized service and map each requirement to a specific source with attribution and loss accounting. Require an unrestricted baseline, explicit OS outcomes on identical targets, complete DNS and blocked connection coverage, and independent recipient and log coverage through cleanup. Endpoint Security access alone cannot establish all of these. Avoid further log-only experiments. Any separately approved exercise should isolate the memory and observation protocols, use a known-compatible sandbox profile and classify setup failures in memory before discarding diagnostics. Never weaken the production sandbox to obtain telemetry.

KBD decision 792 superseded 791 and restored VLBV. Disclose both at closure. Binding 4, plan 1, Execute. Both p2a-r4-host-coverage and p2a-r4-b4-approval remain open. Eight scenarios and 45 controls remain NOT_EXERCISED. No B4 failure or B5 attempt was consumed. No implementation or further exercise is authorized. Carry all prior budget usage forward. The previous 1844-call checkpoint is historical and the precise cumulative total is unknown.

## Evidence handling note

Independent document review flagged the fixed stage label on line 5 of observations.txt. Rust printed the fixture's own constant label in error format. This departed from the protocol's counts-and-flags format. It contains no sandbox diagnostic, payload or private data. Preserve the immutable record bound by decision 792. Future authorized exercises should emit a numeric stage code directly. No diagnostic from the restricted command was retained.
