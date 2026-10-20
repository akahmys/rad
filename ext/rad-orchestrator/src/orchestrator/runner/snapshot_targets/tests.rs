use super::*;

fn call(name: &str, arguments: &str) -> PendingToolCall {
    PendingToolCall {
        id: format!("id_{name}"),
        name: name.to_string(),
        arguments: arguments.to_string(),
        result: None,
    }
}

/// The reason this AWU exists: the call site passed `.` and the snapshot copied
/// the workspace. Whatever the derivation returns, it is not that.
#[test]
fn the_workspace_root_is_never_a_target() {
    let targets = snapshot_targets(&[
        call("write_file", r#"{"path": "src/main.rs", "content": "x"}"#),
        call("execute_command", r#"{"command": "cargo build"}"#),
    ]);

    assert!(
        !targets.contains(&PathBuf::from(".")),
        "`.` is the whole workspace: {targets:?}"
    );
    assert!(
        !targets.contains(&PathBuf::from("./")),
        "`./` is the same path spelled differently: {targets:?}"
    );
    assert_eq!(targets, vec![PathBuf::from("src/main.rs")]);
}

#[test]
fn a_call_naming_no_path_contributes_no_target() {
    assert!(
        snapshot_targets(&[
            call("execute_command", r#"{"command": "cargo test"}"#),
            call("list_tools", "{}"),
        ])
        .is_empty()
    );
}

/// All three keys, because `digest.rs` reads all three and a tool that uses the
/// other two would otherwise lose its snapshot silently.
#[test]
fn every_key_the_digest_reads_is_read_here_too() {
    let targets = snapshot_targets(&[
        call("a", r#"{"path": "one.rs"}"#),
        call("b", r#"{"file_path": "two.rs"}"#),
        call("c", r#"{"filename": "three.rs"}"#),
    ]);

    assert_eq!(
        targets,
        vec![
            PathBuf::from("one.rs"),
            PathBuf::from("two.rs"),
            PathBuf::from("three.rs"),
        ]
    );
}

#[test]
fn the_same_path_named_twice_is_one_target() {
    let targets = snapshot_targets(&[
        call("write_file", r#"{"path": "a.rs"}"#),
        call("write_file", r#"{"path": "a.rs"}"#),
    ]);

    assert_eq!(targets, vec![PathBuf::from("a.rs")]);
}

/// A path the host cannot strip the workspace prefix from fails
/// `take_snapshot` entirely, so one of these would cost the others their
/// coverage (ADR-0007).
#[test]
fn a_path_outside_the_workspace_is_dropped_and_the_rest_survive() {
    let targets = snapshot_targets(&[
        call("read_file", r#"{"path": "/etc/hosts"}"#),
        call("read_file", r#"{"path": "../sibling/file.rs"}"#),
        call("write_file", r#"{"path": "inside.rs"}"#),
    ]);

    assert_eq!(targets, vec![PathBuf::from("inside.rs")]);
}

#[test]
fn malformed_arguments_are_skipped_rather_than_failing_the_turn() {
    let targets = snapshot_targets(&[
        call("broken", "not json at all"),
        call("write_file", r#"{"path": "still_here.rs"}"#),
    ]);

    assert_eq!(targets, vec![PathBuf::from("still_here.rs")]);
}

/// A file a tool is about to create does not exist when the snapshot is taken.
/// It is kept anyway — the host skips a target that is neither file nor
/// directory, and keeping it means the one case where the file *does* already
/// exist is covered without the guest having to know which it is.
#[test]
fn a_path_that_does_not_exist_yet_is_still_a_target() {
    let targets = snapshot_targets(&[call("write_file", r#"{"path": "brand/new/file.rs"}"#)]);

    assert_eq!(targets, vec![PathBuf::from("brand/new/file.rs")]);
}
