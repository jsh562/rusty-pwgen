//! Criterion benches for `rusty-pwgen`. Gated behind the `bench` feature.
//!
//! **STUB** — full criterion harness lands in Polish (T121).

#[cfg(feature = "bench")]
fn main() {
    eprintln!("rusty-pwgen: bench harness not yet implemented (Polish phase)");
}

#[cfg(not(feature = "bench"))]
fn main() {
    eprintln!("rusty-pwgen: rebuild with --features bench to run throughput benches");
}
