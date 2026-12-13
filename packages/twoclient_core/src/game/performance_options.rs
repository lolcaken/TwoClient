//! Preview/apply/undo for performance presets against a version's
//! `options.txt`. The game's file stays the source of truth for values the
//! launcher does not propose changing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use twoclient_cluster::performance::{PerformanceProfile, ResolvedPerformance, ValueSource};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::game_options::apply_options;
use crate::LauncherResult;
use crate::game::GameError;
use crate::state::LauncherState;

pub const JOURNAL_NAME: &str = ".twoclient-performance-undo.json";
const OPTIONS_NAME: &str = "options.txt";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChange {
    /// options.txt key, or `mem_max_mb` for the launcher heap (never written
    /// to options.txt).
    pub key: String,
    pub current: Option<String>,
    pub proposed: String,
    pub source: ValueSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedField {
    pub key: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformancePreview {
    pub changes: Vec<FieldChange>,
    pub skipped: Vec<SkippedField>,
    /// options.txt edits only (heap excluded), ready for `apply_options`.
    pub edits: HashMap<String, String>,
    /// SHA-256 of the options.txt content the preview was built from.
    /// Apply re-reads the file and aborts when it no longer matches.
    pub expected_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoJournal {
    pub version: u32,
    pub original_existed: bool,
    pub original_hash: String,
    pub original_text: String,
    pub edits: HashMap<String, String>,
    /// Heap (`mem_max`) captured at apply time so undo can restore the
    /// profile side together with the file side.
    pub mem_max_before: Option<u32>,
    #[serde(default)]
    pub performance_before: Option<PerformanceProfile>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct UndoReport {
    /// Keys the user edited after apply; their current value was kept.
    pub conflicts: Vec<String>,
    pub mem_max_before: Option<u32>,
    pub performance_before: Option<PerformanceProfile>,
    pub had_journal: bool,
}

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn option_map(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':') {
            map.insert(key.to_string(), value.to_string());
        }
    }
    map
}

fn format_scale(x100: u16) -> String {
    let mut s = format!("{:.2}", f64::from(x100) / 100.0);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.push('0');
    }
    s
}

/// Build the exact change list for applying `resolved` to the options text
/// as it stands now. Unsupported or unrecognized fields are skipped with a
/// reason, never invented.
pub fn build_preview(
    text: &str,
    resolved: &ResolvedPerformance,
    current_heap_mb: Option<u32>,
) -> PerformancePreview {
    let current = option_map(text);
    let values = &resolved.values;
    let mut changes = Vec::new();
    let mut skipped = Vec::new();
    let mut edits = HashMap::new();

    let source = |field: &str| {
        resolved
            .sources
            .get(field)
            .copied()
            .unwrap_or(ValueSource::Preset)
    };

    // (field, key, proposed) for plain numeric options.
    let numeric: [(&str, &str, Option<String>); 9] = [
        (
            "render_distance",
            "renderDistance",
            values.render_distance.map(|v| v.to_string()),
        ),
        (
            "simulation_distance",
            "simulationDistance",
            values.simulation_distance.map(|v| v.to_string()),
        ),
        (
            "particles",
            "particles",
            values.particles.map(|v| v.to_string()),
        ),
        (
            "graphics_mode",
            "graphicsMode",
            values.graphics_mode.map(|v| v.to_string()),
        ),
        ("vsync", "enableVsync", values.vsync.map(|v| v.to_string())),
        (
            "entity_shadows",
            "entityShadows",
            values.entity_shadows.map(|v| v.to_string()),
        ),
        (
            "biome_blend",
            "biomeBlendRadius",
            values.biome_blend.map(|v| v.to_string()),
        ),
        (
            "mipmap_levels",
            "mipmapLevels",
            values.mipmap_levels.map(|v| v.to_string()),
        ),
        (
            "prioritize_chunk_updates",
            "prioritizeChunkUpdates",
            values.prioritize_chunk_updates.map(|v| v.to_string()),
        ),
    ];
    for (field, key, proposed) in numeric {
        let Some(proposed) = proposed else { continue };
        propose(
            key,
            &current,
            proposed,
            source(field),
            &mut changes,
            &mut skipped,
            &mut edits,
        );
    }

    if let Some(scale) = values.entity_distance_scale_x100 {
        propose(
            "entityDistanceScaling",
            &current,
            format_scale(scale),
            source("entity_distance_scale_x100"),
            &mut changes,
            &mut skipped,
            &mut edits,
        );
    }

    if let Some(fps) = values.max_fps {
        // `0` is our unlimited sentinel; modern versions spell unlimited as
        // 260 (the game clamps it on older versions that cap lower).
        let proposed = if fps == 0 { "260".to_string() } else { fps.to_string() };
        propose(
            "maxFps",
            &current,
            proposed,
            source("max_fps"),
            &mut changes,
            &mut skipped,
            &mut edits,
        );
    }

    if let Some(ao) = values.smooth_lighting {
        // `ao` spelling differs by version: numeric 0/1/2 or boolean.
        match current.get("ao").map(String::as_str) {
            Some(cur) if matches!(cur, "0" | "1" | "2") => propose(
                "ao",
                &current,
                ao.to_string(),
                source("smooth_lighting"),
                &mut changes,
                &mut skipped,
                &mut edits,
            ),
            Some(cur) if matches!(cur, "true" | "false") => propose(
                "ao",
                &current,
                if ao == 0 { "false" } else { "true" }.to_string(),
                source("smooth_lighting"),
                &mut changes,
                &mut skipped,
                &mut edits,
            ),
            Some(cur) => skipped.push(SkippedField {
                key: "ao".to_string(),
                reason: format!("current value {cur:?} is not a recognized smooth-lighting spelling"),
            }),
            None => skipped.push(SkippedField {
                key: "ao".to_string(),
                reason: "option not present in this game's options.txt".to_string(),
            }),
        }
    }

    if let Some(clouds) = &values.clouds {
        match (
            current.get("renderClouds").map(String::as_str),
            clouds.as_str(),
        ) {
            (Some(cur), _) if !matches!(cur, "true" | "false" | "fast") => {
                skipped.push(SkippedField {
                    key: "renderClouds".to_string(),
                    reason: format!("current value {cur:?} is not a recognized clouds spelling"),
                });
            }
            (_, "off") => propose(
                "renderClouds",
                &current,
                "false".to_string(),
                source("clouds"),
                &mut changes,
                &mut skipped,
                &mut edits,
            ),
            (_, "fast") => propose(
                "renderClouds",
                &current,
                "fast".to_string(),
                source("clouds"),
                &mut changes,
                &mut skipped,
                &mut edits,
            ),
            (_, "fancy") => propose(
                "renderClouds",
                &current,
                "true".to_string(),
                source("clouds"),
                &mut changes,
                &mut skipped,
                &mut edits,
            ),
            (Some(_), other) => skipped.push(SkippedField {
                key: "renderClouds".to_string(),
                reason: format!("unknown clouds value {other:?}"),
            }),
            (None, _) => skipped.push(SkippedField {
                key: "renderClouds".to_string(),
                reason: "option not present in this game's options.txt".to_string(),
            }),
        }
    }

    if let Some(heap) = values.mem_max_mb
        && current_heap_mb != Some(heap)
    {
        changes.push(FieldChange {
            key: "mem_max_mb".to_string(),
            current: current_heap_mb.map(|v| v.to_string()),
            proposed: heap.to_string(),
            source: source("mem_max_mb"),
        });
    }

    PerformancePreview {
        changes,
        skipped,
        edits,
        expected_hash: sha256_hex(text),
    }
}

#[allow(clippy::too_many_arguments)]
fn propose(
    key: &str,
    current: &HashMap<String, String>,
    proposed: String,
    source: ValueSource,
    changes: &mut Vec<FieldChange>,
    skipped: &mut Vec<SkippedField>,
    edits: &mut HashMap<String, String>,
) {
    let Some(cur) = current.get(key) else {
        skipped.push(SkippedField {
            key: key.to_string(),
            reason: "option not present in this game's options.txt".to_string(),
        });
        return;
    };
    if cur == &proposed {
        return;
    }
    changes.push(FieldChange {
        key: key.to_string(),
        current: Some(cur.clone()),
        proposed: proposed.clone(),
        source,
    });
    edits.insert(key.to_string(), proposed);
}

fn journal_path(game_dir: &Path) -> PathBuf {
    game_dir.join(JOURNAL_NAME)
}

/// Write the preview to options.txt with full rollback. `mem_max_before` is
/// the profile heap captured by the caller; it is restored by undo, not here.
/// With `keep_existing_journal` (launch re-apply) an existing journal — the
/// snapshot from the user's manual apply — is left in place so Undo still
/// reaches the true original.
pub async fn apply_with_journal(
    game_dir: &Path,
    preview: &PerformancePreview,
    mem_max_before: Option<u32>,
    performance_before: Option<PerformanceProfile>,
    keep_existing_journal: bool,
) -> LauncherResult<UndoJournal> {
    let path = game_dir.join(OPTIONS_NAME);
    let existed = path.exists();
    let text = if existed {
        tokio::fs::read_to_string(&path).await?
    } else {
        String::new()
    };
    if sha256_hex(&text) != preview.expected_hash {
        return Err(GameError::OptionsChanged.into());
    }

    let journal = UndoJournal {
        version: 1,
        original_existed: existed,
        original_hash: preview.expected_hash.clone(),
        original_text: text.clone(),
        edits: preview.edits.clone(),
        mem_max_before,
        performance_before,
    };
    let journal_file = journal_path(game_dir);
    let kept_journal = if keep_existing_journal {
        match tokio::fs::read_to_string(&journal_file).await {
            Ok(raw) => serde_json::from_str::<UndoJournal>(&raw).ok(),
            Err(_) => None,
        }
    } else {
        None
    };
    let wrote_journal = kept_journal.is_none();
    if wrote_journal {
        twoclient_io::write_atomic(&journal_file, serde_json::to_vec_pretty(&journal)?).await?;
    }

    let updated = apply_options(&text, &preview.edits);
    let write_result = if existed || !updated.is_empty() {
        twoclient_io::write_atomic(&path, updated).await
    } else {
        Ok(())
    };
    if let Err(err) = write_result {
        // Roll back: restore the original bytes, drop a journal we wrote.
        if existed {
            let _ = twoclient_io::write_atomic(&path, &text).await;
        }
        if wrote_journal {
            let _ = tokio::fs::remove_file(&journal_file).await;
        }
        return Err(err.into());
    }
    Ok(kept_journal.unwrap_or(journal))
}

/// Undo the last journaled apply. Lines the user edited after applying are
/// kept and reported as conflicts; unrelated lines are never touched.
pub async fn undo_with_journal(game_dir: &Path) -> LauncherResult<UndoReport> {
    let journal_file = journal_path(game_dir);
    let Ok(raw) = tokio::fs::read_to_string(&journal_file).await else {
        return Ok(UndoReport::default());
    };
    let journal: UndoJournal = serde_json::from_str(&raw)?;
    let path = game_dir.join(OPTIONS_NAME);
    if !path.exists() && journal.original_existed {
        // File deleted since apply: restore the snapshot verbatim instead of
        // merging against empty text (which would write nothing).
        twoclient_io::write_atomic(&path, &journal.original_text).await?;
        let _ = tokio::fs::remove_file(&journal_file).await;
        return Ok(UndoReport {
            conflicts: Vec::new(),
            mem_max_before: journal.mem_max_before,
            performance_before: journal.performance_before,
            had_journal: true,
        });
    }
    // Unreadable/non-UTF8 propagates: the journal stays for a retry rather
    // than being consumed after overwriting the file with merged-empty text.
    let current = if path.exists() {
        tokio::fs::read_to_string(&path).await?
    } else {
        String::new()
    };
    let (merged, conflicts) = undo_merge(&journal.original_text, &journal.edits, &current);
    if journal.original_existed || path.exists() {
        twoclient_io::write_atomic(&path, merged).await?;
    }
    let _ = tokio::fs::remove_file(&journal_file).await;
    Ok(UndoReport {
        conflicts,
        mem_max_before: journal.mem_max_before,
        performance_before: journal.performance_before,
        had_journal: true,
    })
}

pub fn undo_merge(
    original: &str,
    applied_edits: &HashMap<String, String>,
    current: &str,
) -> (String, Vec<String>) {
    let original_map = option_map(original);
    let current_map = option_map(current);
    let mut restore: HashMap<String, String> = HashMap::new();
    let mut conflicts = Vec::new();
    for (key, applied) in applied_edits {
        let cur = current_map.get(key);
        let orig = original_map.get(key);
        match (orig, cur) {
            (Some(orig), Some(cur)) if cur == applied && orig != applied => {
                restore.insert(key.clone(), orig.clone());
            }
            (Some(orig), Some(cur)) if cur == orig => {}
            (Some(_), Some(cur)) if cur == applied => {}
            (_, None) => {} // Line deleted since apply: keep the deletion.
            (_, Some(_)) => conflicts.push(key.clone()),
        }
    }
    conflicts.sort();
    (apply_options(current, &restore), conflicts)
}

pub async fn apply_performance(
    state: &LauncherState,
    game_dir: &Path,
    exclude: Option<i64>,
    preview: &PerformancePreview,
    mem_max_before: Option<u32>,
    performance_before: Option<PerformanceProfile>,
    keep_existing_journal: bool,
) -> LauncherResult<UndoJournal> {
    if let Some(running) = state.games.dir_in_use_by(game_dir, exclude) {
        return Err(GameError::AlreadyRunning(running).into());
    }
    apply_with_journal(
        game_dir,
        preview,
        mem_max_before,
        performance_before,
        keep_existing_journal,
    )
    .await
}

pub async fn undo_performance(
    state: &LauncherState,
    game_dir: &Path,
    exclude: Option<i64>,
) -> LauncherResult<UndoReport> {
    if let Some(running) = state.games.dir_in_use_by(game_dir, exclude) {
        return Err(GameError::AlreadyRunning(running).into());
    }
    undo_with_journal(game_dir).await
}

/// Fill *missing* keys in known mod config files with tuned defaults.
/// Existing values (user-edited or mod-generated) are never overwritten,
/// unknown keys are preserved, and a missing file is created with the
/// defaults. Defaults mirror the mods' own shipped defaults (safe on
/// partial files) plus, for Extreme, Sodium's render-ahead limit of 1.
pub async fn apply_mod_config_defaults(
    game_dir: &Path,
    extreme: bool,
) -> LauncherResult<()> {
    let config_dir = game_dir.join("config");
    let mut sodium_advanced = serde_json::json!({ "use_advanced_staging_buffers": true });
    if extreme {
        sodium_advanced["cpu_render_ahead_limit"] = serde_json::json!(1);
    }
    let files: [(&str, serde_json::Value); 3] = [
        (
            "sodium-options.json",
            serde_json::json!({
                "quality": {
                    "hidden_fluid_culling": true,
                    "pixel_filtering_mode": "NEAREST"
                },
                "performance": {
                    "chunk_builder_threads": 0,
                    "chunk_build_defer_mode": "ALWAYS",
                    "animate_only_visible_textures": true,
                    "use_entity_culling": true,
                    "use_fog_occlusion": true,
                    "use_block_face_culling": true,
                    "use_no_error_g_l_context": true,
                    "quad_splitting_mode": "SAFE"
                },
                "advanced": sodium_advanced,
            }),
        ),
        (
            "immediatelyfast.json",
            serde_json::json!({
                "enhanced_batching": true,
                "font_atlas_resizing": true,
                "font_atlas_size": 1024,
                "map_atlas_generation": true,
                "map_atlas_size": 2048,
                "skip_text_translucency_sorting": true,
                "fast_text_lookup": true,
                "avoid_redundant_framebuffer_switching": true
            }),
        ),
        (
            "entityculling.json",
            serde_json::json!({
                "sleepDelay": 10,
                "hitboxLimit": 50,
                "tracingDistance": 128,
                "safeMode": true
            }),
        ),
    ];
    for (name, defaults) in files {
        let path = config_dir.join(name);
        match merge_missing_json(&path, &defaults).await {
            Ok(()) => {}
            Err(err) => {
                tracing::warn!(file = name, error = %err, "could not apply mod config defaults; leaving the file as-is");
            }
        }
    }
    Ok(())
}

async fn merge_missing_json(path: &Path, defaults: &serde_json::Value) -> LauncherResult<()> {
    if !path.exists() {
        if let Some(parent) = path.parent() {
            twoclient_io::create_dir_all(parent).await?;
        }
        let body = serde_json::to_vec_pretty(defaults)?;
        twoclient_io::write_atomic(path, body).await?;
        return Ok(());
    }
    let raw = tokio::fs::read_to_string(path).await?;
    let mut existing: serde_json::Value = match serde_json::from_str(&raw) {
        Ok(value) => value,
        Err(_) => return Ok(()), // Unparseable user file: hands off.
    };
    if merge_missing(&mut existing, defaults) {
        let body = serde_json::to_vec_pretty(&existing)?;
        twoclient_io::write_atomic(path, body).await?;
    }
    Ok(())
}

/// Recursively insert keys present in `defaults` but absent in `target`.
/// Returns true when anything was added.
fn merge_missing(
    target: &mut serde_json::Value,
    defaults: &serde_json::Value,
) -> bool {
    let (Some(target_obj), Some(defaults_obj)) = (target.as_object_mut(), defaults.as_object())
    else {
        return false;
    };
    let mut changed = false;
    for (key, default_value) in defaults_obj {
        match target_obj.get_mut(key) {
            Some(existing) => {
                changed |= merge_missing(existing, default_value);
            }
            None => {
                target_obj.insert(key.clone(), default_value.clone());
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use async_tempfile::TempDir;
    use twoclient_cluster::performance::{PerformancePreset, ResolvedPerformance};

    use super::*;

    const SAMPLE: &str = "version:3465\r\nrenderDistance:12\nsimulationDistance:10\nmaxFps:120\nparticles:0\nrenderClouds:true\ngraphicsMode:2\nentityShadows:true\nenableVsync:true\nfov:0.0\nkey_key.attack:key.mouse.left\n";

    fn resolved(preset: PerformancePreset) -> ResolvedPerformance {
        let mut r = ResolvedPerformance {
            preset: Some(preset),
            values: preset.values(),
            sources: Default::default(),
        };
        let _ = &mut r;
        r
    }

    #[test]
    fn preview_skips_fields_the_installed_game_does_not_have() {
        // Older options.txt without simulationDistance.
        let text = "renderDistance:12\nmaxFps:120\nfov:0.0\n";
        let preview = build_preview(text, &resolved(PerformancePreset::LowEnd), None);
        assert!(
            preview
                .changes
                .iter()
                .any(|c| c.key == "renderDistance" && c.proposed == "6"),
            "{preview:?}"
        );
        assert!(
            preview
                .skipped
                .iter()
                .any(|s| s.key == "simulationDistance" && s.reason.contains("not present")),
            "{preview:?}"
        );
        assert!(!preview.edits.contains_key("simulationDistance"));
    }

    #[test]
    fn preview_omits_unchanged_values_and_maps_clouds() {
        let text = "renderDistance:6\nrenderClouds:true\n";
        let preview = build_preview(text, &resolved(PerformancePreset::LowEnd), None);
        assert!(
            !preview.changes.iter().any(|c| c.key == "renderDistance"),
            "{preview:?}"
        );
        let clouds = preview
            .changes
            .iter()
            .find(|c| c.key == "renderClouds")
            .expect("clouds change");
        assert_eq!(clouds.proposed, "false");
    }

    #[test]
    fn preview_writes_unlimited_fps_as_260_and_skips_unrecognized_clouds() {
        let r = resolved(PerformancePreset::Extreme);
        let preview = build_preview("maxFps:120\nrenderClouds:2\n", &r, None);
        let fps = preview
            .changes
            .iter()
            .find(|c| c.key == "maxFps")
            .expect("unlimited sentinel must propose the modern spelling");
        assert_eq!(fps.proposed, "260");
        assert_eq!(preview.edits.get("maxFps").map(String::as_str), Some("260"));
        assert!(
            preview.skipped.iter().any(|s| s.key == "renderClouds"),
            "{preview:?}"
        );
    }

    #[test]
    fn preview_maps_smooth_lighting_to_the_installed_spelling() {
        let r = resolved(PerformancePreset::Extreme);
        let numeric = build_preview("ao:2\n", &r, None);
        assert_eq!(numeric.edits.get("ao").map(String::as_str), Some("0"));
        let boolean = build_preview("ao:true\n", &r, None);
        assert_eq!(boolean.edits.get("ao").map(String::as_str), Some("false"));
        let unknown = build_preview("ao:smooth\n", &r, None);
        assert!(unknown.skipped.iter().any(|s| s.key == "ao"), "{unknown:?}");
        assert!(!unknown.edits.contains_key("ao"));
    }

    #[test]
    fn heap_is_a_preview_change_but_never_an_options_edit() {
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), Some(3_072));
        let heap = preview
            .changes
            .iter()
            .find(|c| c.key == "mem_max_mb")
            .expect("heap change");
        assert_eq!(heap.current.as_deref(), Some("3072"));
        assert_eq!(heap.proposed, "2048");
        assert!(!preview.edits.contains_key("mem_max_mb"));
    }

    #[tokio::test]
    async fn apply_preserves_unknown_lines_and_undo_restores_them() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), Some(3_072));
        let perf_before = Some(twoclient_cluster::performance::PerformanceProfile {
            preset: Some(PerformancePreset::Potato),
            values: Default::default(),
        });
        apply_with_journal(&game_dir, &preview, Some(3_072), perf_before.clone(), false)
            .await
            .unwrap();

        let applied = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        assert!(applied.contains("fov:0.0\n"), "{applied}");
        assert!(
            applied.contains("key_key.attack:key.mouse.left\n"),
            "{applied}"
        );
        assert!(
            applied.contains("\r\n"),
            "CRLF before first edit preserved: {applied:?}"
        );
        assert!(applied.contains("renderDistance:6\n"), "{applied}");

        let report = undo_with_journal(&game_dir).await.unwrap();
        assert!(report.conflicts.is_empty(), "{report:?}");
        assert_eq!(report.mem_max_before, Some(3_072));
        assert_eq!(report.performance_before, perf_before);
        let restored = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        assert_eq!(restored, SAMPLE);
        assert!(!game_dir.join(JOURNAL_NAME).exists(), "journal consumed");
    }

    #[tokio::test]
    async fn undo_keeps_unrelated_edits_and_flags_conflicting_ones() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), None);
        apply_with_journal(&game_dir, &preview, None, None, false)
            .await
            .unwrap();

        // User edits fov (unrelated) and renderDistance (conflicts with apply).
        let current = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap()
            .replace("fov:0.0", "fov:0.5")
            .replace("renderDistance:6", "renderDistance:9");
        tokio::fs::write(game_dir.join("options.txt"), &current)
            .await
            .unwrap();

        let report = undo_with_journal(&game_dir).await.unwrap();
        assert_eq!(report.conflicts, vec!["renderDistance".to_string()]);
        let after = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        assert!(after.contains("fov:0.5\n"), "unrelated edit kept: {after}");
        assert!(
            after.contains("renderDistance:9\n"),
            "conflict kept: {after}"
        );
        assert!(
            after.contains("simulationDistance:10\n"),
            "restored: {after}"
        );
    }

    #[tokio::test]
    async fn apply_aborts_when_the_file_changed_since_preview() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), None);
        let changed = SAMPLE.replace("fov:0.0", "fov:0.9");
        tokio::fs::write(game_dir.join("options.txt"), &changed)
            .await
            .unwrap();

        let err = apply_with_journal(&game_dir, &preview, None, None, false)
            .await
            .expect_err("must abort on concurrent edit");
        assert!(err.to_string().contains("changed since"), "{err}");
        let after = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        assert_eq!(after, changed, "file untouched");
        assert!(!game_dir.join(JOURNAL_NAME).exists(), "no journal left");
    }

    #[tokio::test]
    async fn undo_restores_original_when_the_file_was_deleted() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), None);
        apply_with_journal(&game_dir, &preview, None, None, false)
            .await
            .unwrap();
        tokio::fs::remove_file(game_dir.join("options.txt"))
            .await
            .unwrap();

        let report = undo_with_journal(&game_dir).await.unwrap();
        assert!(report.had_journal);
        let restored = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        assert_eq!(restored, SAMPLE);
    }

    #[tokio::test]
    async fn undo_propagates_read_errors_and_keeps_the_journal() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let preview = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), None);
        apply_with_journal(&game_dir, &preview, None, None, false)
            .await
            .unwrap();
        tokio::fs::write(game_dir.join("options.txt"), [0xFF, 0xFE, 0x00])
            .await
            .unwrap();

        let err = undo_with_journal(&game_dir)
            .await
            .expect_err("non-UTF8 options.txt must not be overwritten with empty");
        assert!(!err.to_string().is_empty());
        assert!(
            game_dir.join(JOURNAL_NAME).exists(),
            "journal kept for retry"
        );
    }

    #[tokio::test]
    async fn launch_apply_keeps_the_existing_journal() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        tokio::fs::write(game_dir.join("options.txt"), SAMPLE)
            .await
            .unwrap();
        let first = build_preview(SAMPLE, &resolved(PerformancePreset::LowEnd), None);
        apply_with_journal(&game_dir, &first, None, None, false)
            .await
            .unwrap();

        // User edits a value; the launch re-apply must not replace the
        // journal's snapshot of the pre-manual-apply original.
        let edited = SAMPLE.replace("renderDistance:12", "renderDistance:20");
        tokio::fs::write(game_dir.join("options.txt"), &edited)
            .await
            .unwrap();
        let second = build_preview(&edited, &resolved(PerformancePreset::Balanced), None);
        let kept = apply_with_journal(&game_dir, &second, None, None, true)
            .await
            .unwrap();
        assert_eq!(kept.original_text, SAMPLE);

        let report = undo_with_journal(&game_dir).await.unwrap();
        let restored = tokio::fs::read_to_string(game_dir.join("options.txt"))
            .await
            .unwrap();
        // Keys the second apply moved away from the first journal's applied
        // values are conflicts and stay; untouched-by-second-apply keys
        // restore to the true original from the kept journal.
        assert_eq!(
            report.conflicts,
            vec![
                "graphicsMode".to_string(),
                "renderClouds".to_string(),
                "renderDistance".to_string()
            ]
        );
        assert!(restored.contains("renderDistance:8\n"), "{restored}");
        assert!(restored.contains("simulationDistance:10\n"), "{restored}");
    }

    #[test]
    fn undo_merge_without_journal_file_is_pure_text() {
        let edits: HashMap<String, String> =
            HashMap::from([("renderDistance".to_string(), "6".to_string())]);
        let (text, conflicts) = undo_merge(SAMPLE, &edits, SAMPLE);
        assert_eq!(text, SAMPLE);
        assert!(conflicts.is_empty());
    }

    #[tokio::test]
    async fn mod_config_defaults_fill_only_missing_keys() {
        let dir = TempDir::new().await.unwrap();
        let game_dir = dir.dir_path().to_path_buf();
        let config = game_dir.join("config");
        tokio::fs::create_dir_all(&config).await.unwrap();
        // User-customized Sodium file: custom thread count + unknown key.
        tokio::fs::write(
            config.join("sodium-options.json"),
            r#"{"performance":{"chunk_builder_threads":3},"mine":true}"#,
        )
        .await
        .unwrap();

        apply_mod_config_defaults(&game_dir, false).await.unwrap();

        let merged: serde_json::Value = serde_json::from_str(
            &tokio::fs::read_to_string(config.join("sodium-options.json"))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(merged["performance"]["chunk_builder_threads"], 3, "user value kept");
        assert_eq!(merged["mine"], true, "unknown key preserved");
        assert_eq!(merged["performance"]["use_entity_culling"], true, "missing key filled");
        assert!(
            merged["advanced"].get("cpu_render_ahead_limit").is_none(),
            "render-ahead tweak is Extreme-only"
        );

        // Absent files are created with defaults; ImmediatelyFast included.
        let created: serde_json::Value = serde_json::from_str(
            &tokio::fs::read_to_string(config.join("immediatelyfast.json"))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(created["enhanced_batching"], true);

        // Extreme adds the render-ahead limit only where absent.
        apply_mod_config_defaults(&game_dir, true).await.unwrap();
        let merged: serde_json::Value = serde_json::from_str(
            &tokio::fs::read_to_string(config.join("sodium-options.json"))
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(merged["advanced"]["cpu_render_ahead_limit"], 1);
    }
}
