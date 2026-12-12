//! The loop against the scripted fake provider, end to end.

#[path = "../fake.rs"]
mod fake;

use serde_json::json;

use super::{TurnEnd, run_turn};
use crate::provider::ProviderError;
use crate::responses;

/// One call, one reply: the turn ends with the script's text, the transcript holds the
/// person's message and the assistant's, and the service was sent the message alone.
#[test]
fn a_reply_without_a_tool_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(include_str!("one_reply.json"));
    let mut items = vec![responses::user("Say hello.")];
    let end = run_turn(&mut provider, &mut items, 10);
    assert_eq!(end, Ok(TurnEnd::Replied("Hello.".to_owned())));
    assert_eq!(
        items,
        vec![
            json!({"type": "message", "role": "user",
                   "content": [{"type": "input_text", "text": "Say hello."}]}),
            json!({"type": "message", "role": "assistant", "id": "msg_1",
                   "content": [{"type": "output_text", "text": "Hello.", "annotations": []}]}),
        ]
    );
    assert_eq!(provider.sent, vec![vec![responses::user("Say hello.")]]);
}

/// A tool `rad` does not have is answered `unknown tool <name>`, and the model is called
/// again with that result.
#[test]
fn an_unknown_tool_is_answered_and_the_model_called_again() {
    let mut provider = fake::Scripted::new(include_str!("unknown_tool.json"));
    let mut items = vec![responses::user("Run python.")];
    let end = run_turn(&mut provider, &mut items, 10);
    assert_eq!(end, Ok(TurnEnd::Replied("No python here.".to_owned())));
    assert_eq!(provider.sent.len(), 2);
    assert_eq!(
        provider.sent.get(1).and_then(|sent| sent.get(2)),
        Some(
            &json!({"type": "function_call_output", "call_id": "call_1", "output": "unknown tool python"})
        )
    );
}

/// A model that only calls tools stops at the bound.
#[test]
fn the_turn_stops_after_max_calls() {
    let mut provider = fake::Scripted::new(include_str!("unknown_tool.json"));
    let mut items = vec![responses::user("Run python.")];
    assert_eq!(
        run_turn(&mut provider, &mut items, 1),
        Ok(TurnEnd::StoppedMaxCalls)
    );
    assert_eq!(provider.sent.len(), 1);
}

/// A failed call ends the turn with its error.
#[test]
fn a_failed_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(r#"{"responses": []}"#);
    let mut items = vec![responses::user("Hello?")];
    let end = run_turn(&mut provider, &mut items, 10);
    assert_eq!(
        end,
        Err(ProviderError {
            status: 0,
            body: "the script holds no more responses".to_owned()
        })
    );
}
