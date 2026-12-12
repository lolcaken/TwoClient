# Baseline build record (upstream 497f744d)

Date: 2026-12-13. Host: Core Ultra 5 225U, 16 GB RAM (dev host, not target laptop).

Command: `cargo build --release -p oneclient_app --locked`

Result: **Failed (exit 101), twice.** `rustc-LLVM ERROR: out of memory /
Allocation failed` while compiling `oneclient_app` with the upstream release
profile (`opt-level=3, lto=fat, codegen-units=1, strip=symbols`). Second attempt
with `-j 1` and ~9.6 GB physical RAM free failed identically
(`STATUS_STACK_BUFFER_OVERRUN` from rustc abort on allocation failure).
All dependency crates and workspace library crates compiled; only the final
app binary link/step OOMs.

Logs: `upstream-build.log` (first attempt, planning repo), plus
`twoclient-baseline-build2.log` session output (second attempt).

Consequences:
- No baseline exe exists to hash or smoke-test. Baseline is source-pinned at
  `497f744d4a16347b491cc1d8041967ebcda10acc`; runtime A/B baseline (BENCHMARKS
  run A) is Blocked on a host that can link the fat-LTO binary, or on building
  both sides with the same labeled thin-LTO override.
- TwoClient verification builds use per-crate `cargo test` (dev profile) and,
  for the final exe smoke, `CARGO_PROFILE_RELEASE_LTO=thin` +
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16` as an explicit deviation. Release
  profile in Cargo.toml is unchanged.

Count reconciliation at 497f744d: 1,097 tracked files = INVENTORY.csv data
rows (1,098 lines incl. header); 30 bundle manifests; findings F01–F15.
