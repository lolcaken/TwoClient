# Two Client implementation progress

Latest task authority: the user's implementation request of 2026-12-13. **Preserve every upstream feature unless removal receives explicit approval.** Earlier plan proposals to remove integrations, pages, platform support, reporting, Java migration or distribution formats are superseded. No feature removals are approved.

## Repositories and resumption

- Planning/evidence repository: `C:/Users/moath/Documents/ChatGPT/TwoClient` (this file).
- Untouched reference clone: `C:/Users/moath/Documents/ChatGPT/TwoClient/upstream`.
- Implementation Git worktree: `C:/Users/moath/.codex/worktrees/twoclient/TwoClient`.
- Implementation branch: `codex/twoclient`, based on `497f744d4a16347b491cc1d8041967ebcda10acc`.
- Worktree has been attached to this Codex chat.
- Source edits must occur in the implementation worktree, never the reference clone. Evidence/docs currently remain in this planning repository; copy milestone documents into the implementation branch before committing the implementation milestone.

## Current work

1. Read the completed plan, findings and benchmark protocol. Accepted the user's parity override; using behavior-preserving refactoring.
2. Created the isolated implementation worktree. No product changes yet: mandatory pre-change feature inventory is in progress.
3. Started the unchanged upstream release build from the implementation worktree. Log: `docs/audit/baseline/upstream-build.log`. Initial tool session ID: 98991. Check live process and log before rerunning.
4. Parallel source auditors: UI surfaces; content/auth/Java/DB/bundles; release/CLI/protocol/common/events/polyio. They are read-only on product source until the feature inventory is frozen.
5. Primary implementer owns core/network audit, integration of feature parity, baseline/verification, independent branding and performance-preserving fixes.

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

- [ ] Complete and freeze `docs/FEATURE-PARITY.md` plus granular controls/settings/CLI/background inventory before product modifications.
- [ ] Establish unchanged baseline build/tests and record available runtime measurements.
- [ ] Complete classified all-file and 30-manifest audit with honest manual/automated coverage.
- [ ] Implement and test isolated fork branding/trust without removing integrations or migration/import capabilities.
- [ ] Fix confirmed bugs and source-level inefficiencies, compiling/testing after significant changes.
- [ ] Commit verified milestones; record failed/blocked checks explicitly.
- [ ] Preserve dependency-aware optional performance-profile capability and existing profiles.
- [ ] Validate all release formats/capabilities to the environment's supported extent; build actual Windows artifacts.
- [ ] Independent final review and remaining-regression report.

Ruling: pre-change inventory and read-only baseline work may run concurrently; no product source edits occur before inventory freeze. Cost if wrong: baseline must be rebuilt if source changes overlap compilation.

Ruling: earlier removal proposals are replaced by lazy/optional initialization and efficient replacements. Cost if wrong: greater binary size and verification scope, accepted to meet explicit parity requirements.
