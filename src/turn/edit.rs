//! An edit of the transcript, taken up or reverted in the loop, after Freehand's
//! `load_transcript_if_edited` and the revert in `run_turn` (`runtime/agent.py`, 67a9683).

use std::io;

use serde_json::json;

use super::{TurnContext, TurnError};
use crate::provider::ProviderError;
use crate::responses;
use crate::transcript::{Edit, Transcript};

/// Takes up an edit of `transcript.json`, journals it, and tells the model, in Freehand's
/// words; `when` is Freehand's name for the point in the turn.
pub(super) fn take_up_edit(
    transcript: &mut Transcript,
    context: &mut TurnContext,
    when: &str,
) -> io::Result<()> {
    let note = match transcript.adopt_edit()? {
        Edit::None => return Ok(()),
        Edit::Loaded {
            replaced,
            after,
            kept,
        } => {
            let before = replaced.len();
            let new = transcript.items.get(..after).unwrap_or_default();
            context.trace.edit(context.calls, when, &replaced, new)?;
            let fields =
                json!({"when": when, "items_before": before, "items_after": after, "tail": kept});
            context
                .journal
                .write(context.calls, "transcript_edit", fields)?;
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
pub(super) fn revert(
    transcript: &mut Transcript,
    context: &mut TurnContext,
    error: ProviderError,
) -> Result<(), TurnError> {
    if transcript.restore_last_good().is_err() {
        return Err(TurnError::Provider(error));
    }
    let body: String = error.body.chars().take(1500).collect();
    context
        .journal
        .write(context.calls, "transcript_revert", json!({"error": body}))?;
    transcript.items.push(responses::note(&format!(
        "[harness] the API rejected your edited transcript (HTTP {}); the last accepted transcript was restored. Error: {body}",
        error.status
    )));
    transcript.save(true)?;
    Ok(())
}

#[cfg(test)]
mod tests;
