//! The history's first layer: `transcript.json`, the items sent to the model, which the
//! model may edit, and `.state/transcript.last_good.json`, the last one the service
//! accepted. After Freehand's `save_transcript`, `load_transcript_if_edited`, `load_state`
//! and the revert in `run_turn` (`runtime/agent.py`, 67a9683; ADR-0013's amendments).
//!
//! An edit is noticed by comparing the file with the bytes last written, where Freehand
//! compares their SHA-256: the same test without a hash.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The transcript of a session, as written and as edited.
#[derive(Debug, Clone)]
pub struct Transcript {
    path: PathBuf,
    last_good: PathBuf,
    /// The items, the edited ones followed by any appended since the last save.
    pub items: Vec<Value>,
    written: Vec<u8>,
    saved_len: usize,
    edited_pending: bool,
}

/// What reading an edited `transcript.json` found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// The file is as it was last written.
    None,
    /// The edit was taken up: the items it `replaced`, `after` items in the edit, and the
    /// `kept` items appended since the save, now after them.
    Loaded {
        /// The items in the file as last written, which the edit replaced.
        replaced: Vec<Value>,
        /// Items in the edited file.
        after: usize,
        /// Items appended since the save, kept after the edited ones.
        kept: usize,
    },
    /// The edit does not read; the items are as they were. Not read again until it changes.
    Unreadable(String),
}

/// A session whose transcript and last-good copy both fail to read.
#[derive(Debug)]
pub enum OpenError {
    /// Reading or writing a file failed.
    Io(io::Error),
    /// Neither file reads: why the transcript does not, and why the copy does not.
    Unreadable {
        /// Why `transcript.json` does not read.
        transcript: String,
        /// Why the last-good copy does not.
        last_good: String,
    },
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Unreadable {
                transcript,
                last_good,
            } => write!(
                f,
                "transcript.json does not read ({transcript}), and neither does its last-good copy ({last_good})"
            ),
        }
    }
}

impl std::error::Error for OpenError {}

impl Transcript {
    /// The session in `dir`: its transcript, or its last-good copy when the transcript does
    /// not read, or no items when there is neither. The second value says whether the copy
    /// was used.
    ///
    /// # Errors
    ///
    /// [`OpenError::Unreadable`] when the transcript and its copy both fail to read.
    pub fn open(dir: &Path) -> Result<(Self, bool), OpenError> {
        let path = dir.join("transcript.json");
        let last_good = dir.join(".state").join("transcript.last_good.json");
        let mut transcript = Self {
            path,
            last_good,
            items: Vec::new(),
            written: Vec::new(),
            saved_len: 0,
            edited_pending: false,
        };
        let raw = match fs::read(&transcript.path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok((transcript, false)),
            Err(e) => return Err(OpenError::Io(e)),
        };
        let restored = match parse(&raw) {
            Ok(items) => {
                transcript.items = items;
                transcript.written = raw;
                false
            }
            Err(why) => {
                let copy = fs::read(&transcript.last_good).map_err(|e| e.to_string());
                transcript.items =
                    copy.and_then(|c| parse(&c))
                        .map_err(|last_good| OpenError::Unreadable {
                            transcript: why,
                            last_good,
                        })?;
                true
            }
        };
        transcript.saved_len = transcript.items.len();
        Ok((transcript, restored))
    }

    /// Writes the items through a temporary file. They become the last-good copy too when
    /// `good` and no edit is waiting for the service to accept it.
    ///
    /// # Errors
    ///
    /// An I/O error from writing either file.
    pub fn save(&mut self, good: bool) -> io::Result<()> {
        let mut raw =
            serde_json::to_vec_pretty(&json!({"items": self.items})).map_err(io::Error::other)?;
        raw.push(b'\n');
        write_through_temporary(&self.path, &raw)?;
        self.written = raw;
        self.saved_len = self.items.len();
        if good && !self.edited_pending {
            if let Some(state) = self.last_good.parent() {
                fs::create_dir_all(state)?;
            }
            fs::copy(&self.path, &self.last_good)?;
        }
        Ok(())
    }

    /// Takes up an edit of the file made since the last save, the items appended since then
    /// kept after the edited ones.
    ///
    /// # Errors
    ///
    /// An I/O error from reading the file, other than its being missing.
    pub fn adopt_edit(&mut self) -> io::Result<Edit> {
        let raw = match fs::read(&self.path) {
            Ok(raw) => raw,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Edit::None),
            Err(e) => return Err(e),
        };
        if raw == self.written {
            return Ok(Edit::None);
        }
        let edited = match parse(&raw) {
            Ok(items) => items,
            Err(why) => {
                self.written = raw;
                return Ok(Edit::Unreadable(why));
            }
        };
        let tail = self.items.split_off(self.saved_len.min(self.items.len()));
        let edit = Edit::Loaded {
            replaced: std::mem::take(&mut self.items),
            after: edited.len(),
            kept: tail.len(),
        };
        self.items = edited;
        self.items.extend(tail);
        self.written = raw;
        self.edited_pending = true;
        Ok(edit)
    }

    /// The service accepted what was sent: an edit is no longer waiting.
    pub const fn accepted(&mut self) {
        self.edited_pending = false;
    }

    /// Whether an edit is waiting for the service to accept it.
    #[must_use]
    pub const fn edit_pending(&self) -> bool {
        self.edited_pending
    }

    /// The service rejected an edit: the items become the last-good copy again, saved.
    ///
    /// # Errors
    ///
    /// An I/O error, or the copy not reading, as text.
    pub fn restore_last_good(&mut self) -> Result<(), String> {
        let copy = fs::read(&self.last_good).map_err(|e| e.to_string())?;
        self.items = parse(&copy)?;
        self.edited_pending = false;
        self.save(true).map_err(|e| e.to_string())
    }
}

/// `{"items": [...]}`, or a bare list, of JSON objects, as Freehand reads it.
fn parse(raw: &[u8]) -> Result<Vec<Value>, String> {
    let data: Value = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
    let items = if let Value::Object(mut object) = data {
        object.remove("items").unwrap_or(Value::Null)
    } else {
        data
    };
    if let Value::Array(items) = items
        && items.iter().all(Value::is_object)
    {
        return Ok(items);
    }
    Err("expected {\"items\": [ {...}, ... ]}".to_owned())
}

fn write_through_temporary(path: &Path, raw: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, raw)?;
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests;
