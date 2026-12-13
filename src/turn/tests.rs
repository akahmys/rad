//! The loop against the scripted fake provider, end to end.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde_json::json;

use super::{INTERRUPTED, TurnContext, TurnEnd, run_turn};
use crate::bash::Bash;
use crate::provider::ProviderError;
use crate::responses;
use crate::tests::{fake, scratch};

/// Commands run in the test's own directory, their outputs beside them.
fn context() -> TurnContext {
    let dir = scratch::dir();
    TurnContext {
        bash: Bash {
            workdir: dir.clone(),
            default_timeout_s: 120,
            output_max_chars: 40_000,
        },
        outputs: dir,
        interrupt: Arc::new(AtomicBool::new(false)),
        calls: 0,
    }
}

/// One call, one reply: the turn ends with the script's text, the transcript holds the
/// person's message and the assistant's, and the service was sent the message alone.
#[test]
fn a_reply_without_a_tool_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(include_str!("one_reply.json"));
    let mut items = vec![responses::user("Say hello.")];
    let end = run_turn(&mut provider, &mut items, &mut context(), 10);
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
    let end = run_turn(&mut provider, &mut items, &mut context(), 10);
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
        run_turn(&mut provider, &mut items, &mut context(), 1),
        Ok(TurnEnd::StoppedMaxCalls)
    );
    assert_eq!(provider.sent.len(), 1);
}

/// A failed call ends the turn with its error.
#[test]
fn a_failed_call_ends_the_turn() {
    let mut provider = fake::Scripted::new(r#"{"responses": []}"#);
    let mut items = vec![responses::user("Hello?")];
    let end = run_turn(&mut provider, &mut items, &mut context(), 10);
    assert_eq!(
        end,
        Err(ProviderError {
            status: 0,
            body: "the script holds no more responses".to_owned()
        })
    );
}

/// A `bash` call runs, its output and exit code are the result the model is called with
/// next, and its whole output is in the file named after the call.
#[test]
fn a_bash_call_runs_and_its_result_is_sent() {
    let mut provider = fake::Scripted::new(include_str!("bash_echo.json"));
    let mut items = vec![responses::user("Print hi.")];
    let mut context = context();
    let end = run_turn(&mut provider, &mut items, &mut context, 10);
    assert_eq!(end, Ok(TurnEnd::Replied("It printed hi.".to_owned())));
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
    let mut items = vec![responses::user("Wait.")];
    let mut context = context();
    let setter = Arc::clone(&context.interrupt);
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        setter.store(true, Ordering::SeqCst);
    });
    let end = run_turn(&mut provider, &mut items, &mut context, 10);
    thread.join().expect("the setter finished");
    assert_eq!(end, Ok(TurnEnd::Interrupted));
    assert_eq!(
        items.get(3..),
        Some(
            &[
                responses::tool_result("call_1", INTERRUPTED),
                responses::tool_result("call_2", INTERRUPTED)
            ][..]
        )
    );
    assert!(!context.outputs.join("t001_c2.txt").exists());
}
