# Building TwoClient

## Prerequisites

- Windows 10/11 x64.
- Visual Studio 2022 with the MSVC v143 x64 tools and a Windows SDK
  (the app embeds a Windows resource via `build.rs` and links a CRT at
  packaging time).
- Rust: workspace `rust-version = 1.97`. Development used rustc/cargo
  1.98.1. Pin one toolchain per machine; CI uses 1.98.1.
- Git.

The committed release profile is fat LTO + 1 codegen unit + strip
(upstream). On 16 GB hosts the final link OOMs (recorded in
`docs/audit/baseline/BASELINE.md`); for local verification builds use the
explicit thin-LTO override below and label the output accordingly.

## Everyday commands

```powershell
cargo fmt --all -- --check   # report-only: inherited baseline differs under newer rustfmt
cargo clippy --workspace --all-targets --locked
cargo test --workspace --locked
cargo build --release -p twoclient_app --locked
```

Targeted tests while iterating (much cheaper than the workspace):

```powershell
$env:CARGO_INCREMENTAL='0'; $env:CARGO_PROFILE_DEV_DEBUG='0'
cargo test -p twoclient_cluster --locked --lib performance
cargo test -p twoclient_core --locked --lib performance_options
cargo test -p twoclient_net --locked --lib
```

Note: `CARGO_PROFILE_DEV_DEBUG=0` keeps debug artifacts far smaller on
space-constrained machines; it does not change test semantics materially.

Verification build with the thin-LTO deviation:

```powershell
$env:CARGO_PROFILE_RELEASE_LTO='thin'
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16'
cargo build --release -p twoclient_app --locked
# -> target/release/TwoClient.exe (unsigned)
```

## Fast local builds (read this before timing a build)

Cold release builds are slow by construction here: ~400 crates incl. Skia
bindings, opt-level 3, and LTO. That is a one-time cost — **never wipe
`target/`** between builds, and keep one consistent profile override set so
fingerprints stay reusable. Incremental rebuilds then only recompile
changed crates (usually well under a minute) plus the final link.

Fast recipe (dev host class: many cores, watch disk instead):

```powershell
$env:CARGO_PROFILE_RELEASE_LTO='thin'          # fat LTO also OOMs on 16 GB
$env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS='16'  # more parallel units, less RAM
$env:CARGO_PROFILE_RELEASE_DEBUG='0'           # no debuginfo: faster, smaller link
$env:CARGO_BUILD_JOBS='8'                      # raise toward core count when disk allows
cargo build --release -p twoclient_app --locked
```

Notes:

- Switching LTO/profile or debug settings invalidates *all* cached
  artifacts under that profile — the single most expensive mistake is
  alternating profiles on one `target/` dir.
- `cargo check` for compile-error iteration; full `build` only for links.
- Test builds live in `target/debug` (separate artifacts again — one more
  reason not to flip profiles casually). `CARGO_PROFILE_DEV_DEBUG=0`
  shrinks them a lot.
- Optional: `sccache` (`cargo install sccache`) deduplicates rustc outputs
  across profiles/machines; costs disk on first run.
- CI (`build-windows`) uses the same thin override and takes ~30 min cold;
  that is the LTO link, not a hang.

## Packaging (not yet a release path)

Packager metadata lives in `packages/twoclient_app/Cargo.toml`
(`[package.metadata.packager]`, NSIS incl. VC redist requirement).
Planned artifacts: `TwoClient-Setup.exe`, `TwoClient-Portable.zip` —
neither is produced by CI today; CI uploads the raw unsigned exe only.
See `docs/RELEASE.md` for what blocks real releases (signing, update
channel, CRT staging review).

CRT staging helper: `distribution/windows/bundle-crt.py` copies the MSVC
CRT next to the exe and patches the packager resource region. It refuses
`--out-dir` outside `<repo>/target` (F14 guard) — keep it that way.

## Runtime env vars (prefix `TWOCLIENT_`)

| Variable | Effect |
| --- | --- |
| `TWOCLIENT_SETTING_<KEY>` | Override any `settings.json` key (JSON or plain). Legacy `ONECLIENT_SETTING_` still accepted. |
| `TWOCLIENT_UPDATE_ENDPOINT`, `TWOCLIENT_UPDATE_PUBKEY` | Enable the update channel (both required; unset = updates disabled) |
| `TWOCLIENT_DISABLE_AUTOUPDATE=1` | Force-disable update checks |
| `TWOCLIENT_SENTRY_DSN` (build-time) | Crash-report DSN; empty by default |
| `TWOCLIENT_GPU_CACHE_BYTES` | GPU image-cache budget override |

## Data locations

Default (release): `<data>/TwoClient/TwoClient/` (settings.json,
user_data.db, logs, caches). Independent from OneClient's directories.
