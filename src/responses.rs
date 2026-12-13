//! The OpenAI Responses API's format, in which the transcript is the request's `input`
//! item list. After Freehand's `Responses` provider (`runtime/providers.py`, 67a9683).

use serde_json::{Map, Value, json};

/// A message from the person: one `input_text` part.
#[must_use]
pub fn user(text: &str) -> Value {
    json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": text}]})
}

/// A note from `rad` to the model, a developer message, as Freehand's `Responses.note`.
#[must_use]
pub fn note(text: &str) -> Value {
    json!({"type": "message", "role": "developer", "content": [{"type": "input_text", "text": text}]})
}

/// A tool's result, answering the call `call_id`.
#[must_use]
pub fn tool_result(call_id: &str, output: &str) -> Value {
    json!({"type": "function_call_output", "call_id": call_id, "output": output})
}

/// What a response adds to the transcript, the tool calls it asks for, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Digest {
    /// The items to append, in the response's order.
    pub items: Vec<Value>,
    /// The tool calls, in the order they are to run.
    pub calls: Vec<Call>,
    /// The assistant's text, its messages' text parts joined.
    pub reply: String,
}

/// A tool call as the response gave it. A field the response left out is empty, as
/// Freehand passes it on, for the service to reject when it comes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The id its result must carry.
    pub call_id: String,
    /// The tool's name.
    pub name: String,
    /// The arguments, a JSON object as text.
    pub arguments: String,
}

/// The response's `output` items as the transcript keeps them: a reasoning item only with
/// its encrypted content, an assistant message and a function call with only the fields
/// that are sent back, and anything else whole.
#[must_use]
pub fn digest(response: &Value) -> Digest {
    let output = response
        .get("output")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let mut digest = Digest {
        items: Vec::new(),
        calls: Vec::new(),
        reply: String::new(),
    };
    for item in output {
        match item.get("type").and_then(Value::as_str) {
            Some("reasoning") => {
                if item.get("encrypted_content").is_some_and(|c| !c.is_null()) {
                    digest.items.push(only(
                        item,
                        &["type", "id", "summary", "encrypted_content", "content"],
                    ));
                }
            }
            Some("message") if item.get("role").and_then(Value::as_str) != Some("user") => {
                let content = item.get("content").cloned().unwrap_or_else(|| json!([]));
                digest.reply.push_str(&text(&content));
                let role = item
                    .get("role")
                    .cloned()
                    .unwrap_or_else(|| json!("assistant"));
                let id = item.get("id").cloned().unwrap_or(Value::Null);
                digest
                    .items
                    .push(json!({"type": "message", "role": role, "id": id, "content": content}));
            }
            Some("function_call") => {
                digest
                    .items
                    .push(only(item, &["type", "id", "call_id", "name", "arguments"]));
                digest.calls.push(Call {
                    call_id: field(item, "call_id"),
                    name: field(item, "name"),
                    arguments: item
                        .get("arguments")
                        .and_then(Value::as_str)
                        .filter(|a| !a.is_empty())
                        .unwrap_or("{}")
                        .to_owned(),
                });
            }
            _ => digest.items.push(item.clone()),
        }
    }
    digest
}

fn only(item: &Value, keys: &[&str]) -> Value {
    let mut kept = Map::new();
    for key in keys {
        if let Some(value) = item.get(key) {
            kept.insert((*key).to_owned(), value.clone());
        }
    }
    Value::Object(kept)
}

fn field(item: &Value, key: &str) -> String {
    item.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn text(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }
    let parts = content.as_array().map_or(&[][..], Vec::as_slice);
    parts
        .iter()
        .filter(|p| {
            matches!(
                p.get("type").and_then(Value::as_str),
                Some("text" | "output_text")
            )
        })
        .filter_map(|p| p.get("text").and_then(Value::as_str))
        .collect()
}

#[cfg(test)]
mod tests;
