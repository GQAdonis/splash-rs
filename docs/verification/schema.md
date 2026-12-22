# SCHEMA-1 validation supervision

**Planned, NOT_EXERCISED.** Follow the [phase packet and host binding](phase-2a.md) and [reviewed profiles](../../.kbd-orchestrator/phases/phase-2a-chat-completions-parity/fixtures/pattern-profiles.json). No independent launch or rerun is authorized by this guide.

## Before dispatch

Use the isolated Mac, with the whole integration command and its children under host supervision. Keep the monitor for the external-reference exercise described in the phase guide. Include the packet-built `target/debug/p2a-watchdog` SHA-256 in the `watchdog` field of the authenticated `schema-1.json` binding for both commands.

The matcher executes in a Finalize worker inside the case process. The 512 MiB ceiling covers validation. To bound its resident memory, the runner uses the Darwin kernel's lifetime peak resident bytes for this process, less a guaranteed lower bound for **other** resident memory. Set `pattern_base_rss_bytes` to zero or omit it unless the host has independent proof that at least that many unrelated bytes stay resident throughout each validation. Bind any proof to the exact source, binary, process, isolation and runtime configuration. A reading before dispatch, differences of successive peaks and periodic samples cannot prove this lower bound. Never increase it to make the case fit.

The bound can include memory from the earlier cohort and model preparation. If the resulting upper bound reaches 512 MiB before dispatch the runner blocks the exercise. During validation it requests cancellation on a detected breach and checks the kernel peak again at close. This is supervised cancellation with retrospective peak evidence. It cannot atomically prevent an allocation. The host must provide safe containment for the command and block if unavailable.

## What the observer measures

The two operator sequences each start from clean defaults. The runner retains eight effective pairs and 30 isolated invalid startup results using the built daemon's `--print-config` branch, which resolves configuration before any listener. It also sends both budget fields separately to the real service, with zero engine dispatches required. The default A validation confirms the settings after the client attempts.

Five separate, single-attempt requests run in order A, B, D, C, D. Each D repeats A against the preceding service and profile. Compact byte lengths plus 2,048 tokens give the explicit output allowances. Before each request the real model template, tokenizer and live context must accommodate the allowance. The runner compares actual prompt tokens, private commits, validation input, ordered search inputs and any delivered answer in memory. A different model answer cannot establish the required activation. These requests never replace a cohort member.

The case arms a separate watchdog process over an inherited socket before dispatch. Only validation starts the timer. The 15-second worker guard disconnects the one-use client and the runner waits for worker, input and capacity release. A stalled case cannot disable the 20-second outer timer by blocking its runtime. The watchdog targets only its original direct parent on expiry. Normal shutdown stops and reaps the watchdog. A forced exit may leave the engine, listeners, scratch, or a partial receipt. The host must reconcile all effects and retain the original evidence before any authorized repair. Intervention alone is BLOCKED. Preserve any independently established failure.

For B the observer brackets the start, request and interruption with its own monotonic samples. Retain the entire bracket and two resolution ticks of uncertainty. Require completed transitions before the deadline and a later measured block beginning at or after it with further live input. The same cursor must exit by interruption before a normal return. Wrapper timestamps alone are insufficient.

For C, 80 live empty brackets and each real block carry both production and independent thread CPU intervals. Compare both clock arguments, matching thread identity, nesting, ordered dispatches, actual charges, running totals and verdicts. For each clock pair subtract the full observed range of blank costs and widen by four resolution ticks for the two differences. Use the outside envelope across pairs and sum by search. These clocks share a source. If independent host evidence shows additional error or cannot justify the observed overhead range, block attribution. Do not reuse the scratch measurements. A successful run would demonstrate only these specific inputs and tightened limits.

The six timing controls operate on separate copies of the numeric receipt. Two change acceptance, one changes the C clock to monotonic, two move the B intervals independently and one removes B progress alone. Missing progress must block. All other mutations must fail under their own named predicate.
