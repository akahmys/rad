//! One turn of the loop: the model is called, and the tools it asks for run, until it
//! replies without a tool call. After Freehand's `run_turn` and `interrupted`
//! (`runtime/agent.py`, 67a9683), so far without the meter or the other notes (ROADMAP.md,
//! Phase 79).

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;

use crate::bash::{Bash, Ran};
use crate::provider::{Provider, ProviderError};
use crate::responses::{self, Call};
use crate::transcript::{Edit, Transcript};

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

/// Why a turn failed.
#[derive(Debug)]
pub enum TurnError {
    /// A call to the model failed and was not one `rad` recovers from.
    Provider(ProviderError),
    /// Reading or writing the transcript failed.
    Io(io::Error),
}

impl std::fmt::Display for TurnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Provider(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "the transcript could not be kept: {e}"),
        }
    }
}

impl std::error::Error for TurnError {}

impl From<io::Error> for TurnError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Calls the model with the transcript and appends what it answers, and runs the tools it
/// asks for in order, until it replies without a tool call, at most `max_calls` times. An
/// edit of the file is taken up before each call and after the tools, and the transcript
/// is saved after each response.
///
/// # Errors
///
/// A call that failed, other than an edit's rejection, or the transcript not being kept;
/// the transcript keeps what was appended before it.
pub fn run_turn(
    provider: &mut dyn Provider,
    transcript: &mut Transcript,
    context: &mut TurnContext,
    max_calls: u32,
) -> Result<TurnEnd, TurnError> {
    for _ in 0..max_calls {
        if context.interrupt.load(Ordering::SeqCst) {
            return Ok(TurnEnd::Interrupted);
        }
        take_up_edit(transcript)?;
        context.calls += 1;
        let response = match provider.send(&transcript.items) {
            Ok(response) => response,
            Err(e) if transcript.edit_pending() && e.status == 400 => {
                revert(transcript, e)?;
                continue;
            }
            Err(e) => return Err(TurnError::Provider(e)),
        };
        transcript.accepted();
        let digest = responses::digest(&response);
        transcript.items.extend(digest.items);
        let interrupted = run_tools(&digest.calls, transcript, context);
        take_up_edit(transcript)?;
        transcript.save(true)?;
        if interrupted {
            return Ok(TurnEnd::Interrupted);
        }
        if digest.calls.is_empty() {
            return Ok(TurnEnd::Replied(digest.reply));
        }
    }
    Ok(TurnEnd::StoppedMaxCalls)
}

/// Runs the calls in order, appending each result; whether the person interrupted them, in
/// which case that call and the ones after it get [`INTERRUPTED`].
fn run_tools(calls: &[Call], transcript: &mut Transcript, context: &TurnContext) -> bool {
    for (k, call) in calls.iter().enumerate() {
        let Some(result) = run_tool(call, context, k + 1) else {
            for open in calls.iter().skip(k) {
                transcript
                    .items
                    .push(responses::tool_result(&open.call_id, INTERRUPTED));
            }
            return true;
        };
        transcript
            .items
            .push(responses::tool_result(&call.call_id, &result));
    }
    false
}

/// Takes up an edit of `transcript.json` and tells the model, in Freehand's words.
fn take_up_edit(transcript: &mut Transcript) -> io::Result<()> {
    let note = match transcript.adopt_edit()? {
        Edit::None => return Ok(()),
        Edit::Loaded {
            before,
            after,
            kept,
        } => {
            let kept = if kept > 0 {
                format!("; the {kept} items of the current turn were appended after them")
            } else {
                String::new()
            };
            format!(
                "[harness] loaded your edited transcript.json ({before} -> {after} items{kept})."
            )
        }
        Edit::Unreadable(why) => format!(
            "[harness] transcript.json was edited but could not be loaded ({why}); the previous transcript is used."
        ),
    };
    transcript.items.push(responses::note(&note));
    Ok(())
}

/// The service rejected an edit: the last-good copy replaces it, with a note saying why,
/// or, when the copy does not read, the error ends the turn.
fn revert(transcript: &mut Transcript, error: ProviderError) -> Result<(), TurnError> {
    if transcript.restore_last_good().is_err() {
        return Err(TurnError::Provider(error));
    }
    let body: String = error.body.chars().take(1500).collect();
    transcript.items.push(responses::note(&format!(
        "[harness] the API rejected your edited transcript (HTTP {}); the last accepted transcript was restored. Error: {body}",
        error.status
    )));
    transcript.save(true)?;
    Ok(())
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
