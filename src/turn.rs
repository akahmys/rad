//! One turn of the loop: the model is called, and the tools it asks for run, until it
//! replies without a tool call. After Freehand's `run_turn` (`runtime/agent.py`, 67a9683),
//! so far without tools, notes, edits or the meter (ROADMAP.md, Phase 79).

use serde_json::Value;

use crate::provider::{Provider, ProviderError};
use crate::responses;

/// How a turn ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    /// The model replied without a tool call; its text.
    Replied(String),
    /// The turn made `max_calls` calls to the model without a reply, Freehand's
    /// `max_turns`.
    StoppedMaxCalls,
}

/// Calls the model with `items` and appends what it answers until it replies without a
/// tool call, at most `max_calls` times. A tool it asks for that `rad` does not have gets
/// the result `unknown tool <name>`, as in Freehand.
///
/// # Errors
///
/// The [`ProviderError`] of a call that failed; `items` keep what was appended before it.
pub fn run_turn(
    provider: &mut dyn Provider,
    items: &mut Vec<Value>,
    max_calls: u32,
) -> Result<TurnEnd, ProviderError> {
    for _ in 0..max_calls {
        let response = provider.send(items)?;
        let digest = responses::digest(&response);
        items.extend(digest.items);
        if digest.calls.is_empty() {
            return Ok(TurnEnd::Replied(digest.reply));
        }
        for call in digest.calls {
            items.push(responses::tool_result(
                &call.call_id,
                &format!("unknown tool {}", call.name),
            ));
        }
    }
    Ok(TurnEnd::StoppedMaxCalls)
}

#[cfg(test)]
mod tests;
