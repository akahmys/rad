//! Tests of the crate root, and of the test helper `scratch.rs` it includes.

#[path = "scratch.rs"]
mod scratch;

/// A file written in the test's directory is read back from it, and the directory is this
/// test's own: named after it, under `<target>/tmp`, `<target>` being the directory that
/// holds cargo's `CACHEDIR.TAG`, which a profile's directory does not.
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
}
