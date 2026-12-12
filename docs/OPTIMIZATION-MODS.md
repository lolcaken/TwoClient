# Optimization mod compatibility

Status: evaluated from captured upstream bundle manifests (30 bundles,
`docs/audit/snapshots/bundle-manifests.json`, SHA-1 matched catalog at capture
2026-12-13). Mod JARs were not downloaded, decompiled or executed during this
evaluation; per-mod performance impact on the i5-8265U/UHD 620 target is
**unverified** until benchmarked per `docs/BENCHMARKS.md`. No custom mod
(TwoCore or otherwise) is developed by TwoClient.

TwoClient does not bundle its own mod pack. It uses the existing upstream
bundle infrastructure: exact versions are pinned inside each bundle manifest
(archive SHA-1 in the stable catalog), loader is `fabric-loader 0.20.1` for
every captured bundle, and every bundle declares `javaVersionOverride: 25`.
Any future TwoClient-pinned manifest must keep that pinning + hash
verification; a filename match alone is never an install reason.

## What the existing Performance bundles already ship

Modern Fabric Performance bundles (1.21.1, 1.21.11, 26.1.2, 26.2, 26.3; 26.4 is
a smaller 36-file set):

| Directive candidate | In modern Performance bundles | Pinned example (1.21.1) |
| --- | --- | --- |
| Sodium | Yes | sodium-fabric-0.8.15+mc1.21.1 |
| Lithium | Yes | lithium-fabric-0.15.4+mc1.21.1 |
| FerriteCore | Yes (not in 26.4 set) | ferritecore-7.0.3-fabric |
| ImmediatelyFast | Yes | ImmediatelyFast-Fabric-1.6.15+1.21.1 |
| EntityCulling | Yes | entityculling-fabric-1.12.3-mc1.21.1 |
| ModernFix | Yes | modernfix-fabric-5.25.1+mc1.21.1 |
| C2ME | Yes (alpha builds) | c2me-fabric-mc1.21.1-0.4.0-alpha.0.30 |
| FastQuit | Yes (not in 26.2/26.3/26.4 sets) | fastquit-3.0.0+1.20.6 |
| Sodium Extra | Yes | sodium-extra-fabric-0.9.7+mc1.21.1 |
| MoreCulling | No | — |
| Noisium | No | `zfastnoise` ships instead (functionally adjacent; not equated here) |
| Dynamic FPS | No (modern); yes on 1.8.9 (`dynamic-fps-1.0.0`) | — |
| Enhanced Block Entities | No (`obe` ≠ EBE; not equated) | — |
| Krypton | No | — |
| Memory Leak Fix | No | — |
| BadOptimizations | No | — |
| Exordium | No | — |
| Alternate Current | No | — |
| ThreadTweak | No | — |

Also present in modern Performance bundles and retained as-is: Iris (shader
support — Extreme/Low-End presets turn shaders off but do not remove Iris),
Fabric API, fabric-language-kotlin, Cloth Config and other config libraries
that retained mods require, `vmp`, `particle_core`, `cull-fewer-leaves`,
`ScalableLux`, `structure_layout_optimizer`, `servercore`, `sciophobia`,
`slipstream`, `logcleaner`, `asynclogger`, Polyfrost libraries
(OneConfig/Polycompose/Polydium/PolyPlus — required by retained mods, not
removed on filename suspicion), ModMenu, Debugify.

1.8.9 (Ornithe) Performance bundle is a different stack (20 files): no
Sodium/Lithium/FerriteCore. It ships Ornithe libraries, Argentum, Starlight,
Dynamic FPS 1.0.0, SoundFix and the Polyfrost libraries above. Modern Fabric
optimization mod names must never be applied to 1.8.9.

## Candidate disposition

| Candidate | Disposition | Reason |
| --- | --- | --- |
| Sodium + Sodium Extra | Keep (upstream-pinned) | Present in every modern Performance bundle at version-pinned builds; renderer foundation other mods build on. |
| Lithium | Keep | Present in every modern Performance bundle. |
| FerriteCore | Keep where pinned | Present except 26.4 set; memory-footprint mod relevant to 8 GB target. Do not add to 26.4 without a pinned, verified build. |
| ImmediatelyFast | Keep | Present in every modern Performance bundle. |
| EntityCulling | Keep | Present in every modern Performance bundle. |
| ModernFix | Keep | Present in every modern Performance bundle. |
| C2ME | Keep with caution | Present, but alpha builds; chunk-threading interacts with simulation distance. Benchmark separately (BENCHMARKS.md run D protocol) before crediting gains. |
| FastQuit | Keep where pinned | Present in 1.21.1/1.21.11/26.1.2 sets only. |
| Dynamic FPS | Not added (modern) | Absent from modern bundles; background FPS limiting must not be reported as foreground gain. 1.8.9 bundle already ships 1.0.0. Revisit only with a pinned build + pacing measurement. |
| MoreCulling, Noisium, Krypton, Memory Leak Fix, BadOptimizations, Exordium, Alternate Current, ThreadTweak, Enhanced Block Entities | Not added | No pinned build in the captured, hash-verified manifests. Adding any requires: exact MC/loader/Java support, dependencies, license/redistribution terms, incompatibility check against the pinned set above, then one-change-at-a-time benchmark. Smallest-first rule: none is a prerequisite for the Extreme preset, which works through options.txt/JVM settings. |

Known redundancy risks to check before any addition: MoreCulling vs
EntityCulling/Sodium culling paths; Noisium vs Lithium/VMP worldgen paths;
Krypton vs Fabric networking changes in bundled `Gnetum`/`Ixeris` vicinity;
Memory Leak Fix vs ModernFix/FerriteCore overlap. These are evaluation gates,
not findings — none of the absent candidates is installed, so none can
conflict today.

## Version matrix (captured)

| Minecraft | Loader | Java (bundle override) | Performance bundle files | Optimization candidates present |
| --- | --- | --- | --- | --- |
| 1.8.9 | Ornithe (fabric-loader 0.20.1) | 25 | 20 | Dynamic FPS only (Ornithe stack) |
| 1.21.1 | Fabric | 25 | 46 | Sodium, Sodium Extra, Lithium, FerriteCore, ImmediatelyFast, EntityCulling, ModernFix, C2ME, FastQuit |
| 1.21.11 | Fabric | 25 | 48 | same as 1.21.1 |
| 26.1.2 | Fabric | 25 | 46 | same as 1.21.1 |
| 26.2 | Fabric | 25 | 47 | same minus FastQuit |
| 26.3 | Fabric | 25 | 47 | same minus FastQuit |
| 26.4 | Fabric | 25 | 36 | same minus FastQuit, FerriteCore |

1.21.10 appears in the version catalog with no stable bundle in the capture;
no optimization claim is made for it.

## Rules for any future addition

1. Pin exact mod version + archive hash in a TwoClient-owned manifest; verify
   hash before publish (existing bundle installer behavior).
2. Record MC range, loader, Java, dependencies, license and redistribution
   permission in this file before enabling.
3. Benchmark one change at a time, then combined (BENCHMARKS.md runs C/D);
   keep the pre-change bundle as known-good fallback.
4. No mod is auto-installed by a performance preset. Presets change
   options.txt/JVM/launcher settings only.
