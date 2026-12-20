//! Model families: the sampling a family's publisher recommends and the texts
//! that open a turn in its chat format.
//!
//! Transcribed from upstream's `install/families.py` (`QWEN_SAMPLING`,
//! `FAMILIES`) and `server/chat_format.py` (`QWEN.turn_openings`). Phase 1
//! serves the Qwen4-35B-A3B family only, so the table holds that family alone.

/// The sampling a request gets for each of these fields it leaves out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SamplingDefaults {
    /// Temperature.
    pub temperature: f64,
    /// Nucleus probability mass.
    pub top_p: f64,
    /// How many of the likeliest tokens stay candidates; zero keeps all.
    pub top_k: u32,
}

/// What Qwen publishes with its models (`generation_config.json`), as upstream
/// records it: temperature 1.0, top_p 0.95, top_k 20, with thinking or without.
pub const QWEN_SAMPLING: SamplingDefaults = SamplingDefaults {
    temperature: 1.0,
    top_p: 0.95,
    top_k: 20,
};

/// The values that leave the logits unchanged. Upstream has no family-level
/// fallback: a request field missing from the served family's defaults takes
/// these (`request_fields.SAMPLING_NUMBERS` and `top_k` 0), so a family this
/// table does not name gets them for every field.
pub const NEUTRAL_SAMPLING: SamplingDefaults = SamplingDefaults {
    temperature: 1.0,
    top_p: 1.0,
    top_k: 0,
};

/// What the chat layer knows of one family.
pub(crate) struct FamilyProfile {
    /// The family's name, as `model.json` and the engine name it.
    pub(crate) name: &'static str,
    /// The family's published sampling.
    pub(crate) sampling: SamplingDefaults,
    /// The texts that open a turn other than the system's, where a prompt's
    /// head ends.
    pub(crate) turn_openings: &'static [&'static str],
}

const QWEN_TURN_OPENINGS: &[&str] = &[
    "<|im_start|>user",
    "<|im_start|>assistant",
    "<|im_start|>tool",
];

const FAMILIES: &[FamilyProfile] = &[FamilyProfile {
    name: "Qwen4-35B-A3B",
    sampling: QWEN_SAMPLING,
    turn_openings: QWEN_TURN_OPENINGS,
}];

/// The profile of the family called `name`, if the table holds it.
pub(crate) fn profile(name: &str) -> Option<&'static FamilyProfile> {
    FAMILIES.iter().find(|family| family.name == name)
}
