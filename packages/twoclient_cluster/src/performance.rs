//! Typed performance profiles: presets expanded by one resolver shared by
//! preview, validation and launch.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Starting-point bundles, not promises. `Custom` is not stored: it is what a
/// profile is called in the UI when explicit values override its preset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerformancePreset {
    Potato,
    LowEnd,
    Competitive,
    Balanced,
    BatterySaver,
    Extreme,
}

impl PerformancePreset {
    pub const ALL: [Self; 6] = [
        Self::Potato,
        Self::LowEnd,
        Self::Competitive,
        Self::Balanced,
        Self::BatterySaver,
        Self::Extreme,
    ];

    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Potato => "potato",
            Self::LowEnd => "low_end",
            Self::Competitive => "competitive",
            Self::Balanced => "balanced",
            Self::BatterySaver => "battery_saver",
            Self::Extreme => "extreme",
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Potato => "Potato",
            Self::LowEnd => "Low-End",
            Self::Competitive => "Competitive",
            Self::Balanced => "Balanced",
            Self::BatterySaver => "Battery Saver",
            Self::Extreme => "Extreme",
        }
    }

    #[must_use]
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|preset| preset.id() == id)
    }

    /// The standalone profile a seeded named profile carries: the preset
    /// expanded to concrete values so it stands on its own when assigned.
    #[must_use]
    pub fn profile(self) -> PerformanceProfile {
        PerformanceProfile {
            preset: Some(self),
            values: self.values(),
        }
    }

    /// Initial benchmark candidates from the product spec. Fields left unset
    /// are not proposed changes: the game's current value is kept.
    #[must_use]
    pub fn values(self) -> PerformanceValues {
        // VSync defaults ON in every preset (product decision): pacing is
        // handled by VSync + the FPS cap. An explicit user `Some(false)`
        // in a profile still wins in the resolver.
        let base = PerformanceValues {
            mem_max_mb: Some(2_048),
            vsync: Some(true),
            ..Default::default()
        };
        match self {
            Self::Potato => PerformanceValues {
                render_distance: Some(4),
                simulation_distance: Some(4),
                max_fps: Some(30),
                particles: Some(2),
                clouds: Some("off".into()),
                graphics_mode: Some(0),
                entity_shadows: Some(false),
                smooth_lighting: Some(0),
                prioritize_chunk_updates: Some(0),
                ..base
            },
            Self::LowEnd => PerformanceValues {
                render_distance: Some(6),
                simulation_distance: Some(5),
                max_fps: Some(60),
                particles: Some(1),
                clouds: Some("off".into()),
                graphics_mode: Some(0),
                smooth_lighting: Some(0),
                ..base
            },
            Self::Competitive => PerformanceValues {
                render_distance: Some(6),
                simulation_distance: Some(5),
                // Starting cap for the capped-vs-uncapped comparison.
                max_fps: Some(60),
                particles: Some(1),
                clouds: Some("fast".into()),
                graphics_mode: Some(0),
                entity_shadows: Some(false),
                smooth_lighting: Some(0),
                prioritize_chunk_updates: Some(0),
                vsync: Some(true),
                mem_max_mb: Some(2_560),
                ..Default::default()
            },
            Self::Balanced => PerformanceValues {
                render_distance: Some(8),
                simulation_distance: Some(5),
                max_fps: Some(60),
                particles: Some(1),
                clouds: Some("fast".into()),
                graphics_mode: Some(1),
                smooth_lighting: Some(2),
                vsync: Some(true),
                mem_max_mb: Some(3_072),
                ..Default::default()
            },
            Self::BatterySaver => PerformanceValues {
                render_distance: Some(5),
                simulation_distance: Some(5),
                max_fps: Some(30),
                particles: Some(2),
                clouds: Some("off".into()),
                graphics_mode: Some(0),
                entity_shadows: Some(false),
                smooth_lighting: Some(0),
                prioritize_chunk_updates: Some(0),
                vsync: Some(true),
                ..base
            },
            Self::Extreme => PerformanceValues {
                render_distance: Some(4),
                simulation_distance: Some(2),
                max_fps: Some(0),
                particles: Some(2),
                clouds: Some("off".into()),
                graphics_mode: Some(0),
                entity_shadows: Some(false),
                smooth_lighting: Some(0),
                prioritize_chunk_updates: Some(1),
                vsync: Some(true),
                biome_blend: Some(0),
                mipmap_levels: Some(1),
                entity_distance_scale_x100: Some(50),
                ..base
            },
        }
    }
}

/// Sparse per-field values. `None` means "not proposed here" (inherit or keep
/// the game's value, depending on layer).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerformanceValues {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub render_distance: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulation_distance: Option<u8>,
    /// `0` is the unlimited sentinel; the options adapter writes the modern
    /// unlimited spelling (260) for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_fps: Option<u32>,
    /// Minecraft particles: 0 all, 1 decreased, 2 minimal.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub particles: Option<u8>,
    /// "off", "fast" or "fancy"; the adapter maps to the spelling the
    /// installed game version already uses in options.txt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clouds: Option<String>,
    /// 0 fast, 1 fancy, 2 fabulous.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics_mode: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_shadows: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vsync: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub biome_blend: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mipmap_levels: Option<u8>,
    /// `entityDistanceScaling` × 100 (50 means 0.5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_distance_scale_x100: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_max_mb: Option<u32>,
    /// Smooth lighting (`ao`): 0 off, 1 on, 2 smooth. The adapter maps to
    /// the spelling (numeric or boolean) the installed version already uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smooth_lighting: Option<u8>,
    /// `prioritizeChunkUpdates`: 0 player-aware, 1 none, 2 by-near.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prioritize_chunk_updates: Option<u8>,
}

impl PerformanceValues {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// Own `Some` fields win over `base`; used for sparse inheritance.
    #[must_use]
    pub fn overlay(&self, base: &Self) -> Self {
        Self {
            render_distance: self.render_distance.or(base.render_distance),
            simulation_distance: self.simulation_distance.or(base.simulation_distance),
            max_fps: self.max_fps.or(base.max_fps),
            particles: self.particles.or(base.particles),
            clouds: self.clouds.clone().or_else(|| base.clouds.clone()),
            graphics_mode: self.graphics_mode.or(base.graphics_mode),
            entity_shadows: self.entity_shadows.or(base.entity_shadows),
            vsync: self.vsync.or(base.vsync),
            biome_blend: self.biome_blend.or(base.biome_blend),
            mipmap_levels: self.mipmap_levels.or(base.mipmap_levels),
            entity_distance_scale_x100: self
                .entity_distance_scale_x100
                .or(base.entity_distance_scale_x100),
            mem_max_mb: self.mem_max_mb.or(base.mem_max_mb),
            smooth_lighting: self.smooth_lighting.or(base.smooth_lighting),
            prioritize_chunk_updates: self
                .prioritize_chunk_updates
                .or(base.prioritize_chunk_updates),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerformanceProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<PerformancePreset>,
    #[serde(skip_serializing_if = "PerformanceValues::is_empty", default)]
    pub values: PerformanceValues,
}

impl PerformanceProfile {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.preset.is_none() && self.values.is_empty()
    }

    /// Fill only missing preset/fields from the global profile.
    pub fn merge_sparse(&mut self, global: &Self) {
        if self.preset.is_none() {
            self.preset = global.preset;
        }
        self.values = self.values.overlay(&global.values);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueSource {
    Instance,
    Global,
    Preset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedPerformance {
    pub preset: Option<PerformancePreset>,
    pub values: PerformanceValues,
    /// Field name (as in `PerformanceValues`) → where the value came from.
    pub sources: BTreeMap<String, ValueSource>,
}

fn pick<T: Clone>(
    layers: [(Option<T>, ValueSource); 4],
    sources: &mut BTreeMap<String, ValueSource>,
    field: &str,
) -> Option<T> {
    for (value, source) in layers {
        if value.is_some() {
            sources.insert(field.to_string(), source);
            return value;
        }
    }
    None
}

/// Effective values for one instance. Precedence (high → low): instance
/// explicit values, instance preset, global explicit values, global preset.
#[must_use]
pub fn resolve(
    global: Option<&PerformanceProfile>,
    instance: Option<&PerformanceProfile>,
) -> ResolvedPerformance {
    let empty = PerformanceProfile::default();
    let global = global.unwrap_or(&empty);
    let instance = instance.unwrap_or(&empty);
    let preset = instance.preset.or(global.preset);
    let instance_preset_values = instance.preset.map(PerformancePreset::values);
    // The global preset is the lowest layer, always present as fallback.
    let global_preset_values = global.preset.map(PerformancePreset::values);
    let (mut values, mut sources) = fields(
        instance,
        global,
        &instance_preset_values,
        &global_preset_values,
    );
    // VSync ALWAYS defaults ON when no layer specified it. An explicit
    // `Some(false)` from any layer above already won in `fields`.
    if values.vsync.is_none() {
        values.vsync = Some(true);
        sources.insert("vsync".to_string(), ValueSource::Preset);
    }
    ResolvedPerformance {
        preset,
        values,
        sources,
    }
}

#[allow(clippy::too_many_lines)]
fn fields(
    instance: &PerformanceProfile,
    global: &PerformanceProfile,
    instance_preset: &Option<PerformanceValues>,
    global_preset: &Option<PerformanceValues>,
) -> (PerformanceValues, BTreeMap<String, ValueSource>) {
    let mut sources = BTreeMap::new();
    macro_rules! pick_field {
        ($name:literal, $get:expr) => {{
            let get: fn(&PerformanceValues) -> Option<_> = $get;
            pick(
                [
                    (get(&instance.values), ValueSource::Instance),
                    (
                        instance_preset.as_ref().and_then(|v| get(v)),
                        ValueSource::Preset,
                    ),
                    (get(&global.values), ValueSource::Global),
                    (
                        global_preset.as_ref().and_then(|v| get(v)),
                        ValueSource::Preset,
                    ),
                ],
                &mut sources,
                $name,
            )
        }};
    }
    let values = PerformanceValues {
        render_distance: pick_field!("render_distance", |v: &PerformanceValues| {
            v.render_distance
        }),
        simulation_distance: pick_field!("simulation_distance", |v: &PerformanceValues| {
            v.simulation_distance
        }),
        max_fps: pick_field!("max_fps", |v: &PerformanceValues| v.max_fps),
        particles: pick_field!("particles", |v: &PerformanceValues| v.particles),
        clouds: pick_field!("clouds", |v: &PerformanceValues| v.clouds.clone()),
        graphics_mode: pick_field!("graphics_mode", |v: &PerformanceValues| { v.graphics_mode }),
        entity_shadows: pick_field!("entity_shadows", |v: &PerformanceValues| {
            v.entity_shadows
        }),
        vsync: pick_field!("vsync", |v: &PerformanceValues| v.vsync),
        biome_blend: pick_field!("biome_blend", |v: &PerformanceValues| v.biome_blend),
        mipmap_levels: pick_field!("mipmap_levels", |v: &PerformanceValues| { v.mipmap_levels }),
        entity_distance_scale_x100: pick_field!(
            "entity_distance_scale_x100",
            |v: &PerformanceValues| v.entity_distance_scale_x100
        ),
        mem_max_mb: pick_field!("mem_max_mb", |v: &PerformanceValues| v.mem_max_mb),
        smooth_lighting: pick_field!("smooth_lighting", |v: &PerformanceValues| {
            v.smooth_lighting
        }),
        prioritize_chunk_updates: pick_field!(
            "prioritize_chunk_updates",
            |v: &PerformanceValues| v.prioritize_chunk_updates
        ),
    };
    (values, sources)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoTunePreference {
    MaxFps,
    MaxSmoothness,
    Balanced,
}

/// Hardware-based estimate only. Without gameplay measurements this is never
/// presented as a measured optimum.
#[must_use]
pub fn recommend(
    total_ram_mb: u32,
    preference: AutoTunePreference,
) -> (PerformancePreset, &'static str) {
    match preference {
        AutoTunePreference::MaxFps => (
            PerformancePreset::Extreme,
            "Maximum FPS preference: lowest distances and effects; expect the largest visual trade-off.",
        ),
        AutoTunePreference::MaxSmoothness => (
            PerformancePreset::Competitive,
            "Maximum Smoothness preference: capped frame rate with reduced effects for steadier pacing.",
        ),
        AutoTunePreference::Balanced => match total_ram_mb {
            0..6_144 => (
                PerformancePreset::Potato,
                "Under 6 GB RAM detected: smallest viable preset.",
            ),
            6_144..10_240 => (
                PerformancePreset::LowEnd,
                "8 GB-class RAM detected: Low-End keeps native resolution with reduced distances and effects.",
            ),
            _ => (
                PerformancePreset::Balanced,
                "More than 10 GB RAM detected: Balanced keeps higher distances and effects.",
            ),
        },
    }
}

/// Compatibility constraints as validation errors, never silent clamps.
/// A `-Xmx` already present in launch args conflicts with the one heap
/// argument the launcher itself adds from `mem_max_mb`.
#[must_use]
pub fn validate(values: &PerformanceValues, launch_args: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut check_range = |name: &str, value: Option<u32>, min: u32, max: u32| {
        if let Some(value) = value
            && !(min..=max).contains(&value)
        {
            errors.push(format!("{name} {value} is outside {min}..={max}"));
        }
    };
    check_range(
        "render_distance",
        values.render_distance.map(u32::from),
        2,
        32,
    );
    check_range(
        "simulation_distance",
        values.simulation_distance.map(u32::from),
        2,
        32,
    );
    check_range("particles", values.particles.map(u32::from), 0, 2);
    check_range("graphics_mode", values.graphics_mode.map(u32::from), 0, 2);
    check_range("biome_blend", values.biome_blend.map(u32::from), 0, 7);
    check_range("mipmap_levels", values.mipmap_levels.map(u32::from), 0, 4);
    check_range(
        "entity_distance_scale_x100",
        values.entity_distance_scale_x100.map(u32::from),
        25,
        200,
    );
    check_range("mem_max_mb", values.mem_max_mb, 512, 16_384);
    check_range(
        "smooth_lighting",
        values.smooth_lighting.map(u32::from),
        0,
        2,
    );
    check_range(
        "prioritize_chunk_updates",
        values.prioritize_chunk_updates.map(u32::from),
        0,
        2,
    );
    if let Some(clouds) = values.clouds.as_deref()
        && !matches!(clouds, "off" | "fast" | "fancy")
    {
        errors.push(format!(
            "clouds {clouds:?} is not one of off, fast, fancy"
        ));
    }
    if let Some(fps) = values.max_fps
        && fps != 0
        && !(10..=260).contains(&fps)
    {
        errors.push(format!(
            "max_fps {fps} is outside 10..=260 (0 means unlimited)"
        ));
    }
    if values.mem_max_mb.is_some()
        && launch_args
            .split_whitespace()
            .any(|arg| arg.starts_with("-Xmx"))
    {
        errors.push(
            "launch arguments already contain -Xmx, which would duplicate the heap setting"
                .to_string(),
        );
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(preset: Option<PerformancePreset>, values: PerformanceValues) -> PerformanceProfile {
        PerformanceProfile { preset, values }
    }

    #[test]
    fn acceptance_global_change_moves_inheriting_instance_only() {
        // Instance A inherits; instance B explicitly pins render distance 10.
        let mut global = profile(
            Some(PerformancePreset::LowEnd),
            PerformanceValues::default(),
        );
        let instance_a: Option<PerformanceProfile> = None;
        let instance_b = Some(profile(
            None,
            PerformanceValues {
                render_distance: Some(10),
                ..Default::default()
            },
        ));

        let before = resolve(Some(&global), instance_a.as_ref());
        assert_eq!(before.values.render_distance, Some(6));
        assert_eq!(
            resolve(Some(&global), instance_b.as_ref())
                .values
                .render_distance,
            Some(10)
        );

        // Global distance changed to 8: A follows, B stays pinned.
        global.values.render_distance = Some(8);
        let after_a = resolve(Some(&global), instance_a.as_ref());
        assert_eq!(after_a.values.render_distance, Some(8));
        assert_eq!(
            after_a.sources.get("render_distance"),
            Some(&ValueSource::Global)
        );
        let after_b = resolve(Some(&global), instance_b.as_ref());
        assert_eq!(after_b.values.render_distance, Some(10));
        assert_eq!(
            after_b.sources.get("render_distance"),
            Some(&ValueSource::Instance)
        );
    }

    #[test]
    fn instance_preset_beats_global_values_and_preset() {
        let global = profile(
            Some(PerformancePreset::Balanced),
            PerformanceValues {
                render_distance: Some(12),
                ..Default::default()
            },
        );
        let instance = profile(
            Some(PerformancePreset::Potato),
            PerformanceValues::default(),
        );
        let resolved = resolve(Some(&global), Some(&instance));
        assert_eq!(resolved.values.render_distance, Some(4));
        assert_eq!(
            resolved.sources.get("render_distance"),
            Some(&ValueSource::Preset)
        );
        assert_eq!(resolved.preset, Some(PerformancePreset::Potato));
    }

    #[test]
    fn global_preset_fills_fields_the_instance_preset_leaves_unset() {
        // Layering: defaults < global < instance. Potato leaves
        // mipmap_levels unset; the global Extreme preset (1) fills it.
        let global = profile(Some(PerformancePreset::Extreme), PerformanceValues::default());
        let instance = profile(Some(PerformancePreset::Potato), PerformanceValues::default());
        let resolved = resolve(Some(&global), Some(&instance));
        assert_eq!(resolved.values.render_distance, Some(4)); // instance preset wins
        assert_eq!(resolved.values.mipmap_levels, Some(1)); // filled from global preset
        assert_eq!(
            resolved.sources.get("mipmap_levels"),
            Some(&ValueSource::Preset)
        );
    }

    #[test]
    fn vsync_defaults_on_when_unset_everywhere() {
        let resolved = resolve(None, None);
        assert_eq!(resolved.values.vsync, Some(true));
        assert_eq!(
            resolved.sources.get("vsync"),
            Some(&ValueSource::Preset)
        );
        // Every preset defaults it on too.
        for preset in PerformancePreset::ALL {
            assert_eq!(preset.values().vsync, Some(true), "{preset:?}");
        }
    }

    #[test]
    fn explicit_vsync_off_override_is_honored() {
        let instance = profile(
            Some(PerformancePreset::Extreme),
            PerformanceValues {
                vsync: Some(false),
                ..Default::default()
            },
        );
        let resolved = resolve(None, Some(&instance));
        assert_eq!(resolved.values.vsync, Some(false));
        assert_eq!(
            resolved.sources.get("vsync"),
            Some(&ValueSource::Instance)
        );
    }

    #[test]
    fn validation_rejects_unknown_clouds_value() {
        let values = PerformanceValues {
            clouds: Some("potato".to_string()),
            ..Default::default()
        };
        let errors = validate(&values, "");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("clouds"), "{errors:?}");
    }

    #[test]
    fn preset_tables_match_the_documented_candidates() {
        let low_end = PerformancePreset::LowEnd.values();
        assert_eq!(low_end.render_distance, Some(6));
        assert_eq!(low_end.simulation_distance, Some(5));
        assert_eq!(low_end.max_fps, Some(60));
        assert_eq!(low_end.particles, Some(1));
        assert_eq!(low_end.clouds.as_deref(), Some("off"));
        assert_eq!(low_end.graphics_mode, Some(0));

        let extreme = PerformancePreset::Extreme.values();
        assert_eq!(extreme.render_distance, Some(4));
        assert_eq!(extreme.simulation_distance, Some(2));
        assert_eq!(extreme.max_fps, Some(0)); // unlimited sentinel
        assert_eq!(extreme.particles, Some(2));
        assert_eq!(extreme.biome_blend, Some(0));
        assert_eq!(extreme.vsync, Some(true));
        assert_eq!(extreme.entity_shadows, Some(false));
        assert_eq!(extreme.entity_distance_scale_x100, Some(50));
        assert_eq!(extreme.smooth_lighting, Some(0));
        assert_eq!(extreme.prioritize_chunk_updates, Some(1));
        assert_eq!(PerformancePreset::Potato.values().smooth_lighting, Some(0));
        assert_eq!(
            PerformancePreset::Balanced.values().smooth_lighting,
            Some(2)
        );
    }

    #[test]
    fn recommendation_by_ram_and_preference() {
        assert_eq!(
            recommend(7_900, AutoTunePreference::Balanced).0,
            PerformancePreset::LowEnd
        );
        assert_eq!(
            recommend(7_900, AutoTunePreference::MaxFps).0,
            PerformancePreset::Extreme
        );
        assert_eq!(
            recommend(7_900, AutoTunePreference::MaxSmoothness).0,
            PerformancePreset::Competitive
        );
        assert_eq!(
            recommend(4_000, AutoTunePreference::Balanced).0,
            PerformancePreset::Potato
        );
        assert_eq!(
            recommend(16_000, AutoTunePreference::Balanced).0,
            PerformancePreset::Balanced
        );
        // Unknown RAM falls to the safest preset, never the heaviest.
        assert_eq!(
            recommend(0, AutoTunePreference::Balanced).0,
            PerformancePreset::Potato
        );
    }

    #[test]
    fn validation_rejects_out_of_range_and_duplicate_heap_flags() {
        let bad = PerformanceValues {
            render_distance: Some(99),
            mem_max_mb: Some(99_999),
            ..Default::default()
        };
        let errors = validate(&bad, "-Xmx4G -XX:+UseG1GC");
        assert_eq!(errors.len(), 3, "{errors:?}");

        let ok = PerformanceValues {
            render_distance: Some(6),
            mem_max_mb: Some(2_048),
            ..Default::default()
        };
        assert!(validate(&ok, "-XX:+UseG1GC").is_empty());
    }

    #[test]
    fn sparse_merge_fills_only_missing_fields() {
        let global = profile(
            Some(PerformancePreset::LowEnd),
            PerformanceValues {
                render_distance: Some(8),
                max_fps: Some(60),
                ..Default::default()
            },
        );
        let mut instance = profile(
            None,
            PerformanceValues {
                render_distance: Some(10),
                ..Default::default()
            },
        );
        instance.merge_sparse(&global);
        assert_eq!(instance.preset, Some(PerformancePreset::LowEnd));
        assert_eq!(instance.values.render_distance, Some(10));
        assert_eq!(instance.values.max_fps, Some(60));
    }

    #[test]
    fn profile_serde_round_trips_and_reads_old_shape() {
        let old = r#"{"preset":"low_end","values":{"render_distance":7}}"#;
        let parsed: PerformanceProfile = serde_json::from_str(old).unwrap();
        assert_eq!(parsed.preset, Some(PerformancePreset::LowEnd));
        assert_eq!(parsed.values.render_distance, Some(7));
        let written = serde_json::to_string(&parsed).unwrap();
        let again: PerformanceProfile = serde_json::from_str(&written).unwrap();
        assert_eq!(again, parsed);
    }
}
