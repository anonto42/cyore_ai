// What a brain answers for one request: the intent, its confidence, the slot values and the
// command (or why there is none). The GPT fills it (gpt.rs, `GptPredictor::to_prediction`), the
// metrics report scores it (metrics.rs), and the agent turns it into a proposal.
//
// (Until use-gpt-only this file also held the joint model's `Predictor`.)

use std::collections::BTreeMap;

use serde::Serialize;

pub const UNKNOWN: &str = "unknown";
pub const DEFAULT_THRESHOLD: f32 = 0.7;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Prediction {
    pub tokens: Vec<String>,
    /// Predicted tag per token.
    pub tags: Vec<String>,
    pub intent: String,
    /// Probability of `intent`, in [0, 1].
    pub confidence: f32,
    /// The three most likely intents with their probabilities.
    pub top: Vec<(String, f32)>,
    /// Slot values, copied verbatim from the request.
    pub slots: BTreeMap<String, String>,
    /// The command to suggest, or None (see `reason`).
    pub command: Option<String>,
    pub reason: Option<String>,
}
