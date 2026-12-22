# Phase 2a monitoring feasibility

**Independent denial evidence is still blocked.** The restricted process reported two permission errors. The independent log query returned zero matching denial events. A quiet listener and two child-reported errors cannot prove that both operations reached the intended targets under the production profile.

Travis authorized one isolated exercise. KBD decision 763 bound the [protocol](protocol.md) to binding 3 before execution. Decision 764 exhausted that exception and restored VLBV. Disclose both decisions at closure. No retry. No RustySplash source, model, production sandbox, UAR or acceptance command ran. These results are design evidence only. All eight scenarios remain NOT_EXERCISED.

## Observations

[Sanitized results and hashes](observations.txt) cover 2026-12-22 04:19:09–04:19:17 UTC on the local arm64 Mac. A single standard-library Rust 1.100.1 fixture ran outside the repository in a private temporary directory. Compilation, invocation and the filtered query each exited 0. The temporary source, executable, sentinel and scratch directory were removed. No privileges or system settings changed.

| Question | Direct observation | Remaining uncertainty |
|---|---|---|
| Can a fresh process give a separate memory reading? | The timed child touched 8,388,608 bytes. The OS reported 10,174,464 bytes peak resident memory. | This is a lifetime high-water mark including overhead. It does not enforce the cap, prove a live matching deadline or cover network attempts. |
| Can the combined JPEG limit be distinguished? | 51 × 8192 × 8192 gave 3,422,552,064 against 3,355,443,200. The arithmetic fixture selected the combined guard, counted zero raster calls and rejected a scan-only attribution. | The fixture contains no decoder. The independent observer must still see the actual guard and the absence of raster entry. |
| Did confinement change behavior? | The baseline file read and connection succeeded and the listener matched the source port. The restricted child reported errno 1 for each operation. The listener saw no second connection. | The narrow kernel and sandboxd filter produced zero file and zero network events. Loss accounting was unavailable. Target visibility and independent permission-denial attribution remain unknown. |
| Can error comparisons stay in memory? | Two synthetic records matched. Switched IDs, changed message bytes, changed retryability and a missing record were rejected. | The real private frame, typed and HTTP delivery, native deadline race, other recipients and logs remain unobserved. |

## Procedure and limits

The host invoked the following once from the disposable directory. The Rust fixture used one child under the OS time utility, one two-record pipe child and an unrestricted and restricted pair for the same file and loopback port. The temporary sandbox denied reads of that sentinel and outbound connections. It was narrower in purpose than the PDF profile.

```sh
/usr/bin/timeout -k 2 60 "$rustc" --edition=2024 experiment.rs -o p2afsample
/usr/bin/timeout -k 2 30 ./p2afsample
/usr/bin/timeout -k 2 15 /usr/bin/log show --style ndjson --start "$start" --end "$end" --predicate "$pred"
```

The predicate selected kernel or sandboxd events containing both the exact restricted executable and PID and the word deny. The interval started before the fixture invocation and ended two seconds after it. The output was reduced immediately to counts. A different event format, delay or restricted visibility could also yield zero. The result does not establish that macOS lacks a suitable observer. No raw log or message bytes were retained. The fixture hashes identify this invocation. No executable or reusable implementation is part of this record.

**Recommendation.** Resolve authorized host coverage for denied file and network operations and attempted egress before committing to the rest of the monitoring integration. Keep any unresolved claim blocked. A new experiment needs separate owner authority.
