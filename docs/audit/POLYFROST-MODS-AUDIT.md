# In-game mod audit — Polyfrost-authored mods & full jar inventory

Date: 2026-12-13. Scope: all 148 jars (291 MB) in the live instance
(`…\.minecraft\mods\1.21.11 Fabric\`), static analysis only — nothing was
executed. Scanner: `scripts/audit-mod-jars.py` (raw results:
`docs/audit/mod-jars-audit.json`). Nested jars were inventoried by name and
branding-scanned in a separate pass; native binaries were inventoried by
name/size only (not reverse-engineered).

## Headline findings

1. **The in-game "OneClient" branding users see is PolyPlus**, a single
   89 MB mod: window title (`OneClientWindowTitle`), loading splash,
   watermark HUD, main-menu replacement, onboarding wizard, cosmetics.
   Fixed for players by the launcher's same-length jar patcher
   (`twoclient_core::game::brand_patch`, commit `f28a8f00`).
2. **PolyPlus ships Epic Online Services natives** (`EOSSDK-Win64-Shipping.dll`
   et al. + XAudio2 redist) for EOS friends/party/voice — the bulk of its
   89 MB. It also bundles Cosmetica/cloaks API clients and a themes
   marketplace.
3. **EvergreenHUD phones home for weather**: `ip-api.com` geolocation +
   Open-Meteo forecast + Twitch counters via decapi.me. Privacy-relevant
   for a HUD mod; config-gated but present.
4. **Hotwire downloads/adds mods at runtime** inside the game — a real
   trust surface beyond the launcher's hash-verified bundle installs.
5. **OneConfig is the theme/config hub**: PolyTheme/UITheme tokens drive
   the look of every Polyfrost mod screen; translations come from
   `translations.r2.polyfrost.org`.
6. **Polydium is genuinely performance code** (GL dedup/reuse mixins,
   OpenGL/Vulkan graphics-API switch in video options, LWJGL shaderc/spvc
   natives) — keep.
7. **No smoking-gun malware patterns**: no `Runtime.exec` anywhere;
   `ProcessBuilder` appears in 5 mods (needs purpose review per mod —
   listed below); `URLClassLoader` only in spark (known profiler) and
   UniLib (dynamic mod loading library).

## Polyfrost-authored in-game mods (the suite)

| Mod | Version | Size | Role in-game |
| --- | --- | --- | --- |
| PolyPlus | 2.6.8 | 89 MB | Everything social/cosmetic: EOS friends/party/voice, cosmetics (Cosmetica + cloaks APIs), wardrobe, watermark HUD, window title, main-menu + onboarding wizard, controller emotes/voice binds, themes marketplace |
| Polydium | 1.4.43 | 25 MB | Client perf mixins (GL dedup, texture setup reuse, screen optimizations) + OpenGL/Vulkan backend switch |
| OneConfig | 1.11.2 | 14 MB | Config framework + UI theme system (PolyTheme tokens) used by all suite mods; HUD element API; ModMenu replacement; translations |
| PolyCompose | 3.1.6 | 15 MB | JetBrains Compose runtime (40+ nested libs) rendering OneConfig/PolyPlus screens |
| Hotwire | 0.9.7.6-beta.4 | 4.6 MB | Add/remove/update Fabric mods *while the game runs* (Modrinth downloads in-game) |
| EvergreenHUD | 3.10.3 | 1.1 MB | HUD widgets incl. real-world weather (ip-api + Open-Meteo), Twitch counts (decapi), lyrics APIs |
| VanillaHUD | 3.5.22 | 420 KB | Bossbar/scoreboard/tablist customization (45 mixins) |
| CrashPatch | 2.3.1 | 224 KB | Crash/disconnect screens (OneConfig-themed) |
| Chatting | 3.2.8 | 221 KB | Chat window redesign |
| + ~20 small QoL mods | various | KBs | autotext, behindyouv3, chattweaks, colorsaturation, damagetint, overflowanimations/particles, polyblur, polycrosshair, polyhitbox, polynametag, polysprint, polytime, polyweather, REDACTION (screenshot redaction), screencapper, smartsearch, soundtweaks, CrashPatch (above) |

Author strings for screencapper/overflowanimations are third-party
(Deftu/Mixces) but they embed Polyfrost packages and appear in the suite
bundle.

## Per-mod detail (deep dive)

### PolyPlus 2.6.8 (89,417 KB, 9,315 entries)
- Entrypoints: `preLaunch`, `client`, `voicechat` (P2P voice plugin),
  `debugify`, `mixinsquared` compat. Breaks: auto-reauth, wwaypoints <0.9.
- Assets: `mainmenu/` (61), `onboarding/` (49), `lobby/` (41),
  `modicons/` (34), `shaders/` (27), `textures/`, `sounds/`, `ico/`,
  `startup/`, `emoji/`, `font/`, `post_effect/`.
- Nested: EOS wrapper, concentus (Opus), javamp3, rnnoise4j (noise
  suppression), plusrenderer, MediaSession, mixinsquared.
- Natives: `EOSSDK-Win64-Shipping.dll`, Linux/macOS EOS libs,
  `xaudio2_9redist.dll`.
- Domains: polyfrost.org (17), plus-staging.polyfrost.org, status + data-v2
  subdomains, minecraftservices/microsoftonline (auth), modrinth.
- Branding: `OneClient` ×564 in scanned text (title class, configs, lang),
  star `icon.png` (160 KB). All covered by the launcher's jar patcher
  except package paths (`org/polyfrost/…`, immutable).

### Polydium 1.4.43 (25 MB)
- Perf mixins: GL draw dedup, GUI texture setup reuse, title-fade skip,
  plus Vulkan backports; video-options **Graphics API** selector
  (OpenGL/Vulkan) with Sodium compatibility handling.
- Natives: LWJGL shaderc/spvc (all platforms), MoltenVK (macOS).
- No network domains found.

### OneConfig 1.11.2 (LGPL-3.0)
- Theme system: `PolyTheme`, `UITheme`, theme tokens/typography/spacing
  consumed by CrashPatch/Chatting/EvergreenHUD/VanillaHUD screens.
- 37 core mixins (events, HUD hooks, window focus, music ducking…),
  46 nested jars (Adventure chat libs, shims).
- Translations: `translations.r2.polyfrost.org/v1` (note: bare `/v1`, a
  different base than the launcher's `/oneclient/v1` tree).
- Breaks list pins minimum versions of the whole suite (itself a compat
  contract).

### Hotwire beta (PolyForm-Strict-1.0.0)
- Adds/removes Fabric mods at runtime; 117 mixins over Fabric internals
  (events, networking, resource packs, registries).
- Nested: hotwire-core + per-version game jars 1.21.1→1.21.11.
- Risk note: in-game downloads bypass launcher hash pinning by design;
  treat as trusted-code execution surface.

### EvergreenHUD 3.10.3
- Weather widgets call `http://ip-api.com/json` (IP geolocation),
  `api.open-meteo.com` (forecast), `decapi.me` (Twitch followers/viewers),
  plus lyrics APIs (lrclib/kugou). `ProcessBuilder` ×10 (purpose not
  determined statically).
- Recommendation: keep, but document the geolocation call; consider a
  defaults review (weather off) in a future parity-safe change.

### Steamroller of small mods
The remaining ~20 Polyfrost QoL mods are small, single-purpose, and mostly
config/HUD tweaks. Notable: REDACTION (redacts screenshots — privacy-positive),
CrashPatch (above), screencapper (clip/screenshot tooling, talks to
Polyfrost-hosted stuff), smartsearch (search UI).

## Network endpoints inventory (all 148 jars, top)

`github.com` (338 refs, mostly metadata/links), `easings.net` (animation
lib), `modrinth.com`/`api.modrinth.com`, `discord.gg`, `optifine.readthedoc`,
`maven.apache.org`, license/documentation noise (`w3.org`, `apache.org`…),
`polyfrost.org` (27) + `data-v2.polyfrost.org` (9) + `translations.r2…`,
`api.minecraftservices.com` (auth), `decapi.me`, `ip-api.com`,
`api.open-meteo.com`, `spark.lucko.me`. No unknown C2-style domains stood
out; most counts are metadata URLs in fabric.mod.json/license strings.

## Native code inventory

| Jar | Natives |
| --- | --- |
| polyplus | EOS SDK (Win/Linux/Mac) + XAudio2 redist — largest native surface |
| polydium | LWJGL shaderc/spvc + MoltenVK |
| spark | async-profiler (`libasyncProfiler.so`, hotspot attach dlls) |
| voicechat | Opus/lame/rnnoise/speex per-arch |
| gla (macOS GL) | `libgla.dylib` |

## Process execution surface

`ProcessBuilder` strings in: evergreenhud (10), spark (7, profiler —
expected), polyplus (5), polydium (2), polycompose (1), packed_packs (1).
None verified as malicious statically; spark's is its documented profiler
launch. `Runtime.exec`: none anywhere.

## Hash verification vs captured bundles

113/148 jars differ from the captured 30-manifest snapshot. This is
**expected drift, not tampering**: the instance carries all four bundles
(HUD+Performance+QoL+Utility) with auto-update enabled, so versions moved
past the 2026-12-13 capture (e.g. polyplus 2.6.8 vs captured 2.6.7;
polydium/polysprint/rendertweaks newer than any capture). Basename-keyed
comparison also collides across MC versions. Re-capturing a fresh
manifest set is the way to re-baseline; the launcher's live catalog
hash-checks remain the runtime authority.

## Recommendations (parity-safe)

1. Keep the suite (parity directive) — but the branding patcher stays:
   title/splash/watermark/logo now render TwoClient in instance copies.
2. Document EvergreenHUD geolocation in user-facing mod docs; consider
   weather-widget default review with the mod's own config (user-editable).
3. Hotwire: keep, but note in docs that in-game mod installs bypass
   launcher hash pinning.
4. PolyPlus natives (EOS) are the price of social features; dropping
   PolyPlus wholesale would break suite mods that depend on it
   (OneConfig `breaks` pins) — not recommended.
5. Re-capture bundle manifests periodically; treat the JSON in
   `docs/audit/mod-jars-audit.json` as the dated baseline.
