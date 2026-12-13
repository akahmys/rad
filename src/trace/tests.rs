//! The trace as Freehand's: each value stored once, a request rebuilt exactly from the keys
//! it keeps and adds, an edit's keys, its place beside the session, and its continuation.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Map, Value, json};

use super::{HOLE, Trace, sha256, trace_dir};
use crate::tests::scratch;

fn item(n: u64) -> Value {
    json!({"type": "message", "role": "user", "content": [{"type": "input_text", "text": n.to_string()}]})
}

fn body(items: &[Value]) -> Map<String, Value> {
    let mut body = Map::new();
    body.insert("model".to_owned(), json!("m"));
    body.insert("input".to_owned(), json!(items));
    body
}

fn read(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("the file is read");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("a line is JSON"))
        .collect()
}

/// Request `n` as it was sent, rebuilt from the files as Freehand's `Reader.body` does.
fn rebuild(dir: &Path, n: u64) -> (Value, String) {
    let blobs: BTreeMap<String, Value> = read(&dir.join("blobs.jsonl"))
        .into_iter()
        .map(|b| (b["h"].as_str().unwrap_or("").to_owned(), b["v"].clone()))
        .collect();
    let mut list: Vec<Value> = Vec::new();
    for record in read(&dir.join("requests.jsonl"))
        .into_iter()
        .filter(|r| r["kind"] == "request")
    {
        let keep = usize::try_from(record["keep"].as_u64().expect("keep")).expect("a count");
        list.truncate(keep);
        list.extend(
            record["add"]
                .as_array()
                .expect("add")
                .iter()
                .map(|h| h.as_str().unwrap_or("").to_owned())
                .map(Value::String),
        );
        if record["n"] == json!(n) {
            let mut frame = blobs[record["frame"].as_str().expect("frame")].clone();
            let items: Vec<Value> = list
                .iter()
                .map(|h| blobs[h.as_str().unwrap_or("")].clone())
                .collect();
            frame[record["key"].as_str().expect("key")] = json!(items);
            return (frame, record["sha"].as_str().expect("sha").to_owned());
        }
    }
    panic!("request {n} is not in the trace")
}

/// The SHA-256 of `abc`, from FIPS 180-2.
#[test]
fn sha256_is_the_standards() {
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// A request is rebuilt exactly from the items it keeps and adds, a retry and an edit
/// included, and matches the SHA-256 recorded for it.
#[test]
fn a_request_is_rebuilt_from_the_trace() {
    let dir = scratch::dir();
    let mut trace = Trace::open(&dir).expect("the trace opens");
    let sends = [
        vec![item(1)],
        vec![item(1)],
        vec![item(1), item(2), item(3)],
        vec![item(9), item(2), item(3), item(4)],
    ];
    for (turn, items) in (1..).zip(&sends) {
        trace
            .request(&body(items), "input", turn)
            .expect("the request is traced");
    }
    for (n, items) in (1..).zip(&sends) {
        let (rebuilt, sha) = rebuild(&dir, n);
        assert_eq!(rebuilt, Value::Object(body(items)), "request {n}");
        assert_eq!(sha256(rebuilt.to_string().as_bytes()), sha, "request {n}");
    }
    let requests = read(&dir.join("requests.jsonl"));
    let keeps: Vec<&Value> = requests.iter().map(|r| &r["keep"]).collect();
    assert_eq!(keeps, [&json!(0), &json!(1), &json!(1), &json!(0)]);
}

/// A value sent many times is stored once, and the frame holds the hole for the items.
#[test]
fn each_value_is_stored_once() {
    let dir = scratch::dir();
    let mut trace = Trace::open(&dir).expect("the trace opens");
    trace
        .request(&body(&[item(1), item(1)]), "input", 1)
        .expect("the request is traced");
    trace
        .request(&body(&[item(1)]), "input", 2)
        .expect("the request is traced");
    let blobs = read(&dir.join("blobs.jsonl"));
    assert_eq!(blobs.len(), 2, "{blobs:?}");
    assert!(
        blobs
            .iter()
            .any(|b| b["v"] == json!({"model": "m", "input": HOLE}))
    );
}

/// An edit records the keys it removed and added, and the list after it.
#[test]
fn an_edit_records_its_keys() {
    let dir = scratch::dir();
    let mut trace = Trace::open(&dir).expect("the trace opens");
    trace
        .edit(3, "mid-turn", &[item(1), item(2)], &[item(2), item(5)])
        .expect("the edit is traced");
    let key = |n| sha256(item(n).to_string().as_bytes());
    let edit = read(&dir.join("requests.jsonl")).pop().expect("a line");
    assert_eq!(
        (
            &edit["kind"],
            &edit["turn"],
            &edit["when"],
            &edit["removed"],
            &edit["added"],
            &edit["after"]
        ),
        (
            &json!("edit"),
            &json!(3),
            &json!("mid-turn"),
            &json!([key(1)]),
            &json!([key(5)]),
            &json!([key(2), key(5)])
        )
    );
}

/// A trace opened again continues the numbering and the last list, which its last request
/// shortened to what it kept.
#[test]
fn a_trace_opened_again_continues() {
    let dir = scratch::dir();
    let mut first = Trace::open(&dir).expect("the trace opens");
    first
        .request(&body(&[item(1), item(2)]), "input", 1)
        .expect("traced");
    first
        .request(&body(&[item(3)]), "input", 2)
        .expect("traced");
    let mut again = Trace::open(&dir).expect("the trace opens again");
    assert_eq!(
        again
            .request(&body(&[item(3), item(4)]), "input", 3)
            .expect("traced"),
        3
    );
    let last = read(&dir.join("requests.jsonl")).pop().expect("a line");
    assert_eq!(
        (&last["keep"], &last["add"].as_array().map(Vec::len)),
        (&json!(1), &Some(1))
    );
}

/// The trace goes beside the session: `../trace/<name>` under `sessions`, else a hidden
/// sibling.
#[test]
fn the_trace_is_beside_the_session() {
    assert_eq!(
        trace_dir(Path::new("/h/sessions/abc")),
        Path::new("/h/trace/abc")
    );
    assert_eq!(
        trace_dir(Path::new("/work/run")),
        Path::new("/work/.run.trace")
    );
}
