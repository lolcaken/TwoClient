# Two Client implementation progress

Latest task authority: the user's implementation request of 2026-12-13. **Preserve every upstream feature unless removal receives explicit approval.** Earlier plan proposals to remove integrations, pages, platform support, reporting, Java migration or distribution formats are superseded. No feature removals are approved.

## Repositories and resumption

- Planning/evidence repository: `C:/Users/moath/Documents/ChatGPT/TwoClient` (this file).
- Untouched reference clone: `C:/Users/moath/Documents/ChatGPT/TwoClient/upstream`.
- Implementation Git worktree: `C:/Users/moath/.codex/worktrees/twoclient/TwoClient`.
- Implementation branch: `codex/twoclient`, based on `497f744d4a16347b491cc1d8041967ebcda10acc`.
- Worktree has been attached to this Codex chat.
- Source edits must occur in the implementation worktree, never the reference clone. Evidence/docs currently remain in this planning repository; copy milestone documents into the implementation branch before committing the implementation milestone.

## Current work (2026-12-13, session resume)

Implementation is underway on `codex/twoclient` in the worktree above.
Baseline: upstream fat-LTO release build **fails on this host** (LLVM OOM,
twice) — recorded in `docs/audit/baseline/BASELINE.md`; verification uses
per-crate tests plus a labeled thin-LTO override for the exe smoke build.

Shipped so far (commits on `codex/twoclient`):
- `f1a53e2a` audit evidence + plan + benchmark harness imported.
- `d3dce6d5` performance presets/resolver (`twoclient_cluster::performance`).
- `6732e296` persistence: DB migration + profile field.
- `f7fdb09c` options.txt preview/journaled apply/undo (core).
- `7fb02c4d` F01 concurrency wiring + launch-hook options apply.
- `d24926c9` Settings → Performance UI, instance preset row, actions.
- `f511a259`/`463ded20` TwoClient rebrand (crates, binary, paths, icons,
  updater isolation) + legacy-compat corrections.
- `7d28ca49` read-only CI, publisher workflows removed, F14 CRT guard.

Published 2026-12-13 to private repo `lolcaken/TwoClient`
(https://github.com/lolcaken/TwoClient), branches `main` (default) and
`codex/twoclient` synced. Final whole-branch review completed (12 critical
/ 18 risk findings; all criticals fixed in `e12902dd` + follow-ups).
Workspace lib tests: 1,543 passed locally and in CI. CI run 49053279558
green: clippy ✓, test ✓, build-windows ✓ (unsigned `TwoClient.exe`
artifact), fmt report-only ✗ (inherited baseline). Dev-host launcher
smoke: window-ready 893 ms, idle ~98 MB private / 0% CPU (see
`benchmarks/results/`). Target-laptop measurements remain unverified.

Open leads carried over: dependency resolver depth-4 traversal; settings
sidebar system-fact rediscovery; F04/F05/F13 release gates (CI now runs
fmt/clippy/test/build; signing blocked on infra).

## Environment constraints and honest claims

- Development host: Windows 11 Pro 10.0.26200 x64, Core Ultra 5 225U, 16,632,401,920 bytes physical RAM. This is **not** the user's i5-8265U/UHD 620/8 GB benchmark laptop.
- C: had approximately 16 GB free when the build started. Watch disk use during dependency/Skia compilation; do not delete unrelated user data or caches.
- No FPS, memory improvement, functional parity or successful release artifact is claimed yet.
- Production GitHub owner, Two Client updater public key and signing configuration are not supplied. Preserve update capability via explicit independent configuration; do not reuse upstream production trust or invent a release URL.

## Initial audit leads to verify

- F01 disconnected saved request-concurrency setting.
- F02/F03 independent update trust and side-by-side data/installer identity.
- F04 signature validation checks reject only NotSigned in two places.
- F05/F06/F13 deterministic release/test/input/manifest checks.
- F14 unsafe arbitrary recursive CRT output-directory deletion.
- Additional content lead: required-dependency resolver silently stops traversal at depth four.
- Additional UI lead: Settings sidebar synchronously rediscovers immutable system facts on rerender; cache without changing copy/search behavior.

## Milestone gates

- [x] Complete and freeze `docs/FEATURE-PARITY.md` plus granular controls/settings/CLI/background inventory before product modifications.
- [x] Establish unchanged baseline build/tests and record available runtime measurements. (Baseline build failed: fat-LTO OOM — see BASELINE.md)
- [x] Complete classified all-file and 30-manifest audit with honest manual/automated coverage.
- [x] Implement and test isolated fork branding/trust without removing integrations or migration/import capabilities.
- [x] Fix confirmed bugs and source-level inefficiencies, compiling/testing after significant changes.
- [x] Commit verified milestones; record failed/blocked checks explicitly.
- [x] Preserve dependency-aware optional performance-profile capability and existing profiles.
- [x] Validate all release formats/capabilities to the environment's supported extent; build actual Windows artifacts. (Unsigned exe built locally + in CI; signed installer blocked on infra — see docs/RELEASE.md)
- [x] Independent final review and remaining-regression report.

Ruling: pre-change inventory and read-only baseline work may run concurrently; no product source edits occur before inventory freeze. Cost if wrong: baseline must be rebuilt if source changes overlap compilation.

Ruling: earlier removal proposals are replaced by lazy/optional initialization and efficient replacements. Cost if wrong: greater binary size and verification scope, accepted to meet explicit parity requirements.
