//! Shared test harness helpers.

#![allow(dead_code)]

use assert_cmd::Command;

/// Build a rusty-pwgen Command with deterministic env state — strips
/// ambient RUSTY_PWGEN_* env vars except those a test sets explicitly.
pub fn rusty_pwgen_cmd() -> Command {
    let mut cmd = Command::cargo_bin("rusty-pwgen").expect("binary built");
    cmd.env_remove("RUSTY_PWGEN_STRICT");
    cmd.env_remove("RUSTY_PWGEN_TEST_COLUMNS");
    cmd.env_remove("RUSTY_PWGEN_TEST_FORCE_TTY");
    cmd.env_remove("RUSTY_PWGEN_TEST_FORCE_NOT_TTY");
    // Force the binary into "not a TTY" mode by default so tests get
    // deterministic single-column output unless they override.
    cmd.env("RUSTY_PWGEN_TEST_FORCE_NOT_TTY", "1");
    cmd
}

/// Same as `rusty_pwgen_cmd` but for the `pwgen` alias binary.
pub fn pwgen_alias_cmd() -> Command {
    let mut cmd = Command::cargo_bin("pwgen").expect("pwgen-alias binary built");
    cmd.env_remove("RUSTY_PWGEN_STRICT");
    cmd.env_remove("RUSTY_PWGEN_TEST_COLUMNS");
    cmd.env_remove("RUSTY_PWGEN_TEST_FORCE_TTY");
    cmd.env_remove("RUSTY_PWGEN_TEST_FORCE_NOT_TTY");
    cmd.env("RUSTY_PWGEN_TEST_FORCE_NOT_TTY", "1");
    cmd
}

/// Assert that every byte of `bytes` is ASCII (FR-010).
pub fn assert_only_ascii(bytes: &[u8]) {
    for &b in bytes {
        assert!(
            b.is_ascii(),
            "non-ASCII byte {b:#x} in output: {:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}
