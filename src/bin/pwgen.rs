//! `pwgen` alias binary (feature: pwgen-alias). argv[0] auto-detect engages Strict mode.

fn main() -> std::process::ExitCode {
    rusty_pwgen::run()
}
