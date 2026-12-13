<div align="center">

<img src="packages/twoclient_app/assets/official/TwoClient-Ribbon-Header.png" alt="TwoClient logo" width="720" />

# TwoClient

A lightweight, performance-focused Minecraft launcher and client, engineered
for low-end laptops, integrated graphics, and memory-constrained systems.

[![CI](https://github.com/lolcaken/TwoClient/actions/workflows/ci.yml/badge.svg)](https://github.com/lolcaken/TwoClient/actions/workflows/ci.yml)

TwoClient is an independent fork of [Polyfrost OneLauncher](https://github.com/Polyfrost/OneLauncher)
(OneClient), GPL-3.0-only. Upstream attribution and licenses are preserved;
see [Credits](#credits) and `THIRD_PARTY_NOTICES.md`.

</div>

## Status

TwoClient builds and runs from source. There is **no signed installer and no
auto-update channel yet**: the updater ships disabled until a TwoClient
signing key and release hosting are configured (see
[docs/RELEASE.md](docs/RELEASE.md)). CI produces an unsigned development
artifact on GitHub Actions for verification only — do not treat it as a
release build.

Primary development target:

| Component | Reference hardware |
| --- | --- |
| CPU | Intel Core i5-8265U (4 cores / 8 threads) |
| GPU | Intel UHD Graphics 620 (integrated, shared memory) |
| RAM | 8 GB system memory (shared with the GPU; the "4 GB VRAM" some tools report is a shared limit, not additional memory) |
| OS | Windows 10 / 11 x64 |

Secondary targets: older Intel HD/UHD integrated graphics, older low-power
i3/i5 and AMD integrated systems, 4 GB RAM machines for light instances, and
HDD or SATA SSD storage. Performance numbers for the reference laptop are
**not yet measured** — see [Benchmarks](#benchmarks). Nothing in this README
claims a specific FPS.

## Features

Everything upstream OneLauncher ships is preserved (accounts, instances,
loaders, mods/bundles, resource packs, servers, saves, logs, CLI,
accessibility, offline use) — see [docs/FEATURE-PARITY.md](docs/FEATURE-PARITY.md)
for the per-feature ledger. TwoClient adds:

- **Settings → Performance** with hardware-aware presets (Potato, Low-End,
  Competitive, Balanced, Battery Saver, Extreme, plus field-level Custom
  overrides), a read-only preview of exact `options.txt` + heap changes,
  journaled Apply with Undo, and Restore defaults.
- **Auto Tune recommendation** — labeled as a hardware-based estimate, never
  as a measured FPS claim.
- **Instance → Performance preset** (Inherit / preset / Custom) in instance
  settings, with one resolver shared by preview, validation and launch.
- **Ultra-Light during gameplay** — hide the launcher while playing, disable
  decorative animation/background, restore on exit.
- **Working download-concurrency control** (upstream saved this setting but
  never used it). Applies immediately, clamped to 1–64.
- **Independent identity**: separate app data, updater trust (disabled until
  configured), executable metadata, icons, and env-var prefix
  (`TWOCLIENT_`). TwoClient installs side-by-side with OneClient without
  touching its data. Explicit copy-based import from OneClient is available
  in onboarding; credentials are never copied by import.

TwoClient develops **no custom Minecraft mods**. Optimization comes from the
existing open-source mod bundles (Sodium, Lithium, FerriteCore, …),
version-pinned and hash-verified upstream — see
[docs/OPTIMIZATION-MODS.md](docs/OPTIMIZATION-MODS.md).

## Performance profiles

| Profile | Render / sim distance | FPS cap (initial) | Intent |
| --- | --- | --- | --- |
| Potato | 4 / 4 | 30 | Fastest settings; minimal particles, clouds/entity shadows off |
| Low-End | 6 / 5 | 60 | First recommendation on the 8 GB reference laptop |
| Competitive | 6 / 5 | 60 (compare uncapped) | Reduced effects, VSync off, pacing-focused |
| Balanced | 8 / 5 | 60 | Native resolution, moderate effects |
| Battery Saver | 5 / 5 | 30 | Reduced load and background work |
| Extreme | 4 / 2 | Unlimited (game setting kept) | Maximum FPS candidate for weak integrated GPUs |
| Custom | your values | your values | Field-level overrides win over any preset |

Full details: [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## System requirements

| | Minimum (light instances) | Recommended |
| --- | --- | --- |
| OS | Windows 10 22H2 x64 | Windows 11 x64 |
| CPU | 2 cores / 4 threads | Intel Core i5-8265U class or better |
| GPU | Intel HD 520-class integrated | Intel UHD 620 or better |
| RAM | 4 GB (Potato profile, small instances only) | 8 GB |
| Disk | 5 GB free for launcher + one instance | SSD recommended; HDD works |

Supported Minecraft versions/loaders are exactly the upstream catalog
(1.8.9 Ornithe; 1.21.1, 1.21.10, 1.21.11, 26.1.2–26.4 Fabric). Bundles
currently declare Java 25. See [docs/COMPATIBILITY.md](docs/COMPATIBILITY.md).

## Installation

No signed installer is published yet. Options today:

1. **From source** — see [Building](#building). Produces
   `target/release/TwoClient.exe` (unsigned).
2. **CI artifact** — the `build-windows` job in
   [CI](https://github.com/lolcaken/TwoClient/actions/workflows/ci.yml)
   uploads an unsigned `TwoClient.exe` on each run. Development builds only;
   Windows SmartScreen will warn.
3. **Draft dev release** — `twoclient-0.1.0` (draft, unsigned) on GitHub
   carries `TwoClient-Setup.exe` (NSIS installer, smoke-tested) and
   `TwoClient-Portable.zip` with `SHA256SUMS.txt`. Windows x64 only.

See [docs/RELEASE.md](docs/RELEASE.md) for what blocks signed releases.

## Building

Prerequisites: Windows 10/11 x64, Visual Studio 2022 (MSVC v143 tools +
Windows SDK), Rust (workspace `rust-version = 1.97`; development used
1.98.1). Full instructions: [docs/BUILDING.md](docs/BUILDING.md).

```powershell
cargo test --workspace --locked
cargo build --release -p twoclient_app --locked
```

Note: the upstream fat-LTO release profile OOMs the link step on 16 GB
hosts. For local verification builds use the labeled thin-LTO override in
[docs/BUILDING.md](docs/BUILDING.md); the committed release profile is
unchanged.

## Architecture

Rust workspace (Freya/Skia GUI), 17 crates under `packages/twoclient_*`
plus `twoclient_io`. Overview: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Benchmarks

Methodology: [docs/BENCHMARKS.md](docs/BENCHMARKS.md). Harness:
`benchmarks/measure-launcher.ps1`. No benchmark results are published yet:
the upstream baseline binary could not be linked on the development host
(fat-LTO OOM, recorded in `docs/audit/baseline/BASELINE.md`), and the
reference laptop has not been measured. FPS, frame-time and memory claims
will only appear here with raw data and the exact scenario that produced
them.

## Troubleshooting

- **Settings preview says an option is missing** — older game versions
  lack some keys (e.g. simulation distance). The preview skips them with a
  reason; nothing is invented.
- **"options.txt changed since the preview"** — the file changed between
  preview and Apply. Nothing was written; review and apply again. Close
  Minecraft before applying: the game overwrites `options.txt` on exit.
- **Heap conflict warnings** — a `-Xmx` already present in your JVM
  arguments would duplicate the launcher heap argument. Remove it from
  JVM Arguments or clear the preset heap.
- **Start the game once first** — `options.txt` is created by the game on
  first launch; performance previews need it.

More: [docs/BUILDING.md](docs/BUILDING.md), `docs/audit/FINDINGS.md`.

## Known limitations

- No signed installer, no auto-update channel (disabled by design until
  configured).
- Bundle/mod metadata is still served from upstream-hosted catalogs
  (functional dependency, documented in
  [docs/REBRANDING-AUDIT.md](docs/REBRANDING-AUDIT.md)).
- macOS/Linux packaging is deferred; the codebase remains portable.
- Reference-laptop (i5-8265U/UHD 620/8 GB) performance is unverified.

## Roadmap

1. Measure: baseline vs TwoClient on the reference laptop
   ([docs/BENCHMARKS.md](docs/BENCHMARKS.md) runs A–D), then tune presets.
2. TwoClient-owned signed release + update channel
   ([docs/RELEASE.md](docs/RELEASE.md)).
3. Independent icon/brand polish and screenshots from the real build.
4. Normalize inherited formatting/lint baseline in dedicated commits.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Please keep changes small,
reversible, and verified; never commit credentials or signing material.

## Credits

- [Polyfrost](https://github.com/Polyfrost) — OneLauncher/OneClient
  upstream, its contributors, and the `interfrost` / `plusrenderer`
  libraries. TwoClient is an independent fork; upstream code remains under
  GPL-3.0-only (see `LICENSE`), and Polyfrost branding assets are **not**
  used by TwoClient (see `ATTRIBUTION.md` and `THIRD_PARTY_NOTICES.md`).
- Mod authors whose work ships inside the upstream bundles — see
  [docs/OPTIMIZATION-MODS.md](docs/OPTIMIZATION-MODS.md).
- Mojang/Microsoft trademarks belong to their owners; TwoClient is not
  affiliated with Mojang, Microsoft, or Polyfrost.

## License

GPL-3.0-only for TwoClient code, as upstream. See `LICENSE`. Third-party
notices: `THIRD_PARTY_NOTICES.md`.
