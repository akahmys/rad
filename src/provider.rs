//! What `rad` asks of a model's service: the next response to a transcript.

use serde_json::Value;

/// A service that answers a transcript with the model's next response, both in the
/// format of the API the transcript is kept in.
pub trait Provider {
    /// The response to `items`, the whole transcript as it is to be sent.
    ///
    /// # Errors
    ///
    /// A [`ProviderError`] when the service gave no response the loop can use.
    fn send(&mut self, items: &[Value]) -> Result<Value, ProviderError>;
}

/// A call to the service that failed for good, after Freehand's `ModelError`: the HTTP
/// status, 0 when nothing answered at all, and the body or what went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderError {
    /// The HTTP status, or 0 when there was no answer.
    pub status: u16,
    /// The service's body, or a description of the failure.
    pub body: String,
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.status == 0 {
            write!(f, "{}", self.body)
        } else {
            write!(f, "HTTP {}: {}", self.status, self.body)
        }
    }
}

impl std::error::Error for ProviderError {}
