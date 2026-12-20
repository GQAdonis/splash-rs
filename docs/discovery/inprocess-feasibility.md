# In-process feasibility: linking the engine as a library (Decision D8, Phase 8)

OpenSpec change `p0-verification-and-d8`, task 1.3. Status: **implemented** (document written; not reviewed). Written 2026-12-19.

Source: `vendor/splash` at commit `4e1b206cf26bef6f6b897a04bb91c05f39651b55`. Paths are relative to `vendor/splash` unless they start with `docs/` or `/`.

The question: can RustySplash link the engine into a host process through a C ABI (`splash-engine-sys`), instead of driving it as a child process? The hard rule is that nothing under `vendor/splash` is modified, and new code is Rust only.

## Marks

- **read**: read in the pinned source. File and line follow.
- **measured**: observed today on an existing build artifact, with the command. Nothing was built and no engine was run. `vendor/splash` has no `build/` directory. The archive inspected is `/Volumes/T7/Projects/references/splash/build/engine/libsplash.a`, built 2026-12-19 from the same commit (`docs/discovery/evidence/2026-12-19-engine-build/README.md`).
- **unverified**: not confirmed. The reason is given.

Not read in full: `runtime/engine/Engine.cpp`, `runtime/engine/RuntimeResources.mm`, `runtime/metal/MetalBackend.mm`, `runtime/model/Runtime.cpp`. Statements about process-wide state rest on pattern searches of `runtime/`, not on reading every file.

## 1. What the build produces

- `ENGINE_LIBRARY := $(ENGINE_BUILD)/libsplash.a`. It is a static archive made with `ar rcs` from `ENGINE_OBJECTS`. **read** [`Makefile` L210, L378-381, L437-440]
- The Makefile variable named `LIB` is not this archive. `LIB` is `build/splash.metallib`, the compiled Metal kernels. **read** [`Makefile` L69, L202-203]
- `main.o` is not in the archive. It is compiled apart from `runtime/main.mm` and linked with the archive into `build/splash`. **read** [`Makefile` L247, L432-435, L442-445]. The archive holds 118 objects and none is named `main`. **measured** [`ar -t libsplash.a`]
- Objects are C++20 and Objective-C++ with ARC: `-std=c++20 -O3 -Wall -Wextra -Werror -Iruntime`, plus `-fobjc-arc` for `.mm`. No visibility flag is set. **read** [`Makefile` L66-68]
- The link needs Foundation, Metal, IOKit and IOSurface. **read** [`Makefile` L211-212]
- There is no dynamic library target. A search of the Makefile for `dylib` and `-shared` finds nothing. **read**
- The build runs Python tools (`dev/tools/build_config.py`, `dev/tools/build_identity.py`) and generates `BuildIdentity.hpp`, which `main.mm` requires (`SPLASH_BUILD_ID`). **read** [`Makefile` L216, L231-235; `runtime/main.mm` L38, L229]. This is upstream's build and is not ours to change.

## 2. What the archive exposes

- No C entry point. `git grep 'extern "C"'` over `runtime/` returns nothing. No export macro or visibility attribute was found. **read**
- The archive defines 6570 distinct external symbols. 6544 are C++ mangled names. Of the other 26, 24 are Objective-C block helpers and descriptors, one is `___clang_call_terminate`, and one is the data table `_kQuantFormats`. There is no C-callable function. **measured** [`nm -gU libsplash.a`, third column, sorted unique]
- There is no public header set. The headers under `runtime/metal/abi/` are the layout contract between the C++ and the Metal kernels, not a host API. **read** [file list; `runtime/metal/abi/ExecutionGeometry.h`]
- No Swift bridging header or module map exists. The macOS app under `app/` starts the engine as a child process too (`app/Sources/Splash/ChildProcess.swift`, `Runtime.swift`; file names only). **read** for the file list; the app's code was not read

## 3. Entry points besides the serve-native loop

The process has five commands: `device-check`, `model-check`, `vision-check`, `families`, `serve-native`. **read** [`runtime/main.mm` L535-555]

Serving is `serveNative` in `main.mm`. It sits in an anonymous namespace with its helpers: `MemoryPressureMonitor`, `IdleSleepAssertion`, `bootstrapConfig`, `closePersistentCache`, `refuseStart`, and the start retry loop. None of these is in the archive, so none can be linked. **read** [`runtime/main.mm` L42-43, L223-266, L277-322, L328-426]

Inside the archive there are C++ seams a host could reach:

| Seam | What it is | Mark |
|---|---|---|
| `engine::ServingRuntime::start(config, output, loopMaxTick)` | Builds, warms and audits the runtime. Takes a `ByteSink` callback for output frames, not a file descriptor | **read** [`runtime/engine/Bootstrap.hpp` L139-146, L182, L188] |
| `engine::NativeRuntime::receive(bytes)`, `tick()`, `runControl()`, `flushRestorePoints()` | Takes protocol frames as bytes and advances the engine. Upstream's own tests drive it this way with no pipe | **read** [`runtime/engine/NativeRuntime.hpp` L72-83; `dev/tests/engine/native_loop_wire_test.cpp` L51-61; `dev/native.mk` L469-480] |
| `engine::FdTransport(inputFd, outputFd)` | The pipe transport. It takes any two descriptors, not only stdin and stdout | **read** [`runtime/engine/FdTransport.hpp` L44] |

So an in-process engine does not need new engine logic. It needs these seams exported. They are internal C++ classes that take `std::function`, `std::span`, `std::filesystem::path` and `std::unique_ptr`, and report failure by C++ exception (`RuntimeBootstrapError`, `UsageError`, `ModelRootError`, `MetalBackendError`). Rust cannot call them. They carry no version and no stability promise; `Protocol.hpp` changed shape six days before the pin (`docs/discovery/engine-protocol.md` section 12).

A route with no change to `vendor/splash` exists on paper: a C++ and Objective-C++ shim kept outside `vendor/`, compiled with `-Iruntime` against the internal headers, that repeats about 100 lines of `serveNative` and wraps the seams in `extern "C"`. It breaks the Rust-only rule for new code. It copies start logic that upstream changes without notice. It depends on a generated header from upstream's build. It does not solve Sections 4 to 6.

## 4. Failure and exit handling

- The engine's failure policy is to end the process. "An exception is reported once as an EngineUnhealthy ErrorEvent [...], the connection closes and the process exits." **read** [`runtime/engine/NativeRuntime.hpp` L48-56]
- When the Metal backend is unhealthy, `serveNative` calls `_exit` without teardown, because "A command the backend gave up on may never complete; teardown would wait for it. The OS and the driver reclaim everything, as after SIGKILL." **read** [`runtime/main.mm` L400-413]
- In a host process that leaves two choices after such a fault: run the destructors and possibly never return, or abandon a live Metal device, its threads and its memory inside the host. Neither is defined by the source. An upstream change is needed to give a third.
- No `exit`, `_exit`, `abort` or `std::terminate` call was found in `runtime/` outside `main.mm`. **read** [`git grep`]. A compiler-made `___clang_call_terminate` is in the archive, so an exception that escapes a `noexcept` function still ends the host. **measured**
- The server's supervision assumes it can kill the engine: SIGTERM, SIGKILL after 15 seconds, and a status probe every 10 seconds because a stuck loop cannot report itself. **read** [`docs/discovery/engine-protocol.md` sections 6 and 10]. A host cannot kill a thread. A stuck engine in-process is a stuck host.

## 5. Process-wide state and signals

| State | Where | Effect in a host process | Mark |
|---|---|---|---|
| `gStoppingTransport`, `gStoppingParent`; handlers for SIGTERM, SIGINT, SIGHUP; SIGPIPE ignored | `runtime/engine/FdTransport.cpp` L445-480 (`StopSignals`) | Would take the host's signal handling. Avoidable: `StopSignals` is a separate class built only in `serveNative` (`main.mm` L332). One transport per process can be registered | **read** |
| SIGXFSZ set to ignored, process-wide, if it was at its default | `runtime/model/SlotFile.cpp` L598-605 | Changes the host's signal disposition when a slot file is opened. The source says so: "The change is process-wide". Not avoidable from outside | **read** |
| Log lines written straight to file descriptor 2 under a function-static mutex | `runtime/StderrLine.hpp` L19-36 | Engine log lines land on the host's stderr. There is no sink to redirect them | **read** |
| Memory telemetry from the whole task (`task_info(mach_task_self(), TASK_VM_INFO)`) | `runtime/engine/MemoryGovernor.cpp` L96-99 | The host's own memory is counted in the engine's footprint figure. The header says that figure is "acted on by no rule" (`MemoryGovernor.hpp` L57-58) | **read** |
| Memory plan from the machine's physical memory and Metal's recommended working set | `runtime/engine/MemoryPlan.hpp` L242-264 | The engine budgets as the owner of the Mac. How the governor treats memory the host allocates beside it is **unverified** (governor not read in full) | **read** for the inputs |
| `HOME` read for the cache root; executable path read for the metallib | `runtime/main.mm` L197-221, L225-226 | Both are in `main.mm`, not in the archive. The config takes the paths as fields | **read** |
| `SPLASH_ENGINE_STOPPED_BY_PARENT` and `getppid` | `runtime/engine/FdTransport.cpp` L452, L465-466 | Only inside `StopSignals` | **read** |

Two engines in one process: the only blocker found by search is the single `gStoppingTransport` pointer, which is avoidable. Other file-scope state found is small (two "reported once" flags and an id counter in `SlotFile.cpp` L154, L211, L220; a mutex in `GgufPreparation.cpp` L974; two `thread_local` buffers). **read** by pattern search. That nothing else is process-wide is **unverified**; could not confirm without reading the four large files named above. The plan already says two engines on one Mac collide on memory (plan Section D8).

## 6. Objective-C++, Metal ownership and threads

- `main` wraps everything in one `@autoreleasepool`. **read** [`runtime/main.mm` L536]. A host thread that runs the loop needs its own pool. Rust has none without calling the Objective-C runtime.
- The Metal device, queues and libraries are owned inside `metal::MetalBackend`, built by `RuntimeResources`. **read** [`runtime/engine/RuntimeResources.mm` L726; `runtime/metal/MetalBackend.hpp` L409]. Sharing a device with a host that also uses Metal is not offered by the config. **unverified** beyond the constructor signature.
- Threading rule of the backend: "One thread submits, allocates, names tables' reach and looks up pipelines"; only `checkHealth`, `healthy`, `unhealthyReason`, `memoryStats` and `commandInFlight` may be called from any thread. **read** [`runtime/metal/MetalBackend.hpp` L400-402]. The engine loop is single-owner: `FdTransport::run` blocks its caller and hands input, control and ticks to the loop in turn. **read** [`runtime/engine/FdTransport.hpp` L25-34]
- The engine starts its own threads and queues: the transport's reader thread, a backend thread, a slot-file worker, SSD reader threads, a probation thread, and dispatch queues for the Neural Engine and residency. It raises QoS on its own threads only. **read** [`FdTransport.cpp` L267; `MetalBackend.mm` L990, L1056; `SlotFile.hpp` L629; `SsdReaders.cpp` L69, L203; `RuntimeResources.hpp` L447; `ane/Program.mm` L179; `metal/Residency.hpp` L142]
- No use of the main queue or a run loop was found (`dispatch_get_main_queue`, `dispatch_main`, `NSRunLoop`, `CFRunLoop`: no match in `runtime/`). **read** by search. So the engine does not need the host's main thread.
- The memory-pressure source and the idle-sleep assertion live in `main.mm`. A host would have to supply both. **read** [`runtime/main.mm` L44-145]

## 7. Metal libraries and the single binary

- `splash.metallib` is read from a path with `NSData dataWithContentsOfFile`. The path is a config field. **read** [`runtime/metal/MetalBackend.mm` L333-352; `runtime/engine/RuntimeResources.hpp` L114]
- `host-step.metallib` is looked for beside it by file name. **read** [`runtime/metal/MetalBackend.mm` L194-196; `runtime/metal/MetalBackend.hpp` L234-237]
- No entry takes the library as bytes in memory. So "a Rust application ships as a single binary with the engine inside it" (plan Phase 8) needs the two libraries written to disk at run time, or an upstream change.

## 8. What would have to change upstream

Each is a change under `vendor/splash` and so is upstream's or Travis's to approve, not ours to make.

1. A C header and `extern "C"` functions in the archive: create from a plain config struct, feed input bytes, tick or run, request stop, destroy, with an output callback and error codes in place of exceptions. The frame protocol can stay as the payload, which keeps the ABI to bytes in and bytes out.
2. The start logic of `serveNative` (config mapping, start retry window, memory-pressure source, idle-sleep hold, persistent-cache close) moved from `main.mm` into the archive.
3. A defined in-process ending for an unhealthy Metal backend, in place of `_exit`.
4. A log sink in place of writes to descriptor 2.
5. No process-wide signal change, or a switch for it (SIGXFSZ).
6. Metal libraries loadable from memory, or a documented resource directory.
7. A memory budget input that accounts for the host's own use.

Items 1 and 2 are the minimum for any binding. Items 3 to 5 are the minimum for a host that must survive an engine fault. Without them Tier 3 gives up more than crash isolation: it gives up the supervisor's only recovery tool, which is killing the engine.

## 9. The gate, as the plan states it

- Condition 1: "the engine's entry points can be exposed through a C ABI without changing files under `vendor/splash`, or Travis approves a specific, minimal upstream change" (plan lines 218-220). Not met by Rust-only code. Met on paper only by the shim of Section 3, which the Rust-only rule forbids.
- Condition 2: a named consumer, or a measured process-hop cost a user would notice. No consumer is named (plan line 1079). The hop cost is **unverified**: nothing was measured (`docs/discovery/engine-protocol.md` section 13 item 13; Phase 1, Rust engine client).

Phase 8 stays parked whatever is found here (change design). This document does not record the gate as met.

## 10. The uncomfortable thing

The finding below is a ruling on rules and upkeep, not on possibility. The engine already has clean in-process seams, upstream's tests use them, and the transport takes any descriptors. A shim outside `vendor/` of a few hundred lines of Objective-C++ would link today with no vendored file touched. Someone reading gate condition 1 literally could call it met. It is called not met here because the shim is non-Rust code tied to unversioned internal headers, and because the engine's answer to a GPU fault is to end the process, which no shim can change.

The other half is that the benefit side is empty. The process hop has not been measured and no consumer exists. The case for Tier 3 rests on nothing observed.

## Finding

**needs-upstream-change.**

Reasons:

1. The archive exposes no C-callable entry point (**read**: no `extern "C"` in `runtime/`; **measured**: no unmangled function among 6570 external symbols).
2. The serving start logic is in `main.mm`, outside the archive, in an anonymous namespace (**read**). Binding it means copying it or moving it; moving it is an upstream change.
3. The only route that changes no vendored file is a C++ and Objective-C++ shim against internal headers, which the Rust-only rule forbids and which would break on upstream refactors (**read**).
4. The engine ends the process on a Metal fault and changes one signal disposition process-wide (**read**). A host that must outlive an engine fault needs upstream changes 3 to 5 of Section 8.
5. Gate condition 2 is open: the hop cost is **unverified** and no consumer is named.
