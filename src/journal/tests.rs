//! The journal's line: its common fields and the event's, appended.

use serde_json::{Value, json};

use super::Journal;
use crate::tests::scratch;

/// Each event is one line holding `ts`, `turn`, `kind` and its fields, after the lines
/// already there.
#[test]
fn an_event_is_one_line_appended() {
    let dir = scratch::dir();
    let journal = Journal::new(&dir);
    journal
        .write(1, "interrupt", json!({}))
        .expect("the line is written");
    journal
        .write(2, "assistant", json!({"text": "Hi."}))
        .expect("the line is written");
    let text = std::fs::read_to_string(dir.join("log/journal.jsonl")).expect("the journal is read");
    let lines: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).expect("a line is JSON"))
        .collect();
    assert_eq!(lines.len(), 2, "{text}");
    let second = lines.get(1).expect("two lines");
    assert_eq!(
        (second.get("turn"), second.get("kind"), second.get("text")),
        (
            Some(&json!(2)),
            Some(&json!("assistant")),
            Some(&json!("Hi."))
        )
    );
    assert!(
        second
            .get("ts")
            .and_then(Value::as_f64)
            .is_some_and(|ts| ts > 1.7e9),
        "{second}"
    );
}
