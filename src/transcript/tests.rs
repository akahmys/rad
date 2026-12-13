//! The transcript as Freehand keeps it: an unreadable one restored from its last-good
//! copy, an edit taken up with the round's items kept after it, and the copy moving only
//! once the service accepts an edit.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{Edit, OpenError, Transcript};
use crate::tests::scratch;

fn item(n: u64) -> Value {
    json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": n.to_string()}]})
}

/// A transcript saved as good, holding `items`.
fn saved(dir: &Path, items: &[Value]) -> Transcript {
    let (mut transcript, _) = Transcript::open(dir).expect("a new session opens");
    transcript.items = items.to_vec();
    transcript.save(true).expect("the transcript is saved");
    transcript
}

fn edit_file(dir: &Path, items: &[Value]) {
    let raw = serde_json::to_vec(&json!({"items": items})).expect("the edit is JSON");
    fs::write(dir.join("transcript.json"), raw).expect("the edit is written");
}

/// A session with no transcript opens with none.
#[test]
fn a_new_session_has_no_items() {
    let (transcript, restored) = Transcript::open(&scratch::dir()).expect("a new session opens");
    assert!(transcript.items.is_empty());
    assert!(!restored);
}

/// A transcript that does not read is replaced, on opening, by its last-good copy.
#[test]
fn an_unreadable_transcript_is_restored_from_the_last_good_copy() {
    let dir = scratch::dir();
    saved(&dir, &[item(1), item(2)]);
    fs::write(dir.join("transcript.json"), "{\"items\": [").expect("the transcript is broken");
    let (transcript, restored) = Transcript::open(&dir).expect("the session opens from its copy");
    assert!(restored);
    assert_eq!(transcript.items, vec![item(1), item(2)]);
}

/// When the copy does not read either, opening fails and says why for both.
#[test]
fn a_session_with_neither_file_readable_fails() {
    let dir = scratch::dir();
    saved(&dir, &[item(1)]);
    fs::write(dir.join("transcript.json"), "not json").expect("the transcript is broken");
    fs::write(dir.join(".state/transcript.last_good.json"), "[1]").expect("the copy is broken");
    match Transcript::open(&dir) {
        Err(OpenError::Unreadable { last_good, .. }) => {
            assert_eq!(last_good, "expected {\"items\": [ {...}, ... ]}")
        }
        other => panic!("expected both unreadable, got {other:?}"),
    }
}

/// An edit replaces the items written; those appended since the save stay after it, and
/// the same file is not taken up twice.
#[test]
fn an_edit_is_taken_up_with_the_rounds_items_after_it() {
    let dir = scratch::dir();
    let mut transcript = saved(&dir, &[item(1), item(2)]);
    transcript.items.push(item(3));
    edit_file(&dir, &[item(9)]);
    assert_eq!(
        transcript.adopt_edit().expect("the file reads"),
        Edit::Loaded {
            replaced: vec![item(1), item(2)],
            after: 1,
            kept: 1
        }
    );
    assert_eq!(transcript.items, vec![item(9), item(3)]);
    assert!(transcript.edit_pending());
    assert_eq!(transcript.adopt_edit().expect("the file reads"), Edit::None);
}

/// An edit that does not read leaves the items as they were, and is not read again.
#[test]
fn an_unreadable_edit_keeps_the_items() {
    let dir = scratch::dir();
    let mut transcript = saved(&dir, &[item(1)]);
    fs::write(dir.join("transcript.json"), "{\"items\": 3}").expect("the edit is written");
    assert_eq!(
        transcript.adopt_edit().expect("the file reads"),
        Edit::Unreadable("expected {\"items\": [ {...}, ... ]}".to_owned())
    );
    assert_eq!(transcript.items, vec![item(1)]);
    assert!(!transcript.edit_pending());
    assert_eq!(transcript.adopt_edit().expect("the file reads"), Edit::None);
}

/// An edit becomes the last-good copy only once the service accepts it.
#[test]
fn the_copy_moves_only_once_an_edit_is_accepted() {
    let dir = scratch::dir();
    let copy = dir.join(".state/transcript.last_good.json");
    let mut transcript = saved(&dir, &[item(1)]);
    edit_file(&dir, &[item(9)]);
    transcript.adopt_edit().expect("the file reads");
    transcript.save(true).expect("the transcript is saved");
    let (kept, _) = Transcript::open(&dir).expect("the session opens");
    assert_eq!(kept.items, vec![item(9)]);
    assert_eq!(
        super::parse(&fs::read(&copy).expect("the copy reads")),
        Ok(vec![item(1)])
    );
    transcript.accepted();
    transcript.save(true).expect("the transcript is saved");
    assert_eq!(
        super::parse(&fs::read(&copy).expect("the copy reads")),
        Ok(vec![item(9)])
    );
    assert!(!dir.join("transcript.json.tmp").exists());
}

/// An edit the service rejects is replaced by the last-good copy, saved.
#[test]
fn a_rejected_edit_is_replaced_by_the_copy() {
    let dir = scratch::dir();
    let mut transcript = saved(&dir, &[item(1)]);
    edit_file(&dir, &[item(9)]);
    transcript.adopt_edit().expect("the file reads");
    transcript.restore_last_good().expect("the copy reads");
    assert_eq!(transcript.items, vec![item(1)]);
    assert!(!transcript.edit_pending());
    let (reopened, restored) = Transcript::open(&dir).expect("the session opens");
    assert_eq!((reopened.items, restored), (vec![item(1)], false));
}
