# Initial evidence and full-audit backlog

Baseline: OneLauncher `497f744d4a16347b491cc1d8041967ebcda10acc`, workspace 2.14.1. Date: 2026-12-13. This report records planning-stage observations, not a completed audit. Source links refer to the untouched local clone.

Classification:

- **Confirmed source behavior**: directly visible in inspected code; runtime consequence may still need reproduction.
- **Fork blocker**: upstream behavior is legitimate for OneClient but must change before Two Client ships.
- **Candidate**: plausible overhead, dead code or weakness needing further evidence.
- Priority P0 blocks fork execution/distribution where isolation or trust is involved; P1 precedes an alpha; P2 requires measurement or later scope work. These priorities are project sequencing, not vulnerability severity scores.

## Initial findings

### F01 — Saved concurrency configuration has no runtime consumer

**Confirmed source behavior; P1.** [`settings/launcher.rs`](../../upstream/packages/oneclient_core/src/settings/launcher.rs) declares and defaults `max_concurrent_requests` to 25. Repository-wide search finds the field only in settings and settings-store tests. [`net/service.rs`](../../upstream/packages/oneclient_net/src/service.rs) defines `MAX_INFLIGHT_REQUESTS = 64` and initializes its semaphore from that constant. The setting does not enter `NetConfig`.

Action: either wire a validated limit into the actual request/stream/install budgets, including config changes, or migrate away the unused field if the final product exposes no such control. Preserve sane compatibility with saved settings. Check permit lifetime across response bodies and ranged downloads before claiming a total concurrency cap.

Validation: synthetic local slow responses, active body counts, ranged-part counts, cancellation, zero/invalid/extreme settings, reload behavior and realistic HDD/memory-pressure throughput. This establishes a disconnected setting, not proof that 64 requests are always active or that a lower limit always improves performance.

### F02 — Updater trust and hosting belong to upstream

**Fork blocker; P0.** [`cli/update.rs`](../../upstream/packages/oneclient_cli/src/update.rs), lines 4–7, hardcodes the upstream public key and OneLauncher GitHub release endpoints. The GUI delegates checking to this module. A renamed app alone would still consume OneClient releases.

Action: Two Client repository/channel/public key, independent version/tag namespace, matching GUI/CLI release/changelog URLs and final-byte signing. Disable production update installation until configured. Reject upstream endpoints in a release preflight.

Validation: correct/wrong key, modified artifact, missing/duplicate platform, wrong architecture, malformed manifest, partial download, version rollback/replay policy and failed install recovery. No upstream private signing key was accessed or requested.

### F03 — Data and installer migration are tied to OneClient

**Fork blocker; P0.** [`common/paths.rs`](../../upstream/packages/oneclient_common/src/paths.rs), lines 8–15, uses Polyfrost/OneClient roots. [`app/main.rs`](../../upstream/packages/oneclient_app/src/main.rs), line 194, automatically calls legacy-directory adoption. [`app/Cargo.toml`](../../upstream/packages/oneclient_app/Cargo.toml), lines 100–103 and 160–165, contains upstream package identity and a Tauri migration section that deletes an old OneClient executable in the installation root.

Action: independent paths/IPC/protocol/registry/package identifiers, removal of upstream-specific automatic adoption and deletion, explicit copy-based import and separate development identity. Keep upstream attribution separately from product/publisher branding.

Validation: side-by-side install/run/update/uninstall of both products; no changed files under original OneClient roots; original account/game data intact; canceled import leaves source intact.

### F04 — App/CLI signing checks accept statuses other than NotSigned

**Confirmed source check weakness; P1.** [`oneclient_release.yml`](../../upstream/.github/workflows/oneclient_release.yml), lines 418 and 759, rejects only `NotSigned` for the app/CLI. The CRT verification in the same workflow instead requires `Valid` and a Microsoft publisher. Other Authenticode failure statuses are not rejected by those app/CLI conditions.

Action: require a valid signature and intended Two Client signer/timestamp policy for the app, CLI and final installer. Retain final updater-signature generation after installer Authenticode signing. This observation does not establish that an invalid artifact has ever shipped.

Validation: deliberately unsigned, tampered and unexpected-signer fixtures fail a local verifier; actual release artifacts pass after download from the draft.

### F05 — Build workflows do not enforce tests/lints or locked dependency resolution

**Confirmed workflow coverage gap; P1.** Searches of release/nightly workflow files find no `cargo test`, `cargo clippy`, `cargo fmt` or `--locked`. The PR workflow shown in the repository enforces changesets. Tests exist in the source; absence of these workflow commands is not evidence the tests fail or are unused elsewhere.

Action: separate format/lint/test and build gates, pin a complete toolchain version, use lockfile-respecting builds and keep release version preparation explicit. [`setup-rust/action.yml`](../../upstream/.github/actions/setup-rust/action.yml), line 30, selects moving `stable` even though the action itself is SHA-pinned.

Validation: clean checkout reproduces dependency resolution; a failing targeted test blocks release; a lockfile mismatch fails rather than being silently resolved. Capture inherited failures before changing enforcement.

### F06 — Peripheral release workflows contain weaker input/download pinning

**Confirmed source behavior; P2 unless retained.** [`aur_publish.yml`](../../upstream/.github/workflows/aur_publish.yml), lines 41/76, hashes `curl -sL` output without HTTP-error failure; an HTTP error body can be hashed successfully. [`nix-updater.yml`](../../upstream/.github/workflows/nix-updater.yml), lines 15/17, uses moving action tags. Several external publisher workflows place event/input tag values directly inside shell source and parse versions broadly.

Action: defer these publishers from Two Client's active pipeline. If reintroduced, pin actions/images/downloads, enforce failed HTTP status, validate version format and feed event data through environment variables. Do not execute these upstream publishing scripts during the audit.

Validation: invalid tag and missing artifact stop before publication, downloaded checksums correspond to the expected file format, and workflow reruns cannot silently mutate an already published Two Client version.

### F07 — Default settings and startup include removable work

**Confirmed defaults/wiring; candidate performance impact; P1.** [`launcher.rs`](../../upstream/packages/oneclient_core/src/settings/launcher.rs), lines 144–158, enables crash reporting, Discord, automatic log opening, dynamic backgrounds and animation. It retains 20,000 live log lines by default. [`app/main.rs`](../../upstream/packages/oneclient_app/src/main.rs), lines 80–82, starts cloud sync and a Microsoft Java auto-install path after startup.

[`hooks/actions/cloud_sync.rs`](../../upstream/packages/oneclient_app/src/hooks/actions/cloud_sync.rs) has an initial sync and a ten-minute periodic full-sync timer, plus change-triggered work. The engine can decline work when unavailable; do not imply every account uploads data or performs expensive work every cycle. [`core/state.rs`](../../upstream/packages/oneclient_core/src/state.rs) prefetches version art and retries incomplete bundle catalogs with backoff.

Action: remove unwanted services, make diagnostic UI lazy, retain only needed catalog/recovery work and make cancellation ownership explicit. Measure before/after CPU, memory, network and disk costs. Retry/recovery logic is not dead code merely because it is off the happy path.

### F08 — Empty default feature lists do not exclude optional product subsystems

**Confirmed dependency structure; P1.** The app/core manifests have `default = []`, but Poly+ is an ordinary dependency in both. The app directly depends on plusrenderer; core directly depends on Discord and Sentry. Turning off a UI toggle is insufficient to remove these build dependencies.

Action: remove dependent UI/routes/state/events first, remove services/callers next, then prune manifests and assets. Use dependency and binary-size attribution to establish what remains; avoid claiming one dependency's source size equals shipped overhead.

Validation: `cargo tree`/metadata and release binary inspection show unwanted dependencies absent from the final retained target; no network calls or broken navigation to removed services.

### F09 — Windows credential privacy relies on inherited directory permissions

**Confirmed source behavior; risk requires target-path testing; P1.** [`auth/store.rs`](../../upstream/packages/oneclient_auth/src/store.rs) reads/writes a JSON credential store using private atomic-write helpers. [`polyio/file.rs`](../../upstream/packages/polyio/src/file.rs), lines 326–334, applies mode 0600 on Unix and makes `set_owner_only` a no-op elsewhere, with a comment relying on Windows directory ACL inheritance.

Action: inspect actual token fields and ACL behavior for default and user-selected/shared directories; consider Windows credential protection and explicit private ACL handling. Preserve atomic writes and redaction. This is not a demonstrated credential disclosure on the user's laptop, and ordinary Windows user-profile inheritance may already restrict access appropriately.

Validation: separate local Windows accounts, permissive custom directories, copied/imported data, temporary files and failed atomic writes; exported logs contain no tokens. Test protection behavior without using real credentials in fixtures.

### F10 — Upstream already implements several low-memory protections

**Confirmed existing behavior; preserve as baseline.** [`common/memory.rs`](../../upstream/packages/oneclient_common/src/memory.rs) scales default heap with total memory. [`mc/arguments.rs`](../../upstream/packages/oneclient_mc/src/arguments.rs) uses a 512 MB initial heap, gates flags by Java version and reserves automatic ZGC selection for substantially larger heap/RAM/core configurations. [`polyio/file.rs`](../../upstream/packages/polyio/src/file.rs) sizes write buffers; archive helpers offload expensive extraction; network downloads verify hashes and support retry/resume.

Action: audit correctness and measure target behavior before replacing these. An 8 GB laptop does not automatically need the smallest heap; compare paging against GC/load-time regressions. Existing source optimizations are not counted as work performed by Two Client.

### F11 — Real pack contents differ from a generic 1.8.9/Java-8 assumption

**Confirmed remote snapshot; P1.** [`snapshots/bundle-manifests.json`](snapshots/bundle-manifests.json) contains all 30 stable bundle manifests, with matching archive/catalog SHA-1 hashes. All declare Java 25. The 1.8.9 loader is Ornithe. The Performance category includes Poly+, OneConfig, shared libraries and platform/utility components; modern versions also include Iris and chunk/concurrency-related mods.

Action: audit mod contents/dependencies and terms before pruning. Determine whether OneConfig/Polycompose/Kotlin/etc. remain required by retained performance mods. Do not blindly replace the stack with Forge mods or generic Sodium recommendations. Each version gets a lock and compatibility/performance disposition.

Snapshot limitations: underlying mod JARs were not fetched, decompiled or executed; mod licenses, dependencies, rendering correctness, third-party services and performance are unverified. SHA-1 matching establishes consistency with this HTTPS catalog snapshot only.

### F12 — Suppressed dead-code warnings and large modules need reachability review

**Candidate; P2.** `allow(dead_code)` appears in protocol content helpers, UI components, notifications and test support. Several frontend/core files are large, including hooks/actions and launch orchestration. These are review leads, not removal proofs. Helpers can be invoked by macros, external consumers, cfg paths and test harnesses.

Action: inspect callers and registration, run compiler/dependency analysis on the actual retained feature/target set, remove obsolete suppressions selectively and record compatibility implications. Measure size/startup impact separately; reducing lines is not an FPS benchmark.

### F13 — Release assembly lacks explicit manifest-set validation

**Confirmed source behavior; P1.** [`oneclient_release.yml`](../../upstream/.github/workflows/oneclient_release.yml), line 828, merges fragment maps with `platforms.update`; duplicate keys overwrite silently. The shown assembly step has no explicit expected-platform-set check. Upload helpers select the first matching updater artifact and use `--clobber` within the prepared release.

Action: validate exact expected keys, unique input artifacts, version/URL/signature consistency and published-release immutability. Preserve upstream's existing published-tag guard and draft reuse rather than treating all clobber operations as unsafe by definition. Verify that all release-critical jobs, including the CLI if shipped, block promotion.

Validation: missing/duplicate fragment, multiple candidate installers, stale artifact, wrong source SHA and previously published version fail before a manifest can be promoted.

### F14 — CRT bundling helper can recursively delete its supplied output directory

**Confirmed developer-tool behavior; P1 if retained.** [`distribution/windows/bundle-crt.py`](../../upstream/distribution/windows/bundle-crt.py) accepts `--out-dir`, resolves it and recursively deletes an existing output directory in `collect()`. The helper does not restrict the resolved path to the intended build staging root. Default CI invocation uses `target/crt`; no erroneous deletion was executed during this investigation.

Action: validate a safe staging boundary, reject roots/source/input overlap and prefer a generated packaging overlay over modifying the source manifest in place. Validate architecture and DLL provenance. This is a local tooling hazard, not evidence of a remote exploit.

Validation: traversal/root/source/input-overlap paths are rejected before mutation; a disposable staging directory succeeds; source manifest remains reproducible after packaging and interrupted runs.

### F15 — Code and branding have different declared terms

**Confirmed repository declaration; fork distribution blocker; P0 before shipping.** Root `Cargo.toml` declares `GPL-3.0-only`. [`ATTRIBUTION.md`](../../upstream/ATTRIBUTION.md) separately describes Polyfrost branding assets as all rights reserved; its example asset paths include older directory layouts, so the list cannot serve as a complete current asset inventory.

Action: preserve code notices and third-party attribution, trace current embedded images/icons/fonts to their terms, create independent Two Client branding and include corresponding source/build information in the release process. This finding records the repository's declarations; complete the distribution review for the actual retained artifacts rather than assuming every asset shares the code's license.

## Scripts and delivery inventory

All entries below are in the full-audit scope, including inline shell and installer sections. Initial review depth is stated explicitly.

| File / area | Initial coverage | Two Client plan |
| --- | --- | --- |
| `.github/workflows/oneclient_release.yml` | Preparation, build matrix, Windows signing/install/CRT, CLI validation and manifest flow inspected; remaining platform details pending | Replace active delivery flow with Windows x64 pipeline after full review |
| `.github/workflows/oneclient_nightly.yml` | Trigger/profile/cache/build/staging flow inspected; remaining artifact/cache-pruning details pending | Unsigned developer builds with separate channel and caches |
| `.github/workflows/changeset_check.yml` | Initial source pass | Keep independent changelog/version discipline, add actual quality gates |
| `.github/workflows/changelog_publish.yml` | Initial source pass | Two Client tags, release source and immutable verified assets |
| `.github/workflows/aur_publish.yml` | Initial source pass | Deferred publisher |
| `.github/workflows/copr_publish.yml` | Initial source pass | Deferred publisher |
| `.github/workflows/flatpak_publish.yml` | Initial source pass | Deferred publisher |
| `.github/workflows/nix-updater.yml` | Initial source pass | Remove active upstream scheduled update job from fork |
| `.github/workflows/crowdin.yml` | Initial source pass | No inherited project/secrets/R2 publication; decide localization delivery separately |
| `.github/actions/setup-rust/action.yml` | Initial source pass | Pin toolchain; least necessary components; controlled cache inputs |
| `.github/actions/install-cargo-tool/action.yml` | Initial source pass | Pin package tools and validate prebuilt/source fallback provenance |
| `.github/scripts/install-sentry-cli.sh` | Initial source pass | Remove when telemetry publishing is removed; note existing version/digest checks |
| `.github/scripts/upload-release-assets.sh` | Initial source pass | Unique candidates, independent names, manifest validation, draft-only overwrite |
| `.github/crowdin/build_distribution.py` | Request/archive/collection logic inspected; remaining publishing/cleanup behavior pending | Audit completely before retain/remove; default to no inherited remote publisher |
| `distribution/windows/bundle-crt.py` | Initial source pass | Keep CRT support; safe paths, architecture validation and nonmutating packaging overlay |
| `packages/oneclient_app/build.rs` | Initial source pass | Independent Windows metadata/icons; retain required build behavior |
| `packages/oneclient_app/Cargo.toml` inline NSIS/packager config | Initial source pass | Independent identity and safe install/update/uninstall; remove upstream migration |
| `.signpath/*.xml` | Initial source pass | New project/configuration and stricter expected metadata constraints |
| `distribution/{aur,copr,flatpak}`, `nix`, `flake.*`, `.cargo`, `crowdin.yml`, `knope.toml` | Inventory plus selected configuration review | Account for each file; retain build constraints/attribution as required; defer inactive distribution formats |
| `Cargo.toml`, `Cargo.lock`, all crate manifests and generated `.sqlx` | Workspace/dependency inventory; full transitive audit pending | Locked, reproducible retained graph; no blanket generated-file deletion |

## Evidence collected and checks not run

Collected: clone with history; clean upstream working tree; pinned SHA; tracked-file list/count; workspace metadata from `cargo metadata --no-deps --offline`; source searches/reads; remote version/bundle catalogs and 30 extracted manifest snapshots with catalog-hash matches. Installed tool versions observed: Rust 1.98.1, Cargo 1.98.1, Python 3.13.15, Git 2.55.0.windows.3 and ripgrep 15.2.0. These are development-host observations, not the final pinned build environment.

Not run: dependency installation, upstream build scripts, compilation, tests, clippy, runtime launch, account login, installer execution, performance capture, transitive vulnerability/license scanning or external publication. No production credentials were inspected. Public service identifiers already present in upstream were observed but are not reproduced here.

Remaining full-audit findings must record affected paths/versions, evidence, reproduction, severity rationale, proposed change, regression coverage and resolution. The inventory remains open until these passes are complete; this document does not certify the repository as free of other issues.
