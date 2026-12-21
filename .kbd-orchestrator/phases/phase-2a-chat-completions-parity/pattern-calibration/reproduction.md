# Scratch measurement record

This is the record of the completed exception. It grants no permission to repeat the run. The reference Mac used Rust 1.100.1 on aarch64-apple-darwin, two build jobs and a fresh isolated target. The [scratch lock](dependencies.lock.txt) is unrelated to the project lock. The [hash list](inputs.sha256) uses scratch paths and includes the binary identity for provenance. No executable is distributed.

The private source was extracted from the [published jsonschema archive](https://static.crates.io/crates/jsonschema/jsonschema-0.67.0.crate) with verified SHA-256 061b5844292e0a0d04dd380535a212efb4bf30a8fc1bb08bbef2a91f2dd880fd. The only manifest addition inside that copy was the following clock dependency.

```toml
[dependencies.nix]
version = "=0.32.0"
features = ["time"]
default-features = false
```

## Scratch Cargo.toml

```toml
[package]
name = "p2a-fixture-calibration"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
jsonschema = { path = "jsonschema-0.67.0", version = "=0.67.0", default-features = false }
serde_json = { version = "=1.0.157", features = ["preserve_order", "float_roundtrip"] }

[profile.release]
opt-level = 3
debug = false
```

## Source and build record

Dependencies were fetched for aarch64-apple-darwin before offline compilation. The two wrappers in validator.rs surround the original dispatch. No comparison result changes.

```bash
cat > src/main.rs <<'RS'
use jsonschema::calibration::{cpu, observe, resolution, start, stop};
use serde_json::{Map, Value, json};
use std::error::Error;
use std::hint::black_box;
use std::time::Instant;

type Outcome = Result<(), Box<dyn Error>>;

fn measure(name: &str, schema: Value, value: Value) -> Outcome {
    let validator = jsonschema::validator_for(&schema)?;
    for sample in 0..=5 {
        if sample > 0 {
            start();
        }
        let before = cpu()?;
        let wall = Instant::now();
        let valid = validator.is_valid(black_box(&value));
        let elapsed = wall.elapsed().as_nanos();
        let total_cpu = cpu()? - before;
        if !valid || total_cpu < 0 {
            return Err("invalid sample or clock".into());
        }
        let stats = stop().unwrap_or_default();
        if stats.invalid {
            return Err("thread clock error".into());
        }
        println!("{name},{sample},{elapsed},{total_cpu},{},{},{},{}",
                 stats.count, stats.max_wall_ns, stats.wall_ns, stats.cpu_ns);
    }
    Ok(())
}

fn main() -> Outcome {
    eprintln!("thread_cpu_resolution_ns={}", resolution()?);
    println!("case,sample,validation_wall_ns,validation_cpu_ns,matches,max_match_wall_ns,sum_match_wall_ns,sum_match_cpu_ns");
    for round in 1..=5 {
        start();
        for i in 0..65536 {
            black_box(observe(|| black_box(i)));
        }
        let s = stop().ok_or("missing timing control")?;
        if s.invalid { return Err("clock error".into()); }
        println!("empty,{round},0,0,{},{},{},{}", s.count, s.max_wall_ns, s.wall_ns, s.cpu_ns);
    }
    measure("baseline",json!({"type":"string","enum":["orchard"],"pattern":"^orchard$"}),json!("orchard"))?;
    for length in [4096,16384,32768,65536,131072] {
        measure(&format!("single-{length}"),
                json!({"type":"string","pattern":"^[a-z]+$","minLength":length,"maxLength":length}),
                Value::String("a".repeat(length)))?;
    }
    for (keys, count, original) in [(512,64,true),(512,64,false),(512,256,false),(512,512,false),(1024,512,false)] {
        let mut patterns = Map::new();
        for i in 0..count {
            let pattern = if original { format!("^p{i:02}") } else { format!("^p[0-9][0-9]{i:03}$") };
            patterns.insert(pattern, json!({"type":"integer"}));
        }
        let mut object = Map::new();
        for i in 0..keys {
            object.insert(format!("p{i:05}"), json!(0));
        }
        let name = if original { "prefix" } else { "digits" };
        measure(&format!("{name}-{keys}-{count}"),
                json!({"type":"object","minProperties":keys,"maxProperties":keys,"patternProperties":patterns}),
                Value::Object(object))?;
    }
    Ok(())
}
RS
cat > jsonschema-0.67.0/src/calibration.rs <<'RS'
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use std::cell::Cell;
use std::time::Instant;

#[derive(Default, Clone, Copy)]
pub struct Sample {
    pub count: u64,
    pub cpu_ns: i64,
    pub max_wall_ns: u128,
    pub wall_ns: u128,
    pub invalid: bool,
}

thread_local! {
    static ACTIVE: Cell<Option<Sample>> = const { Cell::new(None) };
}

pub fn cpu() -> nix::Result<i64> {
    ClockId::CLOCK_THREAD_CPUTIME_ID.now().map(|t| t.num_nanoseconds())
}

pub fn resolution() -> nix::Result<i64> {
    ClockId::CLOCK_THREAD_CPUTIME_ID.res().map(|t| t.num_nanoseconds())
}

pub fn start() {
    ACTIVE.set(Some(Sample::default()));
}

pub fn stop() -> Option<Sample> {
    ACTIVE.take()
}

#[inline]
pub fn observe<T>(call: impl FnOnce() -> T) -> T {
    let Some(mut sample) = ACTIVE.get() else { return call() };
    let before = cpu();
    let wall = Instant::now();
    let actual = call();
    let elapsed = wall.elapsed().as_nanos();
    let after = cpu();
    match (before, after) {
        (Ok(a), Ok(b)) if b >= a => sample.cpu_ns += b - a,
        _ => sample.invalid = true,
    }
    sample.count += 1;
    sample.max_wall_ns = sample.max_wall_ns.max(elapsed);
    sample.wall_ns += elapsed;
    ACTIVE.set(Some(sample));
    actual
}
RS
printf '\npub mod calibration;\n' >> jsonschema-0.67.0/src/lib.rs
sed -i '' 's/match regex\.is_match(subject) {/match crate::calibration::observe(|| regex.is_match(subject)) {/' jsonschema-0.67.0/src/validator.rs
rg -n 'calibration::observe' jsonschema-0.67.0/src/validator.rs
timeout -k 5 300 cargo build --locked --offline --release -p p2a-fixture-calibration >build.log 2>&1 || { tail -24 build.log; exit 1; }; tail -4 build.log
```

## Invocation record

The shell used `set -eo pipefail`. The sleep belongs only to the external resident memory monitor.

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
