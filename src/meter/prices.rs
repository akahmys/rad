//! Freehand's built-in prices (`PRICING` in `runtime/agent.py`, 67a9683), in US dollars per
//! million tokens: input, cached input, cache write, output. A request with more input
//! tokens than its threshold is billed entirely at its long rates. Written from Freehand's
//! source by a script, not by hand; prices change, and a session's settings override them.

/// The threshold above which a request is billed at its long rates, when Freehand's entry
/// names none.
pub(crate) const LONG_CONTEXT_ABOVE: u64 = 272_000;

/// One model's prices, per million tokens.
pub(crate) struct Price {
    /// The model's own name, without a gateway's prefix.
    pub(crate) model: &'static str,
    /// Input, cached input, cache write, output.
    pub(crate) rates: [f64; 4],
    /// The same, for a request past the threshold.
    pub(crate) long: Option<[f64; 4]>,
    /// The threshold, input tokens.
    pub(crate) long_above: u64,
}

/// The table, in Freehand's order.
pub(crate) const PRICES: &[Price] = &[
    tiered(
        "gpt-6.2-astra",
        [8.0, 0.40, 10.0, 40.0],
        [16.0, 0.80, 20.0, 60.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6.2-sol",
        [2.0, 0.10, 2.50, 10.0],
        [4.0, 0.20, 5.0, 15.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6.1-sol",
        [2.0, 0.10, 2.50, 10.0],
        [4.0, 0.20, 5.0, 15.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6.1-terra",
        [1.0, 0.05, 1.25, 5.0],
        [2.0, 0.10, 2.50, 7.50],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6-astra",
        [10.0, 1.0, 12.50, 50.0],
        [20.0, 2.0, 25.0, 75.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6-sol",
        [2.0, 0.20, 2.50, 10.0],
        [4.0, 0.40, 5.0, 15.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-6-luna",
        [0.10, 0.01, 0.125, 0.50],
        [0.20, 0.02, 0.25, 0.75],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-5.6-sol",
        [4.0, 0.40, 5.0, 20.0],
        [8.0, 0.80, 10.0, 30.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-5.6-terra",
        [2.0, 0.20, 2.50, 12.0],
        [4.0, 0.40, 5.0, 18.0],
        LONG_CONTEXT_ABOVE,
    ),
    tiered(
        "gpt-5.6-luna",
        [0.20, 0.02, 0.25, 1.20],
        [0.40, 0.04, 0.50, 1.80],
        LONG_CONTEXT_ABOVE,
    ),
    flat("claude-fable-5-2", [8.0, 0.20, 10.0, 40.0]),
    flat("claude-fable-5-1", [10.0, 0.25, 12.50, 50.0]),
    flat("claude-fable-5", [10.0, 1.0, 12.50, 50.0]),
    flat("claude-opus-5-5", [4.0, 0.20, 5.0, 20.0]),
    flat("claude-opus-5", [5.0, 0.50, 6.25, 25.0]),
    flat("claude-opus-4-8", [5.0, 0.50, 6.25, 25.0]),
    flat("claude-opus-4-7", [5.0, 0.50, 6.25, 25.0]),
    flat("claude-opus-4-6", [5.0, 0.50, 6.25, 25.0]),
    flat("claude-sonnet-4-6", [3.0, 0.30, 3.75, 15.0]),
    flat("claude-sonnet-5-5", [2.0, 0.20, 2.50, 10.0]),
    flat("claude-sonnet-5", [2.0, 0.20, 2.50, 10.0]),
    tiered(
        "claude-haiku-5-5",
        [0.10, 0.01, 0.125, 0.50],
        [0.50, 0.05, 0.625, 2.50],
        100_000,
    ),
    flat("claude-haiku-4-5", [1.0, 0.10, 1.25, 5.0]),
    flat("claude-sonnet-4-5", [3.0, 0.30, 3.75, 15.0]),
    flat("claude-opus-4-5", [5.0, 0.50, 6.25, 25.0]),
    flat("gemini-4-neon", [3.00, 0.15, 3.00, 15.00]),
    flat("gemini-4-hydrogen", [1.50, 0.075, 1.50, 7.50]),
    flat("gemini-4-carbon", [2.00, 0.10, 2.00, 10.00]),
    flat("gemini-4-argon", [2.00, 0.10, 2.00, 10.00]),
    tiered(
        "gemini-2.5-pro",
        [1.25, 0.125, 1.25, 10.0],
        [2.50, 0.25, 2.50, 15.0],
        200_000,
    ),
    flat("gemini-2.5-flash", [0.30, 0.03, 0.30, 2.50]),
    flat("gemini-2.5-flash-lite", [0.10, 0.01, 0.10, 0.40]),
    flat("deepseek-v4-pro", [0.66, 0.022, 0.66, 1.98]),
    flat("deepseek-v4.1-flash", [0.15, 0.003, 0.15, 0.60]),
    flat("deepseek-v4-flash", [0.15, 0.003, 0.15, 0.60]),
    flat("deepseek-chat", [0.28, 0.028, 0.28, 0.42]),
    flat("deepseek-reasoner", [0.28, 0.028, 0.28, 0.42]),
    flat("kimi-k3.1-pro", [2.00, 0.20, 2.00, 10.00]),
    flat("kimi-k3", [2.00, 0.20, 3.00, 10.00]),
    flat("kimi-k2.7-code", [0.60, 0.10, 0.60, 3.50]),
    flat("kimi-k2.6", [0.60, 0.10, 0.60, 3.00]),
    flat("qwen3.8-max", [2.00, 0.25, 2.50, 6.00]),
    flat("qwen3.8-flash", [0.15, 0.016, 0.20, 0.47]),
    flat("glm-5.3", [1.40, 0.26, 1.40, 4.40]),
    flat("glm-5", [1.00, 0.20, 1.00, 3.20]),
    flat("glm-4.7", [0.60, 0.11, 0.60, 2.20]),
    tiered(
        "minimax-m3",
        [0.30, 0.06, 0.30, 1.20],
        [0.60, 0.12, 0.60, 2.40],
        512_000,
    ),
    flat("minimax-m3.1-flash", [0.15, 0.015, 0.15, 0.60]),
    flat("mistral-large-4", [0.70, 0.07, 0.70, 2.10]),
    flat("gpt-oss-120b", [0.15, 0.075, 0.15, 0.60]),
    tiered(
        "grok-4.7",
        [2.00, 0.50, 2.00, 6.00],
        [4.00, 1.00, 4.00, 12.00],
        200_000,
    ),
    flat("grok-4", [3.00, 0.75, 3.00, 15.00]),
];

/// A model billed at one set of rates.
const fn flat(model: &'static str, rates: [f64; 4]) -> Price {
    Price {
        model,
        rates,
        long: None,
        long_above: LONG_CONTEXT_ABOVE,
    }
}

/// A model billed at its long rates past `long_above` input tokens.
const fn tiered(model: &'static str, rates: [f64; 4], long: [f64; 4], long_above: u64) -> Price {
    Price {
        model,
        rates,
        long: Some(long),
        long_above,
    }
}
