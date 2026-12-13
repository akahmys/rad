//! The scripted fake provider (ADR-0012), declared once by the crate root's `tests.rs` and
//! used by every test that runs the loop: it answers with the responses of a committed script, in order, and keeps
//! every transcript it was sent, so that a test gives the same output on every run.

use std::collections::VecDeque;

use crate::provider::{Provider, ProviderError};
use serde_json::Value;

/// A provider that replays a script.
pub(crate) struct Scripted {
    responses: VecDeque<Value>,
    /// Each transcript the loop sent, in order.
    pub(crate) sent: Vec<Vec<Value>>,
}

impl Scripted {
    /// The script `{"responses": [...]}`, each response in the Responses API's shape, or
    /// `{"error": {"status": N, "body": "..."}}` for a call the service refuses.
    pub(crate) fn new(script: &str) -> Self {
        let script: Value = serde_json::from_str(script).expect("the script is JSON");
        let responses = script["responses"]
            .as_array()
            .expect("the script holds a list of responses");
        Self {
            responses: responses.iter().cloned().collect(),
            sent: Vec::new(),
        }
    }
}

impl Provider for Scripted {
    fn send(&mut self, items: &[Value]) -> Result<Value, ProviderError> {
        self.sent.push(items.to_vec());
        let response = self.responses.pop_front().ok_or_else(|| ProviderError {
            status: 0,
            body: "the script holds no more responses".to_owned(),
        })?;
        match response.get("error") {
            Some(error) => Err(ProviderError {
                status: error["status"]
                    .as_u64()
                    .and_then(|s| u16::try_from(s).ok())
                    .expect("a scripted error has a status"),
                body: error["body"].as_str().unwrap_or_default().to_owned(),
            }),
            None => Ok(response),
        }
    }
}
