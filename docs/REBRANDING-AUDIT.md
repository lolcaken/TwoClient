# Rebranding audit — OneClient/OneLauncher → TwoClient

Date: 2026-12-13. Baseline `497f744d`, rebrand commits `f511a259`,
`463ded20`. Method: `scripts/rebrand.py` (549 files, ~14.8k replacements),
crate/dir renames via `git mv`, then manual fixes (paths organization,
updater isolation, Sentry default removal, binary name, packager IDs) and
two over-reach corrections (legacy migration source, share-code schemes).

Verification commands (from repo root):

```powershell
rg -i -F --count-matches oneclient .
rg -i -F --count-matches onelauncher .
rg -i -c "oneclient|onelauncher" packages benchmarks
```

## Totals (case-insensitive, incl. historical docs)

| Pattern | Matches | Files |
| --- | --- | --- |
| oneclient | 11,612 | 35 |
| onelauncher | 61 | 17 |
| one client | 1 | 1 |
| one launcher | 1 | 1 |
| one_client | 1 | 1 |
| one-client | 1 | 1 |
| one-launcher | 1 | 1 |

The bulk of matches lives in `docs/audit/**` (baseline inventories and
snapshots that record upstream file paths/content verbatim — historical
evidence, intentionally not rewritten).

## Code residuals (packages/, benchmarks/) — all classified

| File | Matches | Classification |
| --- | --- | --- |
| `packages/twoclient_core/src/migration/mod.rs` | 8 | Migration compatibility — `OneClientV1` import source |
| `packages/twoclient_core/src/migration/oneclient_v1.rs` | 5 | Migration compatibility — reads legacy OneClient v1 data dirs (`OneClient` folder, `ONECLIENT_V1_DIR`) |
| `packages/twoclient_core/src/sharing/code.rs` | 3 | Migration compatibility — legacy `oneclient://` share schemes still parse |
| `packages/twoclient_core/src/settings/store.rs` | 2 | Migration compatibility — legacy `ONECLIENT_SETTING_` env prefix accepted |
| `packages/twoclient_cli/src/update.rs` | 2 | Migration compatibility — legacy `ONECLIENT_DISABLE_AUTOUPDATE` honored; comment naming upstream |
| `packages/twoclient_core/tests/sharing.rs` | 1 | Migration compatibility — legacy-scheme parse test |
| `packages/twoclient_app/Cargo.toml` | 1 | Required attribution — copyright line credits upstream |
| `packages/twoclient_common/src/constants.rs` | 1 | Required attribution — comment explaining removed upstream Sentry DSN |

No unresolved branding issues remain in product code.

## Non-code residuals by classification

| Classification | Locations |
| --- | --- |
| Required attribution | `ATTRIBUTION.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `README.md` credits, `SECURITY.md` scope notes, Cargo copyright line |
| Historical reference | `CHANGELOG.md` (pre-fork entries), `docs/TWOCLIENT-PLAN.md`, `docs/audit/**`, `docs/superpowers/plans/2026-12-13-twoclient-performance.md` |
| Migration compatibility | `docs/FEATURE-PARITY.md` findings table, `scripts/rebrand.py` (pattern list is its input data) |
| External API compatibility | See below |

## External identifiers intentionally unchanged

`packages/twoclient_common/src/constants.rs` and manifests still reference
Polyfrost-hosted services that upstream features depend on (303
case-insensitive `polyfrost` matches repo-wide, mostly docs; 12 in code
constants/manifests):

- Bundle/metadata catalogs: `meta.polyfrost.org`, `data-v2.polyfrost.org`
  — where stable bundles come from; a TwoClient-owned catalog is future
  work (docs/RELEASE.md), and changing these URLs now would break installs.
- Poly+ backend `plus.polyfrost.org`, legal pages `polyfrost.org/legal/*`
  — optional upstream account features/terms, preserved per parity policy.
- Crash-data list `raw.githubusercontent.com/Polyfrost/CrashData` —
  upstream crash-mod list, read-only data.
- Microsoft client ID, CurseForge API key, Discord app ID — public
  application identifiers required for sign-in/API compatibility.

What *was* removed: the upstream updater endpoint + signing key
(`twoclient_cli::update`), the built-in upstream Sentry DSN, the
`org.polyfrost.OneClient` bundle id (now
`io.github.lolcaken.TwoClient`), and all Polyfrost branding assets
(icon set, wordmark, repo banner, `.icon`/`icns`).

## Missed-variant fixes caught by this audit

- Bare `ONECLIENT` wordmark text in the pixel theme → `TWOCLIENT`.
- `Kind::Oneclient` CLI enum variant → `Twoclient` (DB kind is an integer
  repr; rename is storage-safe).
- Linux desktop template filename/content and macOS `Info.plist` bundle
  name → TwoClient (macOS/Linux packaging itself remains deferred).
- Share-code schemes: generation now emits `twoclient://`; parsing still
  accepts `oneclient://` and `oneclient-dev://`.

## Identity checklist

| Component | Value |
| --- | --- |
| Product / repo / exe | TwoClient / lolcaken/TwoClient / `TwoClient.exe` |
| Installer / portable (planned) | `TwoClient-Setup.exe` / `TwoClient-Portable.zip` (not yet produced) |
| App directory | `TwoClient` (org segment `TwoClient`, app segment `TwoClient` / `TwoClient-dev`) |
| Crates | `twoclient_*`, `twoclient_io` |
| Env prefix | `TWOCLIENT_` (legacy `ONECLIENT_` read fallback for settings/autoupdate) |
| App id | `io.github.lolcaken.TwoClient` |
| Deep links | `twoclient://` (+ legacy parse) |
| User agent | `TwoClient <version> (https://github.com/lolcaken/TwoClient)` |
