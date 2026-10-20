//! Which paths the pre-execution snapshot covers.
//!
//! Split out of `done.rs`, which is at the 300-line limit, and because the
//! derivation is the whole of what there is to test here — the call site around
//! it is an RPC send whose result is discarded.
//!
//! **The limit this imposes.** A rollback restores only what the calls named.
//! A shell command that modifies a file it does not mention in its arguments is
//! not covered, where a snapshot of `.` would have covered it. That is the
//! trade ADR-0007 took, and the other half of it is that a rollback never
//! removed a *created* file either — `restore_dir_all` copies and does not
//! delete — so the guarantee was already partial in the opposite direction.
use crate::digest::PATH_KEYS;
use crate::types::PendingToolCall;
use std::path::{Component, Path, PathBuf};

#[cfg(test)]
mod tests;

/// The paths a turn's pending calls name, for the snapshot taken before they
/// run.
///
/// Read from `path`, `file_path` and `filename` — the keys `digest.rs` already
/// reads to say which files a conversation touched, which is where this list
/// came from. An empty result means no snapshot is taken; the call site used to
/// pass `.` instead, and ADR-0007 has what that cost.
///
/// Only relative paths that stay inside the workspace. `take_snapshot` fails
/// the *whole* snapshot on a target whose workspace prefix it cannot strip, so
/// one absolute path would cost every other target its coverage. A path that
/// does not exist yet is kept: the host resolves the longest existing prefix
/// and then skips a target that is neither a file nor a directory, which is how
/// a file about to be created needs no special case.
pub(super) fn snapshot_targets(pending_calls: &[PendingToolCall]) -> Vec<PathBuf> {
    let mut targets: Vec<String> = Vec::new();

    for tc in pending_calls {
        let Ok(args) = serde_json::from_str::<serde_json::Value>(&tc.arguments) else {
            continue;
        };
        for key in PATH_KEYS {
            let Some(named) = args.get(key).and_then(|v| v.as_str()) else {
                continue;
            };
            if !is_inside_workspace(named) {
                continue;
            }
            if !targets.iter().any(|existing| existing == named) {
                targets.push(named.to_string());
            }
        }
    }

    targets.into_iter().map(PathBuf::from).collect()
}

/// Lexical, deliberately: this runs in the guest, which cannot see the
/// workspace to resolve against. A path that climbs out with `..` is refused
/// even if it would climb back in, because deciding that needs the thing the
/// guest does not have.
fn is_inside_workspace(named: &str) -> bool {
    let candidate = Path::new(named);
    !candidate.is_absolute()
        && !candidate
            .components()
            .any(|c| matches!(c, Component::ParentDir))
}
