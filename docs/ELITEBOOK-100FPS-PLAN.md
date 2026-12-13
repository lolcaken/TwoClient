# EliteBook 100-FPS plan

Goal: fully optimized client for low-end EliteBook-class laptops
(i5-8265U / Intel UHD 620 / 8 GB reference; detect, never hardcode model
names), targeting **100+ FPS**.

Honest framing up front: **100 stable FPS is a target to verify, not a
promise.** It is only meaningful with settings attached. This plan defines
the target precisely, then works down a measured fallback ladder until the
hardware actually passes it.

## Target definition (acceptance gate)

A configuration "passes" when, on the target EliteBook, plugged in:

- Median FPS ≥ 100 over each 3-minute capture (5 captures, warmup ≥ 2 min)
- 1% low ≥ 60 (1000 / mean of slowest 1% frame times)
- Frames > 33.3 ms: near zero; > 50 ms spikes: explained per run
- 20-minute sustained run: last-5-min median within 10% of first-5-min
  (no heat-soak collapse), no crashes, no monotonic memory growth
- Two resolution tiers, reported separately:
  - **Tier A (native):** panel native resolution
  - **Tier B (performance):** 1280×720 (or 75% scaling) — expected tier
    for UHD 620 in any but trivial scenes

VSync decision (explicit): at a 60 Hz panel, VSync ON caps *displayed*
FPS at 60. Rendering above refresh without VSync tears. Default stays
VSync ON (user directive); the 100-FPS gate therefore applies to Tier B
with an explicit VSync OFF override, or to 120 Hz+ panels with VSync ON.
The plan records which mode produced every number.

## Phase 0 — Identify the machine (nothing tunes blind)

Record on the target EliteBook: exact model, CPU, iGPU + driver version,
RAM size/channels, panel resolution/refresh, storage type, Windows build,
power plan. TwoClient Diagnostics shows what it can detect; unknowns stay
"Unavailable". Comparable EliteBook/ThinkPad/Latitude units re-run Phase 1
before inheriting any tuned defaults — tuning is keyed to detected tiers
(RAM size, core count), never to a model string.

## Phase 1 — Baseline harness (runs A–D, `docs/BENCHMARKS.md`)

- Capture with **PresentMon** (Windows, measures actually-presented
  frames of `javaw.exe`) — primary FPS/frame-time source. Sodium HUD/F3
  only as sanity cross-check, never as the report source.
- Identical disposable world copies; same camera path/time/weather;
  pre-generated-chunk route (steady state) and fresh-generation route
  (separate) reported separately.
- A: stock OneClient · B: TwoClient identical settings · C: + preset ·
  D: + mod-config tuning (Phase 3). Alternate build order, ≥2 min warmup,
  5×3 min captures, +1×20 min sustained, battery runs separate and labeled.
- Record per run: commit, exe hash, mod-lock (bundle manifest hash), Java
  build, exact `options.txt` diff, heap/collector flags, resolution,
  VSync, cap, temperatures/clocks where measurable, AC/battery.

Exit gate: baseline table exists with medians+ranges. No tuning claims
before this exists.

## Phase 2 — Launcher-side tuning experiments (one variable at a time)

On top of the shipped presets, sweep on the target and keep only measured
wins (each: 5×3 min, same world/path):

| Lever | Candidates |
| --- | --- |
| Render distance | 4 / 5 / 6 chunks |
| Simulation distance | 2 / 3 / 5 |
| Resolution scale | 100% / 75% / 50% (Tier B ladder) |
| Mipmap levels | 0 / 1 / 2 |
| Entity distance scaling | 50% / 75% / 100% |
| Particles | minimal / decreased |
| Smooth lighting (`ao`) | off / on |
| Heap | 2048 / 2560 / 3072 MiB |
| Collector | Generational ZGC (current default ≥21) vs G1 pause 50 vs G1 pause 25 |
| StringDedup | on / off |
| `-Xms` | current scaling vs fixed 512 |

Keep a known-good launch configuration at every step; a lever that wins
average FPS but wrecks P99/GC pauses is rejected and recorded.

## Phase 3 — In-game mod stack tuning

Current pinned Fabric Performance stack only (Sodium, Sodium Extra,
Lithium, FerriteCore, ImmediatelyFast, EntityCulling, ModernFix, C2ME,
ScalableLux, Iris-off, VMP/Gnetum/Ixeris present). No new mods this plan —
candidates stay governed by `docs/OPTIMIZATION-MODS.md` gates. Launcher
writes only absent keys (never overwrites); experiments below are run by
editing configs on the test copy and recording the winning values into
the launcher's absent-key defaults.

| Mod / file | Experiment keys | Why |
| --- | --- | --- |
| Sodium `sodium-options.json` | `chunk_builder_threads` 0(auto)/2/3/4; `chunk_build_defer_mode`; `cpu_render_ahead_limit` 1 vs 3; `use_entity_culling` (dup with EntityCulling — test off); `quad_splitting_mode` | Chunk meshing is the biggest CPU sink at low distances; thread count must leave the render thread room on 4 cores |
| Sodium Extra `sodium-extra-options.json` | animation settings (lava/fire/water/portal off), particle sub-toggles (rain splash/block break), sky/sun/moon detail off | Pure render savings, zero gameplay effect |
| ImmediatelyFast `immediatelyfast.json` | `map_atlas_size` 2048→1024; enhanced batching/font atlas on (default) | HUD/text-heavy scenes, inventory FPS |
| EntityCulling `entityculling.json` | `tracingDistance` 128→64 (matches 4-chunk render); `sleepDelay` 10→20; `hitboxLimit` | Less trace work per frame |
| C2ME `c2me.toml` | `globalExecutorParallelism` capped to cores−2 vs default expression | Chunk-gen threads competing with render thread |
| ModernFix `modernfix-mixins.properties` | perf mixins stay default-on (append-only, never override) | Mostly startup/memory; verify no regression |
| Lithium / FerriteCore | defaults only (`lithium.properties` untouched) | No meaningful knobs; risk > reward |
| PolyPlus/Polydium/OneConfig | **In-game profiles**: create per-preset mod profiles in-game (watermark HUD off, cosmetics in-menu only); document steps — launcher cannot write OneConfig profile files safely | HUD watermark + cosmetics render cost; setup-wizard leftovers off |
| Shaders/resource packs | no shaderpack; default pack only for runs B–D | Iris present ≠ enabled; a shader invalidates Tier A feasibility |

In-game mod profiles vs launcher presets (often confused): mod profiles
are per-mod saved config sets inside the game (OneConfig screens);
launcher presets write `options.txt`/JVM/mod-config defaults. The plan
tunes both layers independently and records both in every run.

Exit gate: D-run config table (every key changed vs shipped defaults,
with measured delta per change). Changes that only help average FPS in
menu/static scenes but not the movement route are rejected.

## Phase 4 — Sustained/thermal + fallback ladder

1. 20-minute sustained run at the candidate config; first vs last 5 min.
2. If the gate fails, degrade in order, re-running the 5×3-min gate at
   each step: resolution 100→75→50% → render 6→5→4 → entity distance
   75→50% → mipmaps 1→0 → particles minimal → sim 5→3→2.
3. The first passing rung becomes the recorded config for that detected
   tier (RAM/core-derived), written back into preset defaults +
   OPTIMIZATION-MODS documentation with its raw data. If even the last
   rung fails, the honest output is the measured ceiling (e.g. "72 FPS
   median / 41 1% low at 720p"), not a tuned-until-it-passes claim.

## Phase 5 — Ship the tuning

- Bake winning values into preset definitions + mod-config absent-key
  defaults (still never overwriting user-edited configs or keybinds,
  accessibility, resource packs, shader choices).
- Re-run full gate (clippy/tests/build + Phase 1 spot-check A vs final).
- Update `docs/PERFORMANCE.md` tables with the measured tier configs and
  link raw captures under `benchmarks/results/` (sanitized).

## Open inputs needed from the machine owner

- Exact EliteBook model (for the record; tuning itself uses detected tiers)
- AC power available for benchmark sessions (assumed yes)
- Permission to install PresentMon locally for measurement (free Intel/
  Microsoft tool; not bundled into TwoClient)
