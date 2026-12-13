//! The running test's own directory for the files it writes (TESTING.md T15), declared
//! once by the crate root's `tests.rs` and used by every test that writes, so that tests
//! run in parallel never share a file. No other file names `CARGO_TARGET_TMPDIR` or calls `temp_dir(`
//! (`scripts/audit/source.py`).
//!
//! After brodo's, which reads `CARGO_TARGET_TMPDIR`. Cargo sets none for the unit tests in
//! `src/`, so the directory is found from the test binary instead (ADR-0012).

use std::path::PathBuf;

/// `<target>/tmp`, then the test binary's crate, then the running test, made empty: what
/// an earlier run left there is removed, so that a test reads only what it wrote.
///
/// A test binary is `<target>/<profile>/deps/<name>`, so `<target>` is three levels above
/// it, and `<target>/tmp` is where cargo puts `CARGO_TARGET_TMPDIR` for the tests it does
/// set it for; it follows `CARGO_TARGET_DIR` and a copy of the tree. The test harness names
/// each test's thread after the test, its module path joined by `::`, with one thread or
/// many; `::` is written `-`, which every system's paths take.
pub(crate) fn dir() -> PathBuf {
    let exe = std::env::current_exe().expect("the test binary's path is known");
    let target = exe
        .ancestors()
        .nth(3)
        .expect("the test binary is three levels below the target directory");
    let krate = module_path!().split("::").next().unwrap_or("tests");
    let current = std::thread::current();
    let test = current
        .name()
        .expect("scratch::dir is called on a test's own thread");
    let dir = target.join("tmp").join(krate).join(test.replace("::", "-"));
    match std::fs::remove_dir_all(&dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => panic!("{}: {e}", dir.display()),
        Ok(()) | Err(_) => {}
    }
    std::fs::create_dir_all(&dir).expect("the test's directory is made");
    dir
}
