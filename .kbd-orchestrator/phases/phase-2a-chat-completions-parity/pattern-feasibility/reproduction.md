# Isolated feasibility record

Decision 639 authorized this single series. This record grants no repeat authority. All builds used Rust 1.100.1, two jobs, isolated directories on the reference Mac and a single writer. No distributed executable. The [input identities](inputs.sha256) include the actual binaries and the original profiles from 4e71a03. The [static lock](static.lock.txt) applies only to the static harness. The timing harness retains the [earlier scratch lock](../pattern-calibration/dependencies.lock.txt).

## Static setup

Extracted the checksum-matched LLGuidance 1.8.0 archive alongside the static directory. Copied the read-only tokenizer and profiles to tokenizer.json and profiles.json. Fetched the scratch graph for aarch64-apple-darwin before the offline release build. Initial harness compilation returned E0599 because validate and to_cgrammar belong to GrammarInit. Used GrammarInit::Serialized around the TopLevelGrammar as in the pinned source. The corrected build completed before observation. No fixtures had run.

```toml
[package]
name = "p2a-static"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
llguidance = { path = "../llguidance-1.8.0", version = "=1.8.0", default-features = false, features = ["lark", "referencing"] }
tokenizers = { version = "=1.0.0", default-features = false, features = ["bpe", "convert", "regex"] }
serde_json = { version = "=1.0.157", features = ["preserve_order", "float_roundtrip"] }
```

### static/src/main.rs

```rust
use llguidance::{Logger, api::{GrammarInit, TopLevelGrammar, ValidationResult}};
use serde_json::{Value, json};
use tokenizers::{DecodeOptions, EncodeOptions, Token};

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let tok = tokenizers::from_file("tokenizer.json")?;
    let profiles: Value = serde_json::from_slice(&std::fs::read("profiles.json")?)?;
    println!("case,bytes,tokens,roundtrip,allowance,reserve,context,within,grammar,compile");
    for (name, n, len) in [("A", 1, 4096), ("B", 1, 65536), ("C", 6, 4096)] {
        let answer = if n == 1 {
            json!("a".repeat(len))
        } else {
            Value::Array((0..n).map(|i| Value::String(char::from(b'a' + i).to_string().repeat(len))).collect())
        };
        let text = serde_json::to_string(&answer)?;
        let mut tokens: Vec<Token> = Vec::new();
        tok.encode_into(&text, &EncodeOptions::no_specials(), &mut tokens)?;
        let ids: Vec<u32> = tokens.iter().map(|t| t.id()).collect();
        let roundtrip = tok.decode(&ids, &DecodeOptions::default())? == text;
        let mut schema = profiles[name]["schema"].clone();
        let ws = r"[ \t\n\r]{0,64}";
        schema["x-guidance"] = json!({"lenient":true,"whitespace_pattern":ws});
        let grammar = format!("%llguidance {{}}\nstart: %json {}\nWS: /{ws}/\n", serde_json::to_string(&schema)?);
        let g = TopLevelGrammar::from_lark(grammar);
        let status = match GrammarInit::Serialized(g.clone()).validate(None, Default::default()) {
            ValidationResult::Valid => "valid",
            ValidationResult::Warnings(_) => "warning",
            ValidationResult::Error(_) => "error",
        };
        let compiled = if status == "valid" {
            match GrammarInit::Serialized(g).to_cgrammar(None, &mut Logger::new(0,0), Default::default(), vec![]) {
                Ok(_) => "ok",
                Err(_) => "error",
            }
        } else { "skipped" };
        let allowance = text.len() + 2048;
        let within = ids.len() <= allowance && allowance + 4096 <= 524288;
        println!("{name},{},{},{roundtrip},{allowance},4096,524288,{within},{status},{compiled}", text.len(), ids.len());
    }
    Ok(())
}
```

## Timing setup

Reused the verified [original manifest and jsonschema dispatch wrappers](../pattern-calibration/reproduction.md) in a separate scratch directory. Replaced only the driver and calibration module in this copy, enabling pthread and signal in addition to time on the scratch-only nix 0.32.0 edge. Copied the same profiles.json. Neither matcher nor workspace dependencies changed. Each B worker used a dedicated thread targeting the same process's matching thread. A fixed five-word binary record from the signal handler avoids allocation. The parent reaps each child, converts times to decimal and retains all outcomes.

### timing/src/main.rs

```rust
use jsonschema::calibration as meter;
use serde_json::{Value, json};
use std::hint::black_box;
use std::process::{Command, Output};

type ResultOf<T> = Result<T, Box<dyn std::error::Error>>;

fn child(mode: &str) -> ResultOf<()> {
    let profiles: Value = serde_json::from_slice(&std::fs::read("profiles.json")?)?;
    let validator = jsonschema::validator_for(&profiles[mode]["schema"])?;
    let a = json!("a".repeat(4096));
    let baseline = jsonschema::validator_for(&profiles["A"]["schema"])?;
    let input = if mode == "B" {
        json!("a".repeat(65536))
    } else {
        Value::Array((b'a'..=b'f').map(|c| Value::String(char::from(c).to_string().repeat(4096))).collect())
    };
    if !validator.is_valid(black_box(&input)) { return Err("warmup rejected".into()); }
    if mode == "B" {
        let observer = meter::arm_b()?;
        let _ = black_box(validator.is_valid(black_box(&input)));
        observer.join().map_err(|_| "observer failure")?;
        meter::finish_b()
    }
    meter::blanks()?;
    meter::begin_cpu(false);
    if !baseline.is_valid(black_box(&a)) || meter::count()!=1 { return Err("baseline missing".into()); }
    meter::begin_cpu(true);
    if !validator.is_valid(black_box(&input)) || meter::count()!=6 { return Err("array invalid".into()); }
    std::process::exit(43)
}

fn spawn(mode: &str) -> ResultOf<Output> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.arg(mode);
    Ok(cmd.output()?)
}
fn main() -> ResultOf<()> {
    if let Some(mode) = std::env::args().nth(1) { return child(&mode); }
    for round in 1..=5 {
        let obs = spawn("B")?;
        let code = obs.status.code().ok_or("unexpected interruption")?;
        if !matches!(code,40|41) || obs.stdout.len()!=40 || !obs.stderr.is_empty() {
            return Err(format!("invalid B outcome {code}").into());
        }
        let mut fields = Vec::new();
        for word in obs.stdout.chunks_exact(8) {
            fields.push(u64::from_ne_bytes(word.try_into()?).to_string());
        }
        println!("{round},B,{code},{}", fields.join(","));
        let cpu = spawn("C")?;
        let code = cpu.status.code().ok_or("unexpected CPU interruption")?;
        for line in std::str::from_utf8(&cpu.stdout)?.lines() {
            println!("{round},{line}");
        }
        println!("{round},end,{code}");
        if !matches!(code,42|43) || !cpu.stderr.is_empty() {
            return Err(format!("invalid CPU outcome {code}").into());
        }
    }
    Ok(())
}
```

### timing/jsonschema-0.67.0/src/calibration.rs

```rust
use nix::libc;
use nix::sys::{pthread, signal};
use nix::sys::time::TimeValLike;
use nix::time::ClockId;
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};

static PHASE: AtomicU64 = AtomicU64::new(0);
static ENTRY: AtomicU64 = AtomicU64::new(0);
static REQUEST: AtomicU64 = AtomicU64::new(0);
static RETURNED: AtomicU64 = AtomicU64::new(0);
static RES: AtomicU64 = AtomicU64::new(0);
static COST: AtomicU64 = AtomicU64::new(0);
static TOTAL: AtomicU64 = AtomicU64::new(0);
static COUNT: AtomicU64 = AtomicU64::new(0);

fn fatal() -> ! {
    // SAFETY: dedicated disposable process, no shared buffered output to flush.
    unsafe { libc::_exit(89) }
}
#[inline]
fn read_ns(id: libc::clockid_t) -> u64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: t is live writable storage. Only monotonic and thread CPU clocks are used.
    if unsafe { libc::clock_gettime(id, &mut t) } != 0 || t.tv_sec < 0 || t.tv_nsec < 0 {
        fatal();
    }
    (t.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(t.tv_nsec as u64)
}
#[inline]
fn wall() -> u64 { read_ns(libc::CLOCK_MONOTONIC) }

fn report_b(code: i32, delivery: u64) -> ! {
    let data = [RES.load(SeqCst), ENTRY.load(SeqCst), REQUEST.load(SeqCst),
                delivery, RETURNED.load(SeqCst)];
    let len = std::mem::size_of_val(&data);
    // SAFETY: one fixed-size stack array of initialized u64s. The child owns
    // stdout, exclusively a pipe to its parent. Only signal-safe calls here.
    unsafe {
        let written = libc::write(1, data.as_ptr().cast(), len);
        libc::_exit(if written == len as isize { code } else { 89 })
    }
}
extern "C" fn receive(_: libc::c_int) {
    let delivered = wall();
    report_b(40, delivered)
}
pub fn arm_b() -> Result<std::thread::JoinHandle<()>, Box<dyn std::error::Error>> {
    let r = ClockId::CLOCK_MONOTONIC.res()?.num_nanoseconds();
    if r <= 0 { return Err("invalid monotonic resolution".into()); }
    RES.store(r as u64, SeqCst);
    let action = signal::SigAction::new(signal::SigHandler::Handler(receive),
        signal::SaFlags::empty(), signal::SigSet::empty());
    // SAFETY: only this process installs the static handler. It timestamps,
    // copies lock-free atomic words, writes one record and exits without unwinding.
    unsafe { signal::sigaction(signal::Signal::SIGUSR1, &action)?; }
    let tid = pthread::pthread_self() as usize;
    let (ready, armed) = std::sync::mpsc::sync_channel(0);
    PHASE.store(1, SeqCst);
    let watcher = std::thread::spawn(move || {
        if ready.send(()).is_err() { fatal(); }
        loop {
            let t0 = ENTRY.load(SeqCst);
            if RETURNED.load(SeqCst) != 0 { return; }
            if t0 == 0 { std::hint::spin_loop(); continue; }
            let t = wall();
            if t < t0 { fatal(); }
            if t - t0 >= 10_000 + 2 * r as u64 {
                REQUEST.store(wall(), SeqCst);
                if pthread::pthread_kill(tid as pthread::Pthread, signal::Signal::SIGUSR1).is_err() {
                    fatal();
                }
                return;
            }
        }
    });
    armed.recv()?;
    Ok(watcher)
}
pub fn finish_b() -> ! {
    if RETURNED.load(SeqCst) == 0 { fatal(); }
    report_b(41, 0)
}

#[inline]
fn pair<T>(f: impl FnOnce() -> T) -> (T, u64, u64, u64) {
    let start = wall();
    let outer0 = read_ns(libc::CLOCK_THREAD_CPUTIME_ID);
    let inner0 = ClockId::CLOCK_THREAD_CPUTIME_ID.now();
    let result = f();
    let inner1 = ClockId::CLOCK_THREAD_CPUTIME_ID.now();
    let outer1 = read_ns(libc::CLOCK_THREAD_CPUTIME_ID);
    let end = wall();
    let (Ok(a), Ok(b)) = (inner0, inner1) else { fatal() };
    if b < a || outer1 < outer0 || end < start { fatal(); }
    (result, (b.num_nanoseconds()-a.num_nanoseconds()) as u64,
     outer1-outer0, end-start)
}
pub fn blanks() -> Result<(), Box<dyn std::error::Error>> {
    let r = ClockId::CLOCK_THREAD_CPUTIME_ID.res()?.num_nanoseconds();
    let w = ClockId::CLOCK_MONOTONIC.res()?.num_nanoseconds();
    if r <= 0 || w <= 0 { return Err("invalid resolution".into()); }
    println!("clock,{r},{w}");
    let mut means = [0u64;5];
    for (group, mean) in means.iter_mut().enumerate() {
        let mut rows = Vec::with_capacity(16);
        for i in 0..16 {
            let (_,inner,outer,elapsed) = pair(|| black_box(i));
            rows.push((inner,outer,elapsed));
        }
        *mean = (rows.iter().map(|x|x.0).sum::<u64>()+8)/16;
        for (inner,outer,elapsed) in rows {
            println!("blank,{group},{inner},{outer},{elapsed}");
        }
    }
    means.sort_unstable();
    COST.store(means[2], SeqCst);
    Ok(())
}
pub fn begin_cpu(array: bool) {
    TOTAL.store(0, SeqCst);
    COUNT.store(0, SeqCst);
    PHASE.store(if array { 3 } else { 2 }, SeqCst);
}
pub fn count() -> u64 { COUNT.load(SeqCst) }

#[inline]
pub fn observe<T>(call: impl FnOnce() -> T) -> T {
    let mode = PHASE.load(SeqCst);
    if mode == 0 { return call(); }
    if mode == 1 {
        ENTRY.store(wall(), SeqCst);
        let actual = call();
        RETURNED.store(wall(), SeqCst);
        return actual;
    }
    let (actual,inner,outer,elapsed) = pair(call);
    let charge = inner.saturating_sub(COST.load(SeqCst));
    let total = TOTAL.fetch_add(charge, SeqCst) + charge;
    let i = COUNT.fetch_add(1, SeqCst)+1;
    let label = if mode == 2 { "A" } else { "C" };
    println!("{label},{i},{inner},{outer},{elapsed},{charge},{total}");
    if mode == 3 && total > 3000 { std::process::exit(42); }
    actual
}
```

## Commands

Each release build used cargo build --locked --offline --release in its own directory with a 480 s maximum. The corrected static build used the remaining allowance capped at 240 s. The invocation below ran in the common parent directory. The sleep is only in the external process memory monitor.

```bash
set -eo pipefail
test ! -e evidence/started.utc
set -C
date -u >evidence/started.utc
shasum -a 256 ll.crate static/{Cargo.lock,Cargo.toml,tokenizer.json,profiles.json,src/main.rs,target/release/p2a-static} timing/{Cargo.lock,Cargo.toml,profiles.json,src/main.rs,jsonschema-0.67.0/{Cargo.toml,src/{lib,validator,calibration}.rs},target/release/p2a-fixture-calibration} >evidence/inputs.sha256
(
  ulimit -t 45
  exec timeout -k 1 90 /bin/bash -ec '
    cd static
    /usr/bin/time -l ./target/release/p2a-static >../evidence/static.csv 2>../evidence/static-resource.txt
    cd ../timing
    /usr/bin/time -l ./target/release/p2a-fixture-calibration >../evidence/observations.csv 2>../evidence/timing-resource.txt
  '
) &
root=$!
while kill -0 "$root" 2>/dev/null; do
  over=$(ps -axo pid=,ppid=,rss= | awk -v root="$root" '{parent[$1]=$2;mem[$1]=$3} END{for(p in mem){id=p;for(i=0;i<10 && id>0;i++){if(id==root){if(mem[p]>1048576)print p;break};id=parent[id]}}}')
  if test -n "$over"; then
    for p in $over; do kill -KILL "$p" 2>/dev/null || true; done
    echo "memory stop" >evidence/aborted
    break
  fi
  sleep 0.02
done
rc=0
wait "$root" || rc=$?
echo "$rc" >evidence/exit.txt
date -u >evidence/finished.utc
wc -l evidence/*.csv
head -3 evidence/static-resource.txt
if test -f evidence/timing-resource.txt; then head -3 evidence/timing-resource.txt; fi
exit "$rc"
```
