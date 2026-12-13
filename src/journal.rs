//! The history's third layer: `log/journal.jsonl`, one JSON object appended per event and
//! never rewritten. After Freehand's `journal` (`runtime/agent.py`, 67a9683): each line
//! holds `ts`, the Unix time in seconds to the millisecond, `turn`, the session's model
//! calls so far, `kind`, and the event's fields.

use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

/// A session's journal.
#[derive(Debug, Clone)]
pub struct Journal {
    path: PathBuf,
}

impl Journal {
    /// The journal of the session in `dir`, `log/journal.jsonl`; nothing is written yet.
    #[must_use]
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join("log").join("journal.jsonl"),
        }
    }

    /// The file's path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends the event `kind` of model call `turn`, with `fields`, a JSON object.
    ///
    /// # Errors
    ///
    /// An I/O error from making the directory or appending the line.
    pub fn write(&self, turn: u64, kind: &str, fields: Value) -> io::Result<()> {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0.0, |since| (since.as_secs_f64() * 1000.0).round() / 1000.0);
        let mut record = Map::new();
        record.insert("ts".to_owned(), json!(ts));
        record.insert("turn".to_owned(), json!(turn));
        record.insert("kind".to_owned(), json!(kind));
        if let Value::Object(fields) = fields {
            record.extend(fields);
        }
        let mut line = Value::Object(record).to_string();
        line.push('\n');
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?
            .write_all(line.as_bytes())
    }
}

#[cfg(test)]
mod tests;
