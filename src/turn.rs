//! One turn of the loop: the model is called, and the tools it asks for run, until it
//! replies without a tool call. After Freehand's `run_turn` and `interrupted`
//! (`runtime/agent.py`, 67a9683), so far without the meter or the other notes (ROADMAP.md,
//! Phase 79).

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use crate::bash::{Bash, Ran};
use crate::journal::Journal;
use crate::meter::Meter;
use crate::provider::{Provider, ProviderError};
use crate::responses::{self, Call};
use crate::trace::Trace;
use crate::transcript::Transcript;
use edit::{revert, take_up_edit};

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
    /// The session's model calls so far, which names each command's output file and
    /// numbers the journal's events.
    pub calls: u64,
    /// Where each event of the turn is appended.
    pub journal: Journal,
    /// Where each request and response is kept whole, outside the model's directories.
    pub trace: Trace,
    /// Each response's tokens and cost, and the status line.
    pub meter: Meter,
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
    /// The session's cost reached `max_cost_usd`, Freehand's `stopped_max_cost`.
    StoppedMaxCost,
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
            context
                .journal
                .write(context.calls, "interrupt", json!({}))?;
            return Ok(TurnEnd::Interrupted);
        }
        if context.meter.over_cap() {
            return Ok(TurnEnd::StoppedMaxCost);
        }
        take_up_edit(transcript, context, "before the call")?;
        context.calls += 1;
        let response = match send(provider, transcript, context)? {
            Ok(response) => response,
            Err(e) if transcript.edit_pending() && e.status == 400 => {
                revert(transcript, context, e)?;
                continue;
            }
            Err(e) => return Err(TurnError::Provider(e)),
        };
        transcript.accepted();
        let digest = responses::digest(&response);
        account(&response, &digest.reply, context)?;
        transcript.items.extend(digest.items);
        let interrupted = run_tools(&digest.calls, transcript, context)?;
        take_up_edit(transcript, context, "mid-turn")?;
        if interrupted {
            transcript.save(true)?;
            context
                .journal
                .write(context.calls, "interrupt", json!({}))?;
            return Ok(TurnEnd::Interrupted);
        }
        if context.meter.settings.status_line {
            let line = context.meter.status_line(context.calls);
            transcript.items.push(responses::note(&line));
        }
        transcript.save(true)?;
        if digest.calls.is_empty() {
            return Ok(TurnEnd::Replied(digest.reply));
        }
    }
    Ok(TurnEnd::StoppedMaxCalls)
}

/// Counts and prices a response, and journals it and its reply.
fn account(response: &Value, reply: &str, context: &mut TurnContext) -> io::Result<()> {
    let used = context.meter.account(response);
    let fields = json!({"model": response.get("model"), "request_model": context.meter.settings.model,
        "status": response.get("status"), "input_tokens": used.input, "cached_tokens": used.cached,
        "cache_write_tokens": used.cache_write, "output_tokens": used.output,
        "reasoning_tokens": used.reasoning, "cost_usd": used.cost_usd.map(|c| (c * 1e6).round() / 1e6),
        "incomplete": response.get("incomplete_details")});
    context.journal.write(context.calls, "model_call", fields)?;
    if !reply.is_empty() {
        context
            .journal
            .write(context.calls, "assistant", json!({"text": reply}))?;
    }
    Ok(())
}

/// Sends the transcript, tracing the request and its outcome; the outer error is the
/// trace's, the inner the service's.
fn send(
    provider: &mut dyn Provider,
    transcript: &Transcript,
    context: &mut TurnContext,
) -> io::Result<Result<Value, ProviderError>> {
    let mut body = serde_json::Map::new();
    body.insert("input".to_owned(), Value::Array(transcript.items.clone()));
    let n = context.trace.request(&body, "input", context.calls)?;
    let started = std::time::Instant::now();
    let sent = provider.send(&transcript.items);
    let latency_s = (started.elapsed().as_secs_f64() * 1000.0).round() / 1000.0;
    let fields = match &sent {
        Ok(response) => {
            let mut fields = json!({"latency_s": latency_s, "status": response.get("status"),
                "output": response.get("output"), "usage": response.get("usage")});
            for key in ["incomplete_details", "refusal", "stop_reason"] {
                if let Some(value) = response.get(key).filter(|v| !v.is_null()) {
                    fields[key] = value.clone();
                }
            }
            fields
        }
        Err(e) => json!({"latency_s": latency_s, "error_type": "ProviderError", "status": e.status,
            "code": null, "error": e.body}),
    };
    context.trace.response(n, sent.is_ok(), fields)?;
    Ok(sent)
}

/// Runs the calls in order, appending each result; whether the person interrupted them, in
/// which case that call and the ones after it get [`INTERRUPTED`].
fn run_tools(
    calls: &[Call],
    transcript: &mut Transcript,
    context: &TurnContext,
) -> io::Result<bool> {
    for (k, call) in calls.iter().enumerate() {
        let Some(result) = run_tool(call, context, k + 1)? else {
            for open in calls.iter().skip(k) {
                transcript
                    .items
                    .push(responses::tool_result(&open.call_id, INTERRUPTED));
            }
            return Ok(true);
        };
        transcript
            .items
            .push(responses::tool_result(&call.call_id, &result));
    }
    Ok(false)
}

/// The result of the `k`th call of a response, or `None` when the person interrupted it.
/// A tool's failure is the model's to see, as text, not the turn's end; only the
/// journal's failing ends it.
fn run_tool(call: &Call, context: &TurnContext, k: usize) -> io::Result<Option<String>> {
    if context.interrupt.load(Ordering::SeqCst) {
        return Ok(None);
    }
    let name = &call.name;
    let turn = context.calls;
    context.journal.write(
        turn,
        "tool_call",
        json!({"tool": name, "args": call.arguments}),
    )?;
    tool_result(call, context, k)
}

/// What the `k`th call gets, or `None` when the person interrupted it.
fn tool_result(call: &Call, context: &TurnContext, k: usize) -> io::Result<Option<String>> {
    let name = &call.name;
    let args: Value = match serde_json::from_str(&call.arguments) {
        Ok(args) => args,
        Err(e) => return Ok(Some(format!("{name}: arguments are not valid JSON ({e})"))),
    };
    if !args.is_object() {
        return Ok(Some(format!(
            "{name}: arguments must be a JSON object; nothing was run"
        )));
    }
    if name != "bash" {
        return Ok(Some(format!("unknown tool {name}")));
    }
    let output = context
        .outputs
        .join(format!("t{:03}_c{k}.txt", context.calls));
    let journal = |kind: &str, fields: Value| context.journal.write(context.calls, kind, fields);
    let result = match context.bash.run(&args, &output, &context.interrupt) {
        Ok(Ran::Refused(result)) => result,
        Ok(Ran::Interrupted) => return Ok(None),
        Ok(Ran::Finished(f)) => {
            let fields = json!({"tool": "bash", "exit_code": f.exit_code, "killed": f.killed,
                "duration_s": f.duration_s, "chars": f.chars, "output": output.display().to_string()});
            journal("tool_result", fields)?;
            f.result
        }
        Err(e) => {
            let result = format!("{name}: the tool call failed ({:?}: {e})", e.kind());
            let error: String = result.chars().take(3000).collect();
            journal("tool_error", json!({"tool": name, "error": error}))?;
            result
        }
    };
    Ok(Some(result))
}

mod edit;

#[cfg(test)]
mod tests;
