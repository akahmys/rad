//! An edit in the loop, end to end: taken up through `bash` with a note, reported when it
//! does not read, and reverted when the service rejects it.

use serde_json::{Value, json};

use crate::responses;
use crate::tests::fake;
use crate::tests::fixture::{events, is_note, journal, sent, session};
use crate::trace::trace_dir;
use crate::turn::{TurnEnd, TurnError, run_turn};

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
    let edit = journal(&context)
        .into_iter()
        .find(|e| e["kind"] == "transcript_edit");
    assert_eq!(
        edit.map(|e| (
            e["when"].clone(),
            e["items_before"].clone(),
            e["items_after"].clone(),
            e["tail"].clone()
        )),
        Some((json!("mid-turn"), json!(1), json!(1), json!(2)))
    );
    let trace = trace_dir(&context.outputs).join("requests.jsonl");
    let text = std::fs::read_to_string(trace).expect("the trace is read");
    let edit: Option<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .find(|l: &Value| l["kind"] == "edit");
    let edit = edit.expect("the edit is traced");
    assert_eq!(
        (&edit["when"], edit["removed"].as_array().map(Vec::len)),
        (&json!("mid-turn"), Some(1))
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
    let kinds: Vec<String> = events(&context).into_iter().map(|(_, kind)| kind).collect();
    assert_eq!(
        kinds,
        [
            "transcript_edit",
            "transcript_revert",
            "model_call",
            "assistant"
        ]
    );
}

/// Without an edit waiting, the same rejection ends the turn, and the trace keeps it.
#[test]
fn a_rejection_with_no_edit_ends_the_turn() {
    let mut provider = fake::Scripted::new(include_str!("rejected_edit.json"));
    let (mut transcript, mut context) = session("Original.");
    let end = run_turn(&mut provider, &mut transcript, &mut context, 10);
    assert!(
        matches!(&end, Err(TurnError::Provider(e)) if e.status == 400),
        "{end:?}"
    );
    let trace = trace_dir(&context.outputs).join("requests.jsonl");
    let text = std::fs::read_to_string(trace).expect("the trace is read");
    let last: Value = text
        .lines()
        .last()
        .and_then(|l| serde_json::from_str(l).ok())
        .expect("a line");
    assert_eq!(
        (&last["kind"], &last["ok"], &last["status"]),
        (&json!("response"), &json!(false), &json!(400))
    );
    assert!(
        last["error"]
            .as_str()
            .is_some_and(|e| e.contains("input[0]")),
        "{last}"
    );
}

/// An edit that does not read leaves the transcript as it was, and the model is told.
#[test]
fn an_unreadable_edit_is_reported_to_the_model() {
    let mut provider = fake::Scripted::new(include_str!("../one_reply.json"));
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
