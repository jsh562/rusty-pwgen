//! US4 (Strict moreutils-Compat Mode, P2) integration tests.

mod common;

use assert_cmd::Command;
use common::{pwgen_alias_cmd, rusty_pwgen_cmd};

fn rusty_pwgen_strict() -> Command {
    let mut cmd = rusty_pwgen_cmd();
    cmd.arg("--strict");
    cmd
}

#[test]
fn strict_unknown_short_flag_byte_equal_stderr() {
    // FR-013 + FR-023 + SC-011: -x → first-error formatter.
    let output = rusty_pwgen_strict()
        .arg("-x")
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.trim_end_matches(['\r', '\n']),
        "rusty-pwgen: invalid option -- 'x'"
    );
}

#[test]
fn strict_unknown_long_flag_byte_equal_stderr() {
    let output = rusty_pwgen_strict()
        .arg("--foo")
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.trim_end_matches(['\r', '\n']),
        "rusty-pwgen: unknown option -- 'foo'"
    );
}

#[test]
fn strict_rejects_help_and_version() {
    // FR-013: Strict rejects --help and --version.
    let cases: &[(&str, &str)] = &[
        ("--help", "rusty-pwgen: unknown option -- 'help'"),
        ("--version", "rusty-pwgen: unknown option -- 'version'"),
    ];
    for (flag, expected) in cases {
        let output = rusty_pwgen_strict()
            .arg(flag)
            .assert()
            .failure()
            .get_output()
            .clone();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(stderr.trim_end_matches(['\r', '\n']), *expected);
    }
}

#[test]
fn strict_caps_conflict_last_wins() {
    // FR-015: Strict mode = last-wins for conflicting flag pairs.
    // -c -A → capitalize OFF (matches upstream).
    let output = rusty_pwgen_strict()
        .arg("-c")
        .arg("-A")
        .arg("12")
        .arg("20")
        .assert()
        .success()
        .get_output()
        .clone();
    for &b in &output.stdout {
        if b.is_ascii_whitespace() {
            continue;
        }
        assert!(
            !b.is_ascii_uppercase(),
            "uppercase '{}' should be absent with -c -A (last-wins → -A)",
            b as char
        );
    }
}

#[test]
fn strict_caps_conflict_reversed_last_wins() {
    // -A -c → capitalize ON (last-wins reversed).
    let output = rusty_pwgen_strict()
        .arg("-A")
        .arg("-c")
        .arg("12")
        .arg("100")
        .assert()
        .success()
        .get_output()
        .clone();
    let has_upper = output.stdout.iter().any(|b| b.is_ascii_uppercase());
    assert!(
        has_upper,
        "expected uppercase with -A -c (last-wins → -c); 100×12 sample"
    );
}

#[test]
fn strict_grouped_short_flags() {
    // Upstream pwgen accepts -syB as a group.
    let output = rusty_pwgen_strict()
        .arg("-syB")
        .arg("16")
        .arg("50")
        .assert()
        .success()
        .get_output()
        .clone();
    // -y → has symbols; -B → no l 1 0 O I.
    let has_symbol = output
        .stdout
        .iter()
        .any(|&b| !b.is_ascii_alphanumeric() && b.is_ascii_graphic());
    assert!(has_symbol, "grouped -y should enable symbols");
    for &b in &output.stdout {
        if b.is_ascii_whitespace() {
            continue;
        }
        assert!(!b"l1O0I".contains(&b));
    }
}

#[test]
fn strict_positional_length_count() {
    // Strict accepts `pwgen 12 5` → 5 12-char passwords.
    let output = rusty_pwgen_strict()
        .arg("12")
        .arg("5")
        .assert()
        .success()
        .get_output()
        .clone();
    let s = std::str::from_utf8(&output.stdout).unwrap();
    let lines: Vec<&str> = s.lines().collect();
    assert_eq!(lines.len(), 5);
    for line in &lines {
        assert_eq!(line.len(), 12);
    }
}

#[test]
fn strict_n_flag_wins_over_positional() {
    // FR-011: -N takes precedence in Strict too.
    let output = rusty_pwgen_strict()
        .arg("-N")
        .arg("3")
        .arg("12")
        .arg("99")
        .assert()
        .success()
        .get_output()
        .clone();
    let s = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(s.lines().count(), 3, "-N=3 should win over positional 99");
}

#[test]
fn strict_via_env_var() {
    // FR-022: RUSTY_PWGEN_STRICT=1 engages Strict on the rusty-pwgen binary.
    let mut cmd = Command::cargo_bin("rusty-pwgen").expect("binary built");
    cmd.env("RUSTY_PWGEN_STRICT", "1");
    cmd.env("RUSTY_PWGEN_TEST_FORCE_NOT_TTY", "1");
    cmd.arg("--help");
    let output = cmd.assert().failure().get_output().clone();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.trim_end_matches(['\r', '\n']),
        "rusty-pwgen: unknown option -- 'help'",
        "FR-022: RUSTY_PWGEN_STRICT=1 engages Strict; --help → unknown option"
    );
}

#[test]
fn strict_via_argv0_pwgen_alias() {
    // FR-022: invoked as `pwgen` (via pwgen-alias feature) auto-engages Strict.
    let output = pwgen_alias_cmd()
        .arg("--help")
        .assert()
        .failure()
        .get_output()
        .clone();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        stderr.trim_end_matches(['\r', '\n']),
        "rusty-pwgen: unknown option -- 'help'",
        "FR-022: pwgen binary auto-engages Strict; --help → unknown option"
    );
}

#[test]
fn strict_no_strict_overrides_env() {
    // Precedence: --no-strict > RUSTY_PWGEN_STRICT.
    let mut cmd = Command::cargo_bin("rusty-pwgen").expect("binary built");
    cmd.env("RUSTY_PWGEN_STRICT", "1");
    cmd.env("RUSTY_PWGEN_TEST_FORCE_NOT_TTY", "1");
    cmd.arg("--no-strict");
    cmd.arg("--help");
    let output = cmd.assert().success().get_output().clone();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("rusty-pwgen") || stdout.contains("Usage"),
        "Default mode --help should produce clap help; got: {stdout:?}"
    );
}
