# Two Client: audit and implementation plan

Date: 2026-12-13, Asia/Dubai. Status: proposed plan; implementation has not started.

## 1. Agreed goal and hardware

Create a debloated fork of Polyfrost OneLauncher/OneClient called **Two Client**. Reduce launcher resource consumption and improve Minecraft responsiveness on older Windows laptops. Preserve useful launch, repair and account functionality. Remove features with no place in a lean client, and remove dead code only after establishing that it is unreachable or obsolete.

User decisions:

- Follow OneClient's existing Minecraft versions first.
- Primary laptop: Core i5-8265U, 4 cores / 8 threads, Intel UHD 620, **8 GB system RAM**.
- Screenshot reports C: capacity 476 GB and 266 GB free. Disk technology and installed Windows version remain unverified.
- Target Windows 10 compatibility; also exercise Windows 11. Include a secondary 4 GB Intel integrated-graphics machine when hardware is available.
- Plan first. This phase clones and investigates upstream and produces reviewable documents; it does not change product code or publish anything.

The screenshot's 4 GB graphics-memory figure must not be treated as a dedicated VRAM budget. Record actual shared/dedicated GPU-memory accounting, driver capabilities and memory pressure during benchmarks.

Success means less memory and background work, faster usable launch, stable game compatibility, better frame times where measured, and a release/update system belonging to Two Client. There is no fixed FPS promise. The upstream game packs already include performance mods, so an additional large gain is a hypothesis to test.

## 2. Baseline and scope of investigation so far

Upstream is cloned in [`../upstream`](../upstream) with its history and clean working tree:

- Repository: https://github.com/Polyfrost/OneLauncher
- Commit: `497f744d4a16347b491cc1d8041967ebcda10acc`
- Commit subject: `fix: allow fabric modpacks on ornithe instances`
- Workspace version: `2.14.1`; Rust edition 2024; declared Rust minimum 1.97.
- 17 workspace crates; 1,097 tracked files.
- Current frontend is native Rust/Freya/Skia. Do not design an Electron/Tauri frontend cleanup against an older architecture.
- Release configuration already uses fat LTO, one codegen unit, optimization level 3 and stripping. These are existing optimizations, not future Two Client gains.

Completed investigation: workspace manifests and architecture; selected startup, settings, runtime, networking, authentication-storage, game-launch and updater paths; release workflow structure and Windows signing/install flow; ancillary workflow triage; stable remote catalog and all 30 bundle manifests. Archive SHA-1 values matched the captured catalog. This verifies snapshot consistency, not publisher authenticity or the security of the mods inside.

**This is not a completed exhaustive code or security audit.** No upstream executable, installer, build script or game was run. No build, test suite, dependency advisory scan, FPS capture or memory benchmark has passed yet. File-level tracking and evidence are in [`audit/INVENTORY.csv`](audit/INVENTORY.csv), [`audit/FINDINGS.md`](audit/FINDINGS.md) and [`audit/snapshots`](audit/snapshots).

## 3. Version and content contract

Freeze the observed catalog as the initial compatibility reference. The version catalog and bundle catalog are different sources and must be reconciled explicitly.

| Minecraft | Loader | Stable bundles observed |
| --- | --- | --- |
| 1.8.9 | Ornithe | HUD, Performance, QoL, Utility |
| 1.21.1 | Fabric | HUD, Performance, QoL, Utility |
| 1.21.10 | Fabric | Listed in version catalog; no stable bundle entry in snapshot |
| 1.21.11 | Fabric | HUD, Performance, QoL, Utility |
| 26.1.2 | Fabric | HUD, Performance, QoL, Utility |
| 26.2 | Fabric | HUD, Performance, QoL, SkyBlock, Utility |
| 26.3 | Fabric | HUD, Performance, QoL, SkyBlock, Utility |
| 26.4 | Fabric | HUD, Performance, QoL, Utility |

All 30 captured bundles declare `javaVersionOverride: 25`, including 1.8.9. Do not replace that with Java 8 based solely on the Minecraft version. Determine the runtime requirements of the retained mods, loader and libraries first. Likewise, preserve loader support in the launch engine even if the default UI is smaller.

Preserving version scope does not require installing every version or category on first run. Install only the selected profile. Unsupported hardware/version combinations must explain the actual requirement and offer a compatible profile; do not label all catalog versions as tested on UHD 620 before testing them.

## 4. Approaches and recommendation

| Approach | Advantages | Costs / risks | Decision |
| --- | --- | --- | --- |
| Incremental fork of existing Rust app and core | Reuses authentication, downloads, repair, loaders and existing tests; allows small comparisons | Cross-crate references require deliberate removal | **Recommended** |
| Keep core, replace frontend with a tiny launcher | Potentially smaller interface and renderer footprint | New lifecycle, accessibility and account UI work; no proof Freya is the main bottleneck | Reconsider only if measured renderer costs remain too high |
| Rewrite launcher and game integration | Maximum design freedom | Rebuilds mature compatibility and recovery behavior; widest regression surface | Reject for initial release |

Fork the native app, preserve the core launch path and make the default distribution lean. Retain internal crate names initially to avoid mixing mechanical renaming with behavior changes. External product identity becomes Two Client throughout. Remove unused subsystems completely once dependent callers are removed; do not accumulate a permanent collection of disabled legacy features.

## 5. Proposed Two Client design

### Product surface

Default pages: **Play**, **Profiles**, **Accounts**, **Settings**, and accessible local diagnostics when needed. Provide clear progress, cancel/retry, last error, repair and an advanced path for custom runtimes/mods. Keep keyboard navigation, readable scaling and actionable errors.

Proposed lean defaults:

- Static background; decorative animation off.
- No Discord integration, Poly+ account/services, chat, cloud sync, skin preview renderer or playtime personas in the default product.
- No automatically opened live-log window. Keep full on-disk logs with rotation; lazily load a bounded log view on request.
- Crash reporting absent from the default distribution. Preserve local crash diagnosis and manual, redacted log export.
- No tray/background residence by default.
- Close launcher after successful game handoff by default, with an option to keep it open for diagnostics. Reuse the existing close behavior only after testing child survival, startup failure reporting, log continuity, IPC and relaunch recovery.
- Updates remain authenticated and available, with installation deferred while a game or critical install operation is active.
- No automatic migration to a different Java vendor on ordinary startup. Prepare a compatible runtime when a selected profile needs it.

These are proposed product decisions, not changes already made. Existing user choices must survive upgrades. Applying an optimization preset is explicit and reversible.

### Boundaries and data flow

`UI / CLI -> launch coordinator -> profile and content resolver -> verified artifacts and Java -> game process`

`Update checker -> Two Client manifest -> signature verification -> staged installer -> verified install/restart`

Retain the existing workspace boundaries unless evidence shows a concrete problem:

| Area | Responsibility | Main upstream locations |
| --- | --- | --- |
| Interface | Minimal pages, bounded view state, progress and errors | `oneclient_app` |
| Launch coordinator | Recovery, preflight, profile preparation and process lifecycle | `oneclient_core`, `oneclient_cluster` |
| Account service | Microsoft login, refresh, ownership and local credential storage | `oneclient_auth` |
| Content | Dependency-aware mod resolution, verified cache, install/repair | `oneclient_content`, `oneclient_mc`, `polyio` |
| Java | Compatible runtime resolution, verification, download and overrides | `oneclient_java`, `oneclient_mc` |
| Infrastructure | Network policies, database, events, CLI and local IPC | `oneclient_net`, `oneclient_db`, `oneclient_events`, `oneclient_cli`, `oneclient_protocol` |

Do not make a new service abstraction for every removed feature. Introduce a cancellation/budget boundary only where work survives a view or competes with game launch. Coalesce replaceable progress events; preserve terminal errors and prompts. Do not replace every unbounded channel mechanically.

### Fork identity and isolation

Before executing a forked build, define Two Client's independent application identifier, config/data/cache/log roots, IPC names and locks, URI scheme, executable/installer names, registry entries, publisher strings, shortcuts, update repository/key, changelog source and network user agent.

Use distinct development roots as well. Remove automatic OneClient-directory adoption and OneClient-specific installer migration/deletion from the fork. Import is an explicit copy with preview and backup, never an unsolicited move of upstream data. Do not copy credentials during import by default; sign in independently. Original OneClient must still launch after testing, upgrading or uninstalling Two Client.

The repository declares `GPL-3.0-only` for its code, while `ATTRIBUTION.md` separately reserves rights in Polyfrost branding assets. Preserve the declared code license, copyright notices and third-party attribution; create independent Two Client icons/backgrounds and inventory asset rights before distribution. Do not assume the code license covers every image. Include matching source and build information with releases as part of the distribution review.

Repository owner/domain/publisher and a new signing setup are not yet supplied. Keep release publishing disabled until they are configured; do not invent a production endpoint or fall back to upstream signing infrastructure. Temporary unsigned developer builds can remain clearly labeled and cannot enter the production update channel.

### Content profiles and Minecraft performance

Maintain a versioned, reviewable Two Client manifest rather than applying a blacklist over a mutable remote pack. Include exact mod versions, hashes, dependencies, loader version, runtime requirement, provenance and distribution terms. Sign/version the owned catalog. Resolve provider downloads through allowed HTTPS endpoints and retain repair.

The 1.8.9 Performance manifest contains 20 file entries, 19 enabled; modern Performance manifests contain 36–48 entries. All include more than a renderer optimization. File counts are not unique-mod counts across categories and do not establish runtime cost.

For every entry, record one disposition: required dependency, measured performance benefit, compatibility fix, optional convenience, removed feature, incompatible, or unresolved. Do not remove OneConfig, Kotlin, Fabric API or Ornithe libraries just because their names appear unrelated to FPS; prove remaining dependency closure first. Separate shader support, cosmetics, Poly+, HUD/QoL/utility add-ons, platform-specific fixes, background throttlers, priority boosters and highly threaded chunk work for review. A background FPS limiter must not be reported as a foreground FPS improvement.

Start with the smallest compatible **Performance** profile for each observed version, then offer optional conveniences only if justified. For 1.8.9 evaluate the actual Ornithe mod ecosystem; for Fabric evaluate the captured renderer/culling/memory mods and their dependencies. Exact retained lists are outputs of the audit, not decisions made from filenames.

Two user-visible presets are enough initially:

- **Low-end**: propose 1280×720, reduced render/simulation distances, fast graphics, low particles, clouds/shaders off. Translate keys per game/mod version. Preview changes, back up files and offer undo.
- **Balanced**: preserve more image quality while using the same verified performance foundation.

Keep the current resolution/settings unless the user chooses a preset. Evaluate 2,048 MB and 3,072 MB heap limits on the 8 GB target; the existing default is already 3,072 MB for an ordinary 8 GB report. Retain the existing small initial heap and version-aware flags as the baseline. Measure paging, GC and native memory before changing them. Do not enable ZGC on this target by copying a high-memory flag list. CPU thread count alone does not justify matching every worker pool to eight threads.

Use GPU capability checks and verified drivers/runtime requirements to reject unsupported combinations. Keep builds compatible with the supported minimum CPU; do not compile distributed binaries with `target-cpu=native`. Do not apply registry tweaks, realtime process priority, antivirus exclusions or system service changes as an FPS feature.

## 6. Full audit work packages

Every tracked file gets a recorded disposition, with generated files and binary assets accounted for as groups where appropriate. Inventory is not review. A finding needs source evidence, impact, reproduction or falsification, fix/removal decision, validation and residual risk.

| Work package | Required investigation | Exit evidence |
| --- | --- | --- |
| A1 Architecture and reachability | All crate entry points, UI routes, CLI commands, feature/cfg combinations, macros and external API consumers; current and historical migrations | Component/call map and retained surface list |
| A2 Scripts and delivery | Every workflow, composite action, Bash/Python script, inline PowerShell/Python/Bash/NSIS, packager config, Nix/Flatpak/AUR/COPR metadata, signing XML | Script-by-script disposition and release DAG |
| A3 Startup and steady state | Disk recovery, catalog/art prefetch, cloud/Discord/Poly+, runtime discovery, timers, watches, image cache, tray, log/session work | Traces with critical path, cost and cancellation ownership |
| A4 Launch correctness | Duplicate launch protection, directory locks, hooks/arguments, native extraction, auth refresh, repair, bundles, Java overrides, child handoff and shutdown | Failure/success integration matrix |
| A5 Content and rendering | All 30 manifest inventories; underlying retained mod dependencies, provenance, licenses, mixins and configuration interactions | Per-version locked lean profile and compatibility report |
| A6 Security and privacy | Credentials/Windows ACLs, redaction, OAuth/IPC/URI boundaries, command hooks, redirects/auth headers, remote manifests, checksums, archives, symlinks/junctions, quotas, updater staging | Reproductions for confirmed issues; resolved threat boundaries |
| A7 Dependencies and dead code | Direct/transitive features, Rust advisories and licenses, duplicate versions, git source pinning, unreachable code/assets/translations, obsolete suppressions | Dependency report, size attribution, proven removal ledger |
| A8 Storage and memory | Caches, logs, image decoding, event queues, SQL queries/pools, full-file buffers, concurrent verification/extraction and interrupted operations | Bounded budgets and HDD/SSD/memory-pressure results |
| A9 Compatibility and UX | Windows 10/11, low-end Intel GPU, offline cached operation, corrupt state, paths with spaces/Unicode, no administrator session | Compatibility table, recovery walkthrough and accessibility smoke checks |

Dead-code evidence must cover actual entry points, macro/registration usage, cfg paths, tests and serialized compatibility. A text search with zero hits is a lead. Dependency analyzers can miss proc-macro and runtime registration use; confirm candidates with build/behavior evidence before deletion. Keep database migrations required to open supported older databases; do not delete them because their version is old. Generated `.sqlx` data is part of reproducible offline SQL checks, not generic bloat.

Review new upstream advisories/history against the pinned baseline when implementation starts. Record whether a source bug was inherited or introduced, and check whether upstream already has a fix before maintaining an independent patch.

## 7. Build, release and update design

Initial shipped target: **Windows x86_64**, tested on the user's UHD 620 / 8 GB configuration and Windows 10. Audit every platform's source and workflow, but defer macOS/Linux/ARM packaging and external distro publication from Two Client's active release pipeline. Preserve portable core code unless removing it has a measured benefit and an explicit support decision.

Required release sequence:

1. Validate Two Client identity/configuration; reject default upstream identifiers/endpoints and absent production signing configuration.
2. Pin the Rust toolchain, actions, package tools and source inputs. Run format, lint, relevant tests and advisory/license checks. Build with the committed lockfile and `--locked`.
3. Build the app and useful CLI from one recorded source SHA; keep symbols as separate private artifacts without requiring a telemetry vendor.
4. Stage the correct architecture's Microsoft CRT beside the executable, and verify valid Microsoft signatures. Retain this existing upstream strength.
5. Authenticode-sign the app using Two Client's configured signer. Verify `Valid`, intended signer and timestamp policy; mere presence of a signature is insufficient.
6. Package the signed app into NSIS. Exercise clean install, upgrade, cancellation, uninstall, paths with spaces/Unicode and operation without a machine-wide CRT installation.
7. Authenticode-sign the final installer and verify it. Generate the updater signature over these **final bytes**, preserving upstream's correct ordering.
8. Produce checksums, source archive, attribution/license files, dependency inventory/SBOM, provenance and a complete update manifest. Reject missing/duplicate platform entries, wrong URLs, wrong versions and signature mismatch.
9. Upload to a **draft** release, fetch artifacts back and verify hashes/signatures/install behavior. Check that a rerun cannot overwrite a published version.
10. Promote only after validation. Publishing is a separate future action; this planning task does not create a public fork, push or publish a release.

Updates must never route Two Client users back to OneClient. Test wrong-key signatures, modified bytes, malformed manifests, missing assets, partial downloads, wrong architecture, downgrade/replay behavior, install failure and recovery to a working version. A valid binary signature and an updater signature are separate checks. Keep production key material out of logs and build caches.

Use least-privilege job permissions, separate untrusted PR checks from signing/publishing, and require all verification dependencies before manifest promotion. Pin executable downloads by digest. Validate release tags through environment variables rather than interpolating raw event data into shell source. Remove unnecessary external publishers and scheduled upstream-maintenance jobs from the fork rather than leaving them active under stale identities.

## 8. Ordered implementation and acceptance gates

Implementation begins only after the user reviews this proposed plan. The order is deliberate: characterize, isolate, audit, change, measure, ship.

| Phase | Work | Completion gate |
| --- | --- | --- |
| P0 Baseline preservation | Record source/snapshot hashes, tool availability, inventory and existing failures; do not modify `upstream` | Reproducible baseline reference and no claim of unrun checks |
| P1 Isolated development fork | Create a separate checkout/branch under `codex/`; configure Two Client identity, paths, disabled publishing and safe test roots | Coexists with OneClient; no shared updater or automatic data adoption |
| P2 Establish reproducible build and baseline | Build pinned upstream and isolated fork; run existing relevant tests; capture startup/idle/game baselines | Exact environment, commands, binaries and raw measurements recorded |
| P3 Complete A1–A9 audit | Finish review ledger; reproduce and rank bugs, performance costs and removal dependencies | Every source area/script assigned disposition; unresolved items explicitly tracked |
| P4 Correctness and trust fixes | Fix confirmed networking configuration, credential/path/installer/update issues and regressions before broad pruning | Targeted failure tests pass; independent release identity verified |
| P5 Launcher debloat | Remove unwanted UI/services, callers/assets/dependencies; lazy-load diagnostics; stop unnecessary background work | Minimal flow works; removed services make no connections; before/after resource data |
| P6 Lean game profiles | Create pinned per-version profiles, validate dependency closure/runtime and reversible presets | All selected version/loader combinations install, launch and repair; target GPU matrix documented |
| P7 Measured optimization | Tune actual hot paths, concurrency, caches, event coalescing and game settings in small changes | Repeated A/B evidence attributes gains; correctness and stability remain intact |
| P8 Windows delivery | Build an independent, validated draft release and update path | Clean Windows VM + real laptop install/update/uninstall/recovery pass; source/attribution included |
| P9 Final audit report | Summarize all findings, fixes, removals, deferred support, measurements and remaining limitations | No unresolved release-blocking defects; claims match captured data |

Do not combine large dependency upgrades, mass renaming, feature removal and algorithm changes in one patch. Each meaningful change includes the behavior it fixes and the smallest relevant validation. A reverted performance experiment is recorded without shipping its complexity.

## 9. Verification and performance gates

Detailed protocol: [`BENCHMARKS.md`](BENCHMARKS.md).

Initial engineering targets, to be confirmed against the measured baseline:

- Launcher idle: aim for at least 25% lower private bytes and at most 1% average total-system CPU across a settled two-minute sample. Record private bytes, working set, GPU memory and process tree separately; do not compare unlike metrics.
- Launcher readiness: aim for at least 20% lower median time to a usable cached profile. Separate first install, cold start and warm start; network outage must not block an already installed compatible profile indefinitely.
- During gameplay: close mode should leave zero Two Client launcher processes after successful handoff. If a small helper becomes necessary, justify its behavior and budget explicitly rather than reporting zero.
- Game: preserve stability and avoid a repeated regression greater than 5% in median FPS or 1% low at equal settings. Seek at least a 10% repeatable improvement in a predeclared bottleneck scenario before advertising an FPS/frame-time gain. Show run variation; a gain inside noise is unproven.
- Lower-quality presets get their own comparison, with resolution and distance reductions disclosed. Compare optimized OneClient as well as vanilla when appropriate.

These are targets, not achieved results or hardware-independent guarantees. If a target is unattainable without losing useful behavior or stability, present the evidence and revise the tradeoff explicitly.

Existing integration tests cover bundles, repair/install, native storage, shared groups, mod-folder sync, package updates, archives, bisect, sharing and cloud sync. Preserve tests for retained behavior; remove subsystem-specific tests with the subsystem only after proving they do not also protect shared behavior. Add regression coverage for confirmed bugs, dangerous file operations and installer/update failures; do not add tests that merely mirror cosmetic deletions.

Candidate commands during implementation (not run as part of this planning phase):

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release -p oneclient_app --locked
```

Adapt workspace/feature coverage after the scope reduction; record inherited warnings separately before enforcing a clean gate. Use advisory/dependency/size tools when available, pin their versions and report tools that could not run. Packager and VM tests supplement Rust tests.

## 10. Open inputs and explicit boundaries

Known: primary CPU/GPU/RAM; Windows 10 as a target; existing Minecraft scope. Still to measure: actual OS build, GPU driver/API support, disk type, free-memory behavior under the user's normal apps, thermal/power behavior and baseline performance. These do not block preparing this plan.

Before production publishing, supply the intended GitHub owner/repository, publisher identity, signing account/key custody and release hosting. The local fork, audit and testing can proceed without these by keeping publishing and production auto-install disabled.

No speculative removal is approved by a count of lines or dependencies alone. No kernel/system tuning, cheating features, fake FPS counter, account-ownership bypass, bundled Minecraft game files or unauthorized reuse of upstream signing credentials is part of this design.
