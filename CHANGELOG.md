# Changelog

All notable changes to `rusty-pwgen` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-05-26

### Added (additive only — no v0.1.x behavior changed)

- Portfolio-wide [Cargo Features Convention](https://github.com/jsh562/rustylib/blob/main/specs/adrs/0006-cargo-features-convention-for-portfolio-ports.md)
  layout per ADR-0006 + `project-instructions.md` §Cargo Feature Surface. rusty-pwgen applies the minimum convention as a **single-capability port** per spec 00011 §Scope Edge Cases.
- New umbrella features (all `["cli"]` composition for this single-cap port):
  - `full` — kitchen-sink umbrella per FR-002
  - `pwgen-classic` — required `<port>-classic` umbrella per FR-004; pwgen 2.08 drop-in replacement
  - `pwgen-minimal` — preset bundle per FR-007; explicit minimal-CLI semantic alias
- `default` now aliases to `full` instead of directly to `cli`. Resolved dependency set is identical (`full = ["cli"]`); no observable change for any consumer.
- See [`docs/feature-layout.md`](docs/feature-layout.md) for the zero-leaf rationale.

All v0.1.x feature names are preserved verbatim with identical compositions. `cli = ["dep:clap", "dep:clap_complete", "dep:anyhow", "dep:terminal_size"]` is unchanged. `pwgen-alias = ["cli"]` is unchanged. `bench = ["dep:criterion"]` is unchanged. Library consumers using `default-features = false` get the same CLI-stripped build. Users running `cargo install rusty-pwgen --features pwgen-alias` continue to work unchanged. Users running `cargo bench --features bench` continue to work unchanged. The `-H` reproducible-mode chain (SHA256 + ChaCha20Rng) remains locked at v0.1.0 — byte-for-byte identical output for any stored seed file.

### Notes

- See the new `## Cargo Features` section in `README.md` for the
  feature matrix, preset bundles, keep-list workaround, and convention
  authority citations.
- Reference: [ADR-0006](https://github.com/jsh562/rustylib/blob/main/specs/adrs/0006-cargo-features-convention-for-portfolio-ports.md)
  (why this layout) + [`project-instructions.md` §Cargo Feature Surface](https://github.com/jsh562/rustylib/blob/main/project-instructions.md)
  (what the rules are).
- CI matrix expanded per spec 00011 FR-010..FR-014: now includes
  `test-default` (kitchen sink + cross-compile), `test-no-default`
  (bare library + dep-tree audit per SC-001), `test-pwgen-classic`,
  `test-pwgen-minimal` (preset bundles per SC-003), `test-keeplist`
  (keep-list workaround per SC-004), and `lint-convention` (vendored
  `tools/feature-lint/run.sh` invocation per FR-052). Tier 4
  (`check-leaf-<leaf>`) is intentionally empty — zero leaves carved
  per docs/feature-layout.md.
- The lint script is **vendored** into `tools/feature-lint/` (synced
  from the umbrella `jsh562/rustylib` repo) so per-port CI workflows
  do not depend on cross-repo `actions/checkout` of the private
  umbrella. Sync precedent set by rusty-figlet v0.2.0 (E011 Phase 2
  iteration 6), rusty-ts v0.2.0 (E011 Phase 3), rusty-sponge v0.2.0
  (E011 Phase 4), rusty-vipe v0.2.0 (E011 Phase 5), and rusty-pee
  v0.2.0 (E011 Phase 6).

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

[Unreleased]: https://github.com/jsh562/rusty-pwgen/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/jsh562/rusty-pwgen/releases/tag/v0.2.0
[0.1.0]: https://github.com/jsh562/rusty-pwgen/releases/tag/v0.1.0
