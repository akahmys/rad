//! The history's fourth layer: the call trace, a lossless record of what the model was sent
//! and what came back, kept beside the session and never inside a directory the model
//! reads, since it holds the context the model removed. After Freehand's `calltrace.py`
//! (`runtime/calltrace.py`, 67a9683).
//!
//! `blobs.jsonl` holds each distinct JSON value once, `{"h": <sha256 of its JSON>, "v": ...}`.
//! `requests.jsonl` holds, per call, a request line — its frame (the body with its item
//! list replaced by `"<items>"`), the first `keep` items of the last request's list and
//! the `add`ed ones, and the SHA-256 and length of the body — then its outcome; and a line
//! per edit of the transcript. Both are only appended to.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use sha2::{Digest as _, Sha256};

/// Where the item list sits in a stored frame.
pub const HOLE: &str = "<items>";

/// Where the trace of the session in `root` goes: beside it, never inside. A session under
/// a `sessions` directory has `../trace/<name>`; any other the hidden sibling
/// `.<name>.trace`.
#[must_use]
pub fn trace_dir(root: &Path) -> PathBuf {
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let parent = root.parent().unwrap_or(root);
    if parent.file_name().is_some_and(|p| p == "sessions") {
        return parent.parent().unwrap_or(parent).join("trace").join(name);
    }
    parent.join(format!(".{name}.trace"))
}

/// The SHA-256 of `bytes`, in lowercase hex.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        hex.push(char::from(DIGITS[usize::from(byte >> 4)]));
        hex.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    hex
}

/// A session's trace, open for appending.
#[derive(Debug, Clone)]
pub struct Trace {
    blobs: PathBuf,
    requests: PathBuf,
    seen: BTreeSet<String>,
    n: u64,
    last: Vec<String>,
}

impl Trace {
    /// The trace in `dir`, made if missing; one already there is continued.
    ///
    /// # Errors
    ///
    /// An I/O error from making the directory or reading the files.
    pub fn open(dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let mut trace = Self {
            blobs: dir.join("blobs.jsonl"),
            requests: dir.join("requests.jsonl"),
            seen: BTreeSet::new(),
            n: 0,
            last: Vec::new(),
        };
        for blob in lines(&trace.blobs)? {
            if let Some(h) = blob.get("h").and_then(Value::as_str) {
                trace.seen.insert(h.to_owned());
            }
        }
        for record in lines(&trace.requests)? {
            if record.get("kind").and_then(Value::as_str) == Some("request") {
                trace.n = record.get("n").and_then(Value::as_u64).unwrap_or(trace.n);
                let keep = record
                    .get("keep")
                    .and_then(Value::as_u64)
                    .and_then(|k| usize::try_from(k).ok())
                    .unwrap_or(0);
                trace.last.truncate(keep);
                trace.last.extend(hashes(record.get("add")));
            }
        }
        Ok(trace)
    }

    /// Stores `value` once, and returns its key.
    ///
    /// # Errors
    ///
    /// An I/O error from appending it.
    pub fn put(&mut self, value: &Value) -> io::Result<String> {
        let text = value.to_string();
        let h = sha256(text.as_bytes());
        if !self.seen.contains(&h) {
            append(&self.blobs, &format!("{{\"h\":\"{h}\",\"v\":{text}}}"))?;
            self.seen.insert(h.clone());
        }
        Ok(h)
    }

    /// Records the request `body`, whose item list is under `key`, about to be sent in model
    /// call `turn`; returns its number, for [`Trace::response`].
    ///
    /// # Errors
    ///
    /// An I/O error from appending it.
    pub fn request(&mut self, body: &Map<String, Value>, key: &str, turn: u64) -> io::Result<u64> {
        let items = body
            .get(key)
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        let hs = items
            .iter()
            .map(|item| self.put(item))
            .collect::<io::Result<Vec<_>>>()?;
        let keep = hs
            .iter()
            .zip(&self.last)
            .take_while(|(a, b)| a == b)
            .count();
        let mut frame = body.clone();
        frame.insert(key.to_owned(), json!(HOLE));
        let frame = self.put(&Value::Object(frame))?;
        let raw = Value::Object(body.clone()).to_string();
        self.n += 1;
        let record = json!({"n": self.n, "kind": "request", "ts": now(), "turn": turn, "frame": frame, "key": key,
            "keep": keep, "add": hs.get(keep..), "items": hs.len(), "sha": sha256(raw.as_bytes()), "bytes": raw.len()});
        append(&self.requests, &record.to_string())?;
        self.last = hs;
        Ok(self.n)
    }

    /// Records request `n`'s outcome: `fields`, a JSON object whose `output`, if a list, is
    /// stored as the keys of its items.
    ///
    /// # Errors
    ///
    /// An I/O error from appending it.
    pub fn response(&mut self, n: u64, ok: bool, fields: Value) -> io::Result<()> {
        let mut record = Map::new();
        record.insert("n".to_owned(), json!(n));
        record.insert("kind".to_owned(), json!("response"));
        record.insert("ts".to_owned(), json!(now()));
        record.insert("ok".to_owned(), json!(ok));
        if let Value::Object(fields) = fields {
            record.extend(fields);
        }
        if let Some(Value::Array(output)) = record.get("output").cloned() {
            let keys = output
                .iter()
                .map(|item| self.put(item))
                .collect::<io::Result<Vec<_>>>()?;
            record.insert("output".to_owned(), json!(keys));
        }
        append(&self.requests, &Value::Object(record).to_string())
    }

    /// Records an edit of the transcript in model call `turn`: the items it replaced, `old`,
    /// and those after it, `new`, as the keys removed, added and kept.
    ///
    /// # Errors
    ///
    /// An I/O error from appending it.
    pub fn edit(&mut self, turn: u64, when: &str, old: &[Value], new: &[Value]) -> io::Result<()> {
        let before = old
            .iter()
            .map(|item| self.put(item))
            .collect::<io::Result<Vec<_>>>()?;
        let after = new
            .iter()
            .map(|item| self.put(item))
            .collect::<io::Result<Vec<_>>>()?;
        let removed: Vec<&String> = before.iter().filter(|h| !after.contains(h)).collect();
        let added: Vec<&String> = after.iter().filter(|h| !before.contains(h)).collect();
        let record = json!({"kind": "edit", "ts": now(), "turn": turn, "when": when,
            "removed": removed, "added": added, "after": after});
        append(&self.requests, &record.to_string())
    }
}

fn hashes(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
}

/// The file's lines that read as JSON, a line cut by a crash mid-write left out.
fn lines(path: &Path) -> io::Result<Vec<Value>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn append(path: &Path, line: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(format!("{line}\n").as_bytes())
}

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| (since.as_secs_f64() * 1000.0).round() / 1000.0)
}

#[cfg(test)]
mod tests;
