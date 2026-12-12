# Two Client benchmark protocol

Status: planned; no benchmark results exist yet. Date: 2026-12-13.

## Hardware and environment

Primary target supplied by the user: Intel Core i5-8265U (4 cores, 8 threads), Intel UHD 620, 8 GB system RAM. C: reports 476 GB total / 266 GB free. Dedicated graphics memory, disk type and OS build have not been established. Record actual driver, renderer/API, Java vendor/version/architecture, display mode, scaling, power mode, AC/battery state, temperatures, CPU clocks, background workload and available memory before tests.

Windows 10 and Windows 11 are test targets. Use real hardware for game/GPU measurements; a VM can validate installers and file behavior. A secondary 4 GB Intel iGPU machine is a compatibility target when available, not a result to infer from limiting memory on the primary laptop.

## Baselines and comparisons

Pin upstream SHA `497f744d4a16347b491cc1d8041967ebcda10acc`, launcher release profile and captured content manifests. Preserve baseline binaries with hashes. Use separate directories/accounts/test worlds so neither launcher changes the other's setup. Prevent baseline crash-report submission and production updater installation in the test environment; record any changed baseline settings.

Use four comparisons, each answering a different question:

| Comparison | Hold fixed | What it establishes |
| --- | --- | --- |
| Upstream launcher vs Two Client | Same game, mods, Java, settings and launch behavior | Launcher overhead only |
| Upstream Performance pack vs lean Two Client pack | Same compatible game/loader/runtime, visual settings and launcher state | Effects of mod removal/substitution |
| Two Client balanced vs low-end preset | Same content/runtime/hardware/world | Explicit visual-quality tradeoff |
| Vanilla vs optimized profile, where compatible | Same world route, display settings and measurement method | Contextual gain from the whole mod stack |

Do not credit Two Client with performance work that upstream already includes. Keep a separate result for default end-to-end user behavior, which may combine game-profile changes and launcher shutdown. Do not use that result to attribute an individual cause.

## Launcher workloads

Measure first-install separately from normal starts. Define startup timestamps before collecting data: process creation, first interactive window, cached profile usable, and game process ready. A painted splash screen is not launch readiness.

- At least five cold-start samples across genuinely reset cache/reboot conditions; record the exact cold procedure.
- Ten warm-start samples from the same prepared profile.
- Settled idle with Play visible, settings visible, window hidden and background mode if retained: two minutes each, with startup work excluded and listed separately.
- Game handoff: process tree and resource use until the game exits; close/reopen launcher and recover session state.
- Fresh Java install and game install: peak private bytes, verification/extraction CPU, throughput, disk queue and cancellation/retry behavior. Test constrained bandwidth separately from the local disk bottleneck.
- Cached launch with network disconnected, timeouts, malformed metadata and unavailable optional endpoints.
- Large local mod list and log file; repeated page open/close; thirty-minute idle for retained periodic work and memory growth.

Capture process-tree private bytes, working set, CPU seconds/total-system percentage, thread/handle counts, disk and network bytes and GPU use. Include child processes. Record that file cache and working-set trimming can alter apparent memory without reducing actual allocations. Poll at a documented interval, typically one second, with the same instrumentation in both builds.

## Game workloads

Initial full comparisons: 1.8.9/Ornithe and one modern Fabric version from the frozen supported catalog. Run install/launch/repair smoke tests for every catalog combination before claiming preserved support; expand full performance coverage before advertising version-wide gains.

Use identical local worlds, seeds, routes/camera positions, entities, resource packs, resolution, graphics options, distances, FPS caps and VSync. Test uncapped foreground rendering for throughput and a realistic capped session for resource/thermal behavior. Report server/world simulation changes separately from rendering gains. Do not compare a quiet menu to actual gameplay.

Scenarios:

1. Static scene in a pre-generated area to expose renderer and entity costs.
2. Repeatable movement through a pre-generated area to observe frame pacing.
3. Controlled chunk-generation route in separately copied identical worlds.
4. Dense entities/particles under a repeatable local workload.
5. Fifteen-minute sustained session to expose memory growth and thermal throttling.

For each main condition, allow at least a two-minute warmup, then collect five runs of three minutes each. Alternate/randomize condition order and allow comparable thermal recovery. Do not compare the first shader/JIT compilation run with a warmed counterpart. Use a frame-time capture method actually verified to work with that loader and graphics backend; capture-tool support must be tested before selecting it as the standard.

Report median FPS, frame-time p50/p95/p99, 1% low, stutter count, process memory and available system RAM, paging/hard faults, CPU/GPU load, relevant GC pauses, peak temperature and sustained clock behavior. Define 1% low as `1000 / mean(slowest 1% frame times in ms)` for raw-frame data; never mix a tool's differently defined statistic without labeling it. Declare a stutter threshold in advance, for example a frame over 50 ms, and report the count per minute.

Keep per-run summaries and raw traces; compare distributions across runs. Explain variation and repeat a suspected regression. FPS gains that disappear at equal settings or within run-to-run noise remain unproven. Avoid intrusive profiling during the final FPS measurement; profile separately to locate causes.

## Heap, threading and preset experiments

On the 8 GB target, compare 2,048 MB and 3,072 MB game heap maxima with the required compatible runtime and current version-aware flags. Start from existing upstream behavior, not a copied JVM flag list. Profile OS/iGPU headroom, native memory, loading time, GC, paging and sustained play. Record if a selected modern pack needs more than the target can comfortably supply.

Explore bounded networking/install concurrency in small steps, such as 4/8/16 active operations, only after exposing which limiter applies to headers, streamed bodies, ranged parts, hashing and extraction. Record throughput and peak memory/disk contention together. Do not infer that a saved setting controls all of these.

Low-end preset starting candidates: 1280×720, 4–6 chunk render distance, reduced simulation distance where supported, fast graphics, clouds/shaders off and reduced particles. Apply only known version-appropriate keys after preview and backup; preserve user overrides. These numbers are experimental starting points, not finalized recommended settings for every version.

## Acceptance and artifacts

Initial goals: at least 25% lower idle private bytes, at most 1% settled average total-system CPU, at least 20% faster median cached-profile readiness and zero launcher processes after successful close-mode handoff. They are proposed goals awaiting a baseline.

Equal-settings game comparisons must not show a repeatable regression exceeding 5% in median FPS or 1% low. Require at least 10% repeatable improvement in a predeclared bottleneck scenario for an advertised additional game-performance gain. Stability and correct rendering take precedence over a higher counter. Record exceptions and obtain a scope decision instead of silently dropping a supported version.

Each result records commit, binary hash, mod-lock hash, Java build, machine/driver/OS, scenario and settings, instrumentation version, date, run order, raw trace path and caveats. A report contains baseline, candidate, delta and variation, including negative results. Keep credentials, tokens and private server information out of shared traces.
