//! The meter as Freehand's: a model's name, its prices with the cache's, a cost reported or
//! unknown, the status line, and the cap.

use serde_json::json;

use super::{Meter, MeterSettings, Pricing, base_model, grouped};

fn meter(model: &str) -> Meter {
    Meter::new(MeterSettings {
        model: model.to_owned(),
        pricing_per_token: None,
        context_window: None,
        max_cost_usd: None,
        status_line: true,
    })
}

/// The status line without its elapsed minutes, which change with the clock.
fn line(meter: &Meter, turn: u64) -> String {
    let full = meter.status_line(turn);
    full.rsplit_once(" | ")
        .map_or(full.clone(), |(head, _)| head.to_owned())
}

/// A gateway's or provider's prefix is dropped, as in Freehand's examples.
#[test]
fn a_models_own_name_is_found() {
    assert_eq!(base_model("gw-gpt-6-astra"), "gpt-6-astra");
    assert_eq!(
        base_model("deepseek/deepseek-reasoner"),
        "deepseek-reasoner"
    );
    assert_eq!(base_model("my-gateway-claude-opus-5-5"), "claude-opus-5-5");
    assert_eq!(base_model("GPT-6-Sol@2026"), "gpt-6-sol");
    assert_eq!(base_model("Unknown:latest"), "Unknown");
}

/// Input read from the cache and written to it are priced at their own rates, and the rest
/// at the input rate.
#[test]
fn the_cache_is_priced_at_its_rates() {
    let mut meter = meter("claude-opus-5-5");
    let used = meter.account(&json!({"usage": {"input_tokens": 1_000_000,
        "input_tokens_details": {"cached_tokens": 500_000, "cache_write_tokens": 100_000},
        "output_tokens": 10_000}}));
    let cost = used.cost_usd.expect("the model is priced");
    assert!(
        (cost - (400_000.0 * 4e-6 + 500_000.0 * 0.2e-6 + 100_000.0 * 5e-6 + 10_000.0 * 20e-6))
            .abs()
            < 1e-9,
        "{cost}"
    );
    assert_eq!(
        line(&meter, 1),
        "[harness] turn 1 | context 1,000,000 tokens | total in 1,000,000 (cached 500,000) out 10,000 | $2.40"
    );
}

/// A model with no price shows no cost from then on, unless the service reported one.
#[test]
fn an_unknown_price_shows_no_cost() {
    let mut meter = meter("no-such-model");
    assert_eq!(
        meter
            .account(&json!({"usage": {"input_tokens": 5, "cost_usd": 0.25}}))
            .cost_usd,
        Some(0.25)
    );
    assert!(meter.status_line(1).contains(" | $0.25 | "));
    assert_eq!(
        meter
            .account(&json!({"usage": {"input_tokens": 5}}))
            .cost_usd,
        None
    );
    assert_eq!(
        line(&meter, 2),
        "[harness] turn 2 | context 5 tokens | total in 10 (cached 0) out 0"
    );
}

/// Prices given in the settings replace the table's, and the window is shown.
#[test]
fn the_settings_override_the_table() {
    let mut meter = meter("gpt-6-astra");
    meter.settings.pricing_per_token = Some(Pricing {
        rates: [1.0, 0.0, 0.0, 0.0],
        long: None,
        long_above: 0,
    });
    meter.settings.context_window = Some(1_050_000);
    assert_eq!(
        meter
            .account(&json!({"usage": {"input_tokens": 3}}))
            .cost_usd,
        Some(3.0)
    );
    assert_eq!(
        line(&meter, 1),
        "[harness] turn 1 | context 3 / 1,050,000 tokens | total in 3 (cached 0) out 0 | $3.00"
    );
}

/// The cap stops at its value, and a cap of 0 is none, as Freehand's falsy setting.
#[test]
fn the_cap_is_reached_at_its_value() {
    let mut capped = meter("no-such-model");
    capped.settings.max_cost_usd = Some(1.0);
    capped.account(&json!({"usage": {"cost_usd": 0.5}}));
    assert!(!capped.over_cap());
    capped.account(&json!({"usage": {"cost_usd": 0.5}}));
    assert!(capped.over_cap());
    capped.settings.max_cost_usd = Some(0.0);
    assert!(!capped.over_cap());
}

/// Thousands are separated by commas.
#[test]
fn counts_are_grouped_by_thousands() {
    assert_eq!(
        [0, 999, 1_000, 123_456_789].map(grouped),
        ["0", "999", "1,000", "123,456,789"]
    );
}
