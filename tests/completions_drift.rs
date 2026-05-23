//! US7 (Shell Completions, P3) drift tests + Strict-mode rejection.

use clap::CommandFactory;
use clap_complete::Shell;
use rusty_pwgen::cli::Cli;
use std::fs;
use std::path::PathBuf;

fn generate(shell: Shell) -> Vec<u8> {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    let mut out: Vec<u8> = Vec::new();
    clap_complete::generate(shell, &mut cmd, name, &mut out);
    normalize(&out)
}

fn normalize(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().copied().filter(|b| *b != b'\r').collect()
}

fn committed(filename: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("completions")
        .join(filename);
    let bytes =
        fs::read(&path).unwrap_or_else(|e| panic!("committed completion missing at {path:?}: {e}"));
    normalize(&bytes)
}

#[test]
fn drift_bash() {
    assert_eq!(
        committed("rusty-pwgen.bash"),
        generate(Shell::Bash),
        "bash completion drift — regenerate with `cargo run -- completions bash > completions/rusty-pwgen.bash`"
    );
}

#[test]
fn drift_zsh() {
    assert_eq!(
        committed("_rusty-pwgen"),
        generate(Shell::Zsh),
        "zsh completion drift — regenerate"
    );
}

#[test]
fn drift_fish() {
    assert_eq!(
        committed("rusty-pwgen.fish"),
        generate(Shell::Fish),
        "fish completion drift — regenerate"
    );
}

#[test]
fn drift_powershell() {
    assert_eq!(
        committed("rusty-pwgen.ps1"),
        generate(Shell::PowerShell),
        "powershell completion drift — regenerate"
    );
}

#[test]
fn strict_mode_does_not_expose_completions_subcommand() {
    // US7 AS2 + FR-013: Strict mode does not expose the `completions`
    // subcommand. Upstream pwgen has no subcommands — `completions` reaches
    // the Strict argv parser as an unparseable positional (not an integer),
    // gets ignored, and rusty-pwgen falls through to default password
    // generation. The key assertion is that stdout is NOT a bash completion
    // script (no shebang, no compdef directive).
    let mut cmd = assert_cmd::Command::cargo_bin("rusty-pwgen").expect("binary built");
    cmd.env_remove("RUSTY_PWGEN_STRICT");
    cmd.env("RUSTY_PWGEN_TEST_FORCE_NOT_TTY", "1");
    cmd.arg("--strict").arg("completions").arg("bash");
    let output = cmd.assert().success().get_output().clone();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("#!/")
            && !stdout.contains("compdef")
            && !stdout.contains("_rusty_pwgen()"),
        "Strict mode must NOT emit a completion script; got {stdout:?}"
    );
}
