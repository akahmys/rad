//! The meter: each response's tokens counted and priced, and the status line the model
//! reads after each response. After Freehand's `account`, `status_line` and `base_model`
//! (`runtime/agent.py`, 67a9683).

use std::time::Instant;

use serde_json::Value;

mod prices;

use prices::PRICES;

/// Prices in US dollars per token: input, cached input, cache write, output, and the same
/// for a request past `long_above` input tokens.
#[derive(Debug, Clone, PartialEq)]
pub struct Pricing {
    /// Input, cached input, cache write, output.
    pub rates: [f64; 4],
    /// The rates past the threshold, if the model has them.
    pub long: Option<[f64; 4]>,
    /// The threshold, input tokens.
    pub long_above: u64,
}

/// What the meter is told, Freehand's `config.json` keys of the same names.
#[derive(Debug, Clone, PartialEq)]
pub struct MeterSettings {
    /// The model, whose prices are looked up without a gateway's prefix.
    pub model: String,
    /// Prices that override the table's.
    pub pricing_per_token: Option<Pricing>,
    /// The model's window, shown beside the context.
    pub context_window: Option<u64>,
    /// The cost at which a turn stops.
    pub max_cost_usd: Option<f64>,
    /// Whether the status line is added after each response.
    pub status_line: bool,
}

/// One response's tokens and cost, as the journal records them.
#[derive(Debug, Clone, PartialEq)]
pub struct Usage {
    /// Input tokens, the context sent.
    pub input: u64,
    /// Of those, read from the cache.
    pub cached: u64,
    /// Of those, written to the cache.
    pub cache_write: u64,
    /// Output tokens.
    pub output: u64,
    /// Of those, reasoning.
    pub reasoning: u64,
    /// Its cost, when the model's price is known or the service reported one.
    pub cost_usd: Option<f64>,
}

/// A session's totals.
#[derive(Debug, Clone)]
pub struct Meter {
    /// What the meter was told.
    pub settings: MeterSettings,
    input: u64,
    cached: u64,
    output: u64,
    cost_usd: f64,
    cost_known: bool,
    last_context: u64,
    started: Instant,
}

impl Meter {
    /// A meter with nothing counted, its clock started now.
    #[must_use]
    pub fn new(settings: MeterSettings) -> Self {
        Self {
            settings,
            input: 0,
            cached: 0,
            output: 0,
            cost_usd: 0.0,
            cost_known: true,
            last_context: 0,
            started: Instant::now(),
        }
    }

    /// Counts and prices `response`'s `usage`.
    pub fn account(&mut self, response: &Value) -> Usage {
        let usage = response.get("usage").unwrap_or(&Value::Null);
        let count = |path: &str| usage.pointer(path).and_then(Value::as_u64).unwrap_or(0);
        let mut used = Usage {
            input: count("/input_tokens"),
            cached: count("/input_tokens_details/cached_tokens"),
            cache_write: count("/input_tokens_details/cache_write_tokens"),
            output: count("/output_tokens"),
            reasoning: count("/output_tokens_details/reasoning_tokens"),
            cost_usd: None,
        };
        let pricing = self
            .settings
            .pricing_per_token
            .clone()
            .or_else(|| table(&self.settings.model));
        used.cost_usd = pricing
            .map(|p| cost(&p, &used))
            .or_else(|| usage.get("cost_usd").and_then(Value::as_f64));
        match used.cost_usd {
            Some(cost) => self.cost_usd = ((self.cost_usd + cost) * 1e6).round() / 1e6,
            None => self.cost_known = false,
        }
        self.input += used.input;
        self.cached += used.cached;
        self.output += used.output;
        self.last_context = used.input;
        used
    }

    /// Whether the cost has reached `max_cost_usd`.
    #[must_use]
    pub fn over_cap(&self) -> bool {
        self.settings
            .max_cost_usd
            .is_some_and(|cap| cap > 0.0 && self.cost_usd >= cap)
    }

    /// The status line after model call `turn`, in Freehand's words.
    #[must_use]
    pub fn status_line(&self, turn: u64) -> String {
        let cost = if self.cost_known {
            format!(" | ${:.2}", self.cost_usd)
        } else {
            String::new()
        };
        let window = self
            .settings
            .context_window
            .map_or_else(String::new, |w| format!(" / {}", grouped(w)));
        let minutes = self.started.elapsed().as_secs_f64() / 60.0;
        format!(
            "[harness] turn {turn} | context {}{window} tokens | total in {} (cached {}) out {}{cost} | {minutes:.1} min elapsed",
            grouped(self.last_context),
            grouped(self.input),
            grouped(self.cached),
            grouped(self.output),
        )
    }
}

/// The cost of `used` at `pricing`: the long rates when its input passes the threshold.
fn cost(pricing: &Pricing, used: &Usage) -> f64 {
    let rates = match pricing.long {
        Some(long) if used.input > pricing.long_above => long,
        Some(_) | None => pricing.rates,
    };
    let [input, cached, write, output] = rates;
    let plain = used
        .input
        .saturating_sub(used.cached)
        .saturating_sub(used.cache_write);
    float(plain) * input
        + float(used.cached) * cached
        + float(used.cache_write) * write
        + float(used.output) * output
}

/// The table's prices for `model`, per token.
fn table(model: &str) -> Option<Pricing> {
    let name = base_model(model);
    let per_token = |rates: [f64; 4]| rates.map(|r| r / 1e6);
    PRICES.iter().find(|p| p.model == name).map(|p| Pricing {
        rates: per_token(p.rates),
        long: p.long.map(per_token),
        long_above: p.long_above,
    })
}

/// The model's own name without a gateway's or provider's prefix, as Freehand finds it:
/// `gw-gpt-6-astra` is `gpt-6-astra`, `deepseek/deepseek-reasoner` is `deepseek-reasoner`.
#[must_use]
pub fn base_model(model: &str) -> String {
    let name = model.split('@').next().unwrap_or_default();
    let slug = name
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default();
    let low = slug.to_lowercase();
    if PRICES.iter().any(|p| p.model == low) {
        return low;
    }
    for family in [
        "claude-",
        "gemini-",
        "deepseek-",
        "kimi-",
        "qwen",
        "glm-",
        "minimax-",
        "grok-",
    ] {
        if let Some(i) = low.find(family) {
            return low.get(i..).unwrap_or_default().to_owned();
        }
    }
    PRICES
        .iter()
        .filter(|p| low.ends_with(&format!("-{}", p.model)))
        .max_by_key(|p| p.model.len())
        .map_or_else(|| slug.to_owned(), |p| p.model.to_owned())
}

/// A count as a float, exact up to `u32::MAX`, past which no response's count goes.
fn float(n: u64) -> f64 {
    u32::try_from(n).map_or(f64::from(u32::MAX), f64::from)
}

/// `n` with a comma between each group of three digits, as Python's `{:,}`.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests;
