# Feature parity ledger

Baseline: Polyfrost OneLauncher `497f744d4a16347b491cc1d8041967ebcda10acc`
(workspace 2.14.1, tag describe `oneclient-2.14.1-39-g497f744d`).
Fork branch: `codex/twoclient`.

Change types: Preserved / Optimized / Reimplemented / Added / Approved removal.
Verification: Passed / Failed / Blocked / Unverified (reason required).
No feature removal is approved. A row is not "Passed" without executed evidence.

Granular machine-readable inventories (all rows currently Unverified):
- `docs/audit/release/surface-inventory.csv` — 571 declarations at baseline:
  352 CLI clap surfaces, 132 workflow steps/schedules, 87 protocol/shortcut
  operations.
- `docs/audit/release/file-audit.json`, `symbol-inventory.csv`,
  `enum-inventory.csv` — release-area source census (122 files, 831 symbols).
- `docs/audit/content/files.csv` + `symbols.csv` — content-area census.
- `docs/audit/INVENTORY.csv` — all 1,097 tracked files with SHA-256.
- `docs/audit/FINDINGS.md` — F01–F15 with dispositions tracked in §3 below.

## 1. Routes (source: `packages/oneclient_app/src/routes.rs` at baseline)

All routes Preserved unless noted. Verification is Unverified for every row
until the packaged build is exercised; existing upstream unit tests are
evidence only for the crates they run in.

Startup/onboarding: Startup, Relocating, OnboardingWelcome, OnboardingLocation,
OnboardingTerms, OnboardingMigration, OnboardingAccount, OnboardingPreferences,
OnboardingBundlePicker, OnboardingBundles, OnboardingSummary.
App: Home, Clusters, Browser, BrowserPackage, Wardrobe, Stats, Debug.
Cluster: ClusterOverview, ClusterLogs, ProcessLogs, ClusterScreenshots,
ClusterMods, ClusterShaders, ClusterTextures, ClusterWorlds, ClusterDataPacks,
ClusterLitematica, ClusterSettings.
Settings: SettingsAppearance, SettingsThemeEditor, SettingsMinecraft,
SettingsAccounts, SettingsLauncher, SettingsJava, SettingsStorage,
SettingsApis, SettingsLanguage, SettingsDeveloper, SettingsChangelog.

Added by TwoClient:
- Settings → Performance (Task 6): preset/Auto Tune/preview/apply/undo,
  Ultra-Light launcher combo, download-concurrency control. Change: Added.

## 2. Behavior areas

| ID | Behavior | Change | Verification | Evidence / reason |
| --- | --- | --- | --- | --- |
| FP-01 | Account sign-in, switch, refresh, offline fallback | Preserved | Unverified | No live Microsoft sign-in run on dev host; test fixtures only |
| FP-02 | Instance create/duplicate/import/export, shared folders | Preserved | Unverified | Upstream integration tests exist; not yet run in fork (Task 10) |
| FP-03 | Version/loader selection, bundles install/repair | Preserved | Unverified | 30 captured manifests hash-matched; runtime install not run |
| FP-04 | Mods/resource packs/shaders/worlds/screenshots management | Preserved | Unverified | UI source traced; runtime not exercised |
| FP-05 | Java selection/runtime install, launch args/env/hooks | Preserved | Unverified | Source traced; JVM arg build covered by upstream tests (to run) |
| FP-06 | Downloads, resume, hash verification, repair | Optimized (F01 wiring) | Passed (unit) | `twoclient_net` semaphore tests: configured limit, clamp 1–64, live resize (commit 7fb02c4d) |
| FP-07 | Game launch/child supervision, log tail, crash diagnosis | Preserved + Added hook | Unverified | Performance options re-applied at launch (Task 5) |
| FP-08 | Game options.txt editor (cluster settings) | Preserved | Passed (unit) | `game_options` unit tests at baseline; rerun in Task 10 |
| FP-09 | Global/instance settings inheritance (heap, resolution, args) | Preserved + extended | Passed (unit) for heap/resolution merge at baseline | `profile.rs` tests; performance fields added Task 2–3 |
| FP-10 | Settings search/jump/focus | Preserved + Added entries | Unverified | Existing search-id uniqueness test; new entries Task 6 |
| FP-11 | Updates (GUI+CLI) | Reimplemented isolation | Blocked | No TwoClient update key/channel exists; production install disabled until configured (Task 7). Upstream endpoints must not ship. |
| FP-12 | Discord Rich Presence, Poly+ services, cloud sync, crash reporting | Preserved (lazy where existing) | Unverified | No removal approved; defaults unchanged in this milestone |
| FP-13 | CLI (`oneclient_cli` → renamed Task 7) | Preserved (renamed) | Unverified | 352 clap surfaces inventoried in surface-inventory.csv |
| FP-14 | Accessibility/keyboard/scaling | Preserved | Unverified | 1366×768/125% visual pass not yet run (no display automation for Freya) |
| FP-15 | Offline behavior (cached profile launch) | Preserved | Blocked | Needs installed instance + network isolation test on target-class machine |
| FP-16 | Ultra-Light gameplay mode | Optimized (preset combo over existing Hide/Close + animations settings) | Unverified | `follow_game` hide/restore exists at baseline (`platform.rs`); toggle wiring in Task 6, visual/behavior pass pending |
| FP-17 | Performance presets + resolver + Auto Tune recommendation | Added | Passed (unit) | 7 resolver tests incl. acceptance example (inheriting instance follows global 6→8, pinned instance stays 10) |
| FP-18 | options.txt preview / journaled apply / undo | Added | Passed (unit) | 8 tests: skipped fields, heap not an options edit, CRLF/unknown-line preservation, concurrent-edit abort, undo conflicts |
| FP-19 | Settings → Performance UI + instance preset row | Added | Unverified | Compiles; search/i18n inventory test passes. Visual pass at 1366×768/125% not run (no display automation) — reason recorded |
| FP-20 | Launch-hook performance re-apply | Added | Unverified | Code path compiles and is best-effort; needs a real instance launch to verify effective config |
| FP-21 | TwoClient rebrand (crates, binary, paths, icons, i18n) | Reimplemented (identity) | Passed (search + build) | Residual search classified in docs/REBRANDING-AUDIT.md; full workspace compiles after rename |

## 3. Findings disposition (docs/audit/FINDINGS.md)

| ID | Summary | Disposition |
| --- | --- | --- |
| F01 | `max_concurrent_requests` has no consumer | Done (7fb02c4d): NetConfig field + dynamic semaphore permits, unit-tested |
| F02 | Updater trust/hosting is upstream | Code done: env-gated `TWOCLIENT_UPDATE_*` channel, disabled when unset (f511a259). Infra (key/hosting) Blocked |
| F03 | Data/installer identity tied to OneClient | Code done (f511a259): TwoClient roots/IDs/binary; legacy adoption now probes TwoClient paths only |
| F04 | Release signing checks accept non-NotSigned | Task 9: new CI/release gates require Valid state; publishing blocked until signer configured |
| F05 | Workflows lack fmt/clippy/test/--locked gates | Task 9: ci.yml adds gates |
| F06 | Peripheral publisher pinning weaknesses | Task 9: publisher workflows removed from fork pipeline (capability deferred, documented in RELEASE.md) |
| F07 | Default background work (cloud sync timer, art prefetch) | Preserved; measured in Task 11 benchmarks before any default change |
| F08 | `default=[]` features don't exclude subsystems | Rebrand/debloat assessed after parity freeze; no removal without approval |
| F09 | Windows credential store relies on ACL inheritance | Open; needs target-path ACL test (two local accounts) |
| F10 | Existing memory protections (heap scaling, flag gating) | Preserved as baseline; presets layer on top |
| F11 | Bundles declare Java 25; 1.8.9 is Ornithe | Preserved; see docs/OPTIMIZATION-MODS.md |
| F12 | `allow(dead_code)` / large modules | Open; reachability review per file before any removal |
| F13 | Release manifest assembly lacks set validation | Task 9: artifact verification step; full release blocked on signing config |
| F14 | bundle-crt.py recursive delete of supplied out-dir | Done (7d28ca49): refuses out-dir outside `<repo>/target` or overlapping the CRT source; verified with temp fixtures |
| F15 | GPL code vs reserved branding assets | Task 7/8: independent TwoClient branding, attribution preserved (THIRD_PARTY_NOTICES.md) |

## 4. Installer entry point

Baseline installer opens the Freya GUI binary from `oneclient_app`
(`cargo build -p oneclient_app`). Performance settings land in that binary's
Settings shell (Task 6). Post-rebrand the binary is `TwoClient.exe` from
package `twoclient_app` (`cargo build -p twoclient_app`); the Tauri-migration
NSIS section now deletes only the old dev binary name, never `TwoClient.exe`.
