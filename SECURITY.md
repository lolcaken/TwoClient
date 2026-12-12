# Security policy

## Supported versions

Only the current development revision is supported. There is no signed
release channel yet (see `docs/RELEASE.md`); unsigned CI artifacts are
verification builds, not distribution releases.

## Reporting a vulnerability

Use GitHub private vulnerability reporting on this repository:
<https://github.com/lolcaken/TwoClient/security/advisories/new>.

Please include: affected version/commit, reproduction steps, impact, and
whether credentials or downloaded content are involved. Do not attach real
account tokens, Microsoft credentials, or private signing material; use
synthetic fixtures instead.

## Scope notes

- Credentials: TwoClient stores account credentials locally and never
  includes them in exports, logs, or diagnostics. Windows protection relies
  on user-profile ACLs (inherited upstream behavior; see F09 in
  `docs/audit/FINDINGS.md`).
- Updates: auto-update is disabled until a TwoClient channel is configured
  via `TWOCLIENT_UPDATE_ENDPOINT` + `TWOCLIENT_UPDATE_PUBKEY`. Upstream
  OneLauncher update endpoints/keys never ship in TwoClient builds.
- Downloads: artifacts are hash-verified before publishing into instances.
- Crash reports: no DSN is compiled in. Reports are never sent anywhere
  unless a builder explicitly sets `TWOCLIENT_SENTRY_DSN` at build time
  and the user has not declined reporting.
- Hooks/env/JVM arguments are user-controlled local configuration, executed
  as the user. TwoClient does not sanitize the user's own launch commands.
