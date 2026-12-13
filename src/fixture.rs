//! A session for the loop's tests, declared once by the crate root's `tests.rs` and used
//! by every test that runs a turn: its transcript, its context in the test's own
//! directory, and readers of what the turn sent and wrote.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use serde_json::Value;

use crate::bash::Bash;
use crate::journal::Journal;
use crate::meter::{Meter, MeterSettings};
use crate::responses;
use crate::tests::{fake, scratch};
use crate::trace::{Trace, trace_dir};
use crate::transcript::Transcript;
use crate::turn::TurnContext;

/// A session in `session/` under the test's own directory, its trace beside it, whose
/// transcript, saved as accepted, holds the person's message; commands run there, their
/// outputs beside them.
pub(crate) fn session(message: &str) -> (Transcript, TurnContext) {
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
        meter: Meter::new(MeterSettings {
            model: "gpt-6-astra".to_owned(),
            pricing_per_token: None,
            context_window: None,
            max_cost_usd: None,
            status_line: true,
        }),
    };
    (transcript, context)
}

/// What the `n`th call sent, from its `i`th item on.
pub(crate) fn sent(provider: &fake::Scripted, n: usize, i: usize) -> &[Value] {
    provider
        .sent
        .get(n)
        .and_then(|items| items.get(i..))
        .expect("the call was made")
}

/// The journal's lines, each as JSON.
pub(crate) fn journal(context: &TurnContext) -> Vec<Value> {
    let text = std::fs::read_to_string(context.journal.path()).expect("the journal is read");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// The journal's events, as `(turn, kind)`.
pub(crate) fn events(context: &TurnContext) -> Vec<(u64, String)> {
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
pub(crate) fn is_note(item: &Value, text: &str) -> bool {
    item.get("role").and_then(Value::as_str) == Some("developer")
        && item
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .is_some_and(|t| t.contains(text))
}
