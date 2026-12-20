# Performance

Open this card when working on a hot path or in a performance-sensitive crate. Its rules extend the rule card in `SKILL.md`: the same scope tags apply, and `rules/<id>.md` (relative to the skill folder) holds each rule's upstream text.

- `hot-futures` For async functions on a hot path, track the future's size with a `size_of_val` test and shrink it: smaller arguments and locals held across `.await`, setup done outside the `async` block, or an `impl Future` return. _Large futures cost stack and memcpy on every spawn._
- `throughput` Design for throughput: batch APIs, partitioned work, sleep when idle; no hot spinning, per-item work when batching is possible, or per-item work stealing; share state only when it is cheaper than recomputing. _Items per CPU cycle is the metric that scales._
- `hot-paths` In performance-relevant crates, find hot paths early, benchmark them (criterion or divan), and profile CPU and allocations regularly. _You can't optimize what you don't measure._
- `reuse-allocations` Let callers reuse buffers (`get_in(id, &mut value)`, `.clear()`), and reuse them internally; offer allocating convenience APIs only beside those. _Allocation in hot loops is invisible until profiled._
- `cache-friendly-types` In hot types, avoid nested `Arc` indirection and lift hot fields next to where they are read; store frequently created, immutable internal sequences as `Box<[T]>`, `Box<str>` or `Arc<str>` instead of `Vec`/`String`. _Each indirection is a sequential memory round trip._
- `mimalloc` `[app]` Set `mimalloc` as the application's global allocator. _Measurable speedups on allocation-heavy paths._
- `target-cpu` `[app]` Compile server applications for the highest `target-cpu` the deployment guarantees (for example `x86-64-v3` in `.cargo/config.toml`). _The generic baseline leaves vector instructions unused._
