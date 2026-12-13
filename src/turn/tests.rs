//! The loop against the scripted fake provider, end to end.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::json;

use serde_json::Value;

use super::{INTERRUPTED, TurnContext, TurnEnd, TurnError, run_turn};
use crate::bash::Bash;
use crate::responses;
use crate::tests::{fake, scratch};
use crate::transcript::Transcript;

/// A session in the test's own directory whose transcript, saved as accepted, holds the
/// person's message; commands run there, their outputs beside them.
fn session(message: &str) -> (Transcript, TurnContext) {
    let dir = scratch::dir();
    let (mut transcript, _) = Transcript::open(&dir).expect("a new session opens");
    transcript.items.push(responses::user(message));
    transcript.save(true).expect("the transcript is saved");
    let context = TurnContext {
        bash: Bash {
            workdir: dir.clone(),
            default_timeout_s: 120,
            output_max_chars: 40_000,
        },
        outputs: dir,
        interrupt: Arc::new(AtomicBool::new(false)),
        calls: 0,
    };
    (transcript, context)
}

/// What the `n`th call sent, from its `i`th item on.
fn sent(provider: &fake::Scripted, n: usize, i: usize) -> &[Value] {
    provider
        .sent
        .get(n)
        .and_then(|items| items.get(i..))
        .expect("the call was made")
}

/// A note to the model holding `text`.
fn is_note(item: &Value, text: &str) -> bool {
    item.get("role").and_then(Value::as_str) == Some("developer")
        && item
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .is_some_and(|t| t.contains(text))
}

/// One call, one reply: the turn ends with the script's text, the transcript holds the
/// person's message and the assistant's, and the service was sent the message alone.
#[test]
fn a_reply_without_a_tool_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(include_str!("one_reply.json"));
    let (mut transcript, mut context) = session("Say hello.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(end.ok(), Some(TurnEnd::Replied("Hello.".to_owned())));
    assert_eq!(
        transcript.items,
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
    let (mut transcript, mut context) = session("Run python.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(
        end.ok(),
        Some(TurnEnd::Replied("No python here.".to_owned()))
    );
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
    let (mut transcript, mut context) = session("Run python.");
    assert_eq!(
        run_turn(&mut provider, &mut transcript, &mut context, 1).ok(),
        Some(TurnEnd::StoppedMaxCalls)
    );
    assert_eq!(provider.sent.len(), 1);
}

/// A failed call ends the turn with its error.
#[test]
fn a_failed_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(r#"{"responses": []}"#);
    let (mut transcript, mut context) = session("Hello?");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert!(
        matches!(&end, Err(TurnError::Provider(e)) if e.status == 0 && e.body == "the script holds no more responses"),
        "{end:?}"
    );
}

/// A `bash` call runs, its output and exit code are the result the model is called with
/// next, and its whole output is in the file named after the call.
#[test]
fn a_bash_call_runs_and_its_result_is_sent() {
    let mut provider = fake::Scripted::new(include_str!("bash_echo.json"));
    let (mut transcript, mut context) = session("Print hi.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(
        end.ok(),
        Some(TurnEnd::Replied("It printed hi.".to_owned()))
    );
    let result = provider
        .sent
        .get(1)
        .and_then(|sent| sent.get(2))
        .expect("the result was sent");
    let output = result
        .get("output")
        .and_then(|o| o.as_str())
        .expect("the result has an output");
    assert!(output.starts_with("hi\n[exit 0, "), "{output}");
    let file = context.outputs.join("t001_c1.txt");
    assert_eq!(
        std::fs::read_to_string(file).expect("the output file is read"),
        "$ printf hi\nhi"
    );
}

/// An interrupt during a command ends the turn, and that call and the ones after it get
/// the interrupted result.
#[test]
fn an_interrupt_ends_the_turn_and_closes_the_open_calls() {
    let mut provider = fake::Scripted::new(include_str!("bash_sleep.json"));
    let (mut transcript, mut context) = session("Wait.");
    let setter = Arc::clone(&context.interrupt);
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        setter.store(true, Ordering::SeqCst);
    });
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    thread.join().expect("the setter finished");
    assert_eq!(end.ok(), Some(TurnEnd::Interrupted));
    assert_eq!(
        transcript.items.get(3..),
        Some(
            &[
                responses::tool_result("call_1", INTERRUPTED),
                responses::tool_result("call_2", INTERRUPTED)
            ][..]
        )
    );
    assert!(!context.outputs.join("t001_c2.txt").exists());
}

/// An edit `bash` makes during a turn is taken up before the next call, the turn's items
/// kept after it, and the model told so; once the service accepts it, it is the copy.
#[test]
fn an_edit_through_bash_is_taken_up_with_a_note() {
    let mut provider = fake::Scripted::new(include_str!("bash_edit.json"));
    let (mut transcript, mut context) = session("Edit your transcript.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(end.ok(), Some(TurnEnd::Replied("Edited it.".to_owned())));
    let next = sent(&provider, 1, 0);
    assert_eq!(next.first(), Some(&responses::user("Edited.")));
    assert_eq!(
        next.get(1).and_then(|i| i.get("type")),
        Some(&json!("function_call"))
    );
    assert!(
        next.get(3).is_some_and(|n| is_note(n, "loaded your edited transcript.json (1 -> 1 items; the 2 items of the current turn were appended after them).")),
        "{next:?}"
    );
    let copy = context.outputs.join(".state/transcript.last_good.json");
    let copy: Value = serde_json::from_slice(&std::fs::read(copy).expect("the copy is read"))
        .expect("the copy is JSON");
    assert_eq!(
        copy.pointer("/items/0"),
        Some(&responses::user("Edited.")),
        "accepted, the edit is the copy"
    );
}

/// An edit the service rejects with HTTP 400 is replaced by the last accepted transcript,
/// the model told why, and the call made again.
#[test]
fn a_rejected_edit_is_reverted_with_a_note() {
    let mut provider = fake::Scripted::new(include_str!("rejected_edit.json"));
    let (mut transcript, mut context) = session("Original.");
    let edit = json!({"items": [responses::user("Broken.")]}).to_string();
    std::fs::write(context.outputs.join("transcript.json"), edit).expect("the edit is written");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(end.ok(), Some(TurnEnd::Replied("Back.".to_owned())));
    assert_eq!(
        sent(&provider, 0, 0).first(),
        Some(&responses::user("Broken."))
    );
    let again = sent(&provider, 1, 0);
    assert_eq!(again.first(), Some(&responses::user("Original.")));
    assert!(
        again.get(1).is_some_and(|n| is_note(n, "the API rejected your edited transcript (HTTP 400); the last accepted transcript was restored. Error: {\"error\"")),
        "{again:?}"
    );
    assert_eq!(again.len(), 2);
}

/// Without an edit waiting, the same rejection ends the turn.
#[test]
fn a_rejection_with_no_edit_ends_the_turn() {
    let mut provider = fake::Scripted::new(include_str!("rejected_edit.json"));
    let (mut transcript, mut context) = session("Original.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert!(
        matches!(&end, Err(TurnError::Provider(e)) if e.status == 400),
        "{end:?}"
    );
}

/// An edit that does not read leaves the transcript as it was, and the model is told.
#[test]
fn an_unreadable_edit_is_reported_to_the_model() {
    let mut provider = fake::Scripted::new(include_str!("one_reply.json"));
    let (mut transcript, mut context) = session("Say hello.");
    std::fs::write(context.outputs.join("transcript.json"), "not json")
        .expect("the edit is written");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert_eq!(end.ok(), Some(TurnEnd::Replied("Hello.".to_owned())));
    let first = sent(&provider, 0, 0);
    assert_eq!(first.first(), Some(&responses::user("Say hello.")));
    assert!(
        first.get(1).is_some_and(|n| is_note(
            n,
            "transcript.json was edited but could not be loaded ("
        ) && is_note(n, "); the previous transcript is used.")),
        "{first:?}"
    );
}
