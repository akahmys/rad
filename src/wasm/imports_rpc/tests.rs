//! Tests for `resolve_and_verify_path`, the sandbox check every path a module
//! hands the host passes through.
//!
//! Written before AWU 995 reshapes the `single_match_else` and
//! `manual_let_else` findings in this file. AWU 993 converted that `match` to a
//! `let ... else`, then reverted it on noticing that nothing in the repository
//! asserted on either message the function returns — so there was no check that
//! the conversion had kept the four decisions intact (TESTING.md §2.1).
//!
//! The workspace is a subdirectory of the temporary root, so `..` leads
//! somewhere the test owns rather than into the real system temp directory. The
//! root is canonicalised up front: on macOS the temporary directory is reached
//! through a symlink (`/var` to `/private/var`), and leaving that in would make
//! every assertion pass for the wrong reason.

use super::*;
use std::fs;
use std::path::PathBuf;

struct Fixture {
    _root: tempfile::TempDir,
    root: PathBuf,
    workspace: PathBuf,
}

fn fixture() -> Fixture {
    let root_dir = tempfile::tempdir().unwrap();
    let root = root_dir.path().canonicalize().unwrap();
    let workspace = root.join("ws");
    fs::create_dir(&workspace).unwrap();
    fs::write(workspace.join("inside.txt"), b"x").unwrap();
    fs::write(root.join("secret.txt"), b"x").unwrap();
    Fixture {
        _root: root_dir,
        root,
        workspace,
    }
}

#[test]
fn a_relative_path_inside_the_workspace_resolves() {
    let f = fixture();
    let got = resolve_and_verify_path(&f.workspace, "inside.txt").unwrap();
    assert_eq!(got, f.workspace.join("inside.txt"));
}

#[test]
fn an_absolute_path_inside_the_workspace_resolves() {
    let f = fixture();
    let absolute = f.workspace.join("inside.txt");
    let got = resolve_and_verify_path(&f.workspace, absolute.to_str().unwrap()).unwrap();
    assert_eq!(got, f.workspace.join("inside.txt"));
}

#[test]
fn a_relative_path_climbing_out_of_the_workspace_is_refused() {
    let f = fixture();
    let err = resolve_and_verify_path(&f.workspace, "../secret.txt").unwrap_err();
    assert_eq!(err, "Access denied: path escapes sandbox");
}

#[test]
fn an_absolute_path_outside_the_workspace_is_refused() {
    let f = fixture();
    let outside = f.root.join("secret.txt");
    let err = resolve_and_verify_path(&f.workspace, outside.to_str().unwrap()).unwrap_err();
    assert_eq!(err, "Access denied: path escapes sandbox");
}

#[test]
fn a_file_that_does_not_exist_yet_resolves_through_its_parent() {
    // The write path: a module naming a file it is about to create still gets a
    // canonical path back, built from the parent that does exist.
    let f = fixture();
    let got = resolve_and_verify_path(&f.workspace, "new.txt").unwrap();
    assert_eq!(got, f.workspace.join("new.txt"));
}

#[test]
fn a_file_that_does_not_exist_yet_outside_the_workspace_is_refused() {
    let f = fixture();
    let err = resolve_and_verify_path(&f.workspace, "../new.txt").unwrap_err();
    assert_eq!(err, "Access denied: path escapes sandbox");
}

#[test]
fn a_path_whose_parent_does_not_exist_either_is_refused() {
    let f = fixture();
    let err = resolve_and_verify_path(&f.workspace, "nope/deeper/x.txt").unwrap_err();
    assert!(err.starts_with("Failed to resolve path:"), "{err}");
}

#[cfg(unix)]
#[test]
fn a_symlink_pointing_out_of_the_workspace_is_refused() {
    // The reason the function canonicalises rather than comparing text: the
    // path is inside the workspace by spelling and outside it on disk.
    let f = fixture();
    std::os::unix::fs::symlink(&f.root, f.workspace.join("link")).unwrap();
    let err = resolve_and_verify_path(&f.workspace, "link/secret.txt").unwrap_err();
    assert_eq!(err, "Access denied: path escapes sandbox");
}
