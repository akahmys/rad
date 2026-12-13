//! Tests of the crate root, and the test helpers every module's tests use, declared once
//! here, since a file loaded as a module twice fails `clippy::duplicate_mod`.

#[path = "fake.rs"]
pub(crate) mod fake;
#[path = "fixture.rs"]
pub(crate) mod fixture;
#[path = "scratch.rs"]
pub(crate) mod scratch;

/// A file written in the test's directory is read back from it, and the directory is this
/// test's own: named after it, under `<target>/tmp`, `<target>` being the directory that
/// holds cargo's `CACHEDIR.TAG`, which a profile's directory does not. Asked for again, it
/// is emptied, so that a run never reads what an earlier one left.
#[test]
fn scratch_dir_is_the_tests_own() {
    let dir = scratch::dir();
    let file = dir.join("probe.txt");
    std::fs::write(&file, "scratch").expect("the file is written");
    assert_eq!(
        std::fs::read_to_string(&file).expect("the file is read"),
        "scratch"
    );
    assert!(
        dir.ends_with("tmp/rad/tests-scratch_dir_is_the_tests_own"),
        "{}",
        dir.display()
    );
    let target = dir
        .ancestors()
        .nth(3)
        .expect("the directory is three levels below the target");
    assert!(target.join("CACHEDIR.TAG").is_file(), "{}", dir.display());
    assert_eq!(scratch::dir(), dir);
    assert!(!file.exists(), "what an earlier run left is removed");
}
