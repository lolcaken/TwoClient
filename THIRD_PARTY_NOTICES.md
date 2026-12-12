# Third-party notices

TwoClient is an independent fork of Polyfrost OneLauncher. This file lists
the major third-party components. The authoritative full dependency list is
`Cargo.lock` (regenerate the human-readable inventory with
`cargo tree --locked`).

## Upstream project

- **Polyfrost OneLauncher / OneClient** — base codebase, GPL-3.0-only.
  Copyright and license preserved in `LICENSE`. Polyfrost branding assets
  are all rights reserved per `ATTRIBUTION.md` and are not used by
  TwoClient: the app icon, wordmark, and installer graphics are original
  TwoClient artwork (`scripts/generate-icon.py`).
- **interfrost** (Polyfrost) — Minecraft version/loader metadata client.
- **plusrenderer** (Polyfrost) — skin/cape rendering used by the wardrobe.
- **Poly+ services** (`plus.polyfrost.org`) — optional upstream account
  features, preserved as-is; external service, not part of TwoClient.

## Libraries (selection)

- Freya / Skia (`freya`, `skia-safe`) — native GUI rendering.
- sqlx + SQLite — local database.
- reqwest / rustls / aws-lc / ring — networking and TLS.
- tokio — async runtime.
- serde / serde_json — serialization.
- `cargo-packager` / `cargo-packager-updater` — packaging and (disabled)
  update machinery.
- Sentry SDK — crash reporting, unused without an explicit build-time DSN.

Each crate keeps its own license, included in the crates.io/GitHub sources
referenced by `Cargo.lock`.

## Content

- Minecraft bundles and mods are downloaded from upstream/Modrinth/
  CurseForge catalogs at pinned versions with recorded hashes. Mod
  licenses and redistribution terms are tracked per package in
  `docs/OPTIMIZATION-MODS.md` evaluation gates before any inclusion change.
- TwoClient does not redistribute Minecraft game files, game assets, or
  proprietary mods.

## Trademarks

Minecraft is a trademark of Mojang AB. Microsoft, Xbox, Windows, and
related marks belong to the Microsoft group. Polyfrost and OneClient are
marks of their respective owners. TwoClient is an independent community
fork and is not affiliated with or endorsed by Mojang, Microsoft, or
Polyfrost.
