# Changelog

All notable changes to `rusty-pwgen` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-05-23

### Added

- CLI binary `rusty-pwgen`: generate pronounceable or random passwords from the OS CSPRNG (Rust port of Theodore Ts'o's pwgen).
- Two generation modes: **pronounceable** (default, phoneme-driven alternation) and **secure** (`-s`, uniform random sampling).
- Full upstream flag surface: `-c`/`-A` capitalize, `-n`/`-0` numerals, `-y` symbols, `-s` secure, `-B` ambiguous filter, `-v` no-vowels (implies `-s`), `-1` one column, `-C` force columns, `-N <count>`, `-r <chars>` (implies `-s`), `-H <file>[#suffix]` reproducible mode.
- Reproducible mode (`-H`): `SHA256(file_bytes ++ "#" ++ suffix_bytes)` → 32-byte ChaCha20Rng seed → deterministic output. Chain locked at v0.1.0; any future change is a MAJOR bump.
- TTY detection (`std::io::IsTerminal`) + columnar output formatting on TTY; single-column when piped. Default count is dynamic (1 piped / ~160 on TTY).
- Strict moreutils-compatibility mode via `--strict`, `RUSTY_PWGEN_STRICT=1`, or invocation as `pwgen` (via `pwgen-alias` Cargo feature). Last-wins conflict resolution + byte-equal upstream stderr.
- Public Rust library API: `PwgenBuilder` (chain methods with `#[must_use]`, validation at `build()` time) → `Pwgen::{generate_one, generate_n, iter}` covering one-shot, batch, and streaming use cases.
- Library-without-binary build: `default-features = false` drops clap, clap_complete, anyhow, terminal_size from the dep tree.
- Cross-platform binary distribution: Linux x86_64/aarch64, macOS x86_64/aarch64, Windows x86_64 via `cargo-binstall`.

### Security posture

- **OS CSPRNG**: `rand::rngs::OsRng` → `getrandom` → Linux `getrandom(2)` / Windows `BCryptGenRandom` / macOS `CCRandomGenerateBytes`. Implements `CryptoRng` marker.
- **`-H` reproducible mode is NOT cryptographically appropriate for high-value secrets** — output is deterministic. Disclaimer appears in `--help`, README, and `docs/COMPATIBILITY.md`.
- **Pronounceable mode** trades entropy for memorability (≈30-32 bits at length 8). Use `-s` when memorability isn't required.
- `cargo audit` clean release gate.
- `cargo deny check licenses` release gate prevents transitive GPL/AGPL contamination.

### MSRV

Minimum supported Rust version: **1.85** (edition 2024 floor).

### Known limitations at v0.1.0

- **No "naughty word" filter** (upstream's optional compile-time substring blocklist is omitted; forward-review candidate).
- **No `--secure-source`** (the `/dev/random` vs `/dev/urandom` toggle is meaningless on modern kernels; we always use `OsRng`).
- **No `-a/--alt-phonics`** (legacy upstream no-op).
- **Windows console-host divergence** (mintty / Git Bash): `terminal_size` may return None; we fall back to 80 columns. Same behavior class as the prior rusty-vipe + rusty-pee Windows-console caveats.

### Verified

- Tests passing on Rust 1.85 (MSRV) and current stable.
- Clippy strict (`-D warnings`) clean.
- rustfmt clean.
- `cargo audit` clean.
- Library API consumable with `default-features = false`.

### Compatibility statement

A full Compatibility Matrix lives at [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md).

[Unreleased]: https://github.com/jsh562/rusty-pwgen/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/jsh562/rusty-pwgen/releases/tag/v0.1.0
