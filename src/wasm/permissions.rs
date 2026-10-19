use crate::config::PermissionConfig;
use crate::ipc::RasRpcCommand;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

fn clean_path(path: &Path) -> PathBuf {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::ParentDir => {
                if let Some(last) = components.last() {
                    match last {
                        std::path::Component::RootDir | std::path::Component::Prefix(_) => {}
                        _ => {
                            components.pop();
                        }
                    }
                }
            }
            std::path::Component::Normal(c) => {
                components.push(std::path::Component::Normal(c));
            }
            std::path::Component::CurDir => {}
            std::path::Component::Prefix(p) => {
                components.push(std::path::Component::Prefix(p));
            }
            std::path::Component::RootDir => {
                components.clear();
                components.push(std::path::Component::RootDir);
            }
        }
    }
    components.iter().collect::<PathBuf>()
}

/// Expands `~`, resolves `path` against `workspace` when it is relative, and
/// canonicalises as much of it as exists. A path that does not exist yet is
/// resolved as far as its nearest existing ancestor, so it can still be checked
/// against the sandbox.
#[must_use]
pub fn canonicalize_path(path: &Path, workspace: &Path) -> PathBuf {
    let expanded = crate::config::expand_tilde(&path.to_string_lossy());
    let absolute_target = if expanded.is_absolute() {
        expanded.clone()
    } else {
        workspace.join(&expanded)
    };

    let cleaned_target = clean_path(&absolute_target);

    if let Ok(canonical) = cleaned_target.canonicalize() {
        canonical
    } else {
        let mut current = cleaned_target.as_path();
        while !current.exists() {
            if let Some(parent) = current.parent() {
                current = parent;
            } else {
                break;
            }
        }
        if current.exists() {
            if let Ok(canonical_parent) = current.canonicalize() {
                if let Ok(relative) = cleaned_target.strip_prefix(current) {
                    canonical_parent.join(relative)
                } else {
                    cleaned_target.clone()
                }
            } else {
                cleaned_target.clone()
            }
        } else {
            cleaned_target.clone()
        }
    }
}

fn has_path_permission(path: &Path, allowed_patterns: &[String], workspace: &Path) -> bool {
    let canonical_target = canonicalize_path(path, workspace);

    let canonical_workspace = match workspace.canonicalize() {
        Ok(p) => p,
        Err(_) => clean_path(workspace),
    };

    for pattern in allowed_patterns {
        if pattern == "*" {
            return true;
        }
        // The same resolution the target gets, so a pattern and a target are
        // never compared after different treatment.
        let canonical_pattern = canonicalize_path(Path::new(pattern), workspace);

        if canonical_target.starts_with(&canonical_pattern)
            && canonical_target.starts_with(&canonical_workspace)
        {
            return true;
        }
    }
    false
}

/// Whether a bash command may run at all: the `execution` block's own decision,
/// so `SpawnBashProcess` and `OpenProcess` reach it without one calling the
/// other.
///
/// # Errors
/// Returns an error when there is no `execution` block, when `allow_bash` is
/// false, when the command contains a blocked pattern, or when a non-empty
/// `allow_commands` does not match it.
fn check_execution(perms: &PermissionConfig, command: &str) -> Result<(), String> {
    let exec_config = perms
        .execution
        .as_ref()
        .ok_or("Execution permission denied: no execution config")?;
    if !exec_config.allow_bash {
        return Err("Execution permission denied: allow_bash is false".to_string());
    }

    // The block list is consulted first, so a blocked pattern outranks any
    // allow entry that would also match.
    for blocked in &exec_config.block_commands {
        if command.contains(blocked) {
            return Err(format!(
                "Execution permission denied: command contains blocked pattern '{blocked}'"
            ));
        }
    }

    if exec_config.allow_commands.is_empty() {
        return Ok(());
    }
    let allowed = exec_config.allow_commands.iter().any(|allowed_cmd| {
        allowed_cmd == "*" || command.starts_with(allowed_cmd) || command.contains(allowed_cmd)
    });
    if allowed {
        Ok(())
    } else {
        Err("Execution permission denied: command is not whitelisted".to_string())
    }
}

/// A URL's host, without its scheme, path or port.
///
/// Written with `split` rather than byte indexing: the URL comes from a module,
/// and `CODING.md`'s ban on indexing untrusted input is there so a boundary like
/// this cannot be got wrong.
fn url_host(url: &str) -> &str {
    let after_scheme = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = after_scheme.split('/').next().unwrap_or(after_scheme);
    host.split(':').next().unwrap_or(host)
}

/// Whether a URL may be reached: the `network` block's own decision.
///
/// # Errors
/// Returns an error when there is no `network` block, when `allow_network` is
/// false, or when a non-empty `allow_domains` matches neither the host nor a
/// parent of it.
fn check_network(perms: &PermissionConfig, url: &str) -> Result<(), String> {
    let net_config = perms
        .network
        .as_ref()
        .ok_or("Network permission denied: no network config")?;
    if !net_config.allow_network {
        return Err("Network permission denied: allow_network is false".to_string());
    }

    if net_config.allow_domains.is_empty() {
        return Ok(());
    }
    let domain = url_host(url);
    let allowed = net_config.allow_domains.iter().any(|allowed_domain| {
        allowed_domain == "*"
            || domain == allowed_domain
            || domain.ends_with(&format!(".{allowed_domain}"))
    });
    if allowed {
        Ok(())
    } else {
        Err(format!(
            "Network permission denied: domain '{domain}' is not whitelisted"
        ))
    }
}

/// Verifies whether the given command is allowed based on the `PermissionConfig`.
///
/// # Errors
///
/// Returns an error if the capability check fails or the action is denied.
pub fn check_permissions(
    cmd: &RasRpcCommand,
    perms: &PermissionConfig,
    workspace: &Path,
) -> Result<(), String> {
    match cmd {
        RasRpcCommand::SpawnBashProcess { command } | RasRpcCommand::OpenProcess { command } => {
            check_execution(perms, command)
        }
        RasRpcCommand::OpenFile { path, writeable } => {
            let list = if *writeable {
                &perms.fs_write_allow
            } else {
                &perms.fs_read_allow
            };
            if has_path_permission(path, list, workspace) {
                Ok(())
            } else {
                Err(format!(
                    "File permission denied: access to '{}' is not allowed",
                    path.display()
                ))
            }
        }
        RasRpcCommand::FileRead { path } | RasRpcCommand::ListDir { path } => {
            if has_path_permission(path, &perms.fs_read_allow, workspace) {
                Ok(())
            } else {
                Err(format!(
                    "File permission denied: read access to '{}' is not allowed",
                    path.display()
                ))
            }
        }
        RasRpcCommand::FileWrite { path, .. } | RasRpcCommand::FileEditPatch { path, .. } => {
            if has_path_permission(path, &perms.fs_write_allow, workspace) {
                Ok(())
            } else {
                Err(format!(
                    "File permission denied: write access to '{}' is not allowed",
                    path.display()
                ))
            }
        }
        RasRpcCommand::OpenHttpStream { url, .. } => check_network(perms, url),
        _ => Ok(()),
    }
}
