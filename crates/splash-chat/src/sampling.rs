//! Sampling options: the served family's defaults under a request's values,
//! each checked against the range the engine accepts.
//!
//! Follows upstream's `Frontend._generation_options` and
//! `request_fields.SAMPLING_NUMBERS`.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use crate::error::ChatError;
use crate::family::SamplingDefaults;
use crate::request::SamplingOptions;

/// A nonzero temperature below this samples at it.
const MIN_SAMPLING_TEMPERATURE: f64 = 0.01;

/// The sampling parameters an engine request carries, as the frame holds them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSampling {
    /// Temperature: 0 for greedy, else at least 0.01 and at most 2.
    pub temperature: f32,
    /// Nucleus probability mass in (0, 1].
    pub top_p: f32,
    /// Candidate count; zero keeps every token.
    pub top_k: u32,
    /// Minimum relative probability in [0, 1].
    pub min_p: f32,
    /// Presence penalty in [-2, 2].
    pub presence_penalty: f32,
    /// Frequency penalty in [-2, 2].
    pub frequency_penalty: f32,
    /// Repetition penalty, finite and above zero.
    pub repetition_penalty: f32,
    /// The 64-bit seed, drawn at random where the request named none.
    pub seed: u64,
}

/// 64 random bits from the standard library's per-process hash keys. The crate
/// takes no random-number dependency; these seed sampling and mark quoted
/// tokens, neither of which is a secret an attacker gains from guessing.
pub(crate) fn random_u64() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// The request's sampling over `defaults`, or the first field out of range.
pub(crate) fn resolve(
    options: &SamplingOptions,
    defaults: SamplingDefaults,
) -> Result<ResolvedSampling, ChatError> {
    // The smallest positive float32: a nonzero top_p or repetition penalty
    // must not round to zero in the engine's float32.
    let min_subnormal = f64::from(f32::from_bits(1));
    let float32_max = f64::from(f32::MAX);
    let mut temperature = number(
        "temperature",
        options.temperature.unwrap_or(defaults.temperature),
        (0.0, 2.0),
        "a number in [0, 2]",
    )?;
    if temperature > 0.0 && temperature < MIN_SAMPLING_TEMPERATURE {
        temperature = MIN_SAMPLING_TEMPERATURE;
    }
    let top_p = number(
        "top_p",
        options.top_p.unwrap_or(defaults.top_p),
        (min_subnormal, 1.0),
        "a number in (0, 1]",
    )?;
    let presence_penalty = number(
        "presence_penalty",
        options.presence_penalty.unwrap_or(0.0),
        (-2.0, 2.0),
        "a number in [-2, 2]",
    )?;
    let frequency_penalty = number(
        "frequency_penalty",
        options.frequency_penalty.unwrap_or(0.0),
        (-2.0, 2.0),
        "a number in [-2, 2]",
    )?;
    let repetition_penalty = number(
        "repetition_penalty",
        options.repetition_penalty.unwrap_or(1.0),
        (min_subnormal, float32_max),
        "a positive number",
    )?;
    let min_p = number(
        "min_p",
        options.min_p.unwrap_or(0.0),
        (0.0, 1.0),
        "a number in [0, 1]",
    )?;
    Ok(ResolvedSampling {
        temperature: temperature as f32,
        top_p: top_p as f32,
        top_k: top_k(options.top_k, defaults.top_k)?,
        min_p: min_p as f32,
        presence_penalty: presence_penalty as f32,
        frequency_penalty: frequency_penalty as f32,
        repetition_penalty: repetition_penalty as f32,
        seed: seed(options.seed)?,
    })
}

/// `value` if it is finite and inside `range`, both ends included.
fn number(
    field: &'static str,
    value: f64,
    range: (f64, f64),
    requirement: &'static str,
) -> Result<f64, ChatError> {
    if value.is_finite() && (range.0..=range.1).contains(&value) {
        Ok(value)
    } else {
        Err(ChatError::InvalidField { field, requirement })
    }
}

/// A top_k of 0 or -1 keeps every token, which the frame says with 0; one past
/// the frame's u32 keeps every token too and is sent as its largest value.
fn top_k(requested: Option<i64>, default: u32) -> Result<u32, ChatError> {
    let Some(value) = requested else {
        return Ok(default);
    };
    if value < -1 {
        return Err(ChatError::InvalidField {
            field: "top_k",
            requirement: "0 or -1 (disabled) or a positive integer",
        });
    }
    Ok(u32::try_from(value.max(0)).unwrap_or(u32::MAX))
}

/// A missing seed or -1 is drawn at random; another negative one is taken as
/// its 64 bits.
fn seed(requested: Option<i128>) -> Result<u64, ChatError> {
    let modulus = 1_i128 << 64;
    match requested {
        None | Some(-1) => Ok(random_u64()),
        Some(value) if (-(1_i128 << 63)..modulus).contains(&value) => {
            // rem_euclid leaves a value in 0..2^64, which a u64 holds.
            Ok(u64::try_from(value.rem_euclid(modulus)).unwrap_or(u64::MAX))
        }
        Some(_) => Err(ChatError::InvalidField {
            field: "seed",
            requirement: "a 64-bit integer",
        }),
    }
}
