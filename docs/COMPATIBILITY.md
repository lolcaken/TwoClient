# Compatibility

## Minecraft versions and loaders

From the captured upstream catalogs (2026-12-13 snapshots in
`docs/audit/snapshots/`). "Bundle" = stable upstream bundle set at capture.

| Minecraft | Loader | Java (bundle override) | Stable bundles | Status |
| --- | --- | --- | --- | --- |
| 1.8.9 | Ornithe | 25 | HUD, Performance, QoL, Utility | Catalog-verified; runtime unverified |
| 1.21.1 | Fabric | 25 | HUD, Performance, QoL, Utility | Catalog-verified; runtime unverified |
| 1.21.10 | Fabric | — | none in capture | Version selectable; no bundle claim |
| 1.21.11 | Fabric | 25 | HUD, Performance, QoL, Utility | Catalog-verified; runtime unverified |
| 26.1.2 | Fabric | 25 | HUD, Performance, QoL, Utility | Catalog-verified; runtime unverified |
| 26.2 | Fabric | 25 | HUD, Performance, QoL, SkyBlock, Utility | Catalog-verified; runtime unverified |
| 26.3 | Fabric | 25 | HUD, Performance, QoL, SkyBlock, Utility | Catalog-verified; runtime unverified |
| 26.4 | Fabric | 25 | HUD, Performance, QoL, Utility | Catalog-verified; runtime unverified |

All 30 captured bundle manifests hash-matched their catalog SHA-1 values
(consistency evidence only; mod contents were not executed). Loader version
in every bundle: fabric-loader 0.20.1. Do not infer Java 8 for 1.8.9 — the
bundle declares 25.

Performance-preset `options.txt` support is version-adaptive: modern keys
(`simulationDistance`, `entityDistanceScaling`, `biomeBlendRadius`, …) are
only proposed when present in the installed game's file; the preview lists
skipped fields with reasons.

## Operating systems

| OS | Status |
| --- | --- |
| Windows 11 x64 (build 26200, dev host) | Builds + unit tests run; GUI smoke pending final verification |
| Windows 10 x64 | Target; not yet exercised (dev host has no second OS) |
| Windows 11/10 on i5-8265U/UHD 620/8 GB | Target; unverified until measured there |
| macOS / Linux | Code remains portable; packaging deferred, untested |

## Hardware tiers

| RAM detected | Default recommendation (Balanced preference) |
| --- | --- |
| < 6 GB (incl. unknown) | Potato |
| 6–10 GB (reference laptop) | Low-End |
| > 10 GB | Balanced |

Capabilities are detected at runtime (`total_ram_mb`, available RAM); no
laptop model names are hardcoded. Integrated-GPU shared-memory limits are
treated as limits, never as additive VRAM.

## Known incompatibilities / deferred

- Forge/NeoForge loaders are not in the upstream catalog at the pinned
  baseline and are not added by TwoClient.
- Shaders (Iris) ship in bundles; presets never toggle shader packs.
- Publisher channels (AUR/COPR/Flatpak/Crowdin/nightly) were removed from
  the fork pipeline; see `docs/RELEASE.md`.
