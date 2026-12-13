//! The model's one tool, `bash`. After Freehand's `invalid_arguments` and `tool_bash`
//! (`runtime/agent.py`, 67a9683), as ADR-0013's 2026-12-13 amendment records them: each
//! command runs as `bash -lc` in a process group of its own, its output in a file, and is
//! killed with its group on a timeout or an interrupt. A job the model detaches itself
//! outlives the command.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, kill_process_group};
use serde_json::Value;

/// The seconds a command runs when the call gives none, Freehand's `bash_timeout_s`.
pub const DEFAULT_TIMEOUT_S: u64 = 120;
/// The characters of output the model is shown, Freehand's `tool_output_max_chars`.
pub const OUTPUT_MAX_CHARS: usize = 40_000;
const MAX_TIMEOUT_S: f64 = 86_400.0;
const WHOLE_BYTES: u64 = 4_000_000;
const EDGE_BYTES: u64 = 2_000_000;
const POLL: Duration = Duration::from_millis(10);

/// Where commands run and how much of their output is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bash {
    /// The directory a command starts in.
    pub workdir: PathBuf,
    /// The seconds a command runs when the call gives none.
    pub default_timeout_s: u64,
    /// The characters of output shown before the middle is cut.
    pub output_max_chars: usize,
}

/// How a call ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Ran {
    /// Nothing ran; why, which is the result the model is given.
    Refused(String),
    /// The command ended or was killed on its timeout.
    Finished(Finished),
    /// The person interrupted it; the command and its group were killed.
    Interrupted,
}

/// A command that ended or was killed on its timeout.
#[derive(Debug, Clone, PartialEq)]
pub struct Finished {
    /// The result the model is given: the output and a closing line.
    pub result: String,
    /// The exit code, a signal's negated.
    pub exit_code: i32,
    /// Whether its timeout killed it.
    pub killed: bool,
    /// How long it ran, in seconds to the tenth.
    pub duration_s: f64,
    /// The characters of its output, before the middle cut.
    pub chars: usize,
}

impl Bash {
    /// Runs the call's `command`, writing its output to `output`, until it exits, its
    /// timeout passes, or `interrupt` is set.
    ///
    /// # Errors
    ///
    /// An I/O error from starting, waiting for or killing the command, or from its file.
    pub fn run(&self, args: &Value, output: &Path, interrupt: &AtomicBool) -> std::io::Result<Ran> {
        let (command, timeout) = match arguments(args) {
            Ok(parsed) => parsed,
            Err(refused) => return Ok(Ran::Refused(refused)),
        };
        let timeout = match timeout.map_or(Ok(Duration::from_secs(self.default_timeout_s)), seconds)
        {
            Ok(timeout) => timeout,
            Err(refused) => return Ok(Ran::Refused(refused)),
        };
        let mut file = File::create(output)?;
        file.write_all(format!("$ {command}\n").as_bytes())?;
        let started = Instant::now();
        let mut child = spawn(&command, &self.workdir, &file)?;
        let Some((status, killed)) = wait(&mut child, started + timeout, interrupt)? else {
            return Ok(Ran::Interrupted);
        };
        let elapsed = started.elapsed();
        let text = read(output)?;
        let text = text
            .strip_prefix(&format!("$ {command}\n"))
            .unwrap_or(&text);
        let shown = truncate_middle(text, self.output_max_chars, output);
        let tail = if killed {
            format!("[killed after {}s timeout]", timeout.as_secs())
        } else {
            format!("[exit {}, {:.1}s]", code(status), elapsed.as_secs_f64())
        };
        let body = if shown.trim().is_empty() {
            String::new()
        } else {
            format!("{}\n", shown.trim_end_matches('\n'))
        };
        Ok(Ran::Finished(Finished {
            result: body + &tail,
            exit_code: code(status),
            killed,
            duration_s: (elapsed.as_secs_f64() * 10.0).round() / 10.0,
            chars: text.chars().count(),
        }))
    }
}

/// The command and the timeout as the call gave them, or why nothing runs.
fn arguments(args: &Value) -> Result<(String, Option<f64>), String> {
    let Some(command) = args.get("command").and_then(Value::as_str) else {
        return Err(format!(
            "bash: missing or invalid argument(s) command; nothing was run. Received: {}",
            args.to_string().chars().take(500).collect::<String>()
        ));
    };
    let timeout = match args.get("timeout_s") {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => n.as_f64(),
        Some(Value::String(s))
            if !s.trim().is_empty() && s.trim().chars().all(|c| c.is_ascii_digit()) =>
        {
            s.trim().parse::<f64>().ok()
        }
        Some(_) => {
            return Err("bash: timeout_s must be a number of seconds; nothing was run".to_owned());
        }
    };
    Ok((command.to_owned(), timeout))
}

/// Whole seconds between 1 and 86,400, the fraction dropped, as Freehand's `int(float())`.
fn seconds(given: f64) -> Result<Duration, String> {
    let whole = given.trunc();
    if (1.0..=MAX_TIMEOUT_S).contains(&whole) {
        Ok(Duration::from_secs_f64(whole))
    } else {
        Err(format!(
            "bash: timeout_s must be between 1 and 86400 seconds, got {whole}; the command was not run"
        ))
    }
}

/// `bash -lc command` in a group of its own, stdin closed, stdout and stderr to `file`;
/// `sh` where there is no `bash`.
fn spawn(command: &str, workdir: &Path, file: &File) -> std::io::Result<Child> {
    std::fs::create_dir_all(workdir)?;
    let start = |shell: &str| -> std::io::Result<Child> {
        Command::new(shell)
            .arg("-lc")
            .arg(command)
            .current_dir(workdir)
            .stdin(Stdio::null())
            .stdout(file.try_clone()?)
            .stderr(file.try_clone()?)
            .process_group(0)
            .spawn()
    };
    match start("bash") {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => start("sh"),
        other => other,
    }
}

/// The command's status and whether its timeout killed it, or `None` when an interrupt
/// did. Polled until `deadline`, which bounds the loop.
fn wait(
    child: &mut Child,
    deadline: Instant,
    interrupt: &AtomicBool,
) -> std::io::Result<Option<(ExitStatus, bool)>> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some((status, false)));
        }
        if interrupt.load(Ordering::SeqCst) {
            kill_group(child)?;
            child.wait()?;
            return Ok(None);
        }
        if Instant::now() >= deadline {
            kill_group(child)?;
            return Ok(Some((child.wait()?, true)));
        }
        std::thread::sleep(POLL);
    }
}

/// `SIGKILL` to the command's whole group. A group already gone is not an error.
fn kill_group(child: &Child) -> std::io::Result<()> {
    match kill_process_group(Pid::from_child(child), Signal::KILL) {
        Ok(()) => Ok(()),
        Err(e) if e == rustix::io::Errno::SRCH => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// The exit code, or the negated signal that ended the command, as Python reports it.
fn code(status: ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt;
    status
        .code()
        .or_else(|| status.signal().map(|s| -s))
        .unwrap_or(-1)
}

/// The output file, past 4,000,000 bytes only its first and last 2,000,000.
fn read(path: &Path) -> std::io::Result<String> {
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let mut raw = Vec::new();
    if size <= WHOLE_BYTES {
        file.read_to_end(&mut raw)?;
    } else {
        Read::by_ref(&mut file)
            .take(EDGE_BYTES)
            .read_to_end(&mut raw)?;
        let note = format!(
            "\n…[{} bytes omitted here; full output: {}]…\n",
            size.saturating_sub(WHOLE_BYTES),
            path.display()
        );
        raw.extend_from_slice(note.as_bytes());
        file.seek(SeekFrom::Start(size.saturating_sub(EDGE_BYTES)))?;
        file.read_to_end(&mut raw)?;
    }
    Ok(String::from_utf8_lossy(&raw).into_owned())
}

/// `text` with its middle replaced by a marker naming `path` when it is longer than
/// `limit` characters, half the limit kept from each end.
#[must_use]
pub fn truncate_middle(text: &str, limit: usize, path: &Path) -> String {
    let count = text.chars().count();
    if limit == 0 || count <= limit {
        return text.to_owned();
    }
    let head = limit / 2;
    let tail = limit - head;
    let removed = count - head - tail;
    let first: String = text.chars().take(head).collect();
    let last: String = text.chars().skip(count - tail).collect();
    format!(
        "{first}\n…[{removed} chars truncated; full output: {}]…\n{last}",
        path.display()
    )
}

#[cfg(test)]
mod tests;
