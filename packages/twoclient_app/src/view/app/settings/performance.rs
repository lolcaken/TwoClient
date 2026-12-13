use freya::prelude::*;
use twoclient_cluster::performance::{
    AutoTunePreference, PerformancePreset, PerformanceProfile, PerformanceValues, ValueSource,
    recommend, resolve,
};
use twoclient_common::Patch;
use twoclient_core::settings::{LaunchBehaviour, ProfileUpdate};

use super::{section_header, settings_page, settings_row};
use crate::Route;
use crate::components::{Button, Dropdown, IconType, TextInput, toggle, validate_number};
use crate::hooks::{
    settled_or_loading, use_clusters, use_dispatch, use_game_profile, use_named_profiles,
    use_settings_snapshot,
};
use crate::i18n::{t, tf};
use crate::layout::SearchItem;
use crate::theme::{colors, text_size};

#[derive(PartialEq)]
pub struct SettingsPerformance;

fn parse_u8(state: &State<String>) -> Option<u8> {
    state.read().trim().parse().ok()
}

fn parse_u32(state: &State<String>) -> Option<u32> {
    state.read().trim().parse().ok()
}

fn field_init(global: Option<u8>, preset: Option<u8>) -> String {
    global.or(preset).map(|v| v.to_string()).unwrap_or_default()
}

impl Component for SettingsPerformance {
    fn render(&self) -> impl IntoElement {
        let settings = use_settings_snapshot().settings;
        let global_profile = settings.global_game_settings.clone();
        let global_perf = global_profile.performance.clone().unwrap_or_default();
        let dispatch = use_dispatch();

        let total_ram_mb = twoclient_common::total_ram_mb();
        let available_ram_mb = use_state(|| {
            let system = sysinfo::System::new_with_specifics(
                sysinfo::RefreshKind::nothing()
                    .with_memory(sysinfo::MemoryRefreshKind::nothing().with_ram()),
            );
            let available = system.available_memory() / 1024 / 1024;
            if available == 0 {
                None
            } else {
                Some(available)
            }
        });

        let (recommended_preset, _recommended_reason) =
            recommend(total_ram_mb, AutoTunePreference::Balanced);
        let initial_preset = global_perf.preset.unwrap_or(recommended_preset);
        let initial_values = initial_preset.values();

        let clusters_query = use_clusters();
        let clusters = settled_or_loading(&clusters_query).unwrap_or_default();
        let mut selected_id = use_state(|| None::<i64>);
        let effective_id = (*selected_id.read())
            .filter(|id| clusters.iter().any(|c| c.id == *id))
            .or_else(|| clusters.first().map(|c| c.id));
        let selected_cluster =
            effective_id.and_then(|id| clusters.iter().find(|c| c.id == id).cloned());
        let raw_instance_perf = settled_or_loading(&use_game_profile(
            selected_cluster
                .as_ref()
                .and_then(|c| c.setting_profile_name.clone()),
        ))
        .and_then(|profile| profile.performance);
        let profiles_query = use_named_profiles();
        let named_profiles = settled_or_loading(&profiles_query).unwrap_or_default();

        let mut preset_sel = use_state(|| initial_preset);
        let mut render_dist = use_state(|| {
            field_init(
                global_perf.values.render_distance,
                initial_values.render_distance,
            )
        });
        let mut sim_dist = use_state(|| {
            field_init(
                global_perf.values.simulation_distance,
                initial_values.simulation_distance,
            )
        });
        let mut fps_cap = use_state(|| {
            global_perf
                .values
                .max_fps
                .or(initial_values.max_fps)
                .map(|v| v.to_string())
                .unwrap_or_default()
        });
        // VSync defaults ON; the toggle is the explicit override.
        let mut vsync_on = use_state(|| global_perf.values.vsync.unwrap_or(true));
        let mut pref_sel = use_state(|| AutoTunePreference::Balanced);
        let ultra = use_state(|| settings.launch_behaviour == LaunchBehaviour::HideWhilePlaying);
        let mut ultra_first = use_state(|| true);
        let ultra_dispatch = dispatch.clone();
        use_side_effect(move || {
            if *ultra_first.peek() {
                ultra_first.set(false);
                return;
            }
            let on = *ultra.peek();
            ultra_dispatch.edit_settings(move |s| {
                if on {
                    s.launch_behaviour = LaunchBehaviour::HideWhilePlaying;
                    s.animations_enabled = false;
                    s.dynamic_background_enabled = false;
                    s.open_game_log_on_launch = false;
                } else {
                    s.launch_behaviour = LaunchBehaviour::KeepVisible;
                    s.animations_enabled = true;
                    s.dynamic_background_enabled = true;
                    s.open_game_log_on_launch = true;
                }
            });
        });

        // Resync local fields when the saved global profile changes under us
        // (Undo, Restore defaults, another window): preview/Apply must never
        // keep acting on stale values.
        let global_key = format!("{:?}|{:?}", global_perf.preset, global_perf.values);
        let mut synced_global = use_state(String::new);
        if *synced_global.peek() != global_key {
            synced_global.set(global_key.clone());
            if let Some(preset) = global_perf.preset {
                preset_sel.set(preset);
            }
            let preset_values = global_perf
                .preset
                .map(PerformancePreset::values)
                .unwrap_or_default();
            render_dist.set(field_init(
                global_perf.values.render_distance,
                preset_values.render_distance,
            ));
            sim_dist.set(field_init(
                global_perf.values.simulation_distance,
                preset_values.simulation_distance,
            ));
            fps_cap.set(
                global_perf
                    .values
                    .max_fps
                    .or(preset_values.max_fps)
                    .map(|v| v.to_string())
                    .unwrap_or_default(),
            );
            vsync_on.set(global_perf.values.vsync.unwrap_or(true));
        }

        // options.txt of the selected instance, reloaded when it changes.
        // `options_for` tags each load so a slow read for instance A cannot
        // overwrite instance B's text.
        let mut options_text = use_state(|| None::<Option<String>>);
        let mut options_for = use_state(|| None::<i64>);
        {
            let clusters_for_load = clusters.clone();
            use_side_effect_with_deps(&effective_id, move |&id| {
                let Some(cluster) = clusters_for_load.iter().find(|c| Some(c.id) == id) else {
                    return;
                };
                let Ok(game_dir) = cluster.game_dir() else {
                    return;
                };
                options_for.set(id);
                spawn(async move {
                    let text = tokio::fs::read_to_string(game_dir.join("options.txt"))
                        .await
                        .ok();
                    if *options_for.peek() == id {
                        options_text.set(Some(text));
                    }
                });
            });
        }

        let proposed = PerformanceProfile {
            preset: Some(*preset_sel.read()),
            values: PerformanceValues {
                render_distance: parse_u8(&render_dist),
                simulation_distance: parse_u8(&sim_dist),
                max_fps: parse_u32(&fps_cap),
                vsync: Some(*vsync_on.read()),
                ..Default::default()
            },
        };

        let ram_line = match *available_ram_mb.read() {
            Some(available) => {
                let total_s = total_ram_mb.to_string();
                let available_s = available.to_string();
                tf(
                    "twoclient.settings.performance.hardware.ram",
                    &[&total_s, &available_s],
                )
            }
            None => format!(
                "{} MB — {}",
                total_ram_mb,
                t("twoclient.settings.performance.hardware.unavailable")
            ),
        };
        let (rec_preset, rec_reason) = recommend(total_ram_mb, *pref_sel.read());
        let rec_label = rec_preset.label().to_string();
        let rec_reason_s = rec_reason.to_string();

        let preset_options: Vec<String> = PerformancePreset::ALL
            .iter()
            .map(|p| p.label().to_string())
            .collect();
        let pref_options: Vec<String> = vec![
            t("twoclient.settings.performance.pref.max_fps").to_string(),
            t("twoclient.settings.performance.pref.smoothness").to_string(),
            t("twoclient.settings.performance.pref.balanced").to_string(),
        ];
        let pref_index = match *pref_sel.read() {
            AutoTunePreference::MaxFps => 0,
            AutoTunePreference::MaxSmoothness => 1,
            AutoTunePreference::Balanced => 2,
        };

        let instance_options: Vec<String> = clusters.iter().map(|c| c.name.clone()).collect();
        let instance_current = selected_cluster
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let concurrency_values = [1usize, 2, 4, 8, 16, 25, 64];
        let concurrency_options: Vec<String> =
            concurrency_values.iter().map(|v| v.to_string()).collect();
        let concurrency_index = concurrency_values
            .iter()
            .position(|v| *v == settings.max_concurrent_requests)
            .unwrap_or(5);
        let concurrency_dispatch = dispatch.clone();

        let preview_rows: Vec<Element> = preview_rows(
            &options_text.read().clone(),
            selected_cluster.is_some(),
            &proposed,
            raw_instance_perf.as_ref(),
            global_profile.mem_max,
            (
                render_dist.read().trim().to_string(),
                sim_dist.read().trim().to_string(),
                fps_cap.read().trim().to_string(),
            ),
        );

        // Seeded preset profiles: assignable to the selected instance,
        // resettable to shipped defaults. User-created profiles are not
        // listed here and are never touched.
        let profile_rows: Vec<Element> = PerformancePreset::ALL
            .iter()
            .filter_map(|preset| {
                let profile = named_profiles.iter().find(|p| p.name == preset.label())?;
                let heap_s = profile.mem_max.map(|m| m.to_string()).unwrap_or_default();
                let use_dispatch = dispatch.clone();
                let reset_dispatch = dispatch.clone();
                let use_name = preset.label().to_string();
                let reset_name = preset.label().to_string();
                Some(
                    settings_row(
                        IconType::Rocket02,
                        preset.label(),
                        tf(
                            "twoclient.settings.performance.profiles.heap",
                            &[&heap_s],
                        ),
                        rect()
                            .horizontal()
                            .spacing(4.)
                            .child(
                                Button::new()
                                    .small()
                                    .secondary()
                                    .enabled(effective_id.is_some())
                                    .on_press(move |_| {
                                        if let Some(id) = effective_id {
                                            use_dispatch
                                                .assign_named_profile(id, use_name.clone());
                                        }
                                    })
                                    .text(t("twoclient.settings.performance.profiles.use")),
                            )
                            .child(
                                Button::new()
                                    .small()
                                    .ghost()
                                    .on_press(move |_| {
                                        reset_dispatch.reset_named_profile(reset_name.clone())
                                    })
                                    .text(t("twoclient.settings.performance.profiles.reset")),
                            ),
                    )
                    .into_element(),
                )
            })
            .collect();

        let apply_dispatch = dispatch.clone();
        let undo_dispatch = dispatch.clone();
        let restore_dispatch = dispatch.clone();

        settings_page()
            .child(section_header(t(
                "twoclient.settings.performance.section.hardware",
            )))
            .child(
                rect().padding(Gaps::new_symmetric(4., 16.)).child(
                    label()
                        .text(ram_line)
                        .font_size(text_size(13.))
                        .color(colors::fg_secondary()),
                ),
            )
            .child(settings_row(
                IconType::LineChartUp01,
                t("twoclient.settings.performance.recommended.title"),
                tf(
                    "twoclient.settings.performance.recommended.body",
                    &[&rec_label, &rec_reason_s],
                ),
                rect().width(Size::px(1.)).height(Size::px(1.)),
            ))
            .child(settings_row(
                IconType::Sliders04,
                t("twoclient.settings.performance.autotune.title"),
                t("twoclient.settings.performance.autotune.description"),
                Dropdown::new(pref_options[pref_index].clone(), pref_options)
                    .width(Size::px(220.))
                    .height(Size::px(34.))
                    .on_select(move |idx: usize| {
                        let pref = match idx {
                            0 => AutoTunePreference::MaxFps,
                            1 => AutoTunePreference::MaxSmoothness,
                            _ => AutoTunePreference::Balanced,
                        };
                        pref_sel.set(pref);
                    }),
            ))
            .child(section_header(t(
                "twoclient.settings.performance.section.preset",
            )))
            .child(settings_row(
                IconType::Rocket02,
                t("twoclient.settings.performance.preset.title"),
                t("twoclient.settings.performance.preset.description"),
                Dropdown::new(preset_sel.read().label().to_string(), preset_options)
                    .width(Size::px(220.))
                    .height(Size::px(34.))
                    .on_select(move |idx: usize| {
                        if let Some(preset) = PerformancePreset::ALL.get(idx).copied() {
                            preset_sel.set(preset);
                            let values = preset.values();
                            render_dist.set(field_init(None, values.render_distance));
                            sim_dist.set(field_init(None, values.simulation_distance));
                            fps_cap.set(match values.max_fps {
                                Some(fps) if fps <= u32::from(u8::MAX) => fps.to_string(),
                                _ => String::new(),
                            });
                            vsync_on.set(values.vsync.unwrap_or(true));
                        }
                    }),
            ))
            .child(settings_row(
                IconType::LayoutTop,
                t("twoclient.settings.performance.render.title"),
                t("twoclient.settings.performance.render.description"),
                TextInput::new(render_dist)
                    .placeholder("6")
                    .on_validate(validate_number)
                    .width(Size::px(100.)),
            ))
            .child(settings_row(
                IconType::LayoutTop,
                t("twoclient.settings.performance.sim.title"),
                t("twoclient.settings.performance.sim.description"),
                TextInput::new(sim_dist)
                    .placeholder("5")
                    .on_validate(validate_number)
                    .width(Size::px(100.)),
            ))
            .child(settings_row(
                IconType::Play,
                t("twoclient.settings.performance.fps.title"),
                t("twoclient.settings.performance.fps.description"),
                TextInput::new(fps_cap)
                    .placeholder("60")
                    .on_validate(validate_number)
                    .width(Size::px(100.)),
            ))
            .child(settings_row(
                IconType::RefreshCw01,
                t("twoclient.settings.performance.vsync.title"),
                t("twoclient.settings.performance.vsync.description"),
                toggle(vsync_on),
            ))
            .child(settings_row(
                IconType::Folder,
                t("twoclient.settings.performance.instance.title"),
                t("twoclient.settings.performance.instance.description"),
                Dropdown::new(instance_current, instance_options)
                    .width(Size::px(220.))
                    .height(Size::px(34.))
                    .on_select(move |idx: usize| {
                        if let Some(cluster) = clusters.get(idx) {
                            selected_id.set(Some(cluster.id));
                        }
                    }),
            ))
            .child(section_header(t(
                "twoclient.settings.performance.profiles.title",
            )))
            .child(
                rect()
                    .padding(Gaps::new_symmetric(4., 16.))
                    .child(
                        label()
                            .text(t("twoclient.settings.performance.profiles.desc"))
                            .font_size(text_size(13.))
                            .color(colors::fg_secondary()),
                    ),
            )
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(4.)
                    .children(profile_rows),
            )
            .child(section_header(t(
                "twoclient.settings.performance.section.preview",
            )))
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .spacing(4.)
                    .children(preview_rows),
            )
            .child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .spacing(8.)
                    .padding(Gaps::new_symmetric(8., 16.))
                    .child(
                        Button::new()
                            .primary()
                            .enabled(effective_id.is_some())
                            .on_press(move |_| {
                                if let Some(id) = effective_id {
                                    apply_dispatch.apply_performance_preset(id, proposed.clone());
                                }
                            })
                            .text(t("twoclient.settings.performance.apply.title")),
                    )
                    .child(
                        Button::new()
                            .secondary()
                            .enabled(effective_id.is_some())
                            .on_press(move |_| {
                                if let Some(id) = effective_id {
                                    undo_dispatch.undo_performance_apply(id);
                                }
                            })
                            .text(t("twoclient.settings.performance.undo.title")),
                    ),
            )
            .child(settings_row(
                IconType::RefreshCcw02,
                t("twoclient.settings.performance.restore.title"),
                t("twoclient.settings.performance.restore.description"),
                Button::new()
                    .secondary()
                    .on_press(move |_| {
                        restore_dispatch.update_global_profile(ProfileUpdate {
                            performance: Patch::Clear,
                            mem_max: Patch::Clear,
                            ..Default::default()
                        });
                    })
                    .text(t("twoclient.settings.performance.restore.title")),
            ))
            .child(section_header(t(
                "twoclient.settings.performance.section.launcher",
            )))
            .child(settings_row(
                IconType::Rocket02,
                t("twoclient.settings.performance.ultra.title"),
                t("twoclient.settings.performance.ultra.description"),
                toggle(ultra),
            ))
            .child(settings_row(
                IconType::Download01,
                t("twoclient.settings.performance.concurrency.title"),
                t("twoclient.settings.performance.concurrency.description"),
                Dropdown::new(
                    concurrency_options[concurrency_index].clone(),
                    concurrency_values
                        .iter()
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>(),
                )
                .width(Size::px(140.))
                .height(Size::px(34.))
                .on_select(move |idx: usize| {
                    if let Some(value) = concurrency_values.get(idx).copied() {
                        concurrency_dispatch.edit_settings(move |s| {
                            s.max_concurrent_requests = value;
                        });
                    }
                }),
            ))
            .into_element()
    }
}

fn preview_rows(
    options_text: &Option<Option<String>>,
    has_instance: bool,
    proposed: &PerformanceProfile,
    raw_instance: Option<&PerformanceProfile>,
    current_heap_mb: Option<u32>,
    fields: (String, String, String),
) -> Vec<Element> {
    let note = |text: String| {
        rect()
            .width(Size::fill())
            .padding(Gaps::new_symmetric(10., 16.))
            .corner_radius(8.)
            .background(colors::page_elevated())
            .child(
                label()
                    .text(text)
                    .font_size(text_size(12.))
                    .color(colors::fg_secondary()),
            )
            .into_element()
    };

    if !has_instance {
        return vec![note(
            t("twoclient.settings.performance.preview.no_instance").to_string(),
        )];
    }
    let Some(Some(text)) = options_text else {
        return vec![note(
            t("twoclient.settings.performance.preview.missing").to_string(),
        )];
    };

    // Non-empty but unparsable numeric fields must surface instead of
    // silently falling back to preset values in the preview/apply path.
    let (render_s, sim_s, fps_s) = &fields;
    if let Some(bad) = [
        (!render_s.is_empty() && render_s.parse::<u8>().is_err()).then_some(render_s),
        (!sim_s.is_empty() && sim_s.parse::<u8>().is_err()).then_some(sim_s),
        (!fps_s.is_empty() && fps_s.parse::<u32>().is_err()).then_some(fps_s),
    ]
    .into_iter()
    .flatten()
    .next()
    {
        return vec![note(tf(
            "twoclient.settings.performance.preview.invalid",
            &[bad],
        ))];
    }

    let mut resolved = resolve(Some(proposed), raw_instance);
    // The heap Apply saves to the global profile comes from the proposed
    // profile itself, so preview that heap (vs the global baseline passed
    // in), not an instance-pinned heap the preview is not applying.
    let proposed_heap = proposed
        .values
        .mem_max_mb
        .or_else(|| proposed.preset.and_then(|p| p.values().mem_max_mb));
    resolved.values.mem_max_mb = proposed_heap;
    match proposed_heap {
        Some(_) if proposed.values.mem_max_mb.is_some() => {
            resolved
                .sources
                .insert("mem_max_mb".to_string(), ValueSource::Global);
        }
        Some(_) => {
            resolved
                .sources
                .insert("mem_max_mb".to_string(), ValueSource::Preset);
        }
        None => {
            resolved.sources.remove("mem_max_mb");
        }
    }
    let preview = twoclient_core::game::build_preview(text, &resolved, current_heap_mb);
    let mut rows = Vec::new();
    if preview.changes.is_empty() && preview.skipped.is_empty() {
        return vec![note(
            t("twoclient.settings.performance.preview.none").to_string(),
        )];
    }
    for change in &preview.changes {
        let key_label = if change.key == "mem_max_mb" {
            t("twoclient.settings.performance.preview.heap").to_string()
        } else {
            change.key.clone()
        };
        let source_label = match change.source {
            ValueSource::Instance => t("twoclient.settings.performance.source.instance"),
            ValueSource::Global => t("twoclient.settings.performance.source.global"),
            ValueSource::Preset => t("twoclient.settings.performance.source.preset"),
        };
        rows.push(note(format!(
            "{}: {} → {} ({})",
            key_label,
            change.current.as_deref().unwrap_or("-"),
            change.proposed,
            source_label
        )));
    }
    for skipped in &preview.skipped {
        let name = skipped.key.clone();
        let reason = skipped.reason.clone();
        rows.push(note(tf(
            "twoclient.settings.performance.preview.skipped",
            &[&name, &reason],
        )));
    }
    rows
}

inventory::submit! {
    SearchItem {
        id: "performance.autotune",
        icon: IconType::LineChartUp01,
        title: "twoclient.settings.performance.autotune.title",
        description: "twoclient.settings.performance.autotune.description",
        keywords: &["performance", "auto tune", "recommended", "fps", "preset"],
        route: Route::SettingsPerformance {},
    }
}

inventory::submit! {
    SearchItem {
        id: "performance.preset",
        icon: IconType::Rocket02,
        title: "twoclient.settings.performance.preset.title",
        description: "twoclient.settings.performance.preset.description",
        keywords: &["extreme", "low-end", "potato", "balanced", "render distance", "fps cap"],
        route: Route::SettingsPerformance {},
    }
}

inventory::submit! {
    SearchItem {
        id: "performance.ultra",
        icon: IconType::Rocket02,
        title: "twoclient.settings.performance.ultra.title",
        description: "twoclient.settings.performance.ultra.description",
        keywords: &["ultra-light", "hide launcher", "battery", "background"],
        route: Route::SettingsPerformance {},
    }
}
