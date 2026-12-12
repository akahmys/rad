//! What a response adds to the transcript, after Freehand's `Responses.digest`.

use serde_json::json;

use super::{Call, digest};

/// A reasoning item without encrypted content cannot be sent back and is dropped; one
/// with it keeps only the fields sent back.
#[test]
fn reasoning_is_kept_only_with_its_encrypted_content() {
    let response = json!({"output": [
        {"type": "reasoning", "id": "rs_1", "summary": []},
        {"type": "reasoning", "id": "rs_2", "summary": [], "encrypted_content": "e", "status": "x"},
    ]});
    let digest = digest(&response);
    assert_eq!(
        digest.items,
        vec![json!({"type": "reasoning", "id": "rs_2", "summary": [], "encrypted_content": "e"})]
    );
}

/// A function call keeps its fields, is listed as a call, and an empty argument string
/// is read as an empty object.
#[test]
fn a_function_call_is_kept_and_listed() {
    let response = json!({"output": [
        {"type": "function_call", "id": "fc_1", "call_id": "c1", "name": "bash", "arguments": "", "status": "done"},
    ]});
    let digest = digest(&response);
    assert_eq!(
        digest.items,
        vec![
            json!({"type": "function_call", "id": "fc_1", "call_id": "c1", "name": "bash", "arguments": ""})
        ]
    );
    assert_eq!(
        digest.calls,
        vec![Call {
            call_id: "c1".to_owned(),
            name: "bash".to_owned(),
            arguments: "{}".to_owned()
        }]
    );
}

/// The reply joins the text parts of the assistant's messages; a message from the person,
/// steered in mid-turn, is kept whole and adds no text.
#[test]
fn the_reply_is_the_assistants_text() {
    let person = json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": "and"}]});
    let response = json!({"output": [
        {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "one "}]},
        person.clone(),
        {"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "two"}]},
    ]});
    let digest = digest(&response);
    assert_eq!(digest.reply, "one two");
    assert_eq!(digest.items.get(1), Some(&person));
}
