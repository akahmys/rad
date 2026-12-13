//! The loop against the scripted fake provider, end to end.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::json;

use serde_json::Value;

use super::{INTERRUPTED, TurnContext, TurnEnd, TurnError, run_turn};
use crate::bash::Bash;
use crate::journal::Journal;
use crate::responses;
use crate::tests::{fake, scratch};
use crate::trace::{Trace, trace_dir};
use crate::transcript::Transcript;

/// A session in `session/` under the test's own directory, its trace beside it, whose
/// transcript, saved as accepted, holds the person's message; commands run there, their
/// outputs beside them.
pub(super) fn session(message: &str) -> (Transcript, TurnContext) {
    let dir = scratch::dir().join("session");
    let (mut transcript, _) = Transcript::open(&dir).expect("a new session opens");
    transcript.items.push(responses::user(message));
    transcript.save(true).expect("the transcript is saved");
    let context = TurnContext {
        bash: Bash {
            workdir: dir.clone(),
            default_timeout_s: 120,
            output_max_chars: 40_000,
        },
        outputs: dir.clone(),
        interrupt: Arc::new(AtomicBool::new(false)),
        calls: 0,
        journal: Journal::new(&dir),
        trace: Trace::open(&trace_dir(&dir)).expect("the trace opens"),
    };
    (transcript, context)
}

/// What the `n`th call sent, from its `i`th item on.
pub(super) fn sent(provider: &fake::Scripted, n: usize, i: usize) -> &[Value] {
    provider
        .sent
        .get(n)
        .and_then(|items| items.get(i..))
        .expect("the call was made")
}

/// The journal's lines, each as JSON.
pub(super) fn journal(context: &TurnContext) -> Vec<Value> {
    let text = std::fs::read_to_string(context.journal.path()).expect("the journal is read");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// The journal's events, as `(turn, kind)`.
pub(super) fn events(context: &TurnContext) -> Vec<(u64, String)> {
    journal(context)
        .iter()
        .map(|e| {
            (
                e["turn"].as_u64().unwrap_or(0),
                e["kind"].as_str().unwrap_or("").to_owned(),
            )
        })
        .collect()
}

/// A note to the model holding `text`.
pub(super) fn is_note(item: &Value, text: &str) -> bool {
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
    assert_eq!(events(&context).last(), Some(&(1, "interrupt".to_owned())));
}

/// Each event of a turn is appended to the journal in order, numbered by its model call,
/// and a second turn's events follow the first's.
#[test]
fn the_journal_holds_each_turns_events_in_order() {
    let (mut transcript, mut context) = session("Print hi.");
    let mut provider = fake::Scripted::new(include_str!("bash_echo.json"));
    run_turn(&mut provider, &mut transcript, &mut context, 10).expect("the first turn ran");
    transcript.items.push(responses::user("Say hello."));
    let mut provider = fake::Scripted::new(include_str!("one_reply.json"));
    run_turn(&mut provider, &mut transcript, &mut context, 10).expect("the second turn ran");
    let expected = [
        (1, "model_call"),
        (1, "tool_call"),
        (1, "tool_result"),
        (2, "model_call"),
        (2, "assistant"),
        (3, "model_call"),
        (3, "assistant"),
    ];
    let expected: Vec<(u64, String)> = expected
        .iter()
        .map(|(t, k)| (*t, (*k).to_owned()))
        .collect();
    assert_eq!(events(&context), expected);
    let lines = journal(&context);
    let result = lines.get(2).expect("the tool's result is journaled");
    assert_eq!(
        (&result["exit_code"], &result["killed"], &result["chars"]),
        (&json!(0), &json!(false), &json!(2))
    );
    let output = context.outputs.join("t001_c1.txt").display().to_string();
    assert_eq!(result["output"], json!(output));
    assert_eq!(
        lines.get(1).map(|call| &call["args"]),
        Some(&json!(
            "{\"command\": \"printf hi\", \"description\": \"Print hi\"}"
        ))
    );
}

/// Each call is traced beside the session, outside it: a request whose items are the
/// last's and those added, and its response's output.
#[test]
fn each_call_is_traced_outside_the_session() {
    let (mut transcript, mut context) = session("Print hi.");
    let mut provider = fake::Scripted::new(include_str!("bash_echo.json"));
    run_turn(&mut provider, &mut transcript, &mut context, 10).expect("the turn ran");
    let trace = trace_dir(&context.outputs);
    assert_eq!(trace, context.outputs.with_file_name(".session.trace"));
    let text = std::fs::read_to_string(trace.join("requests.jsonl")).expect("the trace is read");
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line is JSON"))
        .collect();
    let shape: Vec<(Value, Value, Value)> = lines
        .iter()
        .map(|l| (l["kind"].clone(), l["keep"].clone(), l["items"].clone()))
        .collect();
    let request = |keep: u64, items: u64| (json!("request"), json!(keep), json!(items));
    let response = (json!("response"), Value::Null, Value::Null);
    assert_eq!(
        shape,
        vec![request(0, 1), response.clone(), request(1, 3), response]
    );
    let output = lines
        .get(1)
        .and_then(|l| l["output"].as_array())
        .expect("the output is traced");
    assert_eq!(
        lines.get(1).map(|l| (&l["ok"], &l["status"])),
        Some((&json!(true), &json!("completed")))
    );
    let key = output
        .first()
        .and_then(Value::as_str)
        .expect("an item is traced by its key");
    let blobs = std::fs::read_to_string(trace.join("blobs.jsonl")).expect("the blobs are read");
    assert!(
        blobs.contains(&format!("{{\"h\":\"{key}\",\"v\":{{")),
        "{key}"
    );
}
