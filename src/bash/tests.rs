//! `bash` as Freehand's: the group killed on a timeout or an interrupt, the output's
//! closing line, the refusals, and the middle cut.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustix::process::{Pid, test_kill_process};
use serde_json::json;

use super::{Bash, Ran, truncate_middle};
use crate::tests::scratch;

fn bash(dir: &Path, default_timeout_s: u64) -> Bash {
    Bash {
        workdir: dir.to_path_buf(),
        default_timeout_s,
        output_max_chars: 40_000,
    }
}

fn result(ran: std::io::Result<Ran>) -> String {
    match ran.expect("the command ran") {
        Ran::Refused(text) => text,
        Ran::Finished(finished) => finished.result,
        Ran::Interrupted => panic!("the command was interrupted"),
    }
}

/// Whether the process whose id the command wrote to `pid` is gone within two seconds,
/// time enough for an orphan to be reaped.
fn gone(pid_file: &Path) -> bool {
    let text = std::fs::read_to_string(pid_file).expect("the command wrote its child's id");
    let pid = Pid::from_raw(text.trim().parse().expect("an id")).expect("a positive id");
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline {
        if test_kill_process(pid).is_err() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// A command past its timeout is killed with its whole group, at once: a child it started
/// in the background is gone too, long before it would have ended, and the result says so.
#[test]
fn a_timeout_kills_the_group_and_leaves_no_descendant() {
    let dir = scratch::dir();
    let call = json!({"command": "sleep 10 & echo $! > child.pid; sleep 10", "timeout_s": 1});
    let started = Instant::now();
    let text = result(bash(&dir, 120).run(&call, &dir.join("out.txt"), &AtomicBool::new(false)));
    assert!(started.elapsed() < Duration::from_secs(4));
    assert_eq!(text, "[killed after 1s timeout]");
    assert!(gone(&dir.join("child.pid")));
}

/// A call that gives no timeout gets the default.
#[test]
fn the_default_timeout_applies_when_the_call_gives_none() {
    let dir = scratch::dir();
    let call = json!({"command": "sleep 5"});
    let started = Instant::now();
    let text = result(bash(&dir, 1).run(&call, &dir.join("out.txt"), &AtomicBool::new(false)));
    assert_eq!(text, "[killed after 1s timeout]");
    assert!(started.elapsed() < Duration::from_secs(4));
}

/// An interrupt kills the command and its group at once, and the call reports it.
#[test]
fn an_interrupt_kills_the_group() {
    let dir = scratch::dir();
    let interrupt = Arc::new(AtomicBool::new(false));
    let setter = Arc::clone(&interrupt);
    let thread = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        setter.store(true, Ordering::SeqCst);
    });
    let call = json!({"command": "sleep 10 & echo $! > child.pid; wait"});
    let started = Instant::now();
    let ran = bash(&dir, 120)
        .run(&call, &dir.join("out.txt"), &interrupt)
        .expect("the command ran");
    thread.join().expect("the setter finished");
    assert!(started.elapsed() < Duration::from_secs(4));
    assert_eq!(ran, Ran::Interrupted);
    assert!(gone(&dir.join("child.pid")));
}

/// Standard output and error are one stream, kept whole in the file under the command
/// line, and the result closes with the exit code.
#[test]
fn the_result_is_the_output_and_the_exit_code() {
    let dir = scratch::dir();
    let call = json!({"command": "echo out; echo err >&2; exit 3"});
    let output = dir.join("out.txt");
    let text = result(bash(&dir, 120).run(&call, &output, &AtomicBool::new(false)));
    assert!(text.starts_with("out\nerr\n[exit 3, "), "{text}");
    assert_eq!(
        std::fs::read_to_string(&output).expect("the file is read"),
        "$ echo out; echo err >&2; exit 3\nout\nerr\n"
    );
}

/// A command a signal ended reports the signal negated, as Python's return code does.
#[test]
fn a_signal_is_reported_as_a_negative_exit_code() {
    let dir = scratch::dir();
    let call = json!({"command": "kill -TERM $$"});
    let text = result(bash(&dir, 120).run(&call, &dir.join("out.txt"), &AtomicBool::new(false)));
    assert!(text.starts_with("[exit -15, "), "{text}");
}

/// Past 4,000,000 bytes, only the first and last 2,000,000 of the file are read, with a
/// marker between them that counts what was left out and names the file.
#[test]
fn a_huge_output_is_read_by_its_ends() {
    let dir = scratch::dir();
    let command = "head -c 4000010 /dev/zero | tr '\\0' a";
    let output = dir.join("out.txt");
    let wide = Bash {
        output_max_chars: 10_000_000,
        ..bash(&dir, 120)
    };
    let text = result(wide.run(
        &json!({"command": command}),
        &output,
        &AtomicBool::new(false),
    ));
    let omitted = format!("$ {command}\n").len() + 10;
    let marker = format!(
        "\n…[{omitted} bytes omitted here; full output: {}]…\n",
        output.display()
    );
    assert!(
        text.starts_with('a') && text.contains(&marker),
        "{}",
        text.len()
    );
    let prefix = format!("$ {command}\n").len();
    assert_eq!(
        text.matches('a').count(),
        4_000_000 - prefix + marker.matches('a').count()
    );
}

/// A call without a command, or with a timeout out of range or not a number, runs
/// nothing and says why.
#[test]
fn bad_arguments_run_nothing() {
    let dir = scratch::dir();
    let run =
        |call| result(bash(&dir, 120).run(&call, &dir.join("out.txt"), &AtomicBool::new(false)));
    assert!(
        run(json!({"cmd": "ls"}))
            .starts_with("bash: missing or invalid argument(s) command; nothing was run.")
    );
    assert_eq!(
        run(json!({"command": "ls", "timeout_s": 0})),
        "bash: timeout_s must be between 1 and 86400 seconds, got 0; the command was not run"
    );
    assert_eq!(
        run(json!({"command": "ls", "timeout_s": "soon"})),
        "bash: timeout_s must be a number of seconds; nothing was run"
    );
    assert!(!dir.join("out.txt").exists());
}

/// Past the limit, half of it is kept from each end and the marker names the file.
#[test]
fn the_middle_of_a_long_output_is_cut() {
    let path = Path::new("log/outputs/t001_c1.txt");
    assert_eq!(
        truncate_middle("abcdefghij", 4, path),
        "ab\n…[6 chars truncated; full output: log/outputs/t001_c1.txt]…\nij"
    );
    assert_eq!(truncate_middle("abcd", 4, path), "abcd");
}
