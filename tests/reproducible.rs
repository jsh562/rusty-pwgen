//! US6 (Reproducible Mode `-H`, P2) integration tests.

mod common;

use common::rusty_pwgen_cmd;
use std::fs;

#[test]
fn reproducible_same_seed_same_suffix_yields_identical_output() {
    // SC-014: -H seedfile#42 invoked twice → byte-identical output.
    let tmpdir = tempfile::tempdir().unwrap();
    let seedfile = tmpdir.path().join("seed.txt");
    fs::write(&seedfile, b"some-fixture-content").unwrap();
    let spec = format!("{}#42", seedfile.display());

    let a = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&spec)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&spec)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        a, b,
        "same seed file + suffix → identical output across runs"
    );
}

#[test]
fn reproducible_different_suffix_differs() {
    let tmpdir = tempfile::tempdir().unwrap();
    let seedfile = tmpdir.path().join("seed.txt");
    fs::write(&seedfile, b"some-fixture-content").unwrap();

    let spec_a = format!("{}#42", seedfile.display());
    let spec_b = format!("{}#43", seedfile.display());

    let a = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&spec_a)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&spec_b)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_ne!(a, b, "different suffix → different output");
}

#[test]
fn reproducible_no_suffix_vs_with_empty_suffix_differ() {
    // FR-028: `<file>` and `<file>#` are DISTINCT (the former omits the `#` byte;
    // the latter appends `#` then zero suffix bytes).
    let tmpdir = tempfile::tempdir().unwrap();
    let seedfile = tmpdir.path().join("seed.txt");
    fs::write(&seedfile, b"content").unwrap();

    let no_suffix = seedfile.display().to_string();
    let empty_suffix = format!("{}#", seedfile.display());

    let a = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&no_suffix)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = rusty_pwgen_cmd()
        .arg("-H")
        .arg(&empty_suffix)
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_ne!(
        a, b,
        "<file> vs <file># must produce distinct output per FR-028"
    );
}

#[test]
fn reproducible_missing_file_exits_1_with_clear_message() {
    // FR-030 / SC-014: missing file → exit 1 with "seed file '<path>' not found" stderr.
    let output = rusty_pwgen_cmd()
        .arg("-H")
        .arg("/tmp/definitely-not-a-real-pwgen-seed-file-xyz")
        .arg("12")
        .arg("1")
        .assert()
        .failure()
        .get_output()
        .clone();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("seed file") && stderr.contains("not found"),
        "expected 'seed file ... not found'; got {stderr:?}"
    );
}

#[test]
fn reproducible_via_stdin() {
    // FR-029: -H - reads from stdin.
    let a = rusty_pwgen_cmd()
        .arg("-H")
        .arg("-")
        .arg("12")
        .arg("5")
        .write_stdin("identical-stdin-payload")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = rusty_pwgen_cmd()
        .arg("-H")
        .arg("-")
        .arg("12")
        .arg("5")
        .write_stdin("identical-stdin-payload")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(a, b, "-H - with same stdin → same output");
}

#[test]
fn reproducible_stdin_vs_equivalent_file_byte_identical() {
    // FR-067 equivalence requirement: `-H -` reading bytes B and `-H file` where
    // file contains bytes B (with the same #suffix) MUST yield byte-identical output.
    let payload = b"some-bytes-here";
    let tmpdir = tempfile::tempdir().unwrap();
    let seedfile = tmpdir.path().join("seed.txt");
    fs::write(&seedfile, payload).unwrap();

    let from_file = rusty_pwgen_cmd()
        .arg("-H")
        .arg(seedfile.display().to_string())
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let from_stdin = rusty_pwgen_cmd()
        .arg("-H")
        .arg("-")
        .arg("12")
        .arg("5")
        .write_stdin(&payload[..])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(
        from_file, from_stdin,
        "FR-067: -H file and -H - with same bytes must produce identical output"
    );
}

#[test]
fn reproducible_empty_stdin_is_well_defined() {
    // Edge case: empty stdin → SHA256 of empty bytes (well-known constant).
    let a = rusty_pwgen_cmd()
        .arg("-H")
        .arg("-")
        .arg("12")
        .arg("3")
        .write_stdin("")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let b = rusty_pwgen_cmd()
        .arg("-H")
        .arg("-")
        .arg("12")
        .arg("3")
        .write_stdin("")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(a, b, "empty stdin → deterministic output");
}
