//! One turn of the loop: the model is called, and the tools it asks for run, until it
//! replies without a tool call. After Freehand's `run_turn` and `interrupted`
//! (`runtime/agent.py`, 67a9683), so far without notes, edits or the meter (ROADMAP.md,
//! Phase 79).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::bash::{Bash, Ran};
use crate::provider::{Provider, ProviderError};
use crate::responses::{self, Call};

/// The result an open tool call gets when the person interrupts the turn.
pub const INTERRUPTED: &str = "[interrupted by the user before this finished]";

/// What a turn runs in.
#[derive(Debug, Clone)]
pub struct TurnContext {
    /// How `bash` runs commands.
    pub bash: Bash,
    /// The directory each command's whole output is written to.
    pub outputs: PathBuf,
    /// Set by the person to stop the turn: the running command is killed.
    pub interrupt: Arc<AtomicBool>,
    /// The session's model calls so far, which names each command's output file.
    pub calls: u64,
}

/// How a turn ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEnd {
    /// The model replied without a tool call; its text.
    Replied(String),
    /// The turn made `max_calls` calls to the model without a reply, Freehand's
    /// `max_turns`.
    StoppedMaxCalls,
    /// The person interrupted it; every open tool call got [`INTERRUPTED`].
    Interrupted,
}

/// Calls the model with `items` and appends what it answers, and runs the tools it asks
/// for in order, until it replies without a tool call, at most `max_calls` times.
///
/// # Errors
///
/// The [`ProviderError`] of a call that failed; `items` keep what was appended before it.
pub fn run_turn(
    provider: &mut dyn Provider,
    items: &mut Vec<Value>,
    context: &mut TurnContext,
    max_calls: u32,
) -> Result<TurnEnd, ProviderError> {
    for _ in 0..max_calls {
        if context.interrupt.load(Ordering::SeqCst) {
            return Ok(TurnEnd::Interrupted);
        }
        let response = provider.send(items)?;
        context.calls += 1;
        let digest = responses::digest(&response);
        items.extend(digest.items);
        if digest.calls.is_empty() {
            return Ok(TurnEnd::Replied(digest.reply));
        }
        for (k, call) in digest.calls.iter().enumerate() {
            match run_tool(call, context, k + 1) {
                Some(result) => items.push(responses::tool_result(&call.call_id, &result)),
                None => {
                    for open in digest.calls.iter().skip(k) {
                        items.push(responses::tool_result(&open.call_id, INTERRUPTED));
                    }
                    return Ok(TurnEnd::Interrupted);
                }
            }
        }
    }
    Ok(TurnEnd::StoppedMaxCalls)
}

/// The result of the `k`th call of a response, or `None` when the person interrupted it.
/// A tool's failure is the model's to see, as text, not the turn's end.
fn run_tool(call: &Call, context: &TurnContext, k: usize) -> Option<String> {
    if context.interrupt.load(Ordering::SeqCst) {
        return None;
    }
    let name = &call.name;
    let args: Value = match serde_json::from_str(&call.arguments) {
        Ok(args) => args,
        Err(e) => return Some(format!("{name}: arguments are not valid JSON ({e})")),
    };
    if !args.is_object() {
        return Some(format!(
            "{name}: arguments must be a JSON object; nothing was run"
        ));
    }
    if name != "bash" {
        return Some(format!("unknown tool {name}"));
    }
    let output = context
        .outputs
        .join(format!("t{:03}_c{k}.txt", context.calls));
    match context.bash.run(&args, &output, &context.interrupt) {
        Ok(Ran::Result(result)) => Some(result),
        Ok(Ran::Interrupted) => None,
        Err(e) => Some(format!(
            "{name}: the tool call failed ({:?}: {e})",
            e.kind()
        )),
    }
}

#[cfg(test)]
mod tests;
