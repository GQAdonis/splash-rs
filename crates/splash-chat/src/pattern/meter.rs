//! All samples use the worker's real clocks. Only the table walk and final
//! acceptance lookup are inside a charged interval. An observer can independently
//! nest its thread-CPU reads around the same interval, including on empty samples.

use nix::sys::time::TimeValLike;
use nix::time::ClockId;

use super::{Block, Event, Observer, PatternError};

const CPU: ClockId = ClockId::CLOCK_THREAD_CPUTIME_ID;
const WALL: ClockId = ClockId::CLOCK_MONOTONIC;

pub(super) fn wall() -> Result<u64, PatternError> {
    now(WALL)
}

fn now(clock: ClockId) -> Result<u64, PatternError> {
    let time = clock.now().map_err(|_| PatternError::Clock)?;
    u64::try_from(time.num_nanoseconds()).map_err(|_| PatternError::Clock)
}

fn resolution(clock: ClockId) -> Result<u64, PatternError> {
    let tick = clock.res().map_err(|_| PatternError::Clock)?;
    u64::try_from(tick.num_nanoseconds())
        .ok()
        .filter(|&value| value != 0)
        .ok_or(PatternError::Clock)
}

pub(super) fn emit(observer: Option<&dyn Observer>, event: Event) {
    if let Some(observer) = observer {
        observer.observe(event);
    }
}

pub(super) fn measure<T>(
    observer: Option<&dyn Observer>,
    block: Block,
    work: impl FnOnce() -> T,
) -> Result<(T, u64), PatternError> {
    let clock = CPU;
    emit(observer, Event::Enter { block, clock });
    let before_ns = now(clock)?;
    let result = work();
    let after_ns = now(clock)?;
    emit(observer, Event::Leave { block, clock, before_ns, after_ns });
    let delta = after_ns.checked_sub(before_ns).ok_or(PatternError::Clock)?;
    Ok((result, delta))
}

#[derive(Clone, Copy)]
pub(super) struct Calibration {
    pub overhead_ns: u64,
    pub guard_ns: u64,
}

impl Calibration {
    pub fn read(observer: Option<&dyn Observer>) -> Result<Self, PatternError> {
        let cpu_tick_ns = resolution(CPU)?;
        let wall_tick_ns = resolution(WALL)?;
        emit(observer, Event::Resolution { cpu_tick_ns, wall_tick_ns });

        // Preserve every sample via Enter/Leave. The median of the rounded
        // group means is a cost estimate only. It is never an error bound.
        const GROUP_SIZE: u64 = 16;
        let mut means = [0_u64; 5];
        let mut sample = 0;
        for mean in &mut means {
            let mut sum = 0_u64;
            for _ in 0..GROUP_SIZE {
                let (_, ns) = measure(observer, Block::Empty { sample }, || {
                    std::hint::black_box(sample)
                })?;
                sample += 1;
                sum = sum.checked_add(ns).ok_or(PatternError::Clock)?;
            }
            *mean = sum.checked_add(GROUP_SIZE / 2).ok_or(PatternError::Clock)? / GROUP_SIZE;
        }
        means.sort_unstable();
        Ok(Self {
            overhead_ns: means[2],
            guard_ns: wall_tick_ns.checked_mul(2).ok_or(PatternError::Clock)?,
        })
    }
}
