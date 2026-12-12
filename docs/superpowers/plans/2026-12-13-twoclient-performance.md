# TwoClient Performance + Rebrand Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (inline, user-supplied) with superpowers:test-driven-development per task.

**Goal:** Ship Settings → Performance (presets incl. Extreme, Auto Tune recommendation, preview/apply/undo, Ultra-Light combo) on the existing OneLauncher fork, then rebrand to TwoClient, then publish private repo lolcaken/TwoClient.

**Architecture:** Typed sparse `PerformanceProfile` extends existing `GameSettingsProfile` (global in settings.json, named profiles in DB via new TEXT column + migration). One resolver expands preset→field values with per-field source (instance override > global > preset). `options.txt` adapter in twoclient_core builds preview, applies with snapshot journal + atomic write, undo merges preserving unrelated edits. Launch path re-applies resolved values best-effort. UI is one settings page reusing existing rows/dropdowns/dispatch.

**Tech Stack:** Rust 2024, Freya, sqlx/sqlite, serde. Upstream base `497f744d4a16347b491cc1d8041967ebcda10acc` (twoclient-2.14.1-39).

**Spec:** user master prompt 2026-12-13 + Additional Engineering Directive 2026-12-13 (TwoClient identity, Extreme profile, Auto Tune, Ultra-Light, private GitHub).

## Global Constraints
- Product name exactly `TwoClient`; preserve upstream history, GPL-3.0-only + ATTRIBUTION; keep upstream remote.
- No custom Minecraft mod (no TwoCore). Optimization mods only via existing bundles/manifests, compatibility-checked.
- Target: i5-8265U/UHD620/8GB shared RAM (4GB VRAM label = shared limit, never added). Dev host is Core Ultra 5 225U/16GB — target FPS claims stay unverified until run on target.
- Existing instances unchanged until user applies preview. Never overwrite whole options.txt; preserve unknown keys/lines/comments.
- No fabricated FPS/scores. Missing measurements labeled estimate/unavailable.
- Push only to private lolcaken/TwoClient; never upstream; no secrets; review Actions before push.

## Review Focus
- Shared game_dir instances: applied options affect siblings sharing folder — preview must name game_dir; undo journal per game_dir.
- Game overwrites options.txt on exit: launch-hook apply must run before spawn, after bundle install.
- Global preset change must not clobber explicit instance overrides (acceptance example A/B).
- Concurrent edit between preview and apply: re-read + expected-content check aborts.
- Rebrand rename must not break external protocol URLs/IDs (Polyfrost services, Modrinth/CurseForge) — classify remains.

---

### Task 1: Baseline record
**Files:** `docs/audit/baseline/` (in planning repo, copy in at T9)
- [ ] Finish `cargo build --release -p twoclient_app --locked` on clean 497f744d; record exe hash/size, exit code.
- [ ] Reconcile counts: tracked files, INVENTORY.csv rows, 30 manifests, 15 findings vs current tree.

### Task 2: Performance model + resolver (twoclient_cluster)
**Files:** Create `packages/twoclient_cluster/src/performance.rs`; modify `profile.rs`, `profiles.rs`, `lib.rs`
**Produces:** `Preset{Potato,LowEnd,Competitive,Balanced,BatterySaver,Extreme}`, `PerformanceValues` (all Option fields: render_distance u8, simulation_distance u8, max_fps u32 (0=unlimited), particles u8, clouds String, graphics_mode u8, entity_shadows bool, vsync bool, biome_blend u8, mipmap_levels u8, entity_distance_scale_x100 u16, mem_max_mb u32), `PerformanceProfile{preset: Option<Preset>, values: PerformanceValues}`, `Preset::values()`, `recommend(total_ram_mb, AutoTunePreference)->(Preset,&str)`, `AutoTunePreference{MaxFps,MaxSmoothness,Balanced}`, `resolve(global,instance)->ResolvedPerformance{values,preset,sources}`, `validate(&PerformanceValues,&str launch_args)->Vec<String>` (ranges + duplicate -Xmx detection).
- [ ] RED tests: acceptance example (A inherits 6→global 8; B explicit 10 stays); Extreme values (render 4, sim lowest=2? use 4? spec: lowest supported practical — vanilla min sim 5 in UI, options accepts lower; use 2 with clamp note? decide sim=5? Extreme: sim 4? Keep 2..32 validate, Extreme sim=2); recommend(7900MB,Balanced)=LowEnd, (7900,MaxFps)=Extreme, (4000,*)=Potato; validate rejects render 99, mem 99999, launch_args containing -Xmx.
- [ ] Run RED, implement minimal, GREEN. Commit.

### Task 3: Persistence (DB migration + profile fields)
**Files:** Create `packages/twoclient_db/migrations/20261213000000_setting_profile_performance.sql`; modify `models/setting_profile.rs`, `dao/setting_profile.rs` (runtime queries, no query! cache), `twoclient_cluster/profile.rs` (field, from_row/into_row, merge_global field-level), `profiles.rs` (ProfileUpdate.performance)
- [ ] RED: round-trip test in profile.rs (performance survives row), migration test pattern in migrate.rs tests (column exists).
- [ ] Implement. Run `cargo test -p twoclient_db -p twoclient_cluster --locked`. Commit.

### Task 4: options.txt preview/apply/undo (twoclient_core)
**Files:** Create `packages/twoclient_core/src/game/performance_options.rs`; modify `game/mod.rs`
**Produces:** `FieldChange{key,current:Option<String>,proposed,source,reason}`, `Preview{changes,skipped,game_dir}`, `build_preview(text,resolved)->Preview` (skips absent keys + unrecognized current values), `apply_text(text,edits)->String` (reuse game_options::apply_options, make pub(crate)), `undo_merge(original,applied_edits,current)->(String,Vec<String> conflicts)`, async `apply_performance(state,game_dir,exclude,preview)->Result<Journal>`, `undo_performance(state,game_dir,exclude)->Result<UndoReport>`. Journal `.twoclient-performance-undo.json` next to options.txt.
- [ ] RED tests: preview skips missing simulationDistance on old text; apply preserves unknown lines/CRLF; undo preserves unrelated edit made after apply, flags conflicting key; concurrent-edit hash mismatch aborts (pure fn).
- [ ] Implement, GREEN, commit.

### Task 5: Launch hook + F01 concurrency wiring
**Files:** modify `twoclient_core/src/game/launch.rs` (after profile resolve ~L351: best-effort apply resolved performance, warn-not-fail), `twoclient_net/src/config.rs` (+`max_inflight_requests`, clamp 1..=64), `service.rs` (use config value for semaphore), `twoclient_core/src/state.rs` (pass settings value at startup)
- [ ] RED: clamp test in config.rs; service semaphore permits == configured (existing test patterns).
- [ ] Implement, GREEN, commit. Note runtime-change needs restart if semaphore fixed at construction.

### Task 6: Settings → Performance UI (+ Ultra-Light, Auto Tune)
**Files:** Create `packages/twoclient_app/src/view/app/settings/performance.rs`; modify `settings/mod.rs`, `routes.rs` (Route::SettingsPerformance `/app/settings/performance`), `layout/settings_shell.rs` (tab+group), `lang/en_us.json`, `hooks/actions.rs` (apply/undo actions)
**Produces:** page with hardware row (total/available RAM), Auto Tune preference + recommended preset + reason, preset dropdown, instance selector (clusters query), render/sim/FPS numeric fields, Ultra-Light toggle (sets launch_behaviour=HideWhilePlaying, animations off, dynamic bg off via launcher settings save), live preview labels, Apply / Undo / Restore defaults buttons.
- [ ] RED: settings search inventory test must pass with new SearchItems (existing test in settings_shell.rs).
- [ ] Implement, `cargo test -p twoclient_app --locked settings` GREEN, fmt. Commit.

### Task 7: Rebrand to TwoClient (mechanical, scripted)
**Files:** scripted replace across repo (record script in benchmarks/tools), `packages/twoclient_*` → `packages/twoclient_*`, `twoclient_io` → `twoclient_io`, Cargo manifests, `[[bin]] name="TwoClient"`, installer `TwoClient-Setup.exe`, paths.rs roots `TwoClient`, env prefix `TWOCLIENT_` (accept legacy `TWOCLIENT_` read fallback), i18n keys `twoclient.`→`twoclient.`, constants label, updater (F02: env-gated TWOCLIENT_UPDATE_*; disabled when unset — never upstream endpoints in shipped build).
- [ ] RED/proof: rg counts before; after: residual classification list.
- [ ] Rename + build + tests. Separate commits per sub-step (strings, crates, binary/installer, updater). Icon: recolor existing asset via PIL to distinct TwoClient icon set.
- [ ] Generate `docs/REBRANDING-AUDIT.md` from residual search with classification per occurrence group.

### Task 8: Docs + parity + mods matrix + benchmarks harness
**Files:** `README.md` rewrite, `docs/{FEATURE-PARITY,REBRANDING-AUDIT,COMPATIBILITY,OPTIMIZATION-MODS,PERFORMANCE,ARCHITECTURE,BUILDING,RELEASE}.md`, `SECURITY.md`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md` Unreleased, copy planning `docs/audit/` + `docs/BENCHMARKS.md`, `benchmarks/` harness script (launcher startup/idle measurement, dev-host labeled).
- [ ] OPTIMIZATION-MODS: evaluate 19 directive candidates against captured 30 manifests (present: Sodium/Lithium/FerriteCore/ImmediatelyFast/EntityCulling/ModernFix/FastQuit/C2ME in bundles; absent named ones listed not-recommended/absent). No new mod installs.
- [ ] FEATURE-PARITY seeded from audit surface-inventory.csv with change/verification columns; unverified marked honestly.
- [ ] Commit.

### Task 9: Workflows + private GitHub publish
**Files:** `.github/workflows/` — remove upstream publisher workflows (aur/copr/flatpak/nix-updater/crowdin/changelog_publish/twoclient_release/twoclient_nightly), add `ci.yml` (fmt/clippy/test/build windows, no publish/deploy/step-security none) + `windows-build.yml` workflow_dispatch unsigned artifact only.
- [ ] Secrets scan of diff vs 497f744d (rg token patterns), review Actions triggers.
- [ ] `gh repo create lolcaken/TwoClient --private` (verify not exists first), origin=lolcaken/TwoClient, upstream=Polyfrost/OneLauncher, push codex/twoclient + main, set default main, verify visibility PRIVATE + README renders. Commit/push only intended commits.
- [ ] Final whole-branch review (cavecrew-reviewer subagent on diff), fix Critical/Important, rerun suites.

### Task 10: Verification + handoff
- [ ] `cargo fmt --all -- --check`, clippy touched crates, `cargo test --workspace --locked` (or record failures), release build, packaged exe smoke (launch process, kill).
- [ ] Update PROGRESS.md (planning repo + copy to impl), final report: shipped, settings location, recommended profile evidence, before/after (build only; FPS unverified on target), blockers (target laptop absent, signing/update infra absent), commit IDs, artifact paths.
