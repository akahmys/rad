//! Tests for `check_permissions`, the gate every RPC a module makes passes
//! through.
//!
//! Written before AWU 995 reshapes four clippy findings in this file and in
//! `imports_rpc.rs`. Nothing asserted on any of these refusals, so there was no
//! check that a reshape had kept them (TESTING.md §2.1).
//!
//! Two of the bypasses these tests first pinned are gone: AWU 996 removed the
//! `.rad` exemption from the gate (ADR-0002), and the tests below now assert
//! the refusals instead. One pinned behaviour remains, marked
//! `PINS CURRENT BEHAVIOUR` and recorded in `ROADMAP.md` §4.

use super::*;
use crate::config::{ExecutionConfig, NetworkConfig};

fn exec_perms(allow_bash: bool, allow: &[&str], block: &[&str]) -> PermissionConfig {
    PermissionConfig {
        execution: Some(ExecutionConfig {
            allow_bash,
            allow_commands: allow.iter().map(|s| (*s).to_string()).collect(),
            block_commands: block.iter().map(|s| (*s).to_string()).collect(),
        }),
        ..PermissionConfig::default()
    }
}

fn net_perms(allow_network: bool, domains: &[&str]) -> PermissionConfig {
    PermissionConfig {
        network: Some(NetworkConfig {
            allow_network,
            allow_domains: domains.iter().map(|s| (*s).to_string()).collect(),
        }),
        ..PermissionConfig::default()
    }
}

fn fs_perms(read: &[&str], write: &[&str]) -> PermissionConfig {
    PermissionConfig {
        fs_read_allow: read.iter().map(|s| (*s).to_string()).collect(),
        fs_write_allow: write.iter().map(|s| (*s).to_string()).collect(),
        ..PermissionConfig::default()
    }
}

fn bash(command: &str) -> RasRpcCommand {
    RasRpcCommand::SpawnBashProcess {
        command: command.to_string(),
    }
}

fn http(url: &str) -> RasRpcCommand {
    RasRpcCommand::OpenHttpStream {
        url: url.to_string(),
        headers: std::collections::HashMap::new(),
        body: String::new(),
    }
}

fn here() -> &'static Path {
    Path::new(".")
}

// --- Execution -------------------------------------------------------------

#[test]
fn spawn_bash_without_an_execution_config_is_refused() {
    let err = check_permissions(&bash("ls"), &PermissionConfig::default(), here()).unwrap_err();
    assert!(err.contains("no execution config"), "{err}");
}

#[test]
fn spawn_bash_is_refused_while_allow_bash_is_false() {
    let perms = exec_perms(false, &["*"], &[]);
    let err = check_permissions(&bash("ls"), &perms, here()).unwrap_err();
    assert!(err.contains("allow_bash is false"), "{err}");
}

#[test]
fn a_blocked_pattern_anywhere_in_the_command_is_refused() {
    let perms = exec_perms(true, &["*"], &["rm -rf"]);
    let err = check_permissions(&bash("cd /tmp && rm -rf ."), &perms, here()).unwrap_err();
    assert!(err.contains("blocked pattern 'rm -rf'"), "{err}");
}

#[test]
fn the_block_list_outranks_the_allow_list() {
    // Both lists match. The block list is consulted first, so this is refused.
    let perms = exec_perms(true, &["curl"], &["curl"]);
    let err = check_permissions(&bash("curl example.test"), &perms, here()).unwrap_err();
    assert!(err.contains("blocked pattern"), "{err}");
}

#[test]
fn a_command_outside_a_non_empty_allow_list_is_refused() {
    let perms = exec_perms(true, &["git"], &[]);
    let err = check_permissions(&bash("curl example.test"), &perms, here()).unwrap_err();
    assert!(err.contains("not whitelisted"), "{err}");
}

#[test]
fn an_empty_allow_list_permits_anything_not_blocked() {
    let perms = exec_perms(true, &[], &[]);
    assert!(check_permissions(&bash("curl example.test"), &perms, here()).is_ok());
}

#[test]
fn a_star_in_the_allow_list_permits_anything_not_blocked() {
    let perms = exec_perms(true, &["*"], &[]);
    assert!(check_permissions(&bash("curl example.test"), &perms, here()).is_ok());
}

#[test]
fn open_process_is_checked_as_a_bash_command() {
    // The one-level recursion: OpenProcess rebuilds the command as
    // SpawnBashProcess and calls check_permissions again.
    let perms = exec_perms(false, &["*"], &[]);
    let cmd = RasRpcCommand::OpenProcess {
        command: "ls".to_string(),
    };
    let err = check_permissions(&cmd, &perms, here()).unwrap_err();
    assert!(err.contains("allow_bash is false"), "{err}");
}

// --- Network ---------------------------------------------------------------

#[test]
fn http_without_a_network_config_is_refused() {
    let cmd = http("https://example.test/x");
    let err = check_permissions(&cmd, &PermissionConfig::default(), here()).unwrap_err();
    assert!(err.contains("no network config"), "{err}");
}

#[test]
fn http_is_refused_while_allow_network_is_false() {
    let perms = net_perms(false, &["*"]);
    let err = check_permissions(&http("https://example.test/x"), &perms, here()).unwrap_err();
    assert!(err.contains("allow_network is false"), "{err}");
}

#[test]
fn a_domain_outside_a_non_empty_allow_list_is_refused() {
    let perms = net_perms(true, &["example.test"]);
    let err = check_permissions(&http("https://evil.test/x"), &perms, here()).unwrap_err();
    assert!(err.contains("'evil.test' is not whitelisted"), "{err}");
}

#[test]
fn a_subdomain_of_an_allowed_domain_is_permitted() {
    let perms = net_perms(true, &["example.test"]);
    assert!(check_permissions(&http("https://api.example.test/x"), &perms, here()).is_ok());
}

#[test]
fn the_domain_is_taken_from_the_host_not_from_the_path() {
    // The allowed name appearing later in the URL must not pass the check.
    let perms = net_perms(true, &["example.test"]);
    let err =
        check_permissions(&http("https://evil.test/example.test"), &perms, here()).unwrap_err();
    assert!(err.contains("'evil.test' is not whitelisted"), "{err}");
}

#[test]
fn a_port_is_stripped_before_the_domain_is_matched() {
    let perms = net_perms(true, &["example.test"]);
    assert!(check_permissions(&http("http://example.test:8080/x"), &perms, here()).is_ok());
}

// --- Filesystem ------------------------------------------------------------

#[test]
fn a_read_inside_the_read_allow_list_is_permitted() {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("a.txt"), b"x").unwrap();
    let perms = fs_perms(&["."], &[]);
    let cmd = RasRpcCommand::FileRead {
        path: ws.path().join("a.txt"),
    };
    assert!(check_permissions(&cmd, &perms, ws.path()).is_ok());
}

#[test]
fn a_read_outside_the_read_allow_list_is_refused() {
    let ws = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.txt"), b"x").unwrap();
    let perms = fs_perms(&["."], &[]);
    let cmd = RasRpcCommand::FileRead {
        path: outside.path().join("secret.txt"),
    };
    let err = check_permissions(&cmd, &perms, ws.path()).unwrap_err();
    assert!(err.contains("read access to"), "{err}");
}

#[test]
fn a_write_outside_the_write_allow_list_is_refused() {
    let ws = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let perms = fs_perms(&["."], &["."]);
    let cmd = RasRpcCommand::FileWrite {
        path: outside.path().join("out.txt"),
        data: Vec::new(),
    };
    let err = check_permissions(&cmd, &perms, ws.path()).unwrap_err();
    assert!(err.contains("write access to"), "{err}");
}

#[test]
fn open_file_for_writing_consults_the_write_list_not_the_read_list() {
    let ws = tempfile::tempdir().unwrap();
    std::fs::write(ws.path().join("a.txt"), b"x").unwrap();
    // Readable, but nothing is writable.
    let perms = fs_perms(&["."], &[]);
    let cmd = RasRpcCommand::OpenFile {
        path: ws.path().join("a.txt"),
        writeable: true,
    };
    let err = check_permissions(&cmd, &perms, ws.path()).unwrap_err();
    assert!(err.contains("is not allowed"), "{err}");
}

#[test]
fn a_dot_rad_path_is_read_checked_like_any_other() {
    // Until AWU 996 the FileRead arm returned Ok for any path whose canonical
    // form contained the substring `.rad`, before the allow list was consulted
    // at all — so `.radicle` and `not.radical` were readable too (ADR-0002).
    // Nothing is exempt now.
    let ws = tempfile::tempdir().unwrap();
    let perms = fs_perms(&[], &[]);
    for name in [".rad/config.json", ".radicle/keys", "not.radical/secret"] {
        let cmd = RasRpcCommand::FileRead {
            path: ws.path().join(name),
        };
        let err = check_permissions(&cmd, &perms, ws.path()).unwrap_err();
        assert!(err.contains("read access to"), "{name}: {err}");
    }
}

#[test]
fn an_allow_pattern_outside_the_workspace_grants_nothing() {
    // A consequence of ADR-0002 worth stating in a test rather than in prose:
    // `has_path_permission` requires a target to match a pattern *and* to sit
    // under the workspace, so naming a directory outside the workspace in the
    // allow list grants nothing. `*` is the only way to reach outside it.
    let ws = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("f.txt"), b"x").unwrap();
    let cmd = RasRpcCommand::FileRead {
        path: outside.path().join("f.txt"),
    };

    let named = fs_perms(&[outside.path().to_str().unwrap()], &[]);
    assert!(check_permissions(&cmd, &named, ws.path()).is_err());

    let star = fs_perms(&["*"], &[]);
    assert!(check_permissions(&cmd, &star, ws.path()).is_ok());
}

#[test]
fn a_write_outside_the_workspace_is_refused_even_with_dot_rad_in_the_path() {
    // Until AWU 996 `has_path_permission` accepted a target that matched a
    // pattern and contained `.rad`, even outside the workspace, so a pattern
    // naming somewhere outside it became writable (ADR-0002).
    let ws = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let perms = fs_perms(&[], &[outside.path().to_str().unwrap()]);
    for name in [".rad_data/x", "data/x"] {
        let cmd = RasRpcCommand::FileWrite {
            path: outside.path().join(name),
            data: Vec::new(),
        };
        let err = check_permissions(&cmd, &perms, ws.path()).unwrap_err();
        assert!(err.contains("write access to"), "{name}: {err}");
    }
}

// --- Everything the gate does not name -------------------------------------

#[test]
fn a_command_the_gate_does_not_name_is_permitted() {
    // PINS CURRENT BEHAVIOUR (ROADMAP.md §4). `check_permissions` ends in
    // `_ => Ok(())`, so a command it does not match is allowed, and a new
    // variant of `RasRpcCommand` is allowed the day it is added. Rule 7 bans
    // the wildcard arm for exactly this reason.
    let perms = PermissionConfig::default();
    for cmd in [
        RasRpcCommand::CompleteTask,
        RasRpcCommand::GetRepoMap,
        RasRpcCommand::WriteStdout {
            text: "x".to_string(),
        },
    ] {
        assert!(
            check_permissions(&cmd, &perms, here()).is_ok(),
            "{cmd:?} is refused now — Rule 7's AWU should update this test"
        );
    }
}
