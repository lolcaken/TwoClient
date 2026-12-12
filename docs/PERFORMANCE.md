# Performance engineering

Target: i5-8265U / Intel UHD 620 / 8 GB shared RAM. The GPU's reported
"4 GB VRAM" is a shared-memory limit on this class of system — never add it
to system RAM. All recommendations are computed from detected total/available
RAM, never from a hardcoded laptop model.

## Profiles

One typed model (`PerformanceProfile`: optional preset + sparse field
overrides) lives on the existing settings profiles. Resolution precedence —
defaults < global < instance < explicit field overrides — is implemented
once in `twoclient_cluster::performance::resolve` and shared by preview,
validation, and launch. Changing a global field moves inheriting instances
only; explicit instance overrides are untouched (covered by unit tests).

| Profile | Render | Sim | FPS cap | Particles | Clouds | Graphics | Entity shadows | VSync | Biome blend | Mipmaps | Entity dist. | Heap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Potato | 4 | 4 | 30 | minimal | off | fast | off | — | — | — | — | 2048 |
| Low-End | 6 | 5 | 60 | decreased | off | fast | — | — | — | — | — | 2048 |
| Competitive | 6 | 5 | 60* | decreased | fast | fast | off | off | — | — | — | 2560 |
| Balanced | 8 | 5 | 60 | decreased | fast | fancy | — | — | — | — | — | 3072 |
| Battery Saver | 5 | 5 | 30 | minimal | off | fast | off | off | — | — | — | 2048 |
| Extreme | 4 | 2 | unlimited† | minimal | off | fast | off | off | 0 | 1 | 50% | 2048 |

\* Starting point for the capped-vs-uncapped comparison in
`docs/BENCHMARKS.md`, not a recommendation to cap.
† The adapter skips writing `maxFps` (unlimited spelling differs per game
version) and says so in the preview. "—" means *not proposed*: the game's
current value is kept. Heap values are MiB starting candidates; on the 8 GB
target evaluate 2048 / 2560 / 3072 against GC pauses, paging and native
memory before changing the recommendation.

Unsupported fields are skipped in the preview with a reason (key absent in
this version's `options.txt`, unrecognized current spelling, unlimited-FPS
sentinel). Values are validated (ranges; a `-Xmx` already in launch args
conflicts with the launcher heap and is rejected, never duplicated).

## Auto Tune

Settings → Performance → Auto Tune maps a preference (Maximum FPS →
Extreme, Maximum Smoothness → Competitive, Balanced → RAM-based:
<6 GB Potato, 6–10 GB Low-End, >10 GB Balanced) to a preset with a
plain-language reason. Until gameplay measurements exist on the target
machine this is labeled a hardware-based estimate in the UI; no scores or
improvement percentages are shown.

## JVM / heap

- Exactly one effective `-Xmx`: from the resolved profile heap. No copied
  universal flag lists; version-aware upstream flag gating is preserved.
- Initial heap stays modest (upstream 512 MB); heap is not forced equal to
  initial.
- Candidates on 8 GB: 2048 (start), 2560, 3072 MiB. Judge by load time,
  GC pause time, paging/hard faults and native (non-heap) JVM memory — not
  by FPS alone. A heavy pack whose documented minimum exceeds the safe
  range surfaces a conflict instead of silently raising memory or dropping
  mods (validation message in the preview/apply path).

## Launcher runtime

- **Concurrency (F01 fixed):** `max_concurrent_requests` now feeds
  `NetConfig.max_inflight_requests` (clamped 1–64), sizes the request
  semaphore at startup, and resizes it live on settings save (permit
  add/forget). Default remains 25.
- **Ultra-Light:** a settings combination (hide launcher while playing via
  the existing platform supervisor, animations and dynamic background off,
  no auto-opened log). The supervisor restores the window exactly once when
  the last tracked game exits, including multi-instance cases.
- **Launch hook:** resolved performance values are re-applied to
  `options.txt` before spawn (after bundle install), best-effort — failure
  logs a warning and launches with the game's current values.
- Startup/idle/gameplay budgets and the A–D comparison protocol live in
  `docs/BENCHMARKS.md`. No target-laptop numbers exist yet; see
  `docs/audit/baseline/BASELINE.md` for the blocked fat-LTO baseline.

## What presets never do

- Overwrite whole `options.txt` (only existing lines, unknown keys and
  comments preserved) or touch saves, screenshots, user mods, configs.
- Change keybinds, accessibility settings, resource packs, or shader
  selection (shaders are a mod/content choice, not a preset field).
- Install/remove mods. Mod changes go through bundles/bundled profiles
  (`docs/OPTIMIZATION-MODS.md`).
- Rewrite server-controlled settings.
