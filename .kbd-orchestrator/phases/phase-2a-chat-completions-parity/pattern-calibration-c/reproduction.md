# C-only scratch record

The one-time measurement used a new directory, the same Mac, Rust 1.100.1, two build jobs and a private target. No additional authority follows from this record. The [original manifest and two dispatch wrappers](../pattern-calibration/reproduction.md) and [scratch dependency lock](../pattern-calibration/dependencies.lock.txt) were reused unchanged. The first series' input hashes were checked before copying. Only the driver and observation module below replaced their counterparts in that private copy. See [input hashes](inputs.sha256) for the resulting identities, including the binary. Source and build outputs stayed outside the product.

## src/main.rs

```rust
use jsonschema::calibration::{cpu, observe, resolution, start, stop};
use serde_json::{Value, json};
use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

type Outcome = Result<(), Box<dyn Error>>;

fn record(items: u8, length: usize, sample: u8, outer: i64, wall: u128) -> Outcome {
    let rows = stop().unwrap_or_default();
    println!("{items},{length},{sample},0,{outer},{wall}");
    if outer < 0 { return Err("outer clock error".into()); }
    for (i, (delta, elapsed)) in rows.into_iter().enumerate() {
        println!("{items},{length},{sample},{},{delta},{elapsed}", i + 1);
        if delta < 0 { return Err("inner clock error".into()); }
    }
    Ok(())
}

fn main() -> Outcome {
    eprintln!("thread_cpu_resolution_ns={}", resolution()?);
    println!("items,length,sample,ordinal,cpu_ns,wall_ns");
    for round in 1..=5 {
        start();
        for i in 0..16 {
            black_box(observe(|| black_box(i)));
        }
        record(0, 0, round, 0, 0)?;
    }
    for (items, length) in [(6u8,4096usize),(8,4096),(6,8192),(8,8192)] {
        let schema = json!({"type":"array","minItems":items,"maxItems":items,
            "items":{"type":"string","pattern":"^[a-z]+$","minLength":length,"maxLength":length}});
        let value = Value::Array((0..items).map(|i|
            Value::String(char::from(b'a' + i).to_string().repeat(length))).collect());
        let validator = jsonschema::validator_for(&schema)?;
        for sample in 0..=5 {
            if sample > 0 { start(); }
            let before = cpu()?;
            let wall = Instant::now();
            let valid = validator.is_valid(black_box(&value));
            let elapsed = wall.elapsed().as_nanos();
            let outer = cpu()? - before;
            record(items, length, sample, outer, elapsed)?;
            if !valid { return Err("invalid array".into()); }
        }
    }
    Ok(())
}
```

## jsonschema-0.67.0/src/calibration.rs

```rust
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use std::cell::RefCell;
use std::time::Instant;

pub type Trace = Vec<(i64, u128)>;
thread_local! {
    static ACTIVE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

pub fn cpu() -> nix::Result<i64> {
    ClockId::CLOCK_THREAD_CPUTIME_ID.now().map(|t| t.num_nanoseconds())
}

pub fn resolution() -> nix::Result<i64> {
    ClockId::CLOCK_THREAD_CPUTIME_ID.res().map(|t| t.num_nanoseconds())
}

pub fn start() {
    ACTIVE.replace(Some(Vec::with_capacity(16)));
}

pub fn stop() -> Option<Trace> {
    ACTIVE.take()
}

#[inline]
pub fn observe<T>(call: impl FnOnce() -> T) -> T {
    ACTIVE.with_borrow_mut(|trace| {
        let Some(rows) = trace else { return call() };
        let before = cpu();
        let wall = Instant::now();
        let actual = call();
        let elapsed = wall.elapsed().as_nanos();
        let delta = match (before, cpu()) {
            (Ok(a), Ok(b)) if b >= a => b - a,
            _ => -1,
        };
        rows.push((delta, elapsed));
        actual
    })
}
```

## Build and observation commands

Both used a fresh shell with `set -eo pipefail`, `CARGO_TARGET_DIR="$PWD/target"`, `RUSTUP_TOOLCHAIN=1.100.1` and `CARGO_BUILD_JOBS=2`. The sleep applies solely to the external memory monitor.

```bash
timeout -k 5 300 cargo build --locked --offline --release -p p2a-fixture-calibration >build.log 2>&1 || { tail -20 build.log; exit 1; }
tail -3 build.log
```

```bash
test ! -e samples.csv
set -C
date -u > observation-date.txt
shasum -a 256 Cargo.lock Cargo.toml src/main.rs jsonschema-0.67.0/{Cargo.toml,src/{lib,validator,calibration}.rs} target/release/p2a-fixture-calibration > inputs.sha256
(
  ulimit -t 15
  exec timeout -k 1 20 /usr/bin/time -l /bin/bash -c 'echo "$$" > measure.pid; exec ./target/release/p2a-fixture-calibration'
) >samples.csv 2>resource.txt &
outer=$!
while kill -0 "$outer" 2>/dev/null; do
  if test -s measure.pid; then
    child=$(cat measure.pid)
    rss=$(ps -o rss= -p "$child" 2>/dev/null || true)
    if test -n "$rss" && test "$rss" -gt 524288; then
      kill -KILL "$child" 2>/dev/null || true
      echo "memory stop" >> resource.txt
      break
    fi
  fi
  sleep 0.02
done
rc=0; wait "$outer" || rc=$?
printf 'exit=%s\n' "$rc" >>resource.txt
wc -l samples.csv; head -6 resource.txt; tail -2 resource.txt; tail -3 samples.csv
exit "$rc"
```
