# Architecture

TwoClient keeps upstream OneLauncher's workspace boundaries. Names below
use the post-rebrand crate names (`twoclient_*`, `twoclient_io`).

## Workspace map

| Crate | Responsibility |
| --- | --- |
| `twoclient_app` | Freya/Skia GUI (`TwoClient.exe`), onboarding, settings pages, wiring |
| `twoclient_cli` | CLI commands, local IPC, updater client (channel-gated) |
| `twoclient_core` | Launcher state, settings store, launch orchestration, process supervision, sharing/sync |
| `twoclient_cluster` | Instance model, settings profiles + performance resolver, storage layout |
| `twoclient_db` | SQLite (sqlx): clusters, accounts metadata, setting profiles, migrations |
| `twoclient_auth` | Microsoft/Xbox authentication and credential store |
| `twoclient_java` | Java runtime discovery/download/verification |
| `twoclient_mc` | Minecraft version resolution, launch arguments, downloads |
| `twoclient_content` | Packages (Modrinth/CurseForge), bundles, modpacks, repair |
| `twoclient_net` | HTTP client, downloads, global in-flight semaphore |
| `twoclient_events` | Event bus between core and UI |
| `twoclient_protocol` | Deep links (`twoclient://`), file associations, open helpers |
| `twoclient_io` | Atomic file writes, hashing, archive extraction, streaming IO |
| `twoclient_common` | Paths, domain types, memory defaults, constants |
| `twoclient_discord`, `twoclient_polyplus` | Optional upstream integrations (preserved) |
| `twoclient_macro` | Proc macros (icon naming) |

## Data flow (launch)

```
UI / CLI → launch coordinator (twoclient_core::game::launch)
  → resolve instance + settings profile (global ← instance sparse merge)
  → performance resolver → preview-equivalent options.txt apply (journaled)
  → verified artifacts + Java runtime (twoclient_content / twoclient_java)
  → JVM command built once from the resolved profile (single -Xmx)
  → child process supervised by GameProcessManager
```

Settings resolution order: defaults → global profile → instance profile →
explicit per-field overrides. The performance resolver
(`twoclient_cluster::performance::resolve`) is the single implementation
shared by the Settings preview, validation, and the launch hook.

`options.txt` remains the source of truth for values a preset does not
propose changing. Performance application edits only existing lines
(`twoclient_core::game::performance_options`), snapshots the original file
(hash + bytes) into `.twoclient-performance-undo.json` next to it, writes
atomically, and aborts if the file changed since preview. Undo restores
original values per key, preserves unrelated edits, and reports conflicts.

## Persistence

- `settings.json` — launcher settings incl. the global game profile.
  Location: `TwoClient/TwoClient` under the OS data dir (debug builds:
  `TwoClient-dev`), overridable via `TWOCLIENT_SETTING_<KEY>` env vars
  (legacy `ONECLIENT_SETTING_` still accepted).
- `user_data.db` (SQLite, sqlx migrations) — clusters, named setting
  profiles (incl. the `performance` JSON column), accounts metadata.
- Per-instance game directories hold `options.txt`, saves, mods, logs.
  The undo journal lives beside `options.txt` (metadata, safe to delete).

## Identity and isolation

Executable `TwoClient.exe`, app id `io.github.lolcaken.TwoClient`, data
roots under `TwoClient`, deep-link scheme `twoclient://` (legacy
`oneclient://` share-code parsing retained), env prefix `TWOCLIENT_`.
OneClient and TwoClient coexist: separate data dirs, IPC, and updater
trust. The updater is inert unless `TWOCLIENT_UPDATE_ENDPOINT` and
`TWOCLIENT_UPDATE_PUBKEY` are both set at runtime (see `docs/RELEASE.md`).

## Background work

Startup tasks, cloud sync (opt-in account feature), catalog refreshes and
log tailing run in `twoclient_core`. The in-flight HTTP semaphore limit
comes from the saved `max_concurrent_requests` setting and resizes live
(`twoclient_net`). Ultra-Light mode is a launcher-settings combination
(hide-on-play + animations/background off), applied by the platform
supervisor which already restores exactly once on game exit.
