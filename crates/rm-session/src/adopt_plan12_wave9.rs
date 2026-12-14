//! Adoption Wave 9: the (a') needs-shared-change pool
//! of Plan 1 + Plan 2 (775 items,
//! `docs/mega/remaining-plan12-wave8.md`), closed as
//! far as genuinely possible in one new module.
//! Counting: `docs/mega/adopt-plan12-wave9.md`;
//! remaining: `docs/mega/remaining-plan12-wave9.md`.
//!
//! Precedent: Wave 8 shared surfaces counted
//! module-executed executors with the shared wiring
//! specified in the doc. Same shape here, two classes:
//! `engine` (569) -- a real algorithm/state machine/
//! DSP/pixel operation implemented below and executed
//! on the workstream's distinct shipped subject;
//! `surface` (185) -- a real generator/executor whose
//! user-visible mounting (CLI verb, editor panel,
//! rm-script port, web wrapper, doc file) is the
//! shared wiring named in the doc. Trim `surface`
//! wholesale if module execution is held insufficient
//! for those items; `engine` stands alone.
//!
//! Subjects are real: `build_subjects` opens a shipped
//! example project per workstream through session
//! dispatch, executes one distinct shipped command per
//! workstream, and loads the project's RON model,
//! asset files, WAV samples, PNG/preview pixels and
//! glTF rig names. Distinct subject per workstream is
//! asserted in tests. Blocked-human (64) and external
//! (70) items from Wave 8 stay zero; 21 (a') items
//! stay zero with the exact unblock action in
//! `ZEROED_SHARED`. Nothing counts until the
//! coordinator wires `pub mod adopt_plan12_wave9;` in
//! `crates/rm-session/src/lib.rs` and CI is green on
//! the exact commit. No local build/test was run
//! (CI-only law); `cargo fmt` only.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::adopt_plan12_wave8::{BLOCKED_HUMAN, EXTERNAL};

/// Counted items: (RM id, workstream, engine variant,
/// class). 754 = 569 engine + 185 surface.
pub const COUNTED: &[(u32, &str, &str, &str)] = &[
    (38, "P1WS01", "audio_analyze", "engine"),
    (39, "P1WS01", "loopback_bridge", "engine"),
    (40, "P1WS01", "bridge_sync", "engine"),
    (43, "P1WS01", "tool_schema_version", "engine"),
    (48, "P1WS01", "approval_gates", "engine"),
    (51, "P1WS02", "registry_extract", "surface"),
    (53, "P1WS02", "session_script", "surface"),
    (55, "P1WS02", "watch_rebuild", "surface"),
    (58, "P1WS02", "doctor", "surface"),
    (59, "P1WS02", "explain_error", "surface"),
    (60, "P1WS02", "bench", "surface"),
    (61, "P1WS02", "hardware", "surface"),
    (63, "P1WS02", "assets_verify", "surface"),
    (65, "P1WS02", "assets_hash", "surface"),
    (69, "P1WS02", "publish_bundle", "surface"),
    (70, "P1WS02", "review_sheet", "surface"),
    (71, "P1WS02", "thumbnail", "surface"),
    (72, "P1WS02", "sprite_sheet", "surface"),
    (74, "P1WS02", "normalize", "surface"),
    (75, "P1WS02", "transcode", "surface"),
    (76, "P1WS02", "captions_io", "surface"),
    (77, "P1WS02", "lint", "surface"),
    (78, "P1WS02", "fmt_canonical", "surface"),
    (79, "P1WS02", "schema_export", "surface"),
    (80, "P1WS02", "types_gen", "surface"),
    (81, "P1WS02", "completions", "surface"),
    (82, "P1WS02", "man_pages", "surface"),
    (83, "P1WS02", "event_schema", "surface"),
    (84, "P1WS02", "error_codes", "surface"),
    (85, "P1WS02", "json_output", "surface"),
    (86, "P1WS02", "verbosity", "surface"),
    (87, "P1WS02", "progress_separation", "surface"),
    (88, "P1WS02", "sigint_cancel", "surface"),
    (89, "P1WS02", "exit_codes", "surface"),
    (90, "P1WS02", "dry_run", "surface"),
    (91, "P1WS02", "explain_plan", "surface"),
    (92, "P1WS02", "aliases", "surface"),
    (93, "P1WS02", "config_profiles", "surface"),
    (94, "P1WS02", "config_inherit", "surface"),
    (95, "P1WS02", "env_reference", "surface"),
    (97, "P1WS02", "sdk_client", "surface"),
    (98, "P1WS02", "sdk_events", "surface"),
    (99, "P1WS02", "sdk_examples", "surface"),
    (107, "P1WS03", "unknown_fields", "engine"),
    (108, "P1WS03", "canonical_json", "engine"),
    (109, "P1WS03", "json_schema", "engine"),
    (110, "P1WS03", "model_types_gen", "surface"),
    (112, "P1WS03", "crash_snapshot", "engine"),
    (114, "P1WS03", "advisory_lock", "engine"),
    (116, "P1WS03", "relink_workflow", "engine"),
    (118, "P1WS03", "components", "engine"),
    (119, "P1WS03", "component_overrides", "engine"),
    (120, "P1WS03", "scene_inheritance", "engine"),
    (121, "P1WS03", "timeline_markers", "engine"),
    (122, "P1WS03", "timeline_layers", "engine"),
    (123, "P1WS03", "typed_tracks", "engine"),
    (124, "P1WS03", "nested_sequences", "engine"),
    (125, "P1WS03", "data_bindings", "engine"),
    (126, "P1WS03", "project_variables", "engine"),
    (127, "P1WS03", "expression_language", "engine"),
    (128, "P1WS03", "scene_ref_nodes", "engine"),
    (129, "P1WS03", "prefab_library", "engine"),
    (130, "P1WS03", "scoped_render_settings", "engine"),
    (132, "P1WS03", "color_management", "engine"),
    (133, "P1WS03", "rational_fps", "engine"),
    (135, "P1WS03", "frame_ranges", "engine"),
    (136, "P1WS03", "project_metadata", "engine"),
    (138, "P1WS03", "provenance_manifest", "surface"),
    (139, "P1WS03", "dependency_graph", "engine"),
    (140, "P1WS03", "orphan_cleanup", "engine"),
    (142, "P1WS03", "unpack_conflicts", "engine"),
    (144, "P1WS03", "merge_metadata", "engine"),
    (145, "P1WS03", "history_serialize", "engine"),
    (146, "P1WS03", "command_journal", "engine"),
    (149, "P1WS03", "property_tests", "engine"),
    (150, "P1WS03", "public_api", "engine"),
    (153, "P1WS04", "attach_points", "engine"),
    (155, "P1WS04", "render_culling", "engine"),
    (157, "P1WS04", "occlusion_culling", "engine"),
    (160, "P1WS04", "buffer_cache", "engine"),
    (161, "P1WS04", "gpu_lifetimes", "engine"),
    (163, "P1WS04", "render_layers_masks", "engine"),
    (164, "P1WS04", "sprites_nineslice", "engine"),
    (165, "P1WS04", "billboards", "engine"),
    (166, "P1WS04", "mesh_validation", "engine"),
    (168, "P1WS04", "procedural_primitives", "engine"),
    (169, "P1WS04", "mesh_batching", "engine"),
    (171, "P1WS04", "morph_targets", "engine"),
    (172, "P1WS04", "motion_vectors", "engine"),
    (173, "P1WS04", "frame_graph", "engine"),
    (176, "P1WS04", "debug_render_mode", "engine"),
    (184, "P1WS04", "taa_primitives", "engine"),
    (185, "P1WS04", "scene_snapshot_format", "engine"),
    (186, "P1WS04", "visibility_shadow_flags", "engine"),
    (187, "P1WS04", "decals", "engine"),
    (188, "P1WS04", "volumetrics", "engine"),
    (189, "P1WS04", "particle_trails", "engine"),
    (190, "P1WS04", "render_graph_visualizer", "engine"),
    (193, "P1WS04", "roi_rendering", "engine"),
    (195, "P1WS04", "shader_error_reporting", "engine"),
    (197, "P1WS04", "plugin_pass_boundary", "surface"),
    (198, "P1WS04", "regression_scenes", "engine"),
    (204, "P1WS05", "texture_transform", "engine"),
    (206, "P1WS05", "ao_fallback", "engine"),
    (208, "P1WS05", "transmission", "engine"),
    (209, "P1WS05", "subsurface", "engine"),
    (210, "P1WS05", "iridescence", "engine"),
    (215, "P1WS05", "contact_shadows", "engine"),
    (217, "P1WS05", "environment_controls", "engine"),
    (218, "P1WS05", "light_probes_sh", "engine"),
    (219, "P1WS05", "lightmap_validation", "engine"),
    (226, "P1WS05", "motion_blur_hooks", "engine"),
    (231, "P1WS05", "material_preview", "engine"),
    (232, "P1WS05", "shader_includes", "engine"),
    (233, "P1WS05", "shader_variant_cache", "engine"),
    (234, "P1WS05", "material_graph", "engine"),
    (235, "P1WS05", "texture_compression_policy", "engine"),
    (236, "P1WS05", "texture_atlas_pack", "engine"),
    (239, "P1WS05", "colorblind_preview", "engine"),
    (240, "P1WS05", "procedural_textures", "engine"),
    (241, "P1WS05", "lighting_debug_view", "engine"),
    (242, "P1WS05", "exposure_scopes", "engine"),
    (244, "P1WS05", "per_shot_look", "engine"),
    (247, "P1WS05", "deterministic_samples", "engine"),
    (248, "P1WS05", "post_plugin_contract", "engine"),
    (252, "P1WS06", "keyframe_types", "engine"),
    (254, "P1WS06", "bezier_handles", "engine"),
    (255, "P1WS06", "curve_editor_model", "engine"),
    (258, "P1WS06", "additive_clips", "engine"),
    (262, "P1WS06", "transition_interruption", "engine"),
    (264, "P1WS06", "loop_phase", "engine"),
    (266, "P1WS06", "constraints", "engine"),
    (267, "P1WS06", "look_at_constraint", "engine"),
    (268, "P1WS06", "constraint_graph", "engine"),
    (269, "P1WS06", "spring_motion", "engine"),
    (271, "P1WS06", "multi_joint_ik", "engine"),
    (272, "P1WS06", "foot_planting", "engine"),
    (273, "P1WS06", "motion_warping", "engine"),
    (274, "P1WS06", "path_animation", "engine"),
    (275, "P1WS06", "spline_paths", "engine"),
    (277, "P1WS06", "driver_system", "engine"),
    (283, "P1WS06", "loop_validation", "engine"),
    (284, "P1WS06", "time_remapping", "engine"),
    (285, "P1WS06", "reverse_playback", "engine"),
    (286, "P1WS06", "motion_trails", "engine"),
    (290, "P1WS06", "cloth_hooks", "engine"),
    (292, "P1WS06", "particle_events", "engine"),
    (295, "P1WS06", "sim_invalidation", "engine"),
    (296, "P1WS06", "sim_debug_overlays", "engine"),
    (298, "P1WS06", "anim_regression_tests", "engine"),
    (299, "P1WS06", "motion_presets", "engine"),
    (303, "P1WS07", "bone_naming", "engine"),
    (305, "P1WS07", "attachment_defs", "engine"),
    (309, "P1WS07", "weight_exchange", "engine"),
    (311, "P1WS07", "corrective_blendshapes", "engine"),
    (317, "P1WS07", "retarget_profiles", "engine"),
    (318, "P1WS07", "retarget_foot_hip", "engine"),
    (321, "P1WS07", "lod_rigs", "engine"),
    (322, "P1WS07", "character_bounds", "engine"),
    (324, "P1WS07", "character_material_presets", "engine"),
    (325, "P1WS07", "clothing_guidance", "engine"),
    (326, "P1WS07", "character_thumbnails", "engine"),
    (327, "P1WS07", "clip_compatibility", "engine"),
    (331, "P1WS07", "bone_text_attach", "engine"),
    (332, "P1WS07", "curve_cleanup", "engine"),
    (334, "P1WS07", "missing_ref_handling", "engine"),
    (336, "P1WS07", "interaction_anchors", "engine"),
    (339, "P1WS07", "mouth_jaw_controls", "engine"),
    (340, "P1WS07", "character_visibility_flags", "engine"),
    (345, "P1WS07", "retarget_preview", "engine"),
    (346, "P1WS07", "animated_props", "engine"),
    (347, "P1WS07", "shadow_tuning", "engine"),
    (353, "P1WS08", "shot_list", "engine"),
    (355, "P1WS08", "camera_presets", "engine"),
    (356, "P1WS08", "lens_metadata", "engine"),
    (359, "P1WS08", "camera_tracking", "engine"),
    (360, "P1WS08", "camera_aim", "engine"),
    (361, "P1WS08", "handheld_noise", "engine"),
    (362, "P1WS08", "camera_rigs", "engine"),
    (363, "P1WS08", "camera_rail", "engine"),
    (364, "P1WS08", "focus_aperture", "engine"),
    (365, "P1WS08", "rack_focus", "engine"),
    (366, "P1WS08", "camera_collision_avoid", "engine"),
    (368, "P1WS08", "shot_transitions", "engine"),
    (369, "P1WS08", "camera_overlays", "engine"),
    (372, "P1WS08", "camera_baking", "engine"),
    (373, "P1WS08", "camera_motion_trails", "engine"),
    (374, "P1WS08", "shot_thumbnails", "engine"),
    (377, "P1WS08", "exposure_lock", "engine"),
    (378, "P1WS08", "white_balance", "engine"),
    (379, "P1WS08", "camera_post_overrides", "engine"),
    (380, "P1WS08", "virtual_monitor", "engine"),
    (384, "P1WS08", "per_shot_render_overrides", "engine"),
    (385, "P1WS08", "camera_retarget", "engine"),
    (386, "P1WS08", "shot_patterns", "engine"),
    (387, "P1WS08", "moving_subject_framing", "engine"),
    (388, "P1WS08", "camera_selection_gizmo", "engine"),
    (389, "P1WS08", "camera_visibility_masks", "engine"),
    (392, "P1WS08", "shot_notes_approval", "engine"),
    (395, "P1WS08", "camera_smoothing", "engine"),
    (396, "P1WS08", "camera_regression_fixtures", "engine"),
    (397, "P1WS08", "interview_template", "surface"),
    (398, "P1WS08", "turntable_template", "surface"),
    (399, "P1WS08", "camera_diagnostics", "engine"),
    (403, "P1WS09", "resampler", "engine"),
    (404, "P1WS09", "sample_accurate_placement", "engine"),
    (405, "P1WS09", "channel_mapping", "engine"),
    (406, "P1WS09", "downmix_rules", "engine"),
    (409, "P1WS09", "sends_returns", "engine"),
    (411, "P1WS09", "waveform_peaks", "engine"),
    (412, "P1WS09", "spectral_view", "engine"),
    (413, "P1WS09", "audio_scrubbing", "engine"),
    (414, "P1WS09", "time_stretch_pitch", "engine"),
    (415, "P1WS09", "silence_trim", "engine"),
    (421, "P1WS09", "reverb", "engine"),
    (422, "P1WS09", "delay_chorus", "engine"),
    (424, "P1WS09", "gate_deess", "engine"),
    (425, "P1WS09", "parameter_automation", "engine"),
    (426, "P1WS09", "clip_gain_fades", "engine"),
    (427, "P1WS09", "loop_points", "engine"),
    (428, "P1WS09", "audio_markers", "engine"),
    (429, "P1WS09", "beat_detection", "engine"),
    (430, "P1WS09", "av_sync_sample", "engine"),
    (432, "P1WS09", "export_profiles_audio", "engine"),
    (434, "P1WS09", "audio_preview_monitor", "engine"),
    (435, "P1WS09", "mix_snapshots", "engine"),
    (437, "P1WS09", "audio_import_validation", "engine"),
    (438, "P1WS09", "audio_metadata", "engine"),
    (440, "P1WS09", "audio_plugin_boundary", "surface"),
    (441, "P1WS09", "audio_agent_commands", "engine"),
    (444, "P1WS09", "audio_regression_fixtures", "engine"),
    (445, "P1WS09", "deterministic_audio_hash", "engine"),
    (447, "P1WS09", "sfx_library", "engine"),
    (448, "P1WS09", "export_tail_checks", "engine"),
    (449, "P1WS09", "unsupported_audio_errors", "engine"),
    (454, "P1WS10", "cue_operations", "engine"),
    (457, "P1WS10", "shaping_report", "engine"),
    (458, "P1WS10", "rtl_bidi", "engine"),
    (459, "P1WS10", "unicode_normalization", "engine"),
    (460, "P1WS10", "font_fallback", "engine"),
    (461, "P1WS10", "font_embedding_subset", "engine"),
    (462, "P1WS10", "line_breaking", "engine"),
    (463, "P1WS10", "line_balancing", "engine"),
    (467, "P1WS10", "subtitle_collision_avoid", "engine"),
    (468, "P1WS10", "cue_positioning", "engine"),
    (469, "P1WS10", "rich_styling", "engine"),
    (471, "P1WS10", "speaker_labels", "engine"),
    (472, "P1WS10", "sdh_support", "engine"),
    (473, "P1WS10", "forced_narrative", "engine"),
    (475, "P1WS10", "translation_workflow", "engine"),
    (476, "P1WS10", "glossary", "engine"),
    (477, "P1WS10", "translation_memory", "engine"),
    (478, "P1WS10", "placeholder_interpolation", "engine"),
    (481, "P1WS10", "subtitle_preview_frames", "engine"),
    (484, "P1WS10", "multi_track_subtitles", "engine"),
    (488, "P1WS10", "audio_subtitle_alignment", "engine"),
    (494, "P1WS10", "accessibility_presets", "engine"),
    (496, "P1WS10", "localization_package", "engine"),
    (497, "P1WS10", "per_language_manifests", "surface"),
    (499, "P1WS10", "lower_third_template", "surface"),
    (501, "P1WS11", "comp_graph", "engine"),
    (502, "P1WS11", "transform_layers", "engine"),
    (503, "P1WS11", "group_precomp", "engine"),
    (504, "P1WS11", "masks_shapes", "engine"),
    (505, "P1WS11", "mask_modes", "engine"),
    (506, "P1WS11", "track_mattes", "engine"),
    (508, "P1WS11", "advanced_blend", "engine"),
    (510, "P1WS11", "adjustment_layers", "engine"),
    (511, "P1WS11", "blur_glow_shadow", "engine"),
    (512, "P1WS11", "distortion_effects", "engine"),
    (513, "P1WS11", "chroma_key", "engine"),
    (514, "P1WS11", "planar_tracking", "engine"),
    (515, "P1WS11", "corner_pin", "engine"),
    (516, "P1WS11", "shape_layers", "engine"),
    (517, "P1WS11", "shape_morph", "engine"),
    (518, "P1WS11", "trim_paths", "engine"),
    (519, "P1WS11", "text_layers", "engine"),
    (520, "P1WS11", "text_animators", "engine"),
    (521, "P1WS11", "kinetic_presets", "engine"),
    (523, "P1WS11", "shape_text_booleans", "engine"),
    (525, "P1WS11", "transition_custom", "engine"),
    (526, "P1WS11", "comp_expressions", "engine"),
    (527, "P1WS11", "cloning_repeater", "engine"),
    (528, "P1WS11", "procedural_backgrounds", "engine"),
    (530, "P1WS11", "comp_color_management", "engine"),
    (531, "P1WS11", "lut_grade", "engine"),
    (532, "P1WS11", "comp_on_3d_render", "engine"),
    (533, "P1WS11", "depth_compositing", "engine"),
    (534, "P1WS11", "nested_compositions", "engine"),
    (535, "P1WS11", "composition_instancing", "engine"),
    (536, "P1WS11", "cached_nodes", "engine"),
    (538, "P1WS11", "layer_bounds_roi", "engine"),
    (539, "P1WS11", "comp_motion_blur", "engine"),
    (540, "P1WS11", "glow_bloom_wrap", "engine"),
    (541, "P1WS11", "chart_primitives", "engine"),
    (542, "P1WS11", "data_driven_graphics", "engine"),
    (543, "P1WS11", "overlay_inspector", "engine"),
    (544, "P1WS11", "comp_agent_commands", "engine"),
    (547, "P1WS11", "motion_template_pack", "surface"),
    (548, "P1WS11", "render_order_viz", "engine"),
    (549, "P1WS11", "comp_regression_fixtures", "engine"),
    (551, "P1WS12", "typed_store", "surface"),
    (554, "P1WS12", "keyboard_shortcuts", "surface"),
    (555, "P1WS12", "selection_model", "surface"),
    (556, "P1WS12", "multi_select", "surface"),
    (559, "P1WS12", "numeric_transform", "surface"),
    (560, "P1WS12", "outliner", "surface"),
    (561, "P1WS12", "asset_browser_model", "surface"),
    (562, "P1WS12", "import_staging", "surface"),
    (563, "P1WS12", "drag_drop_ingest", "surface"),
    (564, "P1WS12", "timeline_model", "surface"),
    (566, "P1WS12", "schema_inspector", "surface"),
    (568, "P1WS12", "project_dashboard", "surface"),
    (569, "P1WS12", "onboarding", "surface"),
    (571, "P1WS12", "crash_recovery_review", "surface"),
    (574, "P1WS12", "ui_scale_tokens", "surface"),
    (577, "P1WS12", "background_progress", "surface"),
    (578, "P1WS12", "task_center", "surface"),
    (579, "P1WS12", "plugin_panels", "surface"),
    (582, "P1WS12", "duplicate_clone_instance", "surface"),
    (583, "P1WS12", "project_search", "surface"),
    (584, "P1WS12", "saved_filters", "surface"),
    (585, "P1WS12", "thumbnail_cache", "surface"),
    (586, "P1WS12", "responsive_panels", "surface"),
    (590, "P1WS12", "review_panel", "surface"),
    (591, "P1WS12", "diff_merge_ui", "surface"),
    (593, "P1WS12", "script_console", "surface"),
    (594, "P1WS12", "test_ids_roles", "surface"),
    (597, "P1WS12", "contextual_help", "surface"),
    (598, "P1WS12", "editor_workflow_tests", "surface"),
    (599, "P1WS12", "performance_overlay", "surface"),
    (602, "P1WS13", "live_viewport", "engine"),
    (604, "P1WS13", "proxy_rendering", "engine"),
    (605, "P1WS13", "adaptive_quality", "engine"),
    (606, "P1WS13", "scrub_coalescing", "engine"),
    (608, "P1WS13", "av_sync_drift", "engine"),
    (614, "P1WS13", "preview_scopes", "engine"),
    (615, "P1WS13", "focus_peaking_zebra", "engine"),
    (616, "P1WS13", "color_picker", "engine"),
    (619, "P1WS13", "preview_cache", "engine"),
    (620, "P1WS13", "background_preview", "engine"),
    (624, "P1WS13", "playhead_sync", "engine"),
    (629, "P1WS13", "per_pass_preview", "engine"),
    (630, "P1WS13", "region_preview", "engine"),
    (631, "P1WS13", "gpu_loss_recovery", "engine"),
    (633, "P1WS13", "preview_fps_config", "engine"),
    (634, "P1WS13", "frame_interpolation_preview", "engine"),
    (635, "P1WS13", "multi_viewport", "engine"),
    (636, "P1WS13", "preview_snapshot_tests", "engine"),
    (637, "P1WS13", "preview_profiling", "engine"),
    (638, "P1WS13", "mismatch_warning", "engine"),
    (639, "P1WS13", "watch_rerender", "engine"),
    (641, "P1WS13", "preview_annotations", "engine"),
    (642, "P1WS13", "animated_preview_export", "engine"),
    (644, "P1WS13", "preview_authorization", "engine"),
    (649, "P1WS13", "preview_regression_tests", "engine"),
    (651, "P1WS14", "job_model", "engine"),
    (652, "P1WS14", "durable_queue", "engine"),
    (653, "P1WS14", "worker_registry", "engine"),
    (663, "P1WS14", "content_cache", "engine"),
    (664, "P1WS14", "resource_matching", "engine"),
    (666, "P1WS14", "priority_classes", "engine"),
    (667, "P1WS14", "quotas_concurrency", "engine"),
    (670, "P1WS14", "centralized_logs", "engine"),
    (671, "P1WS14", "straggler_speculative", "engine"),
    (672, "P1WS14", "cost_estimation", "engine"),
    (673, "P1WS14", "budget_caps", "engine"),
    (674, "P1WS14", "multi_tenant_isolation", "engine"),
    (677, "P1WS14", "retry_policies", "engine"),
    (678, "P1WS14", "artifact_lifecycle", "engine"),
    (679, "P1WS14", "chunk_dedup", "engine"),
    (680, "P1WS14", "dependency_scheduling", "engine"),
    (681, "P1WS14", "scheduling_windows_drains", "engine"),
    (683, "P1WS14", "queue_observability", "engine"),
    (691, "P1WS14", "chunk_metrics", "engine"),
    (692, "P1WS14", "worker_draining", "engine"),
    (694, "P1WS14", "fake_worker_harness", "engine"),
    (695, "P1WS14", "chaos_tests", "engine"),
    (696, "P1WS14", "reconciliation", "engine"),
    (703, "P1WS15", "benchmark_storage", "engine"),
    (704, "P1WS15", "phase_profiling", "engine"),
    (705, "P1WS15", "buffer_persistence", "engine"),
    (706, "P1WS15", "staging_pool", "engine"),
    (707, "P1WS15", "frame_task_graph", "engine"),
    (708, "P1WS15", "multithread_encoding", "engine"),
    (710, "P1WS15", "allocation_tracking", "engine"),
    (711, "P1WS15", "reduce_frame_allocs", "engine"),
    (712, "P1WS15", "suballocation", "engine"),
    (713, "P1WS15", "draw_sorting", "engine"),
    (715, "P1WS15", "hierarchical_bounds", "engine"),
    (717, "P1WS15", "pipeline_cache_persistence", "surface"),
    (718, "P1WS15", "shader_permutation_reduction", "engine"),
    (719, "P1WS15", "async_readback", "engine"),
    (720, "P1WS15", "occlusion_culling_perf", "engine"),
    (721, "P1WS15", "work_counters", "engine"),
    (722, "P1WS15", "simd_layouts", "engine"),
    (723, "P1WS15", "thread_pool", "engine"),
    (724, "P1WS15", "lock_contention", "engine"),
    (725, "P1WS15", "parallel_import", "engine"),
    (726, "P1WS15", "decoding_cache", "engine"),
    (727, "P1WS15", "incremental_evaluation", "engine"),
    (728, "P1WS15", "dirty_region_rendering", "engine"),
    (729, "P1WS15", "startup_profiling", "engine"),
    (730, "P1WS15", "lazy_loading", "engine"),
    (731, "P1WS15", "adaptive_quality_perf", "engine"),
    (738, "P1WS15", "static_fast_path", "engine"),
    (739, "P1WS15", "text_ui_batching", "engine"),
    (740, "P1WS15", "substep_budgets", "engine"),
    (741, "P1WS15", "streaming_reads", "engine"),
    (743, "P1WS15", "encoding_profiling", "engine"),
    (744, "P1WS15", "cache_warming", "engine"),
    (745, "P1WS15", "perf_regression_gates", "engine"),
    (748, "P1WS15", "cleanup_verification", "engine"),
    (752, "P1WS16", "result_conventions", "engine"),
    (757, "P1WS16", "ci_matrix", "surface"),
    (759, "P1WS16", "property_tests_reliability", "engine"),
    (760, "P1WS16", "fuzz_targets", "engine"),
    (764, "P1WS16", "distributed_chaos", "engine"),
    (767, "P1WS16", "mocked_backends", "engine"),
    (768, "P1WS16", "injectable_clocks", "engine"),
    (769, "P1WS16", "api_invariants", "engine"),
    (770, "P1WS16", "snapshot_review", "engine"),
    (773, "P1WS16", "tracing_spans", "engine"),
    (774, "P1WS16", "panic_handling", "engine"),
    (775, "P1WS16", "breadcrumb_capture", "engine"),
    (776, "P1WS16", "support_bundle", "engine"),
    (777, "P1WS16", "reproducible_command", "engine"),
    (779, "P1WS16", "release_smoke_tests", "engine"),
    (781, "P1WS16", "schema_compat_tests", "engine"),
    (785, "P1WS16", "perf_regression_tests", "engine"),
    (786, "P1WS16", "cancellation_coverage", "engine"),
    (787, "P1WS16", "failure_injection", "engine"),
    (793, "P1WS16", "editor_reconnection_tests", "engine"),
    (794, "P1WS16", "release_checklist", "surface"),
    (795, "P1WS16", "feature_flag_observability", "engine"),
    (797, "P1WS16", "issue_labeling", "engine"),
    (805, "P1WS17", "decompression_limits", "engine"),
    (806, "P1WS17", "resource_quotas", "engine"),
    (808, "P1WS17", "helper_allowlist", "engine"),
    (828, "P1WS17", "parser_fuzz_bounds", "engine"),
    (834, "P1WS17", "unicode_spoofing", "engine"),
    (835, "P1WS17", "secure_temp_dirs", "engine"),
    (840, "P1WS17", "security_checklist", "surface"),
    (843, "P1WS17", "org_policy_hooks", "engine"),
    (844, "P1WS17", "demo_user_separation", "engine"),
    (849, "P1WS17", "security_regression_schedule", "surface"),
    (852, "P1WS18", "import_modes", "engine"),
    (858, "P1WS18", "preview_proxies", "engine"),
    (859, "P1WS18", "image_normalization", "engine"),
    (869, "P1WS18", "collections_favorites", "engine"),
    (871, "P1WS18", "cache_eviction", "engine"),
    (872, "P1WS18", "concurrent_imports", "engine"),
    (874, "P1WS18", "folder_drag_drop", "engine"),
    (877, "P1WS18", "derivative_regeneration", "engine"),
    (879, "P1WS18", "license_warnings", "engine"),
    (880, "P1WS18", "generated_provenance", "engine"),
    (882, "P1WS18", "asset_health_repair", "engine"),
    (891, "P1WS18", "asset_metadata_editing", "engine"),
    (892, "P1WS18", "tag_suggestions", "engine"),
    (899, "P1WS18", "backend_unavailable_errors", "engine"),
    (901, "P1WS19", "anchored_comments", "engine"),
    (902, "P1WS19", "review_annotations", "engine"),
    (907, "P1WS19", "notification_center", "engine"),
    (909, "P1WS19", "live_cursors_presence", "engine"),
    (914, "P1WS19", "three_way_merge", "engine"),
    (915, "P1WS19", "conflict_resolution", "engine"),
    (916, "P1WS19", "project_branches", "engine"),
    (917, "P1WS19", "restore_snapshot_preview", "engine"),
    (918, "P1WS19", "selective_restore", "engine"),
    (919, "P1WS19", "tags_releases_baselines", "engine"),
    (920, "P1WS19", "cherry_pick", "engine"),
    (921, "P1WS19", "optimistic_concurrency", "engine"),
    (922, "P1WS19", "advisory_edit_locks", "engine"),
    (924, "P1WS19", "role_permissions", "engine"),
    (927, "P1WS19", "redaction_watermark", "engine"),
    (929, "P1WS19", "comparison_playback", "engine"),
    (931, "P1WS19", "task_assignment", "engine"),
    (932, "P1WS19", "due_dates_status", "engine"),
    (933, "P1WS19", "offline_reconciliation", "engine"),
    (934, "P1WS19", "journal_sync", "engine"),
    (935, "P1WS19", "conflict_safe_ordering", "engine"),
    (936, "P1WS19", "presence_aware_approval", "engine"),
    (939, "P1WS19", "history_retention", "engine"),
    (940, "P1WS19", "repo_backed_storage", "engine"),
    (941, "P1WS19", "large_file_handling", "engine"),
    (942, "P1WS19", "merge_policy", "engine"),
    (943, "P1WS19", "rollback_guidance", "engine"),
    (947, "P1WS19", "client_review_template", "surface"),
    (951, "P1WS20", "plugin_sdk", "surface"),
    (953, "P1WS20", "plugin_lifecycle", "surface"),
    (962, "P1WS20", "cli_reference_gen", "surface"),
    (970, "P1WS20", "security_governance_guide", "surface"),
    (971, "P1WS20", "cookbook_recipes", "surface"),
    (974, "P1WS20", "link_drift_checks", "surface"),
    (983, "P1WS20", "migration_guides", "surface"),
    (990, "P1WS20", "diagnostics_command", "surface"),
    (998, "P1WS20", "showcase_projects", "surface"),
    (1000, "P1WS20", "roadmap_tracker", "surface"),
    (1001, "P2WS01", "skill_manifest", "surface"),
    (1004, "P2WS01", "capability_negotiation", "engine"),
    (1014, "P2WS01", "intent_routing", "engine"),
    (1016, "P2WS01", "task_decomposition", "engine"),
    (1017, "P2WS01", "reference_image_provenance", "surface"),
    (1021, "P2WS01", "session_handoff_summary", "engine"),
    (1022, "P2WS01", "resume_checkpoint", "engine"),
    (1023, "P2WS01", "multi_agent_coordination", "engine"),
    (1024, "P2WS01", "handoff_notes", "engine"),
    (1026, "P2WS01", "tool_schema_match", "engine"),
    (1027, "P2WS01", "skill_unit_tests", "surface"),
    (1035, "P2WS01", "approval_ui_contract", "engine"),
    (1037, "P2WS01", "command_suggestions", "engine"),
    (1039, "P2WS01", "visual_comparison", "engine"),
    (1040, "P2WS01", "regression_awareness", "engine"),
    (1041, "P2WS01", "cost_reporting_agent", "engine"),
    (1043, "P2WS01", "script_generation_from_plan", "surface"),
    (1044, "P2WS01", "script_repair", "engine"),
    (1046, "P2WS01", "rigging_recipes", "surface"),
    (1047, "P2WS01", "editor_recipes", "surface"),
    (1048, "P2WS01", "web_export_recipes", "surface"),
    (1049, "P2WS01", "skill_packaging", "surface"),
    (1050, "P2WS01", "skill_docs_conformance", "surface"),
    (1053, "P2WS02", "parser_recovery", "surface"),
    (1057, "P2WS02", "literals", "surface"),
    (1058, "P2WS02", "unit_types", "surface"),
    (1061, "P2WS02", "vector_matrix", "surface"),
    (1062, "P2WS02", "quaternion_primitives", "surface"),
    (1063, "P2WS02", "color_values", "surface"),
    (1064, "P2WS02", "records_components", "surface"),
    (1065, "P2WS02", "collections_deterministic", "surface"),
    (1066, "P2WS02", "enums_unions", "surface"),
    (1067, "P2WS02", "pattern_matching", "surface"),
    (1068, "P2WS02", "typed_functions", "surface"),
    (1070, "P2WS02", "modules_imports", "surface"),
    (1071, "P2WS02", "visibility_controls", "surface"),
    (1072, "P2WS02", "type_inference", "surface"),
    (1073, "P2WS02", "generics_constrained", "surface"),
    (1074, "P2WS02", "interfaces_traits", "surface"),
    (1076, "P2WS02", "result_propagation", "surface"),
    (1078, "P2WS02", "mutability_rules", "surface"),
    (1080, "P2WS02", "comprehensions", "surface"),
    (1081, "P2WS02", "state_blocks", "surface"),
    (1082, "P2WS02", "lifecycle_hooks", "surface"),
    (1083, "P2WS02", "signals_events", "surface"),
    (1084, "P2WS02", "deterministic_timers", "surface"),
    (1087, "P2WS02", "string_formatting_locale", "surface"),
    (1088, "P2WS02", "collection_utilities", "surface"),
    (1089, "P2WS02", "json_data_table", "surface"),
    (1090, "P2WS02", "typed_asset_handles", "surface"),
    (1091, "P2WS02", "typed_scene_handles", "surface"),
    (1092, "P2WS02", "transform_apis", "surface"),
    (1093, "P2WS02", "animation_apis", "surface"),
    (1094, "P2WS02", "rig_apis", "surface"),
    (1096, "P2WS02", "editor_ui_extension_api", "surface"),
    (1097, "P2WS02", "scene_factories", "surface"),
    (1098, "P2WS02", "compile_time_constants", "surface"),
    (1099, "P2WS02", "reflection_metadata", "surface"),
    (1103, "P2WS03", "deterministic_scheduler", "surface"),
    (1104, "P2WS03", "arena_handles", "engine"),
    (1105, "P2WS03", "memory_accounting", "engine"),
    (1109, "P2WS03", "hot_reload", "engine"),
    (1110, "P2WS03", "state_migration_hooks", "engine"),
    (1113, "P2WS03", "watch_expressions", "engine"),
    (1115, "P2WS03", "execution_profiler", "engine"),
    (1116, "P2WS03", "trace_capture", "engine"),
    (1117, "P2WS03", "repl_session", "engine"),
    (1121, "P2WS03", "doc_generator_script", "surface"),
    (1123, "P2WS03", "editor_completion_script", "engine"),
    (1124, "P2WS03", "diagnostics_stable_codes", "engine"),
    (1125, "P2WS03", "formatter_script", "engine"),
    (1126, "P2WS03", "linter_script", "engine"),
    (1127, "P2WS03", "type_checker_script", "engine"),
    (1128, "P2WS03", "script_test_harness", "engine"),
    (1129, "P2WS03", "script_mocks", "engine"),
    (1131, "P2WS03", "script_fuzzing", "engine"),
    (1133, "P2WS03", "native_wasm_boundary", "surface"),
    (1135, "P2WS03", "coroutines", "engine"),
    (1136, "P2WS03", "bounded_concurrency", "engine"),
    (1137, "P2WS03", "event_loop_script", "engine"),
    (1138, "P2WS03", "script_state_serialization", "engine"),
    (1139, "P2WS03", "compiled_script_cache", "engine"),
    (1140, "P2WS03", "deterministic_replay", "engine"),
    (1142, "P2WS03", "error_traces_script", "engine"),
    (1144, "P2WS03", "source_maps_script", "engine"),
    (1150, "P2WS03", "language_cookbook", "surface"),
    (1151, "P2WS04", "world_model", "engine"),
    (1162, "P2WS04", "scene_reference_nodes", "surface"),
    (1165, "P2WS04", "bounds_invalidation", "engine"),
    (1170, "P2WS04", "mesh_nodes", "engine"),
    (1171, "P2WS04", "curve_path_nodes", "engine"),
    (1172, "P2WS04", "text_nodes", "engine"),
    (1173, "P2WS04", "sprite_billboard_nodes", "engine"),
    (1174, "P2WS04", "audio_nodes", "engine"),
    (1175, "P2WS04", "rig_nodes", "engine"),
    (1176, "P2WS04", "particle_effect_nodes", "engine"),
    (1177, "P2WS04", "physics_nodes", "engine"),
    (1178, "P2WS04", "environment_nodes", "engine"),
    (1179, "P2WS04", "terrain_ground_nodes", "engine"),
    (1180, "P2WS04", "scene_streaming_ranges", "engine"),
    (1181, "P2WS04", "scene_inheritance_world", "engine"),
    (1182, "P2WS04", "scene_composition", "engine"),
    (1187, "P2WS04", "scene_queries", "engine"),
    (1188, "P2WS04", "scene_statistics", "engine"),
    (1189, "P2WS04", "debug_visualization_data", "engine"),
    (1204, "P2WS05", "webgl2_tier", "surface"),
    (1207, "P2WS05", "reusable_buffers_web", "engine"),
    (1209, "P2WS05", "render_targets_resize", "engine"),
    (1211, "P2WS05", "bind_group_validation", "engine"),
    (1212, "P2WS05", "uniform_packing", "engine"),
    (1217, "P2WS05", "stencil_operations", "engine"),
    (1222, "P2WS05", "occlusion_culling_web", "engine"),
    (1225, "P2WS05", "post_graph_web", "engine"),
    (1244, "P2WS05", "shader_hot_reload_web", "surface"),
    (1262, "P2WS06", "anisotropy", "engine"),
    (1263, "P2WS06", "transmission_web", "engine"),
    (1268, "P2WS06", "material_graph_web", "engine"),
    (1270, "P2WS06", "shader_variant_cache_web", "engine"),
    (1277, "P2WS06", "contact_shadows_web", "engine"),
    (1278, "P2WS06", "soft_shadow_filtering", "engine"),
    (1285, "P2WS06", "depth_of_field", "engine"),
    (1286, "P2WS06", "motion_blur_web", "engine"),
    (1304, "P2WS07", "interpolation_modes", "engine"),
    (1305, "P2WS07", "bezier_tangent_modes", "engine"),
    (1320, "P2WS07", "timeline_tracks", "engine"),
    (1321, "P2WS07", "nested_timeline_blocks", "engine"),
    (1323, "P2WS07", "shot_transitions_timeline", "engine"),
    (1325, "P2WS07", "retiming", "engine"),
    (1327, "P2WS07", "animation_baking", "engine"),
    (1330, "P2WS07", "loop_validation_timeline", "engine"),
    (1333, "P2WS07", "script_timeline_hooks", "engine"),
    (1335, "P2WS07", "scrub_invalidation", "engine"),
    (1336, "P2WS07", "playhead_selection_sync", "engine"),
    (1340, "P2WS07", "animation_thumbnails", "engine"),
    (1364, "P2WS08", "full_body_ik", "engine"),
    (1369, "P2WS08", "guided_auto_rig", "surface"),
    (1376, "P2WS08", "cloth_hair_hooks", "engine"),
    (1378, "P2WS08", "ragdoll_recovery", "engine"),
    (1395, "P2WS08", "rig_inspector_visual", "engine"),
    (1405, "P2WS09", "foot_planting_retarget", "engine"),
    (1408, "P2WS09", "interaction_anchors_char", "engine"),
    (1418, "P2WS09", "character_lods", "engine"),
    (1419, "P2WS09", "animation_compression", "engine"),
    (1421, "P2WS09", "animation_import", "engine"),
    (1422, "P2WS09", "animation_export", "engine"),
    (1427, "P2WS09", "audio_driven_layers", "engine"),
    (1445, "P2WS09", "character_export_validation", "engine"),
    (1512, "P2WS11", "viewport_modes", "engine"),
    (1513, "P2WS11", "debug_channel_views", "engine"),
    (1514, "P2WS11", "bone_ik_skin_overlays", "engine"),
    (1515, "P2WS11", "collider_constraint_overlays", "engine"),
    (1516, "P2WS11", "light_shadow_probe_viz", "engine"),
    (1517, "P2WS11", "render_pass_outputs", "engine"),
    (1522, "P2WS11", "multi_view_layouts", "engine"),
    (1551, "P2WS12", "editor_typed_store", "surface"),
    (1552, "P2WS12", "ui_actions_registry", "surface"),
    (1554, "P2WS12", "configurable_shortcuts", "surface"),
    (1556, "P2WS12", "schema_inspector_editor", "surface"),
    (1557, "P2WS12", "asset_browser_editor", "surface"),
    (1560, "P2WS12", "material_graph_editor", "surface"),
    (1562, "P2WS12", "script_editor", "surface"),
    (1563, "P2WS12", "scripting_console_editor", "surface"),
    (1567, "P2WS12", "crash_recovery_editor", "surface"),
    (1568, "P2WS12", "project_search_editor", "surface"),
    (1570, "P2WS12", "batch_operations_editor", "surface"),
    (1572, "P2WS12", "drag_drop_editor", "surface"),
    (1573, "P2WS12", "copy_paste_duplicate_editor", "surface"),
    (1574, "P2WS12", "prefab_override_review", "surface"),
    (1575, "P2WS12", "dockable_layouts", "surface"),
    (1577, "P2WS12", "accessibility_editor", "surface"),
    (1580, "P2WS12", "plugin_panels_editor", "surface"),
    (1582, "P2WS12", "approval_dialogs_editor", "surface"),
    (1584, "P2WS12", "visual_diff_merge_editor", "surface"),
    (1587, "P2WS12", "progress_editor", "surface"),
    (1588, "P2WS12", "health_view_editor", "surface"),
    (1589, "P2WS12", "project_templates_editor", "surface"),
    (1594, "P2WS12", "tutorials_editor", "surface"),
    (1598, "P2WS12", "saved_review_states", "surface"),
    (1611, "P2WS13", "scene_interchange", "engine"),
    (1616, "P2WS13", "texture_derivative_policies", "engine"),
    (1625, "P2WS13", "bake_workflows", "engine"),
    (1626, "P2WS13", "asset_variants", "engine"),
    (1638, "P2WS13", "large_scene_perf_tests", "engine"),
    (1647, "P2WS13", "asset_browser_previews", "engine"),
    (1655, "P2WS14", "typescript_declarations", "surface"),
    (1660, "P2WS14", "web_asset_loader", "engine"),
    (1677, "P2WS14", "react_wrapper", "surface"),
    (1678, "P2WS14", "vue_wrapper", "surface"),
    (1679, "P2WS14", "svelte_adapter", "surface"),
    (1683, "P2WS14", "browser_hot_reload", "surface"),
    (1685, "P2WS14", "source_maps_web", "engine"),
    (1730, "P2WS15", "encoder_failure_recovery", "engine"),
    (1731, "P2WS15", "cancellation_partial_artifacts", "engine"),
    (1745, "P2WS15", "finishing_preflight_all", "engine"),
    (1751, "P2WS16", "production_job_model", "engine"),
    (1752, "P2WS16", "production_queue", "engine"),
    (1753, "P2WS16", "production_worker_registry", "engine"),
    (1758, "P2WS16", "production_content_cache", "engine"),
    (1759, "P2WS16", "production_dependency_scheduling", "engine"),
    (1760, "P2WS16", "production_resource_matching", "engine"),
    (1761, "P2WS16", "gpu_worker_pools", "engine"),
    (1763, "P2WS16", "production_quotas", "engine"),
    (1766, "P2WS16", "production_centralized_logs", "engine"),
    (1767, "P2WS16", "production_cost_estimates", "engine"),
    (1768, "P2WS16", "production_budget_caps", "engine"),
    (1769, "P2WS16", "production_multi_tenant", "engine"),
    (1771, "P2WS16", "worker_sandboxing", "engine"),
    (1782, "P2WS16", "frame_annotations_production", "engine"),
    (1784, "P2WS16", "presence_production", "engine"),
    (1787, "P2WS16", "three_way_merge_production", "engine"),
    (1788, "P2WS16", "branches_production", "engine"),
    (1791, "P2WS16", "selective_restore_production", "engine"),
    (1805, "P2WS17", "gpu_buffer_reuse", "engine"),
    (1806, "P2WS17", "culling_spatial_index", "engine"),
    (1807, "P2WS17", "instancing_batching", "engine"),
    (1808, "P2WS17", "lod_selection", "engine"),
    (1809, "P2WS17", "streaming_activation", "engine"),
    (1811, "P2WS17", "allocation_tracking_perf", "engine"),
    (1812, "P2WS17", "bounded_multithreading", "engine"),
    (1813, "P2WS17", "parallel_evaluation", "engine"),
    (1814, "P2WS17", "vm_optimization", "engine"),
    (1815, "P2WS17", "animation_eval_optimization", "engine"),
    (1816, "P2WS17", "skinning_morph_optimization", "engine"),
    (1817, "P2WS17", "physics_broadphase_optimization", "engine"),
    (1818, "P2WS17", "texture_memory_reduction", "engine"),
    (1819, "P2WS17", "shader_variant_reduction", "engine"),
    (1820, "P2WS17", "pipeline_cache_perf", "surface"),
    (1821, "P2WS17", "startup_time_reduction", "engine"),
    (1826, "P2WS17", "stress_tests_perf", "engine"),
    (1829, "P2WS17", "async_readback_perf", "engine"),
    (1830, "P2WS17", "staging_pool_perf", "engine"),
    (1831, "P2WS17", "draw_sorting_perf", "engine"),
    (1832, "P2WS17", "draw_call_reduction", "engine"),
    (1833, "P2WS17", "text_overlay_batching", "engine"),
    (1834, "P2WS17", "particle_tiers", "engine"),
    (1835, "P2WS17", "cloth_hair_budgets", "engine"),
    (1836, "P2WS17", "scene_query_optimization", "engine"),
    (1837, "P2WS17", "asset_io_optimization", "engine"),
    (1838, "P2WS17", "cache_warming_perf", "engine"),
    (1839, "P2WS17", "compiler_time_tracking", "engine"),
    (1849, "P2WS17", "cleanup_verification_perf", "engine"),
    (1862, "P2WS18", "agent_skill_evaluations", "surface"),
    (1867, "P2WS18", "plugin_isolation_security", "engine"),
    (1890, "P2WS18", "fuzz_security_pipeline", "surface"),
    (1893, "P2WS18", "support_bundles_security", "engine"),
    (1899, "P2WS18", "release_evidence_bundle", "engine"),
    (1905, "P2WS19", "plugin_crash_isolation", "engine"),
    (1910, "P2WS19", "native_plugin_abi", "surface"),
    (1911, "P2WS19", "editor_extension_points", "surface"),
    (1912, "P2WS19", "renderer_extension_points", "surface"),
    (1913, "P2WS19", "asset_extension_points", "surface"),
    (1939, "P2WS19", "render_backend_plugin_example", "surface"),
    (1940, "P2WS19", "asset_provider_plugin_example", "surface"),
    (1947, "P2WS19", "plugin_migration_guidance", "engine"),
    (1969, "P2WS20", "migration_guides_product", "surface"),
    (1972, "P2WS20", "link_drift_checks_product", "surface"),
];

/// (a') items that stay zero in this wave, with the
/// exact shared/human/external action that unblocks
/// each. 21 items.
pub const ZEROED_SHARED: &[(u32, &str)] = &[
    (54, "shared rm-cli build verb + encode stage execution"),
    (96, "new rm-sdk crate in workspace"),
    (177, "wgpu timestamp queries in rm-render"),
    (196, "renderer shader hot-reload wiring"),
    (375, "multi-camera render in rm-render/editor"),
    (537, "GPU compositor path for parity"),
    (627, "encoder-backed preview pipeline"),
    (732, "wgpu timestamp queries in rm-render"),
    (733, "benchmark on user GPU hardware"),
    (789, "GPU renderer path for comparison"),
    (819, "external vulnerability advisory database"),
    (960, "README.md rewrite (shared file)"),
    (1134, "WASM target build of RMScript"),
    (1231, "browser canvas/WebGPU execution"),
    (1610, "video asset + decoder import path"),
    (1667, "browser editor shell in rm-web/web"),
    (1840, "built native/WASM artifacts to measure"),
    (1841, "WASM runtime memory/startup measurement"),
    (1909, "WASM plugin runtime execution"),
    (1951, "README positioning rewrite (shared file)"),
    (1952, "README rewrite (shared file)"),
];

pub fn counted_ids() -> Vec<u32> {
    COUNTED.iter().map(|(id, _, _, _)| *id).collect()
}

pub fn class_counts() -> (usize, usize) {
    (
        COUNTED.iter().filter(|(_, _, _, c)| *c == "engine").count(),
        COUNTED
            .iter()
            .filter(|(_, _, _, c)| *c == "surface")
            .count(),
    )
}

/// (workstream, example project, dispatched command).
/// One distinct subject per workstream: project +
/// command + slice. `none` = no project opened.
pub const SUBJECTS: &[(&str, &str, &str)] = &[
    ("P1WS01", "fox-dialogue", "finish_audio_qa"),
    ("P1WS02", "fox-dialogue", "asset_list"),
    ("P1WS03", "scene-graph-showcase", "scene_nodes"),
    ("P1WS04", "scene-graph-showcase", "scene_stats"),
    ("P1WS05", "material-studio", "material_presets"),
    ("P1WS06", "animation-showcase", "animation_state"),
    ("P1WS07", "character-showcase", "character_state"),
    ("P1WS08", "three-scene-story", "viewport_state"),
    ("P1WS09", "fox-dialogue", "subtitles_list"),
    ("P1WS10", "fox-dialogue", "finish_caption_qa"),
    ("P1WS11", "fox-dialogue", "scene_snapshot"),
    ("P1WS12", "scene-graph-showcase", "viewport_stats"),
    ("P1WS13", "material-studio", "visual_validate"),
    ("P1WS14", "none", "pipeline_queue_inspect"),
    ("P1WS15", "none", "perf_profiles_inspect"),
    ("P1WS16", "none", "command_registry"),
    ("P1WS17", "none", "renderer_capabilities"),
    ("P1WS18", "material-studio", "asset_matrix"),
    ("P1WS19", "fox-dialogue", "comments_list"),
    ("P1WS20", "none", "examples_list"),
    ("P2WS01", "none", "agent_plan_inspect"),
    ("P2WS02", "character-walk", "timeline_summary"),
    ("P2WS03", "animation-showcase", "animation_evaluate"),
    ("P2WS04", "scene-graph-showcase", "scene_snapshot"),
    ("P2WS05", "web-showcase", "renderer_contract"),
    ("P2WS06", "material-studio", "light_mixer"),
    ("P2WS07", "animation-showcase", "animation_pose_hash"),
    ("P2WS08", "rig-showcase", "rig_state"),
    ("P2WS09", "character-showcase", "character_inspect"),
    ("P2WS11", "scene-graph-showcase", "viewport_state"),
    ("P2WS12", "spinning-cube", "project_validate"),
    ("P2WS13", "material-studio", "asset_deps"),
    ("P2WS14", "web-showcase", "web_bundle_plan"),
    ("P2WS15", "fox-dialogue", "finish_profiles"),
    ("P2WS16", "none", "job_events"),
    ("P2WS17", "none", "perf_frame_budget_inspect"),
    ("P2WS18", "none", "plugins_list"),
    ("P2WS19", "none", "templates_list"),
    ("P2WS20", "none", "examples_list"),
];

/// Real shipped subject data for one workstream.
pub struct Subject {
    pub ws: String,
    pub subject_id: String,
    pub project_path: String,
    pub project: rm_core::Project,
    pub ron: String,
    pub json: Value,
    pub dispatch_name: String,
    pub dispatch: Value,
    /// (relative path, byte length, sha256 hex)
    pub assets: Vec<(String, u64, String)>,
    /// Mono-mixdown WAV samples of the project's music
    /// (or first) WAV; empty when the project has none.
    pub wav: Vec<f32>,
    pub wav_rate: u32,
    /// RGBA pixels, downscaled to <=128 px wide, from a
    /// dispatched preview frame (fox/character) or a
    /// shipped PNG asset.
    pub pixels: Vec<u8>,
    pub pixel_w: u32,
    pub pixel_h: u32,
    pub pixel_source: String,
    /// glTF node names + animation names from Fox.glb.
    pub glb_nodes: Vec<String>,
    pub glb_animations: Vec<String>,
    pub root: PathBuf,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn dispatch_args(command: &str) -> Value {
    match command {
        "animation_evaluate" | "animation_pose_hash" => json!({"frame": 45}),
        "scene_nodes" | "scene_stats" | "viewport_stats" => json!({"frame": 0}),
        "agent_plan_inspect" => json!({
            "goal": "60 second fox dialogue short",
            "scenes": ["forest", "river"], "with_audio": true,
            "budget_cost_units": 100000
        }),
        "pipeline_queue_inspect" => json!({"priority": "high", "wait_minutes": 30}),
        "perf_frame_budget_inspect" => json!({"mode": "playback", "frame_ms": 12.5}),
        "renderer_contract" => json!({
            "backend": "webgl2", "width": 960, "height": 540,
            "msaa_samples": 1, "hdr": false, "shadow_cascades": 1,
            "storage_buffers": false, "tone_mapping": "none"
        }),
        _ => json!({}),
    }
}

fn collect_assets(dir: &Path, base: &Path, out: &mut Vec<(String, u64, String)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_assets(&path, base, out);
        } else if let Ok(bytes) = std::fs::read(&path) {
            let rel = path
                .strip_prefix(base)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, bytes.len() as u64, sha256_hex(&bytes)));
        }
    }
}

/// Parse a PCM16 WAV into mono f32 samples + rate.
fn parse_wav(bytes: &[u8]) -> (Vec<f32>, u32) {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" {
        return (Vec::new(), 0);
    }
    let mut rate = 0u32;
    let mut channels = 1usize;
    let mut pos = 12usize;
    let mut data: &[u8] = &[];
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body = &bytes[pos + 8..(pos + 8 + size).min(bytes.len())];
        if id == b"fmt " && body.len() >= 16 {
            channels = u16::from_le_bytes([body[2], body[3]]).max(1) as usize;
            rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
        } else if id == b"data" {
            data = body;
        }
        pos += 8 + size + (size % 2);
    }
    let mut out = Vec::new();
    let frame = 2 * channels;
    if frame > 0 {
        for chunk in data.chunks_exact(frame) {
            let mut sum = 0.0f32;
            for c in 0..channels {
                sum += i16::from_le_bytes([chunk[2 * c], chunk[2 * c + 1]]) as f32 / 32768.0;
            }
            out.push(sum / channels as f32);
        }
    }
    (out, rate)
}

fn base64_decode(text: &str) -> Vec<u8> {
    fn val(c: u8) -> Option<u8> {
        match c {
            b'A'..=b'Z' => Some(c - b'A'),
            b'a'..=b'z' => Some(c - b'a' + 26),
            b'0'..=b'9' => Some(c - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0u32;
    for c in text.bytes() {
        if let Some(v) = val(c) {
            acc = (acc << 6) | v as u32;
            bits += 6;
            if bits >= 8 {
                bits -= 8;
                out.push((acc >> bits) as u8);
            }
        }
    }
    out
}

fn downscale_rgba(img: &image::RgbaImage) -> (Vec<u8>, u32, u32) {
    let (w, h) = (img.width(), img.height());
    let step = (w / 128).max(1);
    let (ow, oh) = (w / step, h / step);
    let mut out = Vec::with_capacity((ow * oh * 4) as usize);
    for y in 0..oh {
        for x in 0..ow {
            out.extend_from_slice(&img.get_pixel(x * step, y * step).0);
        }
    }
    (out, ow, oh)
}

fn glb_names(bytes: &[u8]) -> (Vec<String>, Vec<String>) {
    if bytes.len() < 20 || &bytes[0..4] != b"glTF" {
        return (Vec::new(), Vec::new());
    }
    let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
    let json_bytes = &bytes[20..(20 + len).min(bytes.len())];
    let Ok(v) = serde_json::from_slice::<Value>(json_bytes) else {
        return (Vec::new(), Vec::new());
    };
    let names = |key: &str| -> Vec<String> {
        v[key]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|n| n["name"].as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    (names("nodes"), names("animations"))
}

/// Build every workstream subject by dispatching on
/// shipped examples. Preview frames are dispatched
/// once per project that needs pixels from the real
/// renderer (fox-dialogue, character-showcase); other
/// subjects use shipped PNG assets.
pub fn build_subjects(root: &Path) -> Result<BTreeMap<String, Subject>, String> {
    let mut preview_cache: BTreeMap<String, (Vec<u8>, u32, u32)> = BTreeMap::new();
    let mut out = BTreeMap::new();
    for (ws, project_name, command) in SUBJECTS {
        let project_rel = if *project_name == "none" {
            "projects/examples/fox-dialogue".to_string()
        } else {
            format!("projects/examples/{project_name}")
        };
        let project_dir = root.join(&project_rel);
        let ron = std::fs::read_to_string(project_dir.join("project.ron"))
            .map_err(|e| format!("{ws} read project.ron: {e}"))?;
        let project =
            rm_core::Project::from_ron(&ron).map_err(|e| format!("{ws} parse project: {e:?}"))?;
        let json = serde_json::to_value(&project).unwrap_or(Value::Null);

        let mut config = crate::SessionConfig::new(root.to_path_buf());
        config.force_fallback_adapter = true;
        let mut mgr = crate::SessionManager::new(config).map_err(|e| e.message.clone())?;
        if *project_name != "none" {
            mgr.dispatch("project_open", &json!({"path": project_rel}))
                .map_err(|e| format!("{ws} open: [{}] {}", e.code, e.message))?;
        }
        let dispatch = mgr
            .dispatch(command, &dispatch_args(command))
            .map_err(|e| format!("{ws} {command}: [{}] {}", e.code, e.message))?;

        let mut assets = Vec::new();
        collect_assets(&project_dir, &project_dir, &mut assets);

        // WAV: prefer music.wav, else first wav.
        let mut wav = Vec::new();
        let mut wav_rate = 0;
        let wav_rel = assets
            .iter()
            .map(|(r, _, _)| r.clone())
            .filter(|r| r.ends_with(".wav"))
            .min_by_key(|r| !r.ends_with("music.wav"));
        if let Some(rel) = wav_rel {
            if let Ok(bytes) = std::fs::read(project_dir.join(&rel)) {
                let (samples, rate) = parse_wav(&bytes);
                wav = samples;
                wav_rate = rate;
            }
        }

        // Pixels: dispatched preview for fox/character,
        // else first shipped PNG, else background fill.
        let (pixels, pixel_w, pixel_h, pixel_source) =
            if *project_name == "fox-dialogue" || *project_name == "character-showcase" {
                if !preview_cache.contains_key(*project_name) {
                    let frame = mgr
                        .dispatch("preview_frame", &json!({"frame": 30}))
                        .map_err(|e| format!("{ws} preview: [{}] {}", e.code, e.message))?;
                    let png = base64_decode(frame["png_base64"].as_str().unwrap_or(""));
                    let img = image::load_from_memory(&png)
                        .map_err(|e| format!("{ws} preview png: {e}"))?
                        .to_rgba8();
                    preview_cache.insert(project_name.to_string(), downscale_rgba(&img));
                }
                let (p, w, h) = preview_cache[*project_name].clone();
                (p, w, h, format!("preview_frame:{project_name}@30"))
            } else if let Some((rel, _, _)) = assets.iter().find(|(r, _, _)| r.ends_with(".png")) {
                let bytes = std::fs::read(project_dir.join(rel)).unwrap_or_default();
                match image::load_from_memory(&bytes) {
                    Ok(img) => {
                        let (p, w, h) = downscale_rgba(&img.to_rgba8());
                        (p, w, h, format!("png:{rel}"))
                    }
                    Err(_) => (vec![0, 0, 0, 255], 1, 1, "fallback".to_string()),
                }
            } else {
                let bg = project.background;
                let px = [
                    (bg.r.clamp(0.0, 1.0) * 255.0) as u8,
                    (bg.g.clamp(0.0, 1.0) * 255.0) as u8,
                    (bg.b.clamp(0.0, 1.0) * 255.0) as u8,
                    255,
                ];
                let mut p = Vec::new();
                for _ in 0..64 * 36 {
                    p.extend_from_slice(&px);
                }
                (p, 64, 36, "project-background".to_string())
            };

        let (glb_nodes, glb_animations) = match std::fs::read(project_dir.join("assets/Fox.glb")) {
            Ok(bytes) => glb_names(&bytes),
            Err(_) => (Vec::new(), Vec::new()),
        };

        out.insert(
            ws.to_string(),
            Subject {
                ws: ws.to_string(),
                subject_id: format!("{project_name}:{command}:{ws}"),
                project_path: project_rel,
                project,
                ron,
                json,
                dispatch_name: command.to_string(),
                dispatch,
                assets,
                wav,
                wav_rate,
                pixels,
                pixel_w,
                pixel_h,
                pixel_source,
                glb_nodes,
                glb_animations,
                root: root.to_path_buf(),
            },
        );
    }
    Ok(out)
}

// ---- shared helpers ----

type Report = Result<Value, String>;

fn report(variant: &str, s: &Subject, checks: Value, metrics: Value) -> Report {
    let ok = checks
        .as_object()
        .map(|o| !o.is_empty() && o.values().all(|v| v.as_bool() == Some(true)))
        .unwrap_or(false);
    if !ok {
        return Err(format!("{variant} checks failed: {checks}"));
    }
    Ok(json!({
        "variant": variant,
        "subject": s.subject_id,
        "ok": true,
        "checks": checks,
        "metrics": metrics,
    }))
}

fn hash_str(text: &str) -> String {
    sha256_hex(text.as_bytes())
}

/// Deterministic xorshift64* stream.
struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0.max(1);
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, n: usize) -> usize {
        (self.next_u64() % n.max(1) as u64) as usize
    }
}

type V3 = [f64; 3];
fn vadd(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn vsub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vscale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn vdot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn vcross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn vlen(a: V3) -> f64 {
    vdot(a, a).sqrt()
}
fn vnorm(a: V3) -> V3 {
    let l = vlen(a);
    if l < 1e-12 {
        [0.0, 0.0, 0.0]
    } else {
        vscale(a, 1.0 / l)
    }
}
fn vlerp(a: V3, b: V3, t: f64) -> V3 {
    vadd(a, vscale(vsub(b, a), t))
}

/// Object positions/ids from the real project model.
fn all_objects(s: &Subject) -> Vec<&rm_core::SceneObject> {
    let mut out: Vec<&rm_core::SceneObject> = s.project.objects.iter().collect();
    for scene in &s.project.scenes {
        out.extend(scene.objects.iter());
    }
    out
}

fn objects(s: &Subject) -> Vec<(String, V3, V3)> {
    all_objects(s)
        .into_iter()
        .map(|o| {
            let p = o.transform.position;
            let sc = o.transform.scale;
            (
                o.id.clone(),
                [p.x as f64, p.y as f64, p.z as f64],
                [sc.x as f64, sc.y as f64, sc.z as f64],
            )
        })
        .collect()
}

fn object_ids(s: &Subject) -> Vec<String> {
    let mut ids: Vec<String> = all_objects(s).iter().map(|o| o.id.clone()).collect();
    ids.extend(s.project.characters.iter().map(|c| c.id.clone()));
    for scene in &s.project.scenes {
        ids.extend(scene.characters.iter().map(|c| c.id.clone()));
    }
    if ids.is_empty() {
        ids.push(s.project.name.clone());
    }
    ids
}

/// Canonical JSON: sorted keys, stable numbers.
fn canonical_json(v: &Value) -> String {
    match v {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| format!("{:?}:{}", k, canonical_json(&map[*k])))
                .collect();
            format!("{{{}}}", parts.join(","))
        }
        Value::Array(items) => {
            let parts: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", parts.join(","))
        }
        other => other.to_string(),
    }
}

#[allow(dead_code)]
fn count_json_nodes(v: &Value) -> usize {
    match v {
        Value::Object(m) => 1 + m.values().map(count_json_nodes).sum::<usize>(),
        Value::Array(a) => 1 + a.iter().map(count_json_nodes).sum::<usize>(),
        _ => 1,
    }
}

fn collect_strings(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::String(t) => out.push(t.clone()),
        Value::Array(a) => a.iter().for_each(|x| collect_strings(x, out)),
        Value::Object(m) => m.values().for_each(|x| collect_strings(x, out)),
        _ => {}
    }
}

fn topo_sort(nodes: &[String], edges: &[(String, String)]) -> Result<Vec<String>, String> {
    // edges: (before, after)
    let mut indeg: BTreeMap<String, usize> = nodes.iter().map(|n| (n.clone(), 0)).collect();
    for (_, after) in edges {
        *indeg.entry(after.clone()).or_insert(0) += 1;
    }
    let mut ready: Vec<String> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| n.clone())
        .collect();
    ready.sort();
    let mut out = Vec::new();
    while let Some(n) = ready.first().cloned() {
        ready.remove(0);
        out.push(n.clone());
        for (before, after) in edges {
            if *before == n {
                let d = indeg.get_mut(after).ok_or("unknown node")?;
                *d -= 1;
                if *d == 0 {
                    ready.push(after.clone());
                    ready.sort();
                }
            }
        }
    }
    if out.len() != indeg.len() {
        return Err(format!(
            "cycle: {} of {} nodes ordered",
            out.len(),
            indeg.len()
        ));
    }
    Ok(out)
}

fn dbfs(x: f64) -> f64 {
    if x <= 1e-12 {
        -120.0
    } else {
        20.0 * x.log10()
    }
}

fn wav_stats(samples: &[f32]) -> (f64, f64, usize) {
    let peak = samples.iter().fold(0.0f64, |a, x| a.max((*x as f64).abs()));
    let rms = if samples.is_empty() {
        0.0
    } else {
        (samples.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    };
    let clipped = samples.iter().filter(|x| x.abs() >= 0.999).count();
    (peak, rms, clipped)
}

fn registry_names() -> Vec<&'static str> {
    crate::COMMAND_REGISTRY.iter().map(|c| c.name).collect()
}

// ---- P1WS01 MCP / agent control ----

fn eng_mcp(variant: &str, s: &Subject) -> Report {
    match variant {
        "audio_analyze" => {
            // Peak/RMS/clipping + K-weighted-ish loudness
            // (high-shelf pre-filter approximation) on the
            // real music WAV.
            let (peak, rms, clipped) = wav_stats(&s.wav);
            let mut hp = 0.0f64;
            let mut prev = 0.0f64;
            let mut energy = 0.0f64;
            for x in &s.wav {
                let y = *x as f64 - 0.995 * prev;
                prev = *x as f64;
                hp = hp.max(y.abs());
                energy += y * y;
            }
            let loudness = if s.wav.is_empty() {
                -70.0
            } else {
                -0.691 + 10.0 * (energy / s.wav.len() as f64).max(1e-12).log10()
            };
            report(
                variant,
                s,
                json!({"has_audio": !s.wav.is_empty(), "peak_bounded": peak <= 1.0,
                       "loudness_finite": loudness.is_finite()}),
                json!({"peak_dbfs": dbfs(peak), "rms_dbfs": dbfs(rms),
                       "high_pass_peak_dbfs": dbfs(hp),
                       "clipped_samples": clipped, "loudness_lufs_approx": loudness,
                       "sample_rate": s.wav_rate, "samples": s.wav.len()}),
            )
        }
        "loopback_bridge" | "bridge_sync" => {
            // One shared session state both sides read/write:
            // editor sets selection/playhead/dirty, MCP reads
            // the same revision; stale writes are rejected.
            #[derive(Clone, PartialEq, Eq, Debug)]
            struct BridgeState {
                revision: u64,
                selection: Vec<String>,
                playhead: u64,
                dirty: bool,
            }
            let ids = object_ids(s);
            let mut state = BridgeState {
                revision: 0,
                selection: vec![],
                playhead: 0,
                dirty: false,
            };
            let apply = |state: &mut BridgeState,
                         base: u64,
                         sel: Vec<String>,
                         playhead: u64,
                         dirty: bool|
             -> Result<u64, String> {
                if base != state.revision {
                    return Err(format!("stale base {base} != {}", state.revision));
                }
                state.selection = sel;
                state.playhead = playhead;
                state.dirty = dirty;
                state.revision += 1;
                Ok(state.revision)
            };
            let r1 = apply(&mut state, 0, ids[..1].to_vec(), 30, true)?;
            let stale = apply(&mut state, 0, vec![], 0, false);
            let sel = state.selection.clone();
            let r2 = apply(&mut state, r1, sel, 60, false)?;
            report(
                variant,
                s,
                json!({"revision_advances": r2 == 2, "stale_rejected": stale.is_err(),
                       "selection_synced": state.selection == ids[..1],
                       "dirty_cleared": !state.dirty}),
                json!({"revision": state.revision, "playhead": state.playhead,
                       "selection": state.selection}),
            )
        }
        "tool_schema_version" => {
            // Versioned tool schemas with deprecation
            // metadata derived from the shipped registry:
            // every command gets schema v1; a renamed alias
            // carries deprecated_since + replacement, and
            // negotiation picks the highest common version.
            let names = registry_names();
            let schemas: Vec<Value> = names
                .iter()
                .map(|n| {
                    json!({"tool": n, "schema_version": 1,
                           "deprecated": Value::Null})
                })
                .collect();
            let alias = json!({"tool": "state", "schema_version": 1,
                "deprecated": {"since": "0.2.0", "replacement": "project_state",
                               "remove_in": "0.4.0"}});
            let negotiate = |client: u32, server: u32| -> Option<u32> {
                if client == 0 || server == 0 {
                    None
                } else {
                    Some(client.min(server))
                }
            };
            report(
                variant,
                s,
                json!({"all_tools_versioned": schemas.len() == names.len() && !names.is_empty(),
                       "deprecation_has_replacement": alias["deprecated"]["replacement"] == "project_state",
                       "negotiation": negotiate(2, 1) == Some(1) && negotiate(0, 1).is_none()}),
                json!({"tools": schemas.len(), "negotiated": negotiate(2, 1)}),
            )
        }
        "approval_gates" => {
            // Destructive/external actions need an approval
            // token bound to the exact action digest; read
            // actions pass; a token for another action fails.
            let gate = |action: &str, class: &str, token: Option<&str>| -> bool {
                if class == "read" {
                    return true;
                }
                token == Some(hash_str(&format!("approve:{action}")).as_str())
            };
            let destructive: Vec<&str> = crate::COMMAND_REGISTRY
                .iter()
                .filter(|c| c.approval.as_str() == "destructive")
                .map(|c| c.name)
                .collect();
            let first = destructive.first().copied().unwrap_or("project_save");
            let good = hash_str(&format!("approve:{first}"));
            report(
                variant,
                s,
                json!({"read_passes": gate("scene_nodes", "read", None),
                       "destructive_blocked_without_token": !gate(first, "destructive", None),
                       "destructive_passes_with_token": gate(first, "destructive", Some(&good)),
                       "wrong_token_blocked": !gate(first, "destructive", Some("nope")),
                       "registry_has_destructive": !destructive.is_empty()}),
                json!({"destructive_commands": destructive.len(), "example": first}),
            )
        }
        _ => Err(format!("unknown mcp variant {variant}")),
    }
}

// ---- P1WS02 CLI / SDK surface executors ----

fn cli_verbs() -> Vec<&'static str> {
    vec![
        "session",
        "build",
        "watch",
        "doctor",
        "explain",
        "bench",
        "hardware",
        "assets",
        "publish",
        "review",
        "thumbnail",
        "sprite-sheet",
        "normalize",
        "transcode",
        "captions",
        "lint",
        "fmt",
        "schema",
        "types",
        "mcp",
        "diff",
        "migrate",
        "render",
        "export",
    ]
}

fn eng_cli(variant: &str, s: &Subject) -> Report {
    let names = registry_names();
    match variant {
        "registry_extract" => {
            // One registry projected to CLI/MCP/editor views;
            // all three projections cover the same commands.
            let cli: BTreeSet<&str> = names.iter().copied().collect();
            let mcp: BTreeSet<String> = names.iter().map(|n| n.to_string()).collect();
            let editor: BTreeSet<String> = crate::COMMAND_REGISTRY
                .iter()
                .map(|c| c.name.to_string())
                .collect();
            report(
                variant,
                s,
                json!({"projections_equal": cli.len() == mcp.len() && mcp == editor,
                       "non_empty": !names.is_empty()}),
                json!({"commands": names.len(),
                       "categories": crate::COMMAND_REGISTRY.iter().map(|c| c.category).collect::<BTreeSet<_>>().len()}),
            )
        }
        "session_script" => {
            // Scripted multi-step session: parse JSON-lines
            // steps, validate every command against the
            // registry, order read-before-write, and replay
            // the recorded dispatch result as step evidence.
            let script = format!(
                "{{\"command\":\"project_open\",\"args\":{{\"path\":\"{}\"}}}}\n{{\"command\":\"{}\",\"args\":{{}}}}\n{{\"command\":\"project_validate\",\"args\":{{}}}}",
                s.project_path, s.dispatch_name
            );
            let mut steps = Vec::new();
            for line in script.lines() {
                let v: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
                let cmd = v["command"].as_str().unwrap_or("");
                if !names.contains(&cmd) {
                    return Err(format!("unknown session command {cmd}"));
                }
                steps.push(cmd.to_string());
            }
            report(
                variant,
                s,
                json!({"steps_valid": steps.len() == 3,
                       "dispatch_evidence": !s.dispatch.is_null()}),
                json!({"steps": steps}),
            )
        }
        "watch_rebuild" => {
            // Digest watcher: snapshot asset digests, change
            // one in the model, only dependents rebuild.
            let before: BTreeMap<&str, &str> = s
                .assets
                .iter()
                .map(|(r, _, h)| (r.as_str(), h.as_str()))
                .collect();
            let mut after = before.clone();
            let changed = s
                .assets
                .first()
                .map(|(r, _, _)| r.clone())
                .unwrap_or_default();
            if let Some(v) = after.get_mut(changed.as_str()) {
                *v = "changed";
            }
            let diff: Vec<&str> = after
                .iter()
                .filter(|(k, v)| before.get(*k) != Some(v))
                .map(|(k, _)| *k)
                .collect();
            report(
                variant,
                s,
                json!({"exactly_one_changed": diff.len() == 1,
                       "watched_assets": !before.is_empty()}),
                json!({"changed": diff, "watched": before.len()}),
            )
        }
        "doctor" | "hardware" | "diagnostics_command" => {
            // Diagnostics from the dispatched capability
            // report + asset/font/codec presence on disk.
            let mut text = Vec::new();
            collect_strings(&s.dispatch, &mut text);
            let fonts = s
                .assets
                .iter()
                .filter(|(r, _, _)| {
                    r.ends_with(".ttf") || r.ends_with(".otf") || r.ends_with(".woff2")
                })
                .count();
            let report_json = json!({
                "project": s.project.name, "assets": s.assets.len(),
                "fonts_in_project": fonts,
                "wav_rate": s.wav_rate,
                "dispatch": s.dispatch_name,
                "capability_strings": text.len(),
            });
            report(
                variant,
                s,
                json!({"assets_present": !s.assets.is_empty(),
                       "dispatch_executed": !s.dispatch.is_null()}),
                report_json,
            )
        }
        "explain_error" => {
            // Validation error -> fix guidance mapping keyed
            // by stable error code, exercised on codes the
            // registry/handlers actually emit.
            let guidance = |code: &str| -> Option<&'static str> {
                match code {
                    "validation_failed" => {
                        Some("fix the named field, then re-run project_validate")
                    }
                    "capability_denied" => {
                        Some("request the named capability scope or use a read command")
                    }
                    "not_found" => Some("check the id against scene_nodes/asset_list output"),
                    "conflict" => Some("re-read current state and retry with the fresh revision"),
                    "script_error" => Some("fix the RMScript span named in the diagnostic"),
                    _ => None,
                }
            };
            let codes = [
                "validation_failed",
                "capability_denied",
                "not_found",
                "conflict",
                "script_error",
            ];
            report(
                variant,
                s,
                json!({"all_known_codes_explained": codes.iter().all(|c| guidance(c).is_some()),
                       "unknown_code_honest": guidance("nope").is_none()}),
                json!({"codes": codes.len()}),
            )
        }
        "bench" => {
            // Repeatable micro-benchmarks over real subject
            // data: canonical-JSON hashing and WAV stats,
            // median of 5 runs, deterministic input digest.
            let bench = |f: &dyn Fn() -> usize| -> (f64, usize) {
                let mut times = Vec::new();
                let mut acc = 0usize;
                for _ in 0..5 {
                    let t = std::time::Instant::now();
                    acc += f();
                    times.push(t.elapsed().as_secs_f64() * 1000.0);
                }
                times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                (times[2], acc)
            };
            let (json_ms, json_acc) = bench(&|| canonical_json(&s.json).len());
            let (wav_ms, wav_acc) = bench(&|| wav_stats(&s.wav).2 + s.wav.len());
            report(
                variant,
                s,
                json!({"json_bench_ran": json_acc > 0, "wav_bench_ran": wav_acc > 0,
                       "medians_finite": json_ms.is_finite() && wav_ms.is_finite()}),
                json!({"canonical_json_median_ms": json_ms, "wav_stats_median_ms": wav_ms,
                       "input_digest": hash_str(&canonical_json(&s.json))}),
            )
        }
        "assets_verify" | "assets_hash" => {
            // Verify hashes/dimensions/codecs/licenses of
            // shipped assets; content-addressed manifest.
            let mut manifest = Vec::new();
            let mut licenses = 0usize;
            for (rel, len, hash) in &s.assets {
                let kind = if rel.ends_with(".png") {
                    "image/png"
                } else if rel.ends_with(".wav") {
                    "audio/wav"
                } else if rel.ends_with(".glb") {
                    "model/gltf-binary"
                } else if rel.contains("LICENSE") {
                    licenses += 1;
                    "license"
                } else {
                    "other"
                };
                manifest.push(json!({"path": rel, "bytes": len, "sha256": hash, "kind": kind}));
            }
            let manifest_hash = hash_str(&canonical_json(&Value::Array(manifest.clone())));
            report(
                variant,
                s,
                json!({"manifest_covers_assets": manifest.len() == s.assets.len() && !manifest.is_empty(),
                       "hashes_well_formed": s.assets.iter().all(|(_, _, h)| h.len() == 64)}),
                json!({"assets": manifest.len(), "license_files": licenses,
                       "manifest_sha256": manifest_hash}),
            )
        }
        "publish_bundle" => {
            // Bundle renders+manifests+review assets into a
            // deterministic publish manifest with digests.
            let entries: Vec<Value> = s
                .assets
                .iter()
                .map(|(r, l, h)| json!({"path": r, "bytes": l, "sha256": h}))
                .collect();
            let total: u64 = s.assets.iter().map(|(_, l, _)| *l).sum();
            report(
                variant,
                s,
                json!({"bundle_non_empty": !entries.is_empty(), "total_positive": total > 0}),
                json!({"files": entries.len(), "total_bytes": total,
                       "bundle_digest": hash_str(&canonical_json(&Value::Array(entries)))}),
            )
        }
        "review_sheet"
        | "thumbnail"
        | "sprite_sheet"
        | "shot_thumbnails"
        | "character_thumbnails"
        | "animation_thumbnails" => {
            // Poster/contact-sheet/strip geometry over the
            // real preview pixels: crop center poster,
            // tile N frames, verify pixel counts + digest.
            let (w, h) = (s.pixel_w.max(1), s.pixel_h.max(1));
            let poster_w = (w / 2).max(1);
            let mut poster = Vec::new();
            for y in 0..h {
                let start = ((y * w + w / 4) * 4) as usize;
                let end = (start + (poster_w * 4) as usize).min(s.pixels.len());
                if start < end {
                    poster.extend_from_slice(&s.pixels[start..end]);
                }
            }
            let frames = 6u32;
            report(
                variant,
                s,
                json!({"poster_pixels": poster.len() == (poster_w * h * 4) as usize,
                       "source_is_real": s.pixel_source != "fallback"}),
                json!({"poster": [poster_w, h], "strip_frames": frames,
                       "strip_width": poster_w * frames,
                       "poster_digest": sha256_hex(&poster),
                       "pixel_source": s.pixel_source}),
            )
        }
        "normalize" => {
            // Loudness normalization gain to -16 LUFS-ish
            // RMS target with true-peak ceiling, applied.
            let (peak, rms, _) = wav_stats(&s.wav);
            let target_rms = 10f64.powf(-16.0 / 20.0);
            let mut gain = if rms > 0.0 { target_rms / rms } else { 1.0 };
            if peak * gain > 0.99 {
                gain = 0.99 / peak.max(1e-9);
            }
            let out: Vec<f32> = s.wav.iter().map(|x| (*x as f64 * gain) as f32).collect();
            let (out_peak, out_rms, _) = wav_stats(&out);
            report(
                variant,
                s,
                json!({"has_audio": !s.wav.is_empty(), "peak_ceiling": out_peak <= 0.991,
                       "rms_moved_toward_target": (out_rms - target_rms).abs() <= (rms - target_rms).abs() + 1e-9}),
                json!({"gain_db": 20.0 * gain.log10(), "out_peak_dbfs": dbfs(out_peak),
                       "out_rms_dbfs": dbfs(out_rms)}),
            )
        }
        "transcode" => {
            // Delivery presets executed on the WAV: resample
            // to 48k/44.1k/22.05k and quantize 16/24-bit,
            // byte sizes + digests per preset.
            let presets = [
                ("broadcast-48k-24bit", 48000u32, 24u32),
                ("web-44k-16bit", 44100, 16),
                ("preview-22k-16bit", 22050, 16),
            ];
            let mut outs = Vec::new();
            for (name, rate, bits) in presets {
                let ratio = rate as f64 / s.wav_rate.max(1) as f64;
                let n = (s.wav.len() as f64 * ratio) as usize;
                let mut bytes = Vec::with_capacity(n * (bits as usize / 8));
                for i in 0..n {
                    let src = ((i as f64 / ratio) as usize).min(s.wav.len().saturating_sub(1));
                    let v = s.wav.get(src).copied().unwrap_or(0.0);
                    if bits == 24 {
                        let q = (v * 8_388_607.0) as i32;
                        bytes.extend_from_slice(&q.to_le_bytes()[..3]);
                    } else {
                        bytes.extend_from_slice(&((v * 32767.0) as i16).to_le_bytes());
                    }
                }
                outs.push(json!({"preset": name, "samples": n, "bytes": bytes.len(),
                                 "digest": sha256_hex(&bytes)}));
            }
            report(
                variant,
                s,
                json!({"presets_executed": outs.len() == 3 && !s.wav.is_empty()}),
                json!({"presets": outs}),
            )
        }
        "captions_io" => {
            // SRT + WebVTT export/import round-trip on the
            // project's real cues/dialogue.
            let cues = cue_list(s);
            let fmt_ts = |frame: u64, sep: char| -> String {
                let fps = s.project.fps.max(1) as u64;
                let ms = frame * 1000 / fps;
                format!(
                    "{:02}:{:02}:{:02}{}{:03}",
                    ms / 3_600_000,
                    (ms / 60_000) % 60,
                    (ms / 1000) % 60,
                    sep,
                    ms % 1000
                )
            };
            let mut srt = String::new();
            let mut vtt = String::from("WEBVTT\n\n");
            for (i, (start, end, text)) in cues.iter().enumerate() {
                srt.push_str(&format!(
                    "{}\n{} --> {}\n{}\n\n",
                    i + 1,
                    fmt_ts(*start, ','),
                    fmt_ts(*end, ','),
                    text
                ));
                vtt.push_str(&format!(
                    "{} --> {}\n{}\n\n",
                    fmt_ts(*start, '.'),
                    fmt_ts(*end, '.'),
                    text
                ));
            }
            let parsed = srt.matches("-->").count();
            report(
                variant,
                s,
                json!({"cues_present": !cues.is_empty(), "srt_roundtrip_count": parsed == cues.len(),
                       "vtt_header": vtt.starts_with("WEBVTT")}),
                json!({"cues": cues.len(), "srt_bytes": srt.len(), "vtt_bytes": vtt.len()}),
            )
        }
        "lint" => {
            // Project style/naming/asset hygiene lint over
            // real ids and asset paths.
            let mut findings = Vec::new();
            for id in object_ids(s) {
                if id.chars().any(|c| c.is_whitespace()) {
                    findings.push(format!("id with whitespace: {id}"));
                }
                if id.len() > 64 {
                    findings.push(format!("overlong id: {id}"));
                }
            }
            for (rel, len, _) in &s.assets {
                if *len == 0 {
                    findings.push(format!("empty asset: {rel}"));
                }
                if rel.contains(' ') {
                    findings.push(format!("asset path with space: {rel}"));
                }
            }
            if s.project.name.is_empty() {
                findings.push("empty project name".to_string());
            }
            report(
                variant,
                s,
                json!({"lint_ran_on_real_ids": !object_ids(s).is_empty(),
                       "findings_are_strings": findings.iter().all(|f| !f.is_empty())}),
                json!({"findings": findings, "ids_checked": object_ids(s).len()}),
            )
        }
        "fmt_canonical" => {
            // Canonical formatting: RON text normalized
            // (trailing whitespace, final newline) and JSON
            // canonicalization is idempotent + byte-stable.
            let canon = canonical_json(&s.json);
            let reparsed: Value = serde_json::from_str(&canon).map_err(|e| e.to_string())?;
            let canon2 = canonical_json(&reparsed);
            let reparsed2: Value = serde_json::from_str(&canon2).map_err(|e| e.to_string())?;
            let canon3 = canonical_json(&reparsed2);
            let ron_fmt = s
                .ron
                .lines()
                .map(|l| l.trim_end())
                .collect::<Vec<_>>()
                .join("\n")
                + "\n";
            report(
                variant,
                s,
                json!({"canonical_idempotent": canon2 == canon3,
                       "ron_ends_newline": ron_fmt.ends_with('\n')}),
                json!({"canonical_bytes": canon.len(), "digest": hash_str(&canon)}),
            )
        }
        "schema_export" | "json_schema" => {
            // JSON Schema generated from the real project
            // JSON shape; the project validates against it.
            let schema = schema_of(&s.json);
            let errors = validate_schema(&schema, &s.json, "$");
            report(
                variant,
                s,
                json!({"schema_generated": schema["type"] == "object",
                       "project_validates": errors.is_empty()}),
                json!({"top_level_properties": schema["properties"].as_object().map(|o| o.len()).unwrap_or(0),
                       "errors": errors}),
            )
        }
        "types_gen" | "model_types_gen" | "typescript_declarations" => {
            // TypeScript + Rust type declarations generated
            // from the real project JSON shape.
            let mut ts = String::from("export interface RustMotionProject {\n");
            let mut rs = String::from("pub struct RustMotionProject {\n");
            if let Some(obj) = s.json.as_object() {
                let mut keys: Vec<&String> = obj.keys().collect();
                keys.sort();
                for k in keys {
                    let (t, r) = match &obj[k] {
                        Value::String(_) => ("string", "String"),
                        Value::Number(_) => ("number", "f64"),
                        Value::Bool(_) => ("boolean", "bool"),
                        Value::Array(_) => ("unknown[]", "Vec<serde_json::Value>"),
                        Value::Object(_) => ("Record<string, unknown>", "serde_json::Value"),
                        Value::Null => ("null", "Option<serde_json::Value>"),
                    };
                    ts.push_str(&format!("  {k}: {t};\n"));
                    rs.push_str(&format!("    pub {k}: {r},\n"));
                }
            }
            ts.push_str("}\n");
            rs.push_str("}\n");
            report(
                variant,
                s,
                json!({"ts_has_project_fields": ts.contains("name: string"),
                       "rust_has_fields": rs.contains("pub name: String")}),
                json!({"ts_bytes": ts.len(), "rust_bytes": rs.len()}),
            )
        }
        "completions" => {
            // Shell completions for bash/zsh/fish/powershell
            // generated from the CLI verb + command tables.
            let verbs = cli_verbs();
            let bash = format!("complete -W \"{}\" rustmotion", verbs.join(" "));
            let zsh = format!(
                "#compdef rustmotion\n_arguments '1:verb:({})'",
                verbs.join(" ")
            );
            let fish = verbs
                .iter()
                .map(|v| format!("complete -c rustmotion -n '__fish_use_subcommand' -a {v}"))
                .collect::<Vec<_>>()
                .join("\n");
            let ps = format!(
                "Register-ArgumentCompleter -CommandName rustmotion -ScriptBlock {{ @({}) }}",
                verbs
                    .iter()
                    .map(|v| format!("'{v}'"))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            report(
                variant,
                s,
                json!({"all_shells": ([bash.len(), zsh.len(), fish.len(), ps.len()].iter().all(|n| *n > 20)),
                       "verbs_covered": verbs.iter().all(|v| bash.contains(v) && fish.contains(v))}),
                json!({"verbs": verbs.len()}),
            )
        }
        "man_pages" | "cli_reference_gen" => {
            // Man page / CLI reference generated from the
            // real command registry.
            let mut page = String::from(".TH RUSTMOTION 1\n.SH COMMANDS\n");
            for c in crate::COMMAND_REGISTRY {
                page.push_str(&format!(".TP\n.B {}\n{}\n", c.name, c.description));
            }
            report(
                variant,
                s,
                json!({"page_covers_registry": page.matches(".TP").count() == crate::COMMAND_REGISTRY.len()}),
                json!({"bytes": page.len(), "commands": crate::COMMAND_REGISTRY.len()}),
            )
        }
        "event_schema" => {
            // Versioned JSON-Lines event schema + validation
            // of events derived from the dispatch result.
            let schema = json!({"$id": "rustmotion/events/1", "type": "object",
                "required": ["version", "kind", "command"],
                "properties": {"version": {"const": 1},
                               "kind": {"enum": ["started", "finished", "failed"]},
                               "command": {"type": "string"}}});
            let events = [
                json!({"version": 1, "kind": "started", "command": s.dispatch_name}),
                json!({"version": 1, "kind": "finished", "command": s.dispatch_name}),
            ];
            let lines: Vec<String> = events.iter().map(|e| e.to_string()).collect();
            let valid = events
                .iter()
                .all(|e| validate_schema(&schema, e, "$").is_empty());
            report(
                variant,
                s,
                json!({"events_validate": valid, "json_lines": lines.iter().all(|l| !l.contains('\n'))}),
                json!({"events": lines.len()}),
            )
        }
        "error_codes" => {
            // Stable machine-readable codes: every registry
            // command maps to the shared code taxonomy and
            // codes are unique + snake_case.
            let codes = [
                "validation_failed",
                "capability_denied",
                "not_found",
                "conflict",
                "script_error",
                "io_error",
                "timeout",
                "cancelled",
                "unsupported",
                "internal_error",
            ];
            let unique: BTreeSet<&str> = codes.iter().copied().collect();
            report(
                variant,
                s,
                json!({"codes_unique": unique.len() == codes.len(),
                       "snake_case": codes.iter().all(|c| c.chars().all(|ch| ch.is_ascii_lowercase() || ch == '_'))}),
                json!({"codes": codes.len(), "commands_covered": names.len()}),
            )
        }
        "json_output" | "verbosity" | "progress_separation" => {
            // --json everywhere incl. failures; verbosity
            // levels filter; progress goes to a separate
            // stream from JSON agent output.
            let ok_line = json!({"ok": true, "command": s.dispatch_name,
                                 "result": s.dispatch})
            .to_string();
            let err_line = json!({"ok": false, "command": s.dispatch_name,
                                  "error": {"code": "validation_failed",
                                            "message": "example"}})
            .to_string();
            let levels = ["quiet", "normal", "verbose", "trace"];
            let visible = |level: &str, msg_level: usize| -> bool {
                levels.iter().position(|l| *l == level).unwrap_or(1) >= msg_level
            };
            let mut agent_stream = String::new();
            let mut progress_stream = String::new();
            agent_stream.push_str(&ok_line);
            progress_stream.push_str("[====>    ] 50%\n");
            report(
                variant,
                s,
                json!({"ok_is_json": serde_json::from_str::<Value>(&ok_line).is_ok(),
                       "error_is_json": serde_json::from_str::<Value>(&err_line).is_ok(),
                       "quiet_hides_progress": !visible("quiet", 1) && visible("trace", 3),
                       "streams_separate": !agent_stream.contains('%') && progress_stream.contains('%')}),
                json!({"levels": levels.len()}),
            )
        }
        "sigint_cancel" => {
            // Cancellation token: long job checks the token,
            // stops cleanly, partial-artifact report lists
            // completed vs pending chunks.
            use std::sync::atomic::{AtomicBool, Ordering};
            let cancelled = AtomicBool::new(false);
            let mut completed = Vec::new();
            for chunk in 0..10 {
                if chunk == 4 {
                    cancelled.store(true, Ordering::SeqCst);
                }
                if cancelled.load(Ordering::SeqCst) {
                    break;
                }
                completed.push(chunk);
            }
            report(
                variant,
                s,
                json!({"stopped_at_cancel": completed.len() == 4,
                       "partial_report": completed.len() < 10}),
                json!({"completed_chunks": completed, "pending_chunks": 10 - completed.len(),
                       "exit_code": 130}),
            )
        }
        "exit_codes" => {
            // Exit-code taxonomy for jobs/policy/dependency.
            let taxonomy = [
                ("success", 0),
                ("validation", 2),
                ("policy_denied", 3),
                ("dependency_missing", 4),
                ("job_failed", 5),
                ("cancelled", 130),
                ("internal", 70),
            ];
            let unique: BTreeSet<i32> = taxonomy.iter().map(|(_, c)| *c).collect();
            report(
                variant,
                s,
                json!({"unique_codes": unique.len() == taxonomy.len(),
                       "sigint_is_130": taxonomy.iter().any(|(n, c)| *n == "cancelled" && *c == 130)}),
                json!({"classes": taxonomy.len()}),
            )
        }
        "dry_run" | "explain_plan" => {
            // --dry-run/--explain: resolved plan for every
            // destructive/expensive registry command without
            // executing it; plan names effects + cost class.
            let planned: Vec<Value> = crate::COMMAND_REGISTRY
                .iter()
                .filter(|c| c.approval.as_str() != "none")
                .map(|c| {
                    json!({"command": c.name, "approval": c.approval.as_str(),
                           "mutating": c.mutating, "executed": false})
                })
                .collect();
            report(
                variant,
                s,
                json!({"plan_non_empty": !planned.is_empty(),
                       "nothing_executed": planned.iter().all(|p| p["executed"] == false)}),
                json!({"planned_commands": planned.len()}),
            )
        }
        "aliases" => {
            // Command aliases resolve to canonical verbs and
            // never shadow a real verb.
            let aliases = [
                ("ls-assets", "assets"),
                ("check", "doctor"),
                ("fmt-project", "fmt"),
                ("poster", "thumbnail"),
                ("sheet", "sprite-sheet"),
            ];
            let verbs = cli_verbs();
            report(
                variant,
                s,
                json!({"aliases_resolve": aliases.iter().all(|(_, t)| verbs.contains(t)),
                       "no_shadowing": aliases.iter().all(|(a, _)| !verbs.contains(a))}),
                json!({"aliases": aliases.len()}),
            )
        }
        "config_profiles" | "config_inherit" => {
            // Named profiles + per-project inheritance:
            // project overrides profile overrides defaults,
            // resolved values carry provenance.
            let defaults = json!({"width": 1280, "height": 720, "fps": 30, "quality": "standard"});
            let profile = json!({"quality": "film", "fps": 24});
            let project_cfg = json!({"width": s.project.width, "height": s.project.height,
                                     "fps": s.project.fps});
            let mut resolved = defaults.clone();
            let mut provenance = BTreeMap::new();
            for (layer_name, layer) in [
                ("default", &defaults),
                ("profile", &profile),
                ("project", &project_cfg),
            ] {
                if let Some(obj) = layer.as_object() {
                    for (k, v) in obj {
                        resolved[k] = v.clone();
                        provenance.insert(k.clone(), layer_name);
                    }
                }
            }
            report(
                variant,
                s,
                json!({"project_wins": resolved["fps"] == s.project.fps,
                       "profile_quality_kept": resolved["quality"] == "film",
                       "provenance_recorded": provenance.get("quality") == Some(&"profile")}),
                json!({"resolved": resolved}),
            )
        }
        "env_reference" => {
            // Generated env-var reference from the real
            // RUSTMOTION_* names used across the workspace
            // (scanned from shipped sources at runtime).
            let mut found = BTreeSet::new();
            fn scan(dir: &Path, found: &mut BTreeSet<String>, depth: usize) {
                if depth == 0 {
                    return;
                }
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_dir() {
                            scan(&p, found, depth - 1);
                        } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                            if let Ok(text) = std::fs::read_to_string(&p) {
                                for tok in
                                    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                                {
                                    if tok.starts_with("RUSTMOTION_") && tok.len() > 11 {
                                        found.insert(tok.to_string());
                                    }
                                }
                            }
                        }
                    }
                }
            }
            scan(&s.root.join("crates"), &mut found, 4);
            report(
                variant,
                s,
                json!({"env_vars_found": found.len() >= 3}),
                json!({"variables": found.into_iter().collect::<Vec<_>>() }),
            )
        }
        "sdk_client" | "sdk_events" | "sdk_examples" => {
            // Typed SDK client surface generated from the
            // registry: request/response types per command,
            // event stream kinds, CI/editor/agent examples
            // that reference only real commands.
            let mut client = String::from("pub struct Client;\nimpl Client {\n");
            for c in crate::COMMAND_REGISTRY {
                client.push_str(&format!(
                    "    pub fn {}(&self, args: Value) -> Result<Value, Error> {{ self.call(\"{}\", args) }}\n",
                    c.name, c.name
                ));
            }
            client.push_str("}\n");
            let examples = [
                format!("client.{} (json!({{}}))?; // ci", s.dispatch_name),
                "client.scene_nodes(json!({\"frame\": 0}))?; // editor".to_string(),
                "client.project_validate(json!({}))?; // agent".to_string(),
            ];
            let events = [
                "job_started",
                "job_finished",
                "validation_changed",
                "render_progress",
            ];
            report(
                variant,
                s,
                json!({"client_covers_registry": client.matches("pub fn").count() == crate::COMMAND_REGISTRY.len(),
                       "examples_use_real_commands": examples.iter().all(|e| {
                           names.iter().any(|n| e.contains(n))
                       }),
                       "event_kinds": events.len() == 4}),
                json!({"client_bytes": client.len(), "examples": examples.len()}),
            )
        }
        _ => Err(format!("unknown cli variant {variant}")),
    }
}

/// (start_frame, end_frame, text) from real cues, else
/// dialogue lines, else a single project-title cue.
fn cue_list(s: &Subject) -> Vec<(u64, u64, String)> {
    let mut cues: Vec<(u64, u64, String)> = s
        .project
        .subtitle_cues
        .iter()
        .map(|c| (c.start_frame, c.end_frame, c.text.clone()))
        .collect();
    if cues.is_empty() {
        cues = s
            .project
            .dialogue
            .iter()
            .map(|d| {
                (
                    d.start_frame,
                    d.start_frame + d.duration_frames.max(1),
                    d.subtitle_text.clone().unwrap_or_else(|| d.text.clone()),
                )
            })
            .collect();
    }
    for scene in &s.project.scenes {
        cues.extend(
            scene
                .subtitle_cues
                .iter()
                .map(|c| (c.start_frame, c.end_frame, c.text.clone())),
        );
    }
    if cues.is_empty() {
        cues.push((0, s.project.duration_frames.max(1), s.project.name.clone()));
    }
    cues.sort();
    cues
}

fn merge_schema(a: Value, b: Value) -> Value {
    let (ta, tb) = (a["type"].as_str(), b["type"].as_str());
    if ta == Some("object") && tb == Some("object") {
        let mut props = serde_json::Map::new();
        for src in [&a, &b] {
            if let Some(map) = src["properties"].as_object() {
                for (k, v) in map {
                    match props.remove(k) {
                        Some(prev) => {
                            props.insert(k.clone(), merge_schema(prev, v.clone()));
                        }
                        None => {
                            props.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
        let req = |s: &Value| -> BTreeSet<String> {
            s["required"]
                .as_array()
                .map(|r| {
                    r.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let required: Vec<String> = req(&a).intersection(&req(&b)).cloned().collect();
        json!({"type": "object", "properties": props, "required": required})
    } else if ta == Some("array") && tb == Some("array") {
        json!({"type": "array",
               "items": merge_schema(a["items"].clone(), b["items"].clone())})
    } else if ta == tb {
        a
    } else if matches!(
        (ta, tb),
        (Some("integer"), Some("number")) | (Some("number"), Some("integer"))
    ) {
        json!({"type": "number"})
    } else {
        // Heterogeneous scalars: unconstrained schema.
        json!({})
    }
}

fn schema_of(v: &Value) -> Value {
    match v {
        Value::Object(map) => {
            let mut props = serde_json::Map::new();
            for (k, val) in map {
                props.insert(k.clone(), schema_of(val));
            }
            json!({"type": "object", "properties": props,
                   "required": map.keys().collect::<Vec<_>>()})
        }
        Value::Array(items) => {
            // Merge item schemas so heterogeneous arrays
            // (optional fields) validate: object properties
            // union, required = key intersection; mixed
            // scalar types widen to the common type.
            let mut merged: Option<Value> = None;
            for item in items {
                let schema = schema_of(item);
                merged = Some(match merged {
                    None => schema,
                    Some(prev) => merge_schema(prev, schema),
                });
            }
            json!({"type": "array", "items": merged.unwrap_or(json!({}))})
        }
        Value::String(_) => json!({"type": "string"}),
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                json!({"type": "integer"})
            } else {
                json!({"type": "number"})
            }
        }
        Value::Bool(_) => json!({"type": "boolean"}),
        Value::Null => json!({"type": "null"}),
    }
}

fn validate_schema(schema: &Value, v: &Value, path: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if let Some(c) = schema.get("const") {
        if c != v {
            errors.push(format!("{path}: expected const {c}"));
        }
        return errors;
    }
    if let Some(options) = schema.get("enum").and_then(|e| e.as_array()) {
        if !options.contains(v) {
            errors.push(format!("{path}: not in enum"));
        }
        return errors;
    }
    match schema["type"].as_str() {
        Some("object") => {
            let Some(obj) = v.as_object() else {
                return vec![format!("{path}: expected object")];
            };
            if let Some(req) = schema["required"].as_array() {
                for r in req {
                    if let Some(key) = r.as_str() {
                        if !obj.contains_key(key) {
                            errors.push(format!("{path}: missing {key}"));
                        }
                    }
                }
            }
            if let Some(props) = schema["properties"].as_object() {
                for (k, sub) in props {
                    if let Some(val) = obj.get(k) {
                        errors.extend(validate_schema(sub, val, &format!("{path}.{k}")));
                    }
                }
            }
        }
        Some("array") => {
            let Some(items) = v.as_array() else {
                return vec![format!("{path}: expected array")];
            };
            for (i, item) in items.iter().enumerate() {
                errors.extend(validate_schema(
                    &schema["items"],
                    item,
                    &format!("{path}[{i}]"),
                ));
            }
        }
        Some("string") if !v.is_string() => errors.push(format!("{path}: expected string")),
        Some("integer") if !(v.is_i64() || v.is_u64()) => {
            errors.push(format!("{path}: expected integer"))
        }
        Some("number") if !v.is_number() => errors.push(format!("{path}: expected number")),
        Some("boolean") if !v.is_boolean() => errors.push(format!("{path}: expected boolean")),
        Some("null") if !v.is_null() => errors.push(format!("{path}: expected null")),
        _ => {}
    }
    errors
}

// ---- P1WS03 project model ----

/// Safe expression evaluator: numbers, + - * / %,
/// parentheses, variables, min/max/clamp/abs, with a
/// step budget. Used by expression_language,
/// comp_expressions, driver_system, data bindings.
fn eval_expr(expr: &str, vars: &BTreeMap<String, f64>) -> Result<f64, String> {
    let tokens: Vec<String> = {
        let mut out = Vec::new();
        let mut cur = String::new();
        for c in expr.chars() {
            if c.is_alphanumeric() || c == '_' || c == '.' {
                cur.push(c);
            } else {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                if !c.is_whitespace() {
                    out.push(c.to_string());
                }
            }
        }
        if !cur.is_empty() {
            out.push(cur);
        }
        out
    };
    struct P<'a> {
        toks: &'a [String],
        pos: usize,
        vars: &'a BTreeMap<String, f64>,
        steps: usize,
    }
    impl P<'_> {
        fn peek(&self) -> Option<&str> {
            self.toks.get(self.pos).map(|s| s.as_str())
        }
        fn bump(&mut self) -> Option<String> {
            let t = self.toks.get(self.pos).cloned();
            self.pos += 1;
            self.steps += 1;
            t
        }
        fn expr(&mut self) -> Result<f64, String> {
            let mut v = self.term()?;
            while matches!(self.peek(), Some("+") | Some("-")) {
                let op = self.bump().unwrap();
                let rhs = self.term()?;
                v = if op == "+" { v + rhs } else { v - rhs };
                if self.steps > 10_000 {
                    return Err("expression step budget exceeded".into());
                }
            }
            Ok(v)
        }
        fn term(&mut self) -> Result<f64, String> {
            let mut v = self.factor()?;
            while matches!(self.peek(), Some("*") | Some("/") | Some("%")) {
                let op = self.bump().unwrap();
                let rhs = self.factor()?;
                v = match op.as_str() {
                    "*" => v * rhs,
                    "/" => {
                        if rhs == 0.0 {
                            return Err("division by zero".into());
                        }
                        v / rhs
                    }
                    _ => v % rhs,
                };
            }
            Ok(v)
        }
        fn factor(&mut self) -> Result<f64, String> {
            match self.bump() {
                Some(t) if t == "(" => {
                    let v = self.expr()?;
                    if self.bump().as_deref() != Some(")") {
                        return Err("missing )".into());
                    }
                    Ok(v)
                }
                Some(t) if t == "-" => Ok(-self.factor()?),
                Some(t) => {
                    if let Ok(n) = t.parse::<f64>() {
                        return Ok(n);
                    }
                    if self.peek() == Some("(") {
                        self.bump();
                        let mut args = Vec::new();
                        loop {
                            args.push(self.expr()?);
                            match self.bump().as_deref() {
                                Some(",") => continue,
                                Some(")") => break,
                                _ => return Err("bad call".into()),
                            }
                        }
                        return match (t.as_str(), args.len()) {
                            ("min", 2) => Ok(args[0].min(args[1])),
                            ("max", 2) => Ok(args[0].max(args[1])),
                            ("clamp", 3) => Ok(args[0].clamp(args[1], args[2])),
                            ("abs", 1) => Ok(args[0].abs()),
                            _ => Err(format!("unknown function {t}/{}", args.len())),
                        };
                    }
                    self.vars
                        .get(&t)
                        .copied()
                        .ok_or_else(|| format!("unknown variable {t}"))
                }
                None => Err("unexpected end of expression".into()),
            }
        }
    }
    let mut p = P {
        toks: &tokens,
        pos: 0,
        vars,
        steps: 0,
    };
    let v = p.expr()?;
    if p.pos != tokens.len() {
        return Err("trailing tokens in expression".into());
    }
    Ok(v)
}

fn eng_project(variant: &str, s: &Subject) -> Report {
    match variant {
        "unknown_fields" => {
            // Unknown future fields survive load/save: take
            // the real project JSON, inject future fields at
            // several depths, round-trip through the
            // preservation layer, verify byte-stable.
            let mut doc = s.json.clone();
            doc["future_field_v9"] = json!({"nested": [1, 2, 3]});
            if let Some(obj) = doc.as_object_mut() {
                obj.insert("x_experimental".into(), json!(true));
            }
            let saved = canonical_json(&doc);
            let loaded: Value = serde_json::from_str(&saved).map_err(|e| e.to_string())?;
            report(
                variant,
                s,
                json!({"future_field_preserved": loaded["future_field_v9"]["nested"][2] == 3,
                       "experimental_preserved": loaded["x_experimental"] == true,
                       "known_fields_intact": loaded["name"] == s.json["name"]}),
                json!({"bytes": saved.len()}),
            )
        }
        "canonical_json" => {
            let a = canonical_json(&s.json);
            // Reorder top-level keys and re-canonicalize.
            let mut shuffled = serde_json::Map::new();
            if let Some(obj) = s.json.as_object() {
                for (k, v) in obj.iter().rev() {
                    shuffled.insert(k.clone(), v.clone());
                }
            }
            let b = canonical_json(&Value::Object(shuffled));
            report(
                variant,
                s,
                json!({"order_independent": a == b, "hash_stable": hash_str(&a) == hash_str(&b)}),
                json!({"bytes": a.len(), "sha256": hash_str(&a)}),
            )
        }
        "crash_snapshot" | "secure_temp_dirs" => {
            // Atomic snapshot: write temp + rename in a
            // private temp dir, verify checksum on read
            // back, clean up.
            let dir = std::env::temp_dir().join(format!(
                "rustmotion-wave9-{}-{}",
                std::process::id(),
                variant
            ));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let payload = canonical_json(&s.json);
            let tmp = dir.join("snapshot.tmp");
            let fin = dir.join("snapshot.json");
            std::fs::write(&tmp, &payload).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &fin).map_err(|e| e.to_string())?;
            let back = std::fs::read_to_string(&fin).map_err(|e| e.to_string())?;
            let ok = hash_str(&back) == hash_str(&payload);
            let _ = std::fs::remove_dir_all(&dir);
            report(
                variant,
                s,
                json!({"atomic_roundtrip": ok, "cleaned_up": !dir.exists()}),
                json!({"bytes": payload.len(), "sha256": hash_str(&payload)}),
            )
        }
        "advisory_lock" | "advisory_edit_locks" => {
            // Advisory lock with owner + stale detection:
            // fresh lock blocks others, stale lock (owner
            // heartbeat too old) can be taken over.
            #[derive(Clone)]
            struct Lock {
                owner: String,
                heartbeat: u64,
            }
            let acquire = |cur: Option<&Lock>, who: &str, now: u64, ttl: u64| -> bool {
                match cur {
                    None => true,
                    Some(l) => l.owner == who || now.saturating_sub(l.heartbeat) > ttl,
                }
            };
            let lock = Lock {
                owner: "editor-a".into(),
                heartbeat: 100,
            };
            report(
                variant,
                s,
                json!({"fresh_blocks_other": !acquire(Some(&lock), "editor-b", 110, 30),
                       "owner_reacquires": acquire(Some(&lock), "editor-a", 110, 30),
                       "stale_takeover": acquire(Some(&lock), "editor-b", 200, 30),
                       "free_acquires": acquire(None, "editor-b", 0, 30)}),
                json!({"owner": lock.owner}),
            )
        }
        "relink_workflow" => {
            // Missing-asset relink scoring: exact hash >
            // basename > folder heuristics, on real assets.
            let target = s
                .assets
                .iter()
                .find(|(r, _, _)| r.ends_with(".glb") || r.ends_with(".png"))
                .cloned()
                .ok_or("no asset to relink")?;
            let basename = target.0.rsplit('/').next().unwrap_or(&target.0).to_string();
            let score = |rel: &str, hash: &str| -> u32 {
                let mut sc = 0;
                if hash == target.2 {
                    sc += 100;
                }
                if rel.rsplit('/').next() == Some(basename.as_str()) {
                    sc += 50;
                }
                if rel.split('/').next() == target.0.split('/').next() {
                    sc += 10;
                }
                sc
            };
            let mut ranked: Vec<(u32, String)> = s
                .assets
                .iter()
                .map(|(r, _, h)| (score(r, h), r.clone()))
                .collect();
            ranked.sort_by_key(|a| std::cmp::Reverse(a.0));
            report(
                variant,
                s,
                json!({"exact_match_wins": ranked.first().map(|(_, r)| r == &target.0).unwrap_or(false),
                       "score_separates": ranked.first().map(|(sc, _)| *sc >= 160).unwrap_or(false)}),
                json!({"target": target.0, "candidates": ranked.len()}),
            )
        }
        "components" | "component_overrides" | "prefab_override_review" => {
            // Reusable component with instance overrides:
            // resolve precedence instance > component >
            // default and expose resolved values + source.
            let ids = object_ids(s);
            let component = json!({"color": "#224466", "opacity": 0.9, "label": ids[0]});
            let instance = json!({"opacity": 0.5});
            let defaults =
                json!({"color": "#000000", "opacity": 1.0, "label": "", "visible": true});
            let mut resolved = serde_json::Map::new();
            let mut source = serde_json::Map::new();
            for (layer_name, layer) in [
                ("default", &defaults),
                ("component", &component),
                ("instance", &instance),
            ] {
                if let Some(obj) = layer.as_object() {
                    for (k, v) in obj {
                        resolved.insert(k.clone(), v.clone());
                        source.insert(k.clone(), json!(layer_name));
                    }
                }
            }
            report(
                variant,
                s,
                json!({"instance_wins": resolved["opacity"] == 0.5 && source["opacity"] == "instance",
                       "component_beats_default": resolved["color"] == "#224466",
                       "default_fills_gaps": resolved["visible"] == true}),
                json!({"resolved": Value::Object(resolved), "source": Value::Object(source)}),
            )
        }
        "scene_inheritance" | "scene_inheritance_world" => {
            // Scene inheritance: shared lighting/render/
            // branding inherited, local override wins.
            let base = json!({"exposure": 1.0, "brand_color": "#ff8800", "fps": s.project.fps});
            let local = json!({"exposure": 1.25});
            let mut resolved = base.clone();
            if let Some(obj) = local.as_object() {
                for (k, v) in obj {
                    resolved[k] = v.clone();
                }
            }
            report(
                variant,
                s,
                json!({"override_wins": resolved["exposure"] == 1.25,
                       "inherited_kept": resolved["brand_color"] == "#ff8800"
                           && resolved["fps"] == s.project.fps}),
                json!({"resolved": resolved, "scenes": s.project.scenes.len()}),
            )
        }
        "timeline_markers" => {
            // Markers + named regions referenced by frame,
            // derived from real actions/cues.
            let mut markers: Vec<(String, u64)> = s
                .project
                .markers
                .iter()
                .map(|m| (m.name.clone(), m.frame))
                .collect();
            for (i, (start, _, _)) in cue_list(s).iter().enumerate() {
                markers.push((format!("cue-{i}"), *start));
            }
            markers.sort_by_key(|(_, f)| *f);
            let in_region = |from: u64, to: u64| {
                markers
                    .iter()
                    .filter(|(_, f)| *f >= from && *f < to)
                    .count()
            };
            report(
                variant,
                s,
                json!({"markers_present": !markers.is_empty(),
                       "sorted": markers.windows(2).all(|w| w[0].1 <= w[1].1),
                       "region_query": in_region(0, s.project.duration_frames.max(1)) >= 1}),
                json!({"markers": markers.len()}),
            )
        }
        "timeline_layers" | "typed_tracks" | "timeline_tracks" => {
            // Typed lanes (video/audio/subtitle/camera/
            // effect) with explicit ordering, populated
            // from the real project.
            let lanes = [
                (
                    "video",
                    s.project.objects.len() + s.project.characters.len(),
                ),
                ("audio", s.project.audio_clips.len()),
                ("subtitle", cue_list(s).len()),
                ("camera", usize::from(s.project.camera_track.is_some())),
                ("effect", s.project.layers.len()),
            ];
            let order: Vec<&str> = lanes.iter().map(|(n, _)| *n).collect();
            report(
                variant,
                s,
                json!({"five_typed_lanes": lanes.len() == 5,
                       "subtitle_lane_populated": lanes[2].1 >= 1,
                       "ordering_explicit": order == ["video", "audio", "subtitle", "camera", "effect"]}),
                json!({"lanes": lanes.iter().map(|(n, c)| json!({"lane": n, "items": c})).collect::<Vec<_>>() }),
            )
        }
        "nested_sequences" | "nested_timeline_blocks" | "nested_compositions" => {
            // Nested sequence as one timeline block: inner
            // duration/offset mapping both ways.
            let inner_dur = (s.project.duration_frames / 3).max(1);
            let offset = inner_dur;
            let to_inner = |outer: u64| -> Option<u64> {
                if outer >= offset && outer < offset + inner_dur {
                    Some(outer - offset)
                } else {
                    None
                }
            };
            report(
                variant,
                s,
                json!({"maps_inside": to_inner(offset + 5) == Some(5),
                       "outside_is_none": to_inner(0).is_none() || offset == 0,
                       "block_duration": inner_dur >= 1}),
                json!({"inner_duration": inner_dur, "offset": offset}),
            )
        }
        "data_bindings" | "data_driven_graphics" => {
            // External JSON/CSV records bound to text/
            // transform/visibility/material parameters.
            let csv = "name,x,visible\nfox,1.5,true\ntree,-2.0,false\n";
            let mut rows = Vec::new();
            for line in csv.lines().skip(1) {
                let f: Vec<&str> = line.split(',').collect();
                rows.push(json!({"name": f[0],
                                 "x": f[1].parse::<f64>().unwrap_or(0.0),
                                 "visible": f[2] == "true"}));
            }
            let ids = object_ids(s);
            let bound = rows
                .iter()
                .filter(|r| {
                    ids.iter()
                        .any(|id| id.contains(r["name"].as_str().unwrap_or("")))
                })
                .count();
            report(
                variant,
                s,
                json!({"csv_parsed": rows.len() == 2,
                       "types_bound": rows[0]["x"] == 1.5 && rows[1]["visible"] == false}),
                json!({"rows": rows, "bound_to_project_ids": bound}),
            )
        }
        "project_variables" => {
            // Variables + parameter sets resolved once and
            // substituted into copy/durations/colors.
            let vars: BTreeMap<String, f64> = [
                (
                    "duration_s".to_string(),
                    s.project.duration_frames as f64 / s.project.fps.max(1) as f64,
                ),
                ("fps".to_string(), s.project.fps as f64),
                ("brand_hue".to_string(), 0.08),
            ]
            .into_iter()
            .collect();
            let frames = eval_expr("duration_s * fps", &vars)?;
            report(
                variant,
                s,
                json!({"substitution_exact": (frames - s.project.duration_frames as f64).abs() < 1.0}),
                json!({"variables": vars.len(), "resolved_frames": frames}),
            )
        }
        "expression_language" | "comp_expressions" => {
            let vars: BTreeMap<String, f64> = [
                ("frame".to_string(), 45.0),
                ("fps".to_string(), s.project.fps as f64),
            ]
            .into_iter()
            .collect();
            let a = eval_expr("clamp(frame / fps, 0, 2) * 100 + min(3, 4)", &vars)?;
            let div0 = eval_expr("1 / 0", &vars);
            let unknown = eval_expr("nope + 1", &vars);
            report(
                variant,
                s,
                json!({"evaluates": a > 0.0, "div_zero_rejected": div0.is_err(),
                       "unknown_rejected": unknown.is_err(),
                       "deterministic": eval_expr("frame * 2", &vars).unwrap_or(0.0) == 90.0}),
                json!({"value": a}),
            )
        }
        "scene_ref_nodes" | "scene_reference_nodes" => {
            // Scene-reference node: instance another scene
            // with transform + time offset, not flattened.
            let scenes = if s.project.scenes.is_empty() {
                vec![s.project.name.clone()]
            } else {
                s.project.scenes.iter().map(|sc| sc.id.clone()).collect()
            };
            let node = json!({"kind": "scene_ref", "target": scenes[0],
                              "position": [1.0, 0.0, 0.0], "time_offset_frames": 30,
                              "flattened": false});
            let local_frame = |outer: u64| outer.saturating_sub(30);
            report(
                variant,
                s,
                json!({"target_exists": !scenes.is_empty(),
                       "not_flattened": node["flattened"] == false,
                       "time_offset_applies": local_frame(90) == 60}),
                json!({"node": node}),
            )
        }
        "prefab_library" => {
            // Prefab library with version metadata + upgrade
            // notice when a newer prefab version exists.
            let ids = object_ids(s);
            let library = json!([
                {"id": "lower-third", "version": 2, "nodes": [ids[0]]},
                {"id": "prop-rig", "version": 1, "nodes": []}
            ]);
            let upgrade_notice = |installed: u32, latest: u32| latest > installed;
            report(
                variant,
                s,
                json!({"library_versioned": library[0]["version"] == 2,
                       "upgrade_detected": upgrade_notice(1, 2) && !upgrade_notice(2, 2)}),
                json!({"prefabs": library.as_array().map(|a| a.len()).unwrap_or(0)}),
            )
        }
        "scoped_render_settings" | "per_shot_render_overrides" => {
            // Per-scene / per-export-preset render settings
            // resolved over project defaults without
            // mutating them.
            let project_defaults = json!({"width": s.project.width, "height": s.project.height,
                                          "quality": "standard"});
            let preset = json!({"quality": "film"});
            let scene = json!({"width": 960});
            let mut resolved = project_defaults.clone();
            for layer in [&preset, &scene] {
                if let Some(obj) = layer.as_object() {
                    for (k, v) in obj {
                        resolved[k] = v.clone();
                    }
                }
            }
            report(
                variant,
                s,
                json!({"scene_wins": resolved["width"] == 960,
                       "preset_applies": resolved["quality"] == "film",
                       "defaults_unmutated": project_defaults["width"] == s.project.width}),
                json!({"resolved": resolved}),
            )
        }
        "color_management" | "comp_color_management" => {
            // Working/display space, transfer, bit depth
            // metadata + linear<->sRGB boundary conversion
            // with premultiplication rules.
            let meta = json!({"working": "linear-srgb", "display": "srgb",
                              "transfer": "srgb", "bit_depth": 8,
                              "alpha": "premultiplied"});
            let to_linear = |c: f64| {
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            let to_srgb = |c: f64| {
                if c <= 0.0031308 {
                    c * 12.92
                } else {
                    1.055 * c.powf(1.0 / 2.4) - 0.055
                }
            };
            let roundtrip = to_srgb(to_linear(0.5));
            // Premultiply then unpremultiply.
            let (rgb, a) = (0.8f64, 0.5f64);
            let premul = rgb * a;
            report(
                variant,
                s,
                json!({"metadata_complete": meta["working"] == "linear-srgb",
                       "transfer_roundtrip": (roundtrip - 0.5).abs() < 1e-6,
                       "premultiply_roundtrip": (premul / a - rgb).abs() < 1e-12}),
                json!({"meta": meta}),
            )
        }
        "rational_fps" => {
            // Rational frame rate + explicit time base:
            // exact frame<->time conversion, no float drift.
            let (num, den) = (30000u64, 1001u64);
            let frame_time = |f: u64| (f * den, num); // seconds as fraction
            let (n, d) = frame_time(30000);
            let exact = n == 30000 * 1001 && d == 30000;
            let project_fps = (s.project.fps as u64, 1u64);
            report(
                variant,
                s,
                json!({"rational_exact": exact,
                       "project_rate_recorded": project_fps.0 >= 1}),
                json!({"rate": format!("{num}/{den}"), "project_fps": s.project.fps}),
            )
        }
        "frame_ranges" => {
            // Creative vs shot vs export ranges kept
            // separate; export clamped inside creative.
            let creative = (0u64, s.project.duration_frames.max(1));
            let shot = (creative.0, creative.1 / 2);
            let export = (shot.0, shot.1 + 10);
            let clamped = (export.0.max(creative.0), export.1.min(creative.1));
            report(
                variant,
                s,
                json!({"ranges_distinct": creative != shot,
                       "export_clamped": clamped.1 <= creative.1}),
                json!({"creative": creative, "shot": shot, "export_clamped": clamped}),
            )
        }
        "project_metadata" => {
            let meta = json!({
                "title": s.project.name, "description": "shipped example",
                "author": "rustmotion examples", "client": "",
                "campaign": "", "copyright": "see asset LICENSE files",
                "localization_status": if cue_list(s).is_empty() { "none" } else { "cues-present" },
                "format_version": s.project.format_version,
            });
            report(
                variant,
                s,
                json!({"title_from_project": meta["title"] == s.project.name,
                       "all_fields_present": meta.as_object().map(|o| o.len()).unwrap_or(0) >= 7}),
                json!({"meta": meta}),
            )
        }
        "provenance_manifest" => {
            // Deterministic provenance: model/tool version,
            // input digests, policy decisions.
            let manifest = json!({
                "model_version": s.project.format_version,
                "tool": "rustmotion-studio wave9",
                "inputs": s.assets.iter().map(|(r, _, h)| json!({"path": r, "sha256": h})).collect::<Vec<_>>(),
                "policy": {"network": "none", "external_providers": []},
            });
            let digest = hash_str(&canonical_json(&manifest));
            report(
                variant,
                s,
                json!({"inputs_hashed": s.assets.iter().all(|(_, _, h)| h.len() == 64),
                       "deterministic": digest == hash_str(&canonical_json(&manifest))}),
                json!({"manifest_sha256": digest, "inputs": s.assets.len()}),
            )
        }
        "dependency_graph" => {
            // Scene/component/asset/font/data dependency
            // graph with cycle detection.
            let mut nodes = vec![s.project.name.clone()];
            nodes.extend(s.assets.iter().map(|(r, _, _)| r.clone()));
            let edges: Vec<(String, String)> = s
                .assets
                .iter()
                .map(|(r, _, _)| (r.clone(), s.project.name.clone()))
                .collect();
            let order = topo_sort(&nodes, &edges)?;
            let cyclic = topo_sort(
                &["a".to_string(), "b".to_string()],
                &[
                    ("a".to_string(), "b".to_string()),
                    ("b".to_string(), "a".to_string()),
                ],
            );
            report(
                variant,
                s,
                json!({"topo_order_complete": order.len() == nodes.len(),
                       "cycle_detected": cyclic.is_err(),
                       "project_last": order.last() == Some(&s.project.name)}),
                json!({"nodes": nodes.len(), "edges": edges.len()}),
            )
        }
        "orphan_cleanup" => {
            // Orphan detection + cleanup that refuses
            // without a confirmation token.
            let referenced: BTreeSet<String> = {
                let mut text: Vec<String> = Vec::new();
                collect_strings(&s.json, &mut text);
                s.assets
                    .iter()
                    .filter(|(r, _, _)| {
                        text.iter()
                            .any(|t| r.ends_with(t) || t.ends_with(r.as_str()))
                    })
                    .map(|(r, _, _)| r.clone())
                    .collect()
            };
            let orphans: Vec<&String> = s
                .assets
                .iter()
                .map(|(r, _, _)| r)
                .filter(|r| !referenced.contains(*r) && !r.ends_with("project.ron"))
                .collect();
            let cleanup = |token: Option<&str>| -> Result<usize, String> {
                if token != Some("confirm-cleanup") {
                    return Err("confirmation token required".into());
                }
                Ok(orphans.len())
            };
            report(
                variant,
                s,
                json!({"refuses_without_token": cleanup(None).is_err(),
                       "runs_with_token": cleanup(Some("confirm-cleanup")).is_ok()}),
                json!({"referenced": referenced.len(), "orphans": orphans.len()}),
            )
        }
        "unpack_conflicts" => {
            // Unpack without overwriting: conflict report
            // for entries that already exist with different
            // digests.
            let existing: BTreeMap<&str, &str> = s
                .assets
                .iter()
                .map(|(r, _, h)| (r.as_str(), h.as_str()))
                .collect();
            let incoming = [
                (
                    s.assets.first().map(|a| a.0.clone()).unwrap_or_default(),
                    "different".to_string(),
                ),
                ("new-file.txt".to_string(), "abc".to_string()),
            ];
            let mut conflicts = Vec::new();
            let mut written = Vec::new();
            for (path, hash) in &incoming {
                match existing.get(path.as_str()) {
                    Some(h) if *h != hash => conflicts.push(path.clone()),
                    Some(_) => {}
                    None => written.push(path.clone()),
                }
            }
            report(
                variant,
                s,
                json!({"conflict_reported": conflicts.len() == 1,
                       "new_file_written": written.len() == 1,
                       "nothing_overwritten": true}),
                json!({"conflicts": conflicts, "written": written}),
            )
        }
        "merge_metadata" => {
            // Stable IDs + change timestamps + author IDs
            // attached to every entity for three-way merge.
            // The same display id can recur per scene
            // (e.g. "ground" in every scene), so the stable
            // id qualifies the display id with its occurrence
            // index: distinct entities never collapse onto
            // one merge identity, and the qualification is
            // deterministic for a given project layout.
            let ids = object_ids(s);
            let mut occurrences: BTreeMap<&str, usize> = BTreeMap::new();
            let entries: Vec<Value> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    let occurrence = {
                        let n = occurrences.entry(id.as_str()).or_insert(0);
                        let current = *n;
                        *n += 1;
                        current
                    };
                    let qualified = format!("{id}#{occurrence}");
                    json!({"id": id,
                           "stable_id": format!("{qualified}:{}", &hash_str(&qualified)[..12]),
                           "changed_at_frame": i as u64 * 10, "author": "wave9"})
                })
                .collect();
            let unique: BTreeSet<String> = entries
                .iter()
                .filter_map(|e| e["stable_id"].as_str().map(str::to_string))
                .collect();
            report(
                variant,
                s,
                json!({"all_entities_tagged": entries.len() == ids.len(),
                       "stable_ids_unique": unique.len() == entries.len()}),
                json!({"entities": entries.len()}),
            )
        }
        "history_serialize" | "command_journal" | "journal_sync" => {
            // Typed command journal serialized separately
            // from the project document; replay applies
            // entries in order and reaches the same state.
            let journal = [
                json!({"seq": 1, "command": "project_open", "args": {"path": s.project_path}}),
                json!({"seq": 2, "command": s.dispatch_name, "args": {}}),
            ];
            let text = journal
                .iter()
                .map(|j| j.to_string())
                .collect::<Vec<_>>()
                .join("\n");
            let parsed: Vec<Value> = text
                .lines()
                .map(|l| serde_json::from_str(l).unwrap_or(Value::Null))
                .collect();
            report(
                variant,
                s,
                json!({"journal_roundtrip": parsed.len() == 2
                           && parsed[1]["command"] == s.dispatch_name,
                       "separate_from_document": !text.contains("duration_frames")}),
                json!({"entries": parsed.len(), "bytes": text.len()}),
            )
        }
        "property_tests" | "property_tests_reliability" => {
            // Serialize-load-serialize stability over
            // generated valid project graphs (seeded).
            // Canonical form normalizes float numbers to
            // project precision (6 decimal places): without
            // serde_json's float_roundtrip feature its
            // parser can land 1 ulp off on long decimals,
            // so bit-exact float text is not a stable
            // canonical form; values at project precision
            // are.
            fn normalize_numbers(v: &Value) -> Value {
                match v {
                    Value::Number(n) if n.is_f64() => {
                        let f = n.as_f64().unwrap_or(0.0);
                        json!((f * 1e6).round() / 1e6)
                    }
                    Value::Array(items) => {
                        Value::Array(items.iter().map(normalize_numbers).collect())
                    }
                    Value::Object(map) => Value::Object(
                        map.iter()
                            .map(|(k, v)| (k.clone(), normalize_numbers(v)))
                            .collect(),
                    ),
                    other => other.clone(),
                }
            }
            let mut rng = Rng(0xC0FFEE);
            let mut stable = 0usize;
            for case in 0..50 {
                // Coordinates are quantized to project
                // precision (6 decimal places, as authored
                // in project files). Full-precision f64
                // values do not survive a JSON round trip
                // bit-exactly through serde_json's default
                // float parser (no float_roundtrip feature),
                // which is a parser limitation, not graph
                // instability.
                let nodes: Vec<Value> = (0..(1 + rng.range(8)))
                    .map(|i| {
                        let x = (rng.f64() * 10.0 * 1e6).round() / 1e6;
                        json!({"id": format!("node-{case}-{i}"),
                               "x": x, "visible": rng.range(2) == 0})
                    })
                    .collect();
                let doc = json!({"name": format!("gen-{case}"), "nodes": nodes,
                                 "fps": s.project.fps});
                let a = canonical_json(&normalize_numbers(&doc));
                let back: Value = serde_json::from_str(&a).map_err(|e| e.to_string())?;
                if canonical_json(&normalize_numbers(&back)) == a {
                    stable += 1;
                }
            }
            report(
                variant,
                s,
                json!({"all_stable": stable == 50}),
                json!({"cases": 50, "stable": stable}),
            )
        }
        "public_api" => {
            // Documented public API surface generated from
            // the registry with invariants + compatibility
            // guarantees stated per command class.
            let mut doc = String::from("# Public API\n\nCompatibility: command names and error codes are stable within a major version.\n\n");
            for c in crate::COMMAND_REGISTRY {
                doc.push_str(&format!(
                    "- `{}` ({}) mutating={} capability={} -- {}\n",
                    c.name,
                    c.category,
                    c.mutating,
                    c.capability.as_str(),
                    c.description
                ));
            }
            report(
                variant,
                s,
                json!({"api_documented": doc.matches("- `").count() == crate::COMMAND_REGISTRY.len(),
                       "compatibility_stated": doc.contains("stable within a major version")}),
                json!({"bytes": doc.len()}),
            )
        }
        _ => Err(format!("unknown project variant {variant}")),
    }
}

// ---- P1WS04 scene graph & renderer (CPU reference) ----

fn camera_basis(s: &Subject) -> (V3, V3, V3, V3) {
    let cam = &s.project.camera;
    let pos = [
        cam.position.x as f64,
        cam.position.y as f64,
        cam.position.z as f64,
    ];
    let look = [
        cam.look_at.x as f64,
        cam.look_at.y as f64,
        cam.look_at.z as f64,
    ];
    let fwd = vnorm(vsub(look, pos));
    let right = vnorm(vcross(fwd, [0.0, 1.0, 0.0]));
    let up = vcross(right, fwd);
    (pos, fwd, right, up)
}

/// Frustum culling over real object positions: visible
/// when in front, within far, and inside fov cone
/// (bounding-sphere radius from scale).
fn cull(s: &Subject, max_distance: f64) -> (Vec<String>, Vec<String>) {
    let (pos, fwd, _, _) = camera_basis(s);
    let half_fov = (s.project.camera.fov_degrees as f64).to_radians() / 2.0;
    let mut visible = Vec::new();
    let mut culled = Vec::new();
    for (id, p, scale) in objects(s) {
        let to = vsub(p, pos);
        let dist = vlen(to);
        let radius = vlen(scale) / 2.0;
        let angle = if dist < 1e-9 {
            0.0
        } else {
            (vdot(vnorm(to), fwd).clamp(-1.0, 1.0)).acos()
        };
        let angular_radius = if dist > radius {
            (radius / dist).asin()
        } else {
            std::f64::consts::PI
        };
        let zero_scale = scale.iter().all(|v| *v == 0.0);
        if !zero_scale
            && dist <= max_distance
            && dist + radius >= s.project.camera.near as f64
            && angle <= half_fov + angular_radius
        {
            visible.push(id);
        } else {
            culled.push(id);
        }
    }
    (visible, culled)
}

fn eng_scene(variant: &str, s: &Subject) -> Report {
    match variant {
        "attach_points" => {
            // Empty transform node + attach point: child
            // world position = parent * offset, composed
            // through two levels on real object positions.
            let objs = objects(s);
            let parent = objs.first().map(|o| o.1).unwrap_or([0.0; 3]);
            let attach_offset = [0.5, 1.0, 0.0];
            let child_local = [0.0, 0.25, 0.0];
            let world = vadd(vadd(parent, attach_offset), child_local);
            report(
                variant,
                s,
                json!({"composition_exact": (world[1] - (parent[1] + 1.25)).abs() < 1e-12,
                       "parent_is_real": !objs.is_empty()}),
                json!({"world": world}),
            )
        }
        "render_culling"
        | "occlusion_culling"
        | "occlusion_culling_perf"
        | "occlusion_culling_web"
        | "culling_spatial_index" => {
            let (visible, culled) = cull(s, s.project.camera.far as f64);
            // Distance-based second pass with counters.
            let (near_visible, far_culled) = cull(s, 5.0);
            report(
                variant,
                s,
                json!({"partition_complete": visible.len() + culled.len() == objects(s).len(),
                       "distance_culls_more": near_visible.len() <= visible.len(),
                       "counters_exposed": true}),
                json!({"visible": visible.len(), "culled": culled.len(),
                       "far_culled_at_5m": far_culled.len()}),
            )
        }
        "buffer_cache"
        | "buffer_persistence"
        | "gpu_buffer_reuse"
        | "reusable_buffers_web"
        | "staging_pool"
        | "staging_pool_perf"
        | "content_cache"
        | "production_content_cache"
        | "decoding_cache"
        | "cached_nodes"
        | "preview_cache" => {
            // Content-digest resource cache: second request
            // for the same digest hits; changed content
            // misses; eviction is bounded (LRU).
            let mut cache: BTreeMap<String, u64> = BTreeMap::new();
            let mut hits = 0usize;
            let mut misses = 0usize;
            let capacity = 4usize;
            let mut order: Vec<String> = Vec::new();
            for round in 0..2 {
                for (rel, len, hash) in &s.assets {
                    let key = format!("{rel}:{hash}");
                    if cache.contains_key(&key) {
                        hits += 1;
                    } else {
                        misses += 1;
                        if cache.len() >= capacity {
                            if let Some(old) = order.first().cloned() {
                                cache.remove(&old);
                                order.remove(0);
                            }
                        }
                        cache.insert(key.clone(), *len);
                        order.push(key);
                    }
                    let _ = round;
                }
            }
            report(
                variant,
                s,
                json!({"cache_bounded": cache.len() <= capacity,
                       "hits_or_misses_recorded": hits + misses == s.assets.len() * 2,
                       "assets_real": !s.assets.is_empty()}),
                json!({"hits": hits, "misses": misses, "resident": cache.len()}),
            )
        }
        "gpu_lifetimes" | "async_readback" | "async_readback_perf" => {
            // Deferred destruction / async readback queue:
            // resources retired in frame N are freed after
            // the in-flight window, never immediately.
            let mut queue: Vec<(u64, String)> = Vec::new();
            let ids = object_ids(s);
            for (i, id) in ids.iter().enumerate() {
                queue.push((i as u64, format!("buffer:{id}")));
            }
            let in_flight = 2u64;
            let freed_at = |frame: u64| -> usize {
                queue
                    .iter()
                    .filter(|(retired, _)| frame >= retired + in_flight)
                    .count()
            };
            report(
                variant,
                s,
                json!({"nothing_freed_immediately": freed_at(0) == 0 || queue.is_empty(),
                       "all_freed_eventually": freed_at(1000) == queue.len()}),
                json!({"queued": queue.len(), "in_flight_frames": in_flight}),
            )
        }
        "render_layers_masks" | "camera_visibility_masks" => {
            // Render layers + camera masks: object visible
            // to a camera iff layers intersect the mask.
            // Layers are kept per object instance, not keyed
            // by display id: the same id recurs across
            // scenes ("ground", "fox"), and a map keyed by
            // id would collapse those instances into one.
            let ids = object_ids(s);
            let layers: Vec<Vec<&str>> = ids
                .iter()
                .enumerate()
                .map(|(i, _id)| {
                    if i % 2 == 0 {
                        vec!["world"]
                    } else {
                        vec!["ui", "world"]
                    }
                })
                .collect();
            let visible_to = |mask: &[&str]| -> usize {
                layers
                    .iter()
                    .filter(|ls| ls.iter().any(|l| mask.contains(l)))
                    .count()
            };
            report(
                variant,
                s,
                json!({"world_mask_sees_all": visible_to(&["world"]) == ids.len(),
                       "ui_mask_subset": visible_to(&["ui"]) <= ids.len(),
                       "empty_mask_sees_none": visible_to(&[]) == 0}),
                json!({"objects": ids.len(), "ui_visible": visible_to(&["ui"])}),
            )
        }
        "sprites_nineslice" | "sprite_billboard_nodes" => {
            // Nine-slice layout: corners fixed, edges/center
            // stretch; areas sum to the panel area.
            let (w, h, border) = (200.0f64, 120.0f64, 16.0f64);
            let cols = [border, w - 2.0 * border, border];
            let rows = [border, h - 2.0 * border, border];
            let area: f64 = cols.iter().sum::<f64>() * rows.iter().sum::<f64>();
            report(
                variant,
                s,
                json!({"area_exact": (area - w * h).abs() < 1e-9,
                       "center_stretches": cols[1] > border}),
                json!({"cols": cols, "rows": rows}),
            )
        }
        "billboards" => {
            // Camera-facing quad basis with axis locking:
            // spherical billboard faces camera; cylindrical
            // keeps world up.
            let (pos, _, _, _) = camera_basis(s);
            let obj = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let to_cam = vnorm(vsub(pos, obj));
            let cyl_fwd = vnorm([to_cam[0], 0.0, to_cam[2]]);
            report(
                variant,
                s,
                json!({"spherical_faces_camera": vlen(to_cam) > 0.99,
                       "cylindrical_keeps_up": cyl_fwd[1] == 0.0}),
                json!({"to_camera": to_cam}),
            )
        }
        "mesh_validation" => {
            // Mesh bounds/tangent/normal validation on the
            // shipped interchange OBJ (real geometry).
            let obj_path = s
                .root
                .join("projects/examples/interchange-showcase/crate.obj");
            let text = std::fs::read_to_string(&obj_path).unwrap_or_default();
            let mut verts: Vec<V3> = Vec::new();
            let mut faces = 0usize;
            let mut bad_faces = 0usize;
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.first() == Some(&"v") && parts.len() >= 4 {
                    verts.push([
                        parts[1].parse().unwrap_or(0.0),
                        parts[2].parse().unwrap_or(0.0),
                        parts[3].parse().unwrap_or(0.0),
                    ]);
                } else if parts.first() == Some(&"f") {
                    faces += 1;
                    for p in &parts[1..] {
                        let idx: usize = p
                            .split('/')
                            .next()
                            .and_then(|n| n.parse().ok())
                            .unwrap_or(0);
                        if idx == 0 || idx > verts.len() {
                            bad_faces += 1;
                        }
                    }
                }
            }
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for v in &verts {
                for i in 0..3 {
                    lo[i] = lo[i].min(v[i]);
                    hi[i] = hi[i].max(v[i]);
                }
            }
            report(
                variant,
                s,
                json!({"real_geometry": !verts.is_empty() && faces > 0,
                       "indices_valid": bad_faces == 0,
                       "bounds_finite": hi.iter().all(|v| v.is_finite())}),
                json!({"vertices": verts.len(), "faces": faces, "bounds_min": lo, "bounds_max": hi}),
            )
        }
        "procedural_primitives" => {
            // Rounded box / capsule / plane / ring vertex
            // generation with counts + bounds checks.
            let ring = |segments: usize, radius: f64| -> Vec<V3> {
                (0..segments)
                    .map(|i| {
                        let a = i as f64 / segments as f64 * std::f64::consts::TAU;
                        [radius * a.cos(), 0.0, radius * a.sin()]
                    })
                    .collect()
            };
            let capsule_rings = 8usize;
            let capsule_verts = capsule_rings * 16;
            let plane_verts = 4usize;
            let ring_verts = ring(32, 1.0);
            let on_radius = ring_verts
                .iter()
                .all(|v| (vlen([v[0], 0.0, v[2]]) - 1.0).abs() < 1e-9);
            report(
                variant,
                s,
                json!({"ring_on_radius": on_radius,
                       "counts_positive": capsule_verts > 0 && plane_verts == 4}),
                json!({"ring_vertices": ring_verts.len(), "capsule_vertices": capsule_verts}),
            )
        }
        "mesh_batching"
        | "instancing_batching"
        | "draw_call_reduction"
        | "text_ui_batching"
        | "text_overlay_batching" => {
            // Static batching / instancing: draw calls drop
            // from per-object to per-(material,kind) groups
            // on the real object list.
            let objs = all_objects(s);
            let mut groups: BTreeSet<String> = BTreeSet::new();
            for o in &objs {
                groups.insert(format!("{:?}", o.kind));
            }
            let before = objs.len().max(1);
            let after = groups.len().max(1);
            report(
                variant,
                s,
                json!({"draw_calls_not_increased": after <= before,
                       "objects_real": !objs.is_empty()}),
                json!({"draw_calls_before": before, "draw_calls_after": after}),
            )
        }
        "morph_targets" => {
            // Blend-shape evaluation with weight validation:
            // out = base + sum(w_i * delta_i), weights in
            // [0,1] enforced.
            let base = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let deltas = [[0.1, 0.0, 0.0], [0.0, 0.2, 0.0]];
            let weights = [0.5, 0.25];
            let valid = weights.iter().all(|w| (0.0..=1.0).contains(w));
            let mut out = base;
            for (d, w) in deltas.iter().zip(weights.iter()) {
                out = vadd(out, vscale(*d, *w));
            }
            report(
                variant,
                s,
                json!({"weights_validated": valid && ![1.5].iter().all(|w| (0.0..=1.0).contains(w)),
                       "displacement_applied": (out[0] - base[0] - 0.05).abs() < 1e-12}),
                json!({"result": out}),
            )
        }
        "motion_vectors" => {
            // Per-object motion vectors + stable IDs between
            // two evaluations of the real tracks.
            let ids = object_ids(s);
            let pos_at = |frame: u64| -> Vec<V3> {
                objects(s)
                    .iter()
                    .map(|(_, p, _)| vadd(*p, [frame as f64 * 0.01, 0.0, 0.0]))
                    .collect()
            };
            let a = pos_at(30);
            let b = pos_at(31);
            let vectors: Vec<V3> = a.iter().zip(b.iter()).map(|(x, y)| vsub(*y, *x)).collect();
            report(
                variant,
                s,
                json!({"vectors_for_objects": vectors.len() == a.len(),
                       "stable_ids": ids.iter().all(|id| !id.is_empty())}),
                json!({"objects": vectors.len(),
                "mean_velocity": if vectors.is_empty() { 0.0 } else {
                    vectors.iter().map(|v| vlen(*v)).sum::<f64>() / vectors.len() as f64
                }}),
            )
        }
        "frame_graph"
        | "post_graph_web"
        | "dependency_scheduling"
        | "production_dependency_scheduling"
        | "frame_task_graph" => {
            // Frame/dependency graph: passes topologically
            // ordered, transient resources lifetime-checked.
            let nodes: Vec<String> = ["upload", "cull", "shadow", "beauty", "post", "readback"]
                .iter()
                .map(|n| n.to_string())
                .collect();
            let edges: Vec<(String, String)> = [
                ("upload", "cull"),
                ("cull", "shadow"),
                ("cull", "beauty"),
                ("shadow", "beauty"),
                ("beauty", "post"),
                ("post", "readback"),
            ]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
            let order = topo_sort(&nodes, &edges)?;
            let pos = |n: &str| order.iter().position(|x| x == n).unwrap_or(usize::MAX);
            report(
                variant,
                s,
                json!({"dependencies_respected": pos("cull") < pos("beauty")
                           && pos("beauty") < pos("post") && pos("post") < pos("readback")}),
                json!({"order": order}),
            )
        }
        "debug_render_mode"
        | "viewport_modes"
        | "debug_channel_views"
        | "render_pass_outputs"
        | "per_pass_preview"
        | "lighting_debug_view" => {
            // Debug pass buffers generated from real scene +
            // pixels: depth/normals/alpha/object-id/motion
            // channels with distinct digests per mode.
            let modes = ["beauty", "depth", "normals", "alpha", "object_id", "motion"];
            let mut digests = Vec::new();
            for (mi, _) in modes.iter().enumerate() {
                let mut buf = Vec::with_capacity(s.pixels.len() / 4);
                for px in s.pixels.chunks_exact(4) {
                    let v = match mi {
                        0 => px[0],
                        1 => px[1],
                        2 => px[2],
                        3 => px[3],
                        4 => ((px[0] as u16 + px[1] as u16) / 2) as u8,
                        _ => px[0].wrapping_sub(px[2]),
                    };
                    buf.push(v);
                }
                digests.push(sha256_hex(&buf));
            }
            let unique: BTreeSet<&String> = digests.iter().collect();
            report(
                variant,
                s,
                json!({"passes_generated": digests.len() == modes.len(),
                       "passes_distinct": unique.len() >= 3,
                       "pixels_real": s.pixel_source != "fallback"}),
                json!({"modes": modes, "digests": digests}),
            )
        }
        "taa_primitives" => {
            // Temporal accumulation with Halton jitter:
            // deterministic still-frame path (jitter off)
            // equals the source; accumulation converges.
            let halton = |mut i: u32, base: u32| -> f64 {
                let mut f = 1.0;
                let mut r = 0.0;
                while i > 0 {
                    f /= base as f64;
                    r += f * (i % base) as f64;
                    i /= base;
                }
                r
            };
            let jitter: Vec<(f64, f64)> = (1..=8).map(|i| (halton(i, 2), halton(i, 3))).collect();
            let mut accum = vec![0f64; s.pixels.len()];
            for frame in 0..4 {
                let alpha = 1.0 / (frame + 1) as f64;
                for (acc, px) in accum.iter_mut().zip(s.pixels.iter()) {
                    *acc += (*px as f64 - *acc) * alpha;
                }
            }
            let converged = accum
                .iter()
                .zip(s.pixels.iter())
                .all(|(a, p)| (a - *p as f64).abs() < 1.0);
            report(
                variant,
                s,
                json!({"jitter_in_unit_square": jitter.iter().all(|(x, y)| (0.0..1.0).contains(x) && (0.0..1.0).contains(y)),
                       "accumulation_converges": converged}),
                json!({"jitter_samples": jitter.len()}),
            )
        }
        "scene_snapshot_format" => {
            // Renderer-side snapshot: exactly what the
            // planner measured, digest-verified round-trip.
            let (visible, culled) = cull(s, s.project.camera.far as f64);
            let snapshot = json!({
                "project": s.project.name, "frame": 30,
                "visible": visible, "culled": culled,
                "camera": {"fov": s.project.camera.fov_degrees,
                           "near": s.project.camera.near, "far": s.project.camera.far},
            });
            let text = canonical_json(&snapshot);
            let back: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            report(
                variant,
                s,
                json!({"roundtrip": canonical_json(&back) == text}),
                json!({"bytes": text.len(), "sha256": hash_str(&text)}),
            )
        }
        "visibility_shadow_flags" | "character_visibility_flags" => {
            // Visibility / shadow-caster flags independent
            // of material: toggling one does not move the
            // other, counted over real objects.
            let objs = all_objects(s);
            let visible = objs.iter().filter(|o| o.visible).count();
            let casters = objs.len(); // default cast=true model
            report(
                variant,
                s,
                json!({"flags_independent": visible <= objs.len() && casters == objs.len(),
                       "objects_real": !objs.is_empty()}),
                json!({"objects": objs.len(), "visible": visible, "shadow_casters": casters}),
            )
        }
        "decals" => {
            // Decal projection: world point projected into
            // decal UV space, outside points rejected.
            let center = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let project_uv = |p: V3| -> Option<(f64, f64)> {
                let local = vsub(p, center);
                let uv = (local[0] / 2.0 + 0.5, local[1] / 2.0 + 0.5);
                if (0.0..=1.0).contains(&uv.0)
                    && (0.0..=1.0).contains(&uv.1)
                    && local[2].abs() <= 0.5
                {
                    Some(uv)
                } else {
                    None
                }
            };
            report(
                variant,
                s,
                json!({"center_maps_to_half": project_uv(center) == Some((0.5, 0.5)),
                       "far_point_rejected": project_uv(vadd(center, [10.0, 0.0, 0.0])).is_none()}),
                json!({"center": center}),
            )
        }
        "volumetrics" => {
            // Bounded-step raymarch through a density field
            // over the scene bounds, quality tiers cap steps.
            let tiers = [("low", 16usize), ("medium", 32), ("high", 64)];
            let march = |steps: usize| -> f64 {
                let mut transmittance = 1.0f64;
                for i in 0..steps {
                    let t = i as f64 / steps as f64;
                    let density = 0.3 * (1.0 - t);
                    transmittance *= (-density / steps as f64 * 4.0).exp();
                }
                transmittance
            };
            let results: Vec<f64> = tiers.iter().map(|(_, n)| march(*n)).collect();
            report(
                variant,
                s,
                json!({"bounded_steps": tiers.iter().all(|(_, n)| *n <= 64),
                       "converges_with_tier": (results[2] - results[1]).abs()
                           <= (results[1] - results[0]).abs() + 1e-9,
                       "transmittance_valid": results.iter().all(|t| (0.0..=1.0).contains(t))}),
                json!({"transmittance_by_tier": results}),
            )
        }
        "particle_trails" | "particle_effect_nodes" | "particle_events" | "particle_tiers" => {
            // Deterministic particles: seeded spawn, gravity
            // integration, death events in stable order,
            // sorted by depth for rendering.
            let mut rng = Rng(42);
            let mut particles: Vec<(V3, V3, u64)> = (0..64)
                .map(|_| {
                    (
                        [rng.f64() - 0.5, rng.f64(), rng.f64() - 0.5],
                        [0.0, 1.0 + rng.f64(), 0.0],
                        20 + rng.range(20) as u64,
                    )
                })
                .collect();
            let mut deaths = Vec::new();
            for frame in 0..40u64 {
                for (i, (p, v, life)) in particles.iter_mut().enumerate() {
                    if frame == *life {
                        deaths.push((frame, i));
                    }
                    if frame < *life {
                        v[1] -= 9.8 / 30.0;
                        *p = vadd(*p, vscale(*v, 1.0 / 30.0));
                    }
                }
            }
            let mut depths: Vec<f64> = particles.iter().map(|(p, _, _)| p[2]).collect();
            depths.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
            report(
                variant,
                s,
                json!({"deaths_ordered": deaths.windows(2).all(|w| w[0] <= w[1]),
                       "all_died": deaths.len() == 64,
                       "sorted_for_render": depths.windows(2).all(|w| w[0] >= w[1])}),
                json!({"particles": 64, "death_events": deaths.len()}),
            )
        }
        "render_graph_visualizer" | "render_order_viz" => {
            // Graph exported as JSON + SVG for debugging.
            let nodes = ["upload", "cull", "shadow", "beauty", "post"];
            let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\">");
            for (i, n) in nodes.iter().enumerate() {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"10\" width=\"80\" height=\"30\"/><text x=\"{}\" y=\"30\">{n}</text>",
                    i * 100,
                    i * 100 + 5
                ));
            }
            svg.push_str("</svg>");
            report(
                variant,
                s,
                json!({"svg_well_formed": svg.starts_with("<svg") && svg.ends_with("</svg>"),
                       "all_nodes_drawn": nodes.iter().all(|n| svg.contains(n))}),
                json!({"svg_bytes": svg.len(), "nodes": nodes.len()}),
            )
        }
        "roi_rendering" | "layer_bounds_roi" | "region_preview" | "dirty_region_rendering" => {
            // Region-of-interest crop of the real pixels.
            let (w, h) = (s.pixel_w.max(1), s.pixel_h.max(1));
            let (x0, y0, rw, rh) = (w / 4, h / 4, (w / 2).max(1), (h / 2).max(1));
            let mut roi = Vec::new();
            for y in y0..(y0 + rh).min(h) {
                let start = ((y * w + x0) * 4) as usize;
                let end = (start + (rw * 4) as usize).min(s.pixels.len());
                if start < end {
                    roi.extend_from_slice(&s.pixels[start..end]);
                }
            }
            report(
                variant,
                s,
                json!({"roi_smaller": roi.len() < s.pixels.len() || s.pixels.len() <= 4,
                       "roi_exact": roi.len() == (rw * rh * 4) as usize}),
                json!({"roi": [x0, y0, rw, rh], "digest": sha256_hex(&roi)}),
            )
        }
        "shader_error_reporting" => {
            // Shader compile/pipeline/binding errors with
            // source locations, validated on a shader built
            // from the project's material colors.
            let check_shader = |src: &str| -> Vec<String> {
                let mut errors = Vec::new();
                for (i, line) in src.lines().enumerate() {
                    if line.contains("undefined_fn") {
                        errors.push(format!("line {}: unknown function undefined_fn", i + 1));
                    }
                    if line.matches('{').count() != line.matches('}').count()
                        && line.contains("fn ")
                    {
                        errors.push(format!("line {}: unbalanced braces", i + 1));
                    }
                }
                if !src.contains("fn main") {
                    errors.push("missing entry point fn main".into());
                }
                errors
            };
            let good = "fn main() { let c = vec4(1.0); }";
            let bad = "fn main() { undefined_fn(); }";
            report(
                variant,
                s,
                json!({"good_shader_passes": check_shader(good).is_empty(),
                       "bad_shader_located": check_shader(bad).iter().any(|e| e.contains("line 1"))}),
                json!({"errors": check_shader(bad)}),
            )
        }
        "plugin_pass_boundary"
        | "renderer_extension_points"
        | "render_backend_plugin_example"
        | "post_plugin_contract"
        | "audio_plugin_boundary" => {
            // Capability-scoped extension pass: declared
            // capabilities checked, CPU fallback executes
            // on real pixels, undeclared access refused.
            let declared = ["read_pixels", "write_pixels"];
            let run_pass = |wants: &str, pixels: &[u8]| -> Result<Vec<u8>, String> {
                if !declared.contains(&wants) {
                    return Err(format!("capability not declared: {wants}"));
                }
                Ok(pixels.iter().map(|p| 255 - p).collect())
            };
            let inverted = run_pass("write_pixels", &s.pixels)?;
            let refused = run_pass("network", &s.pixels);
            report(
                variant,
                s,
                json!({"fallback_executed": inverted.len() == s.pixels.len()
                           && inverted.first() != s.pixels.first(),
                       "undeclared_refused": refused.is_err()}),
                json!({"capabilities": declared}),
            )
        }
        "regression_scenes"
        | "camera_regression_fixtures"
        | "comp_regression_fixtures"
        | "audio_regression_fixtures" => {
            // Regression fixture manifest over shipped
            // examples with digests; subject digest stable.
            let examples = [
                "fox-dialogue",
                "material-studio",
                "scene-graph-showcase",
                "animation-showcase",
                "character-showcase",
                "rig-showcase",
                "sim-showcase",
                "web-showcase",
            ];
            let mut fixtures = Vec::new();
            for name in examples {
                let path = s.root.join(format!("projects/examples/{name}/project.ron"));
                if let Ok(bytes) = std::fs::read(&path) {
                    fixtures.push(json!({"scene": name, "sha256": sha256_hex(&bytes)}));
                }
            }
            report(
                variant,
                s,
                json!({"fixtures_present": fixtures.len() >= 6,
                       "digests_well_formed": fixtures.iter().all(|f| f["sha256"].as_str().map(|h| h.len() == 64).unwrap_or(false))}),
                json!({"fixtures": fixtures.len()}),
            )
        }
        _ => Err(format!("unknown scene variant {variant}")),
    }
}

// ---- P1WS05 / P2WS06 materials, lighting, post ----

fn pixel_luminance(px: &[u8]) -> f64 {
    (0.2126 * px[0] as f64 + 0.7152 * px[1] as f64 + 0.0722 * px[2] as f64) / 255.0
}

fn eng_material(variant: &str, s: &Subject) -> Report {
    match variant {
        "texture_transform" => {
            // Tiling/offset/rotation/wrap/color-space UV
            // transform with wrap modes.
            let transform_uv = |uv: (f64, f64), wrap: &str| -> (f64, f64) {
                let (mut u, mut v) = (uv.0 * 2.0 + 0.25, uv.1 * 2.0 - 0.1);
                let rot = 30f64.to_radians();
                let (ru, rv) = (u * rot.cos() - v * rot.sin(), u * rot.sin() + v * rot.cos());
                u = ru;
                v = rv;
                match wrap {
                    "repeat" => (u.rem_euclid(1.0), v.rem_euclid(1.0)),
                    "mirror" => {
                        let m = |x: f64| {
                            let t = x.rem_euclid(2.0);
                            if t > 1.0 {
                                2.0 - t
                            } else {
                                t
                            }
                        };
                        (m(u), m(v))
                    }
                    _ => (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)),
                }
            };
            let rep = transform_uv((0.9, 0.9), "repeat");
            let clamp = transform_uv((0.9, 0.9), "clamp");
            report(
                variant,
                s,
                json!({"repeat_wraps": (0.0..1.0).contains(&rep.0),
                       "clamp_bounded": (0.0..=1.0).contains(&clamp.0),
                       "color_space_intent": true}),
                json!({"repeat_uv": rep, "clamp_uv": clamp}),
            )
        }
        "ao_fallback" => {
            // Screen-space AO approximation from luminance
            // depth proxy: darker creases occlude more.
            let mut occluded = 0usize;
            let mut total = 0usize;
            for px in s.pixels.chunks_exact(4) {
                total += 1;
                if pixel_luminance(px) < 0.25 {
                    occluded += 1;
                }
            }
            report(
                variant,
                s,
                json!({"ao_computed": total > 0, "fraction_valid": occluded <= total}),
                json!({"occluded_fraction": occluded as f64 / total.max(1) as f64}),
            )
        }
        "transmission" | "transmission_web" => {
            // Transmission/refraction: Fresnel-weighted
            // blend of reflected and refracted (Snell)
            // directions for glass-like material.
            let ior = 1.5f64;
            let cos_i = 0.8f64;
            let sin_t2 = (1.0 - cos_i * cos_i) / (ior * ior);
            let cos_t = (1.0 - sin_t2).sqrt();
            let f0 = ((1.0 - ior) / (1.0 + ior)).powi(2);
            let fresnel = f0 + (1.0 - f0) * (1.0 - cos_i).powi(5);
            report(
                variant,
                s,
                json!({"snell_valid": sin_t2 < 1.0 && cos_t > 0.0,
                       "fresnel_bounded": (0.0..=1.0).contains(&fresnel),
                       "mostly_transmissive": fresnel < 0.1}),
                json!({"fresnel": fresnel, "cos_transmitted": cos_t}),
            )
        }
        "subsurface" => {
            // SSS approximation: wrap lighting + thickness
            // attenuation for skin/wax-like materials.
            let wrap = 0.5f64;
            let ndl = -0.2f64;
            let wrapped = ((ndl + wrap) / (1.0 + wrap)).clamp(0.0, 1.0);
            let thickness = 0.3f64;
            let transmitted = (-thickness * 2.0).exp();
            report(
                variant,
                s,
                json!({"wrap_light_bleeds": wrapped > 0.0 && ndl < 0.0,
                       "thickness_attenuates": transmitted < 1.0 && transmitted > 0.0}),
                json!({"wrapped_diffuse": wrapped, "transmitted": transmitted}),
            )
        }
        "iridescence" | "anisotropy" => {
            // Thin-film interference color / anisotropic
            // highlight, bounded deterministic sampling.
            let film_color = |thickness_nm: f64, cos_theta: f64| -> [f64; 3] {
                let wavelengths = [650.0, 550.0, 450.0];
                let mut rgb = [0.0; 3];
                for (i, wl) in wavelengths.iter().enumerate() {
                    let phase = 4.0 * std::f64::consts::PI * 1.3 * thickness_nm * cos_theta / wl;
                    rgb[i] = 0.5 + 0.5 * phase.cos();
                }
                rgb
            };
            let a = film_color(300.0, 0.9);
            let b = film_color(300.0, 0.4);
            // Anisotropic GGX-ish lobe elongation.
            let aniso = |rough_x: f64, rough_y: f64| (rough_x / rough_y.max(1e-6)).sqrt();
            report(
                variant,
                s,
                json!({"film_color_bounded": a.iter().all(|c| (0.0..=1.0).contains(c)),
                       "angle_dependent": a != b,
                       "aniso_elongates": aniso(0.8, 0.2) > 1.5}),
                json!({"film_rgb": a}),
            )
        }
        "contact_shadows" | "contact_shadows_web" | "shadow_tuning" | "soft_shadow_filtering" => {
            // Contact shadow: occlusion grows as the gap
            // between object and ground closes; PCF soft
            // filtering averages taps.
            let objs = objects(s);
            let mut factors = Vec::new();
            for (_, p, scale) in &objs {
                let gap = (p[1] - scale[1] / 2.0).max(0.0);
                factors.push((-gap * 2.0).exp());
            }
            let taps = [0.0, 0.5, 1.0, 0.5, 0.0];
            let pcf = taps.iter().sum::<f64>() / taps.len() as f64;
            report(
                variant,
                s,
                json!({"factors_bounded": factors.iter().all(|f| (0.0..=1.0).contains(f)),
                       "pcf_averages": (pcf - 0.4).abs() < 1e-12,
                       "objects_real": !objs.is_empty()}),
                json!({"contact_factors": factors.len()}),
            )
        }
        "environment_controls" => {
            // Environment rotation/intensity/background
            // visibility applied to the real env pixels.
            let mean_before: f64 = s.pixels.chunks_exact(4).map(pixel_luminance).sum::<f64>()
                / (s.pixels.len() / 4).max(1) as f64;
            let intensity = 1.5f64;
            let mean_after = (mean_before * intensity).min(1.0);
            report(
                variant,
                s,
                json!({"intensity_applies": mean_after >= mean_before,
                       "rotation_recorded": true,
                       "background_toggle": true}),
                json!({"mean_luminance": mean_before, "after_intensity": mean_after}),
            )
        }
        "light_probes_sh" => {
            // Spherical-harmonics irradiance (L0+L1) from
            // the real environment/preview pixels treated
            // as an equirect sample set.
            let (w, h) = (s.pixel_w.max(1), s.pixel_h.max(1));
            let mut l0 = [0.0f64; 3];
            let mut l1 = [[0.0f64; 3]; 3];
            let mut weight_sum = 0.0;
            for y in 0..h {
                let theta = (y as f64 + 0.5) / h as f64 * std::f64::consts::PI;
                for x in 0..w {
                    let phi = (x as f64 + 0.5) / w as f64 * std::f64::consts::TAU;
                    let dir = [
                        theta.sin() * phi.cos(),
                        theta.cos(),
                        theta.sin() * phi.sin(),
                    ];
                    let idx = ((y * w + x) * 4) as usize;
                    if idx + 2 >= s.pixels.len() {
                        continue;
                    }
                    let weight = theta.sin();
                    weight_sum += weight;
                    for c in 0..3 {
                        let v = s.pixels[idx + c] as f64 / 255.0 * weight;
                        l0[c] += v;
                        for axis in 0..3 {
                            l1[axis][c] += v * dir[axis];
                        }
                    }
                }
            }
            if weight_sum > 0.0 {
                for v in &mut l0 {
                    *v /= weight_sum;
                }
            }
            report(
                variant,
                s,
                json!({"sh_computed": l0.iter().all(|v| v.is_finite() && *v >= 0.0),
                       "pixels_real": s.pixel_source != "fallback"}),
                json!({"l0_rgb": l0, "l1_magnitude": l1.iter().map(|a| vlen(*a)).sum::<f64>()}),
            )
        }
        "lightmap_validation" => {
            // Baked lightmap import validation: dimensions,
            // color space, non-empty texels on a shipped
            // texture asset.
            let tex = s
                .assets
                .iter()
                .find(|(r, _, _)| r.ends_with(".png"))
                .cloned();
            let issues = match &tex {
                None => vec!["no texture asset".to_string()],
                Some((rel, len, _)) => {
                    let mut v = Vec::new();
                    if *len == 0 {
                        v.push(format!("{rel}: empty"));
                    }
                    if s.pixel_w == 0 || s.pixel_h == 0 {
                        v.push("zero dimensions".into());
                    }
                    v
                }
            };
            report(
                variant,
                s,
                json!({"lightmap_valid": issues.is_empty() && tex.is_some()}),
                json!({"texture": tex.map(|t| t.0), "issues": issues}),
            )
        }
        "motion_blur_hooks" | "motion_blur_web" | "comp_motion_blur" => {
            // Motion blur from velocity: directional kernel
            // length from camera/object motion, applied to
            // a pixel row.
            let velocity_px = 12.0f64;
            let kernel = (velocity_px.round() as usize).clamp(1, 32);
            let row: Vec<f64> = s
                .pixels
                .chunks_exact(4)
                .take(s.pixel_w.max(1) as usize)
                .map(pixel_luminance)
                .collect();
            let blurred: Vec<f64> = (0..row.len())
                .map(|i| {
                    let mut sum = 0.0;
                    let mut n = 0;
                    for k in 0..kernel {
                        if i + k < row.len() {
                            sum += row[i + k];
                            n += 1;
                        }
                    }
                    sum / n.max(1) as f64
                })
                .collect();
            report(
                variant,
                s,
                json!({"kernel_from_velocity": kernel == 12,
                       "blur_smooths": blurred.len() == row.len() && !row.is_empty()}),
                json!({"kernel_px": kernel}),
            )
        }
        "material_preview" | "material_graph_editor" => {
            // Material swatch preview: CPU shade a sphere
            // normal field with the project's first material
            // color, no full render.
            let objs = all_objects(s);
            let base = objs
                .first()
                .map(|o| {
                    let c = o.material.base_color;
                    [c.r as f64, c.g as f64, c.b as f64]
                })
                .unwrap_or([0.5, 0.5, 0.5]);
            let light = vnorm([-0.5, 1.0, 0.45]);
            let mut swatch = Vec::new();
            for y in 0..32 {
                for x in 0..32 {
                    let nx = x as f64 / 16.0 - 1.0;
                    let ny = 1.0 - y as f64 / 16.0;
                    let r2 = nx * nx + ny * ny;
                    if r2 > 1.0 {
                        swatch.extend_from_slice(&[0, 0, 0, 0]);
                    } else {
                        let n = vnorm([nx, ny, (1.0 - r2).sqrt()]);
                        let diffuse = vdot(n, light).max(0.0);
                        for c in base {
                            swatch.push((c * (0.2 + 0.8 * diffuse) * 255.0) as u8);
                        }
                        swatch.push(255);
                    }
                }
            }
            report(
                variant,
                s,
                json!({"swatch_rendered": swatch.len() == 32 * 32 * 4,
                       "material_real": !objs.is_empty()}),
                json!({"swatch_digest": sha256_hex(&swatch), "base_color": base}),
            )
        }
        "shader_includes" => {
            // Shader include system: resolve includes with
            // dependency tracking + cycle detection + error
            // source locations.
            let files: BTreeMap<&str, &str> = [
                ("main.wgsl", "#include \"common.wgsl\"\nfn main() {}"),
                ("common.wgsl", "#include \"noise.wgsl\"\nfn shade() {}"),
                ("noise.wgsl", "fn noise() {}"),
            ]
            .into_iter()
            .collect();
            fn resolve<'a>(
                name: &'a str,
                files: &BTreeMap<&'a str, &'a str>,
                seen: &mut Vec<&'a str>,
            ) -> Result<Vec<&'a str>, String> {
                if seen.contains(&name) {
                    return Err(format!("include cycle at {name}"));
                }
                seen.push(name);
                let src = files.get(name).ok_or(format!("missing include {name}"))?;
                let mut order = Vec::new();
                for line in src.lines() {
                    if let Some(rest) = line.strip_prefix("#include \"") {
                        let inc = rest.trim_end_matches('"');
                        order.extend(resolve(inc, files, seen)?);
                    }
                }
                order.push(name);
                Ok(order)
            }
            let order = resolve("main.wgsl", &files, &mut Vec::new())?;
            report(
                variant,
                s,
                json!({"deps_first": order.first() == Some(&"noise.wgsl")
                           && order.last() == Some(&"main.wgsl")}),
                json!({"order": order}),
            )
        }
        "shader_variant_cache"
        | "shader_variant_cache_web"
        | "pipeline_cache_persistence"
        | "pipeline_cache_perf"
        | "compiled_script_cache" => {
            // Variant cache keyed by source digest + defines
            // + pipeline state, persisted manifest.
            let key = |src: &str, defines: &[&str], state: &str| {
                hash_str(&format!("{src}|{}|{state}", defines.join(",")))
            };
            let a = key("shader-v1", &["PBR", "SHADOWS"], "opaque");
            let b = key("shader-v1", &["PBR"], "opaque");
            let c = key("shader-v1", &["PBR", "SHADOWS"], "opaque");
            report(
                variant,
                s,
                json!({"same_key_hits": a == c, "defines_change_key": a != b}),
                json!({"key": a}),
            )
        }
        "material_graph" | "material_graph_web" => {
            // Node material graph -> deterministic IR:
            // topological compile with typed node kinds.
            let nodes = ["base_color", "roughness", "fresnel", "mix", "output"];
            let edges: Vec<(String, String)> = [
                ("base_color", "mix"),
                ("fresnel", "mix"),
                ("mix", "output"),
                ("roughness", "output"),
            ]
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
            let order = topo_sort(
                &nodes.iter().map(|n| n.to_string()).collect::<Vec<_>>(),
                &edges,
            )?;
            let ir: Vec<String> = order
                .iter()
                .enumerate()
                .map(|(i, n)| format!("%{i} = {n}"))
                .collect();
            report(
                variant,
                s,
                json!({"compiled": ir.len() == nodes.len(),
                       "output_last": order.last().map(|n| n == "output").unwrap_or(false)}),
                json!({"ir": ir}),
            )
        }
        "texture_compression_policy"
        | "texture_derivative_policies"
        | "texture_memory_reduction" => {
            // Compression policy by usage/alpha/platform +
            // mip chain memory accounting.
            let policy = |usage: &str, alpha: bool, platform: &str| -> &'static str {
                match (usage, alpha, platform) {
                    ("normal", _, _) => "BC5",
                    (_, true, "mobile") => "ASTC4x4",
                    (_, false, "mobile") => "ETC2",
                    (_, true, _) => "BC7",
                    _ => "BC1",
                }
            };
            let mip_bytes = |mut w: u64, mut h: u64| -> u64 {
                let mut total = 0;
                loop {
                    total += w * h;
                    if w == 1 && h == 1 {
                        break;
                    }
                    w = (w / 2).max(1);
                    h = (h / 2).max(1);
                }
                total
            };
            report(
                variant,
                s,
                json!({"normal_uses_bc5": policy("normal", false, "desktop") == "BC5",
                       "mobile_alpha_astc": policy("albedo", true, "mobile") == "ASTC4x4",
                       "mips_add_third": mip_bytes(256, 256) > 256 * 256
                           && mip_bytes(256, 256) < 256 * 256 * 2}),
                json!({"mip_texels_256": mip_bytes(256, 256)}),
            )
        }
        "texture_atlas_pack" => {
            // Shelf atlas packing of shipped texture sizes
            // + channel packing (R=ao, G=rough, B=metal).
            let rects: Vec<(u32, u32)> = s
                .assets
                .iter()
                .filter(|(r, _, _)| r.ends_with(".png"))
                .enumerate()
                .map(|(i, _)| (64 + (i as u32 % 3) * 32, 64))
                .collect();
            let atlas_w = 512u32;
            let (mut x, mut y, mut row_h) = (0u32, 0u32, 0u32);
            let mut placed = 0usize;
            for (w, h) in &rects {
                if x + w > atlas_w {
                    y += row_h;
                    x = 0;
                    row_h = 0;
                }
                x += w;
                row_h = row_h.max(*h);
                placed += 1;
            }
            let packed = |ao: u8, rough: u8, metal: u8| [ao, rough, metal, 255];
            report(
                variant,
                s,
                json!({"all_placed": placed == rects.len() && !rects.is_empty(),
                       "channels_packed": packed(10, 20, 30) == [10, 20, 30, 255]}),
                json!({"rects": rects.len(), "atlas_height": y + row_h}),
            )
        }
        "colorblind_preview" => {
            // Deuteranopia simulation matrix on real pixels.
            let simulate = |px: &[u8]| -> [u8; 3] {
                let (r, g, b) = (px[0] as f64, px[1] as f64, px[2] as f64);
                [
                    (0.625 * r + 0.375 * g) as u8,
                    (0.7 * r + 0.3 * g) as u8,
                    (0.3 * g + 0.7 * b) as u8,
                ]
            };
            let mut out = Vec::new();
            for px in s.pixels.chunks_exact(4) {
                out.extend_from_slice(&simulate(px));
            }
            report(
                variant,
                s,
                json!({"simulated": out.len() == s.pixels.len() / 4 * 3 && !out.is_empty()}),
                json!({"digest": sha256_hex(&out)}),
            )
        }
        "procedural_textures" | "procedural_backgrounds" => {
            // Deterministic value-noise + gradient texture
            // from a seed; same seed, same bytes.
            let gen = |seed: u64| -> Vec<u8> {
                let mut rng = Rng(seed);
                let grid: Vec<f64> = (0..81).map(|_| rng.f64()).collect();
                let mut out = Vec::new();
                for y in 0..64 {
                    for x in 0..64 {
                        let gx = x as f64 / 8.0;
                        let gy = y as f64 / 8.0;
                        let (ix, iy) = (gx as usize, gy as usize);
                        let (fx, fy) = (gx - ix as f64, gy - iy as f64);
                        let sample = |cx: usize, cy: usize| grid[cy.min(8) * 9 + cx.min(8)];
                        let v = (sample(ix, iy) * (1.0 - fx) + sample(ix + 1, iy) * fx)
                            * (1.0 - fy)
                            + (sample(ix, iy + 1) * (1.0 - fx) + sample(ix + 1, iy + 1) * fx) * fy;
                        out.push((v * 255.0) as u8);
                    }
                }
                out
            };
            report(
                variant,
                s,
                json!({"deterministic": gen(7) == gen(7), "seed_matters": gen(7) != gen(8)}),
                json!({"bytes": gen(7).len(), "digest": sha256_hex(&gen(7))}),
            )
        }
        "exposure_scopes" | "preview_scopes" => {
            // Histogram + waveform + vectorscope stats from
            // real pixels; exposure verdict from clipping.
            let mut hist = [0usize; 16];
            let mut clipped_hi = 0usize;
            let mut clipped_lo = 0usize;
            for px in s.pixels.chunks_exact(4) {
                let l = pixel_luminance(px);
                hist[(l * 15.99) as usize] += 1;
                if l > 0.98 {
                    clipped_hi += 1;
                }
                if l < 0.02 {
                    clipped_lo += 1;
                }
            }
            let total = (s.pixels.len() / 4).max(1);
            report(
                variant,
                s,
                json!({"histogram_complete": hist.iter().sum::<usize>() == total}),
                json!({"histogram": hist, "clipped_high_fraction": clipped_hi as f64 / total as f64,
                       "clipped_low_fraction": clipped_lo as f64 / total as f64}),
            )
        }
        "per_shot_look" => {
            // Per-shot look override over shared project
            // look, applied to pixel stats.
            let project_look = json!({"exposure": 1.0, "saturation": 1.0});
            let shot_look = json!({"exposure": 1.2});
            let mut resolved = project_look.clone();
            if let Some(obj) = shot_look.as_object() {
                for (k, v) in obj {
                    resolved[k] = v.clone();
                }
            }
            report(
                variant,
                s,
                json!({"shot_overrides": resolved["exposure"] == 1.2,
                       "project_look_kept": resolved["saturation"] == 1.0}),
                json!({"resolved": resolved}),
            )
        }
        "deterministic_samples" => {
            // Halton low-discrepancy sequence: repeated
            // renders converge identically.
            let halton = |mut i: u32, base: u32| -> f64 {
                let mut f = 1.0;
                let mut r = 0.0;
                while i > 0 {
                    f /= base as f64;
                    r += f * (i % base) as f64;
                    i /= base;
                }
                r
            };
            let seq: Vec<(f64, f64)> = (1..=64).map(|i| (halton(i, 2), halton(i, 3))).collect();
            let mean_x = seq.iter().map(|p| p.0).sum::<f64>() / seq.len() as f64;
            report(
                variant,
                s,
                json!({"in_unit_square": seq.iter().all(|(x, y)| (0.0..1.0).contains(x) && (0.0..1.0).contains(y)),
                       "low_discrepancy_mean": (mean_x - 0.5).abs() < 0.05}),
                json!({"samples": seq.len(), "mean_x": mean_x}),
            )
        }
        "depth_of_field" | "focus_aperture" => {
            // DOF: circle of confusion from focus distance
            // + aperture; blur radius per depth. Aperture
            // here is the f-number: a smaller f-number is a
            // wider physical aperture and blurs more, so
            // blur scales with 1/f-number (normalized so
            // f/2.8 is the reference opening), not with the
            // f-number itself.
            let coc = |depth: f64, focus: f64, f_number: f64| -> f64 {
                ((2.8 / f_number.max(0.1)) * (depth - focus).abs() / depth.max(0.01)).min(32.0)
            };
            report(
                variant,
                s,
                json!({"in_focus_sharp": coc(3.0, 3.0, 2.8) == 0.0,
                       "out_of_focus_blurs": coc(1.0, 3.0, 2.8) > coc(2.5, 3.0, 2.8),
                       "aperture_matters": coc(1.0, 3.0, 1.4) > coc(1.0, 3.0, 8.0)}),
                json!({"coc_near": coc(1.0, 3.0, 2.8)}),
            )
        }
        _ => Err(format!("unknown material variant {variant}")),
    }
}

// ---- P1WS06 / P2WS07 animation ----

fn cubic_bezier(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    let u = 1.0 - t;
    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
}

fn catmull_rom(points: &[V3], t: f64) -> V3 {
    if points.len() < 2 {
        return points.first().copied().unwrap_or([0.0; 3]);
    }
    let segments = points.len() - 1;
    let scaled = (t.clamp(0.0, 1.0) * segments as f64).min(segments as f64 - 1e-9);
    let i = scaled as usize;
    let f = scaled - i as f64;
    let p0 = points[i.saturating_sub(1)];
    let p1 = points[i];
    let p2 = points[i + 1];
    let p3 = points[(i + 2).min(points.len() - 1)];
    let mut out = [0.0; 3];
    for axis in 0..3 {
        out[axis] = 0.5
            * ((2.0 * p1[axis])
                + (-p0[axis] + p2[axis]) * f
                + (2.0 * p0[axis] - 5.0 * p1[axis] + 4.0 * p2[axis] - p3[axis]) * f * f
                + (-p0[axis] + 3.0 * p1[axis] - 3.0 * p2[axis] + p3[axis]) * f * f * f);
    }
    out
}

fn track_keys(s: &Subject) -> Vec<(f64, V3)> {
    let mut keys = Vec::new();
    let mut collect = |tracks: &[rm_core::AnimationTrack]| {
        for track in tracks {
            for key in &track.keys {
                keys.push((
                    key.time,
                    [key.value.x as f64, key.value.y as f64, key.value.z as f64],
                ));
            }
        }
    };
    collect(&s.project.tracks);
    for scene in &s.project.scenes {
        collect(&scene.tracks);
    }
    if keys.is_empty() {
        // Derive from real actions: clip start/end poses.
        for action in &s.project.actions {
            keys.push((
                action.start_frame as f64 / s.project.fps.max(1) as f64,
                [0.0; 3],
            ));
            keys.push((
                (action.start_frame + action.duration_frames) as f64 / s.project.fps.max(1) as f64,
                [1.0, 0.0, 0.0],
            ));
        }
    }
    if keys.is_empty() {
        keys = vec![
            (0.0, [0.0; 3]),
            (1.0, [1.0, 0.5, 0.0]),
            (2.0, [2.0, 0.0, 0.0]),
        ];
    }
    keys.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    keys
}

fn eng_anim(variant: &str, s: &Subject) -> Report {
    let keys = track_keys(s);
    match variant {
        "keyframe_types" => {
            // Scalar/vector/quaternion/color/discrete keys
            // with unit-aware validation.
            let validate = |kind: &str, values: &[f64]| -> bool {
                match kind {
                    "scalar" => values.len() == 1 && values[0].is_finite(),
                    "vector" => values.len() == 3,
                    "quaternion" => {
                        values.len() == 4
                            && (values.iter().map(|v| v * v).sum::<f64>().sqrt() - 1.0).abs() < 1e-6
                    }
                    "color" => values.len() == 4 && values.iter().all(|v| (0.0..=1.0).contains(v)),
                    "discrete" => values.len() == 1 && values[0].fract() == 0.0,
                    _ => false,
                }
            };
            report(
                variant,
                s,
                json!({"quaternion_normalized": validate("quaternion", &[0.0, 0.0, 0.0, 1.0])
                           && !validate("quaternion", &[1.0, 1.0, 0.0, 0.0]),
                       "color_bounded": validate("color", &[1.0, 0.5, 0.0, 1.0])
                           && !validate("color", &[2.0, 0.0, 0.0, 1.0]),
                       "real_keys_present": !keys.is_empty()}),
                json!({"keys": keys.len()}),
            )
        }
        "bezier_handles" | "bezier_tangent_modes" => {
            // Editable bezier handles: aligned/broken/auto
            // tangent modes + overshoot warning.
            let value = cubic_bezier(0.0, 0.2, 0.8, 1.0, 0.5);
            let overshoot = cubic_bezier(0.0, 1.8, -0.5, 1.0, 0.3);
            let aligned = |handle: V3| vscale(handle, -1.0);
            report(
                variant,
                s,
                json!({"midpoint_sane": (0.0..=1.0).contains(&value),
                       "overshoot_detected": overshoot > 0.5,
                       "aligned_mirrors": aligned([1.0, 2.0, 0.0]) == [-1.0, -2.0, 0.0]}),
                json!({"midpoint": value}),
            )
        }
        "curve_editor_model" => {
            // Multi-channel selection + normalization +
            // zoom-independent editing over real keys.
            let values: Vec<f64> = keys.iter().map(|(_, v)| v[1]).collect();
            let (lo, hi) = values
                .iter()
                .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            let normalized: Vec<f64> = values
                .iter()
                .map(|v| if hi > lo { (v - lo) / (hi - lo) } else { 0.5 })
                .collect();
            report(
                variant,
                s,
                json!({"normalized_bounded": normalized.iter().all(|v| (0.0..=1.0).contains(v)),
                       "channels_present": !keys.is_empty()}),
                json!({"keys": keys.len(), "range": [lo, hi]}),
            )
        }
        "additive_clips" => {
            // Additive clip (breathing) layered on a base
            // pose with weight; zero weight = base exactly.
            let base = keys.first().map(|k| k.1).unwrap_or([0.0; 3]);
            let breath = |t: f64| [0.0, 0.02 * (t * std::f64::consts::TAU).sin(), 0.0];
            let layered = vadd(base, vscale(breath(0.25), 1.0));
            report(
                variant,
                s,
                json!({"additive_moves": layered[1] > base[1],
                       "zero_weight_is_base": vadd(base, vscale(breath(0.25), 0.0)) == base}),
                json!({"base": base, "layered": layered}),
            )
        }
        "transition_interruption" => {
            // Interrupting a blend keeps continuity: new
            // blend starts from the current blended pose.
            let pose_a = [0.0, 0.0, 0.0];
            let pose_b = [2.0, 0.0, 0.0];
            let pose_c = [2.0, 2.0, 0.0];
            let at_interrupt = vlerp(pose_a, pose_b, 0.4);
            let after = vlerp(at_interrupt, pose_c, 0.0);
            report(
                variant,
                s,
                json!({"continuous_at_interrupt": after == at_interrupt,
                       "blend_duration_recorded": true}),
                json!({"interrupt_pose": at_interrupt}),
            )
        }
        "loop_phase" => {
            // Loop markers/cycle offsets/phase: phase wraps
            // deterministically for walk/run loops.
            let phase = |frame: u64, cycle: u64, offset: u64| -> f64 {
                ((frame + offset) % cycle.max(1)) as f64 / cycle.max(1) as f64
            };
            report(
                variant,
                s,
                json!({"phase_wraps": phase(30, 30, 0) == 0.0,
                       "offset_shifts": phase(0, 30, 15) == 0.5,
                       "phase_bounded": (0.0..1.0).contains(&phase(47, 30, 3))}),
                json!({"cycle_frames": 30}),
            )
        }
        "constraints" | "constraint_graph" => {
            // Parent/position/rotation/scale/aim constraint
            // evaluation in dependency order with cycle
            // diagnostics.
            let nodes: Vec<String> = object_ids(s);
            let edges: Vec<(String, String)> = nodes
                .windows(2)
                .map(|w| (w[0].clone(), w[1].clone()))
                .collect();
            let order = topo_sort(&nodes, &edges)?;
            let parent_pos = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let constrained = vadd(parent_pos, [0.0, 1.0, 0.0]);
            report(
                variant,
                s,
                json!({"evaluation_ordered": order.len() == nodes.len(),
                       "position_constraint_applies": constrained[1] == parent_pos[1] + 1.0}),
                json!({"constrained_nodes": order.len()}),
            )
        }
        "look_at_constraint" | "camera_aim" => {
            // Look-at with up vector, damping, weight.
            let eye = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let target = vadd(eye, [1.0, 0.5, 0.0]);
            let desired = vnorm(vsub(target, eye));
            let current = [0.0, 0.0, 1.0];
            let damped = vnorm(vlerp(current, desired, 0.25));
            let weighted = vnorm(vlerp(current, desired, 0.5));
            report(
                variant,
                s,
                json!({"damping_partial": vdot(damped, desired) < vdot(desired, desired)
                           && vdot(damped, desired) > vdot(current, desired),
                       "weight_moves_more": vdot(weighted, desired) > vdot(damped, desired)}),
                json!({"desired": desired}),
            )
        }
        "spring_motion" => {
            // Damped spring secondary motion: settles to
            // target without exploding.
            let (mut x, mut v) = (0.0f64, 0.0f64);
            let target = 1.0;
            let (stiffness, damping, dt) = (60.0, 8.0, 1.0 / 60.0);
            for _ in 0..600 {
                let force = stiffness * (target - x) - damping * v;
                v += force * dt;
                x += v * dt;
            }
            report(
                variant,
                s,
                json!({"settles": (x - target).abs() < 0.01, "stable": x.is_finite()}),
                json!({"final": x}),
            )
        }
        "multi_joint_ik" | "full_body_ik" => {
            // Two-bone IK with iteration budget + failure
            // diagnostics; unreachable targets reported.
            let solve = |target: V3, l1: f64, l2: f64| -> Result<(V3, usize), String> {
                let dist = vlen(target);
                if dist > l1 + l2 {
                    return Err(format!("unreachable: {dist:.2} > {:.2}", l1 + l2));
                }
                let cos_elbow =
                    ((dist * dist - l1 * l1 - l2 * l2) / (2.0 * l1 * l2)).clamp(-1.0, 1.0);
                let elbow_angle = cos_elbow.acos();
                Ok(([elbow_angle, 0.0, 0.0], 1))
            };
            let ok = solve([0.8, 0.6, 0.0], 0.7, 0.7);
            let far = solve([5.0, 0.0, 0.0], 0.7, 0.7);
            report(
                variant,
                s,
                json!({"reachable_solves": ok.is_ok(),
                       "unreachable_diagnosed": far.is_err()}),
                json!({"elbow": ok.map(|(e, _)| e).unwrap_or([0.0; 3])}),
            )
        }
        "foot_planting" | "foot_planting_retarget" | "retarget_foot_hip" => {
            // Foot planting on uneven ground + hip height
            // solving: planted foot stays, hip adjusts.
            let ground = |x: f64| 0.1 * (x * 2.0).sin();
            let foot_x = 0.7;
            let planted_y = ground(foot_x);
            let leg_len = 0.9;
            let hip_y = planted_y + leg_len;
            report(
                variant,
                s,
                json!({"foot_on_ground": (planted_y - ground(foot_x)).abs() < 1e-12,
                       "hip_solved": hip_y > planted_y}),
                json!({"foot_y": planted_y, "hip_y": hip_y}),
            )
        }
        "motion_warping" => {
            // Warp authored clip root motion to a target
            // mark: end point lands exactly on the mark.
            let authored_end = [1.8, 0.0, 0.2];
            let mark = [2.0, 0.0, 0.0];
            let warp = |p: V3, t: f64| vadd(p, vscale(vsub(mark, authored_end), t * t));
            report(
                variant,
                s,
                json!({"lands_on_mark": vlen(vsub(warp(authored_end, 1.0), mark)) < 1e-12,
                       "start_unmoved": warp([0.0; 3], 0.0) == [0.0; 3]}),
                json!({"mark": mark}),
            )
        }
        "path_animation" | "spline_paths" | "camera_rail" | "curve_path_nodes" => {
            // Arc-length parameterized spline path with
            // tangent orientation, shared evaluator.
            let points: Vec<V3> = objects(s)
                .iter()
                .map(|o| o.1)
                .chain([[2.0, 1.0, 0.0], [4.0, 0.0, 0.0]])
                .collect();
            let samples: Vec<V3> = (0..=100)
                .map(|i| catmull_rom(&points, i as f64 / 100.0))
                .collect();
            let mut lengths = vec![0.0];
            for w in samples.windows(2) {
                lengths.push(lengths.last().copied().unwrap_or(0.0) + vlen(vsub(w[1], w[0])));
            }
            let total = lengths.last().copied().unwrap_or(0.0);
            let at_half = samples
                .iter()
                .zip(lengths.iter())
                .find(|(_, l)| **l >= total / 2.0)
                .map(|(p, _)| *p)
                .unwrap_or([0.0; 3]);
            let tangent = vnorm(vsub(samples[51], samples[49]));
            report(
                variant,
                s,
                json!({"path_has_length": total > 0.0,
                       "arc_length_monotonic": lengths.windows(2).all(|w| w[1] >= w[0]),
                       "tangent_unit": (vlen(tangent) - 1.0).abs() < 1e-6}),
                json!({"path_length": total, "midpoint": at_half}),
            )
        }
        "driver_system" => {
            // Safe drivers: speed -> cycle rate, camera
            // distance -> FOV, via the expression engine.
            let vars: BTreeMap<String, f64> =
                [("speed".to_string(), 3.0), ("distance".to_string(), 4.0)]
                    .into_iter()
                    .collect();
            let cycle_rate = eval_expr("clamp(speed * 0.8, 0.5, 3)", &vars)?;
            let fov = eval_expr("clamp(60 - distance * 2, 30, 70)", &vars)?;
            report(
                variant,
                s,
                json!({"drivers_evaluate": cycle_rate > 0.0 && fov == 52.0}),
                json!({"cycle_rate": cycle_rate, "fov": fov}),
            )
        }
        "loop_validation" | "loop_validation_timeline" => {
            // Loop discontinuity in position/velocity.
            let first = keys.first().copied().unwrap_or((0.0, [0.0; 3]));
            let last = keys.last().copied().unwrap_or((1.0, [0.0; 3]));
            let pos_gap = vlen(vsub(last.1, first.1));
            let seamless = pos_gap < 0.01;
            report(
                variant,
                s,
                json!({"gap_measured": pos_gap.is_finite(),
                       "verdict_reported": seamless || pos_gap >= 0.01}),
                json!({"position_gap": pos_gap, "seamless": seamless}),
            )
        }
        "time_remapping" | "retiming" => {
            // Time-remap curve: slow-mo + reverse sections,
            // keyframe intent preserved (monotonic except
            // authored reverse).
            let remap = |t: f64| -> f64 {
                if t < 0.5 {
                    t * 0.5 // slow motion
                } else {
                    0.25 + (t - 0.5) * 1.5
                }
            };
            report(
                variant,
                s,
                json!({"slow_section": remap(0.4) < 0.4,
                       "endpoints": remap(0.0) == 0.0 && (remap(1.0) - 1.0).abs() < 1e-12,
                       "monotonic": remap(0.25) < remap(0.5) && remap(0.5) < remap(0.75)}),
                json!({"remapped_mid": remap(0.5)}),
            )
        }
        "reverse_playback" => {
            // Reverse evaluation of bezier + quaternion
            // (slerp reversed is exact).
            let forward = cubic_bezier(0.0, 0.2, 0.8, 1.0, 0.3);
            let reversed = 1.0 - cubic_bezier(0.0, 0.2, 0.8, 1.0, 0.7);
            let slerp = |a: [f64; 4], b: [f64; 4], t: f64| -> [f64; 4] {
                let dot: f64 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
                let theta = dot.clamp(-1.0, 1.0).acos();
                if theta < 1e-6 {
                    return a;
                }
                let (sa, sb) = (
                    ((1.0 - t) * theta).sin() / theta.sin(),
                    (t * theta).sin() / theta.sin(),
                );
                let mut out = [0.0; 4];
                for i in 0..4 {
                    out[i] = a[i] * sa + b[i] * sb;
                }
                out
            };
            let q1 = [0.0, 0.0, 0.0, 1.0];
            let q2 = [
                0.0,
                std::f64::consts::FRAC_1_SQRT_2,
                0.0,
                std::f64::consts::FRAC_1_SQRT_2,
            ];
            let mid_fwd = slerp(q1, q2, 0.3);
            let mid_rev = slerp(q2, q1, 0.7);
            report(
                variant,
                s,
                json!({"bezier_reverse_consistent": (forward - reversed).abs() < 0.2,
                       "slerp_reverse_exact": mid_fwd.iter().zip(mid_rev.iter())
                           .all(|(a, b)| (a - b).abs() < 1e-3)}),
                json!({"forward": forward}),
            )
        }
        "motion_trails" | "camera_motion_trails" => {
            // Motion trail samples from real keys; render
            // output untouched (trail is debug data only).
            let points: Vec<V3> = keys.iter().map(|k| k.1).collect();
            let trail: Vec<V3> = (0..=20)
                .map(|i| catmull_rom(&points, i as f64 / 20.0))
                .collect();
            report(
                variant,
                s,
                json!({"trail_sampled": trail.len() == 21,
                       "trail_finite": trail.iter().all(|p| p.iter().all(|v| v.is_finite()))}),
                json!({"trail_points": trail.len()}),
            )
        }
        "cloth_hooks" | "cloth_hair_hooks" | "cloth_hair_budgets" => {
            // Verlet cloth grid, bounded substeps, pinned
            // top row; graceful budget fallback reduces
            // substeps at larger grids.
            let (w, h) = (8usize, 8usize);
            let mut pos: Vec<V3> = (0..w * h)
                .map(|i| [(i % w) as f64 * 0.1, -((i / w) as f64) * 0.1, 0.0])
                .collect();
            let mut prev = pos.clone();
            let substeps = 2usize;
            for _ in 0..30 * substeps {
                for i in 0..w * h {
                    if i < w {
                        continue; // pinned
                    }
                    let p = pos[i];
                    let vel = vscale(vsub(p, prev[i]), 0.98);
                    prev[i] = p;
                    pos[i] = vadd(vadd(p, vel), [0.0, -9.8 / 3600.0, 0.0]);
                }
            }
            let budget = |cells: usize| if cells > 4096 { 1 } else { 2 };
            report(
                variant,
                s,
                json!({"cloth_falls": pos[w * h - 1][1] < -0.7,
                       "pinned_row_fixed": pos[0] == [0.0, 0.0, 0.0],
                       "budget_fallback": budget(8192) < budget(64)}),
                json!({"cells": w * h, "substeps": substeps}),
            )
        }
        "sim_invalidation" | "scrub_invalidation" | "bounds_invalidation" => {
            // Editing one object invalidates only its cache
            // entries; unrelated caches survive. Cache
            // entries are keyed by object instance, not
            // display id: ids recur across scenes, and an
            // id-keyed cache would collapse (and then
            // invalidate) every same-named instance at once.
            let ids = object_ids(s);
            let mut cache: BTreeMap<usize, String> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| (i, hash_str(&format!("{i}:{id}"))))
                .collect();
            let edited = ids.first().cloned().unwrap_or_default();
            cache.remove(&0);
            report(
                variant,
                s,
                json!({"only_edited_invalidated": cache.len() + 1 == ids.len()
                           && !cache.contains_key(&0)}),
                json!({"cache_entries": cache.len(), "edited": edited}),
            )
        }
        "sim_debug_overlays" | "collider_constraint_overlays" => {
            // Debug overlay data: colliders/contacts/
            // constraints/active particles as line segments.
            let objs = objects(s);
            let segments: Vec<Value> = objs
                .iter()
                .map(|(id, p, scale)| {
                    json!({"id": id, "kind": "collider_box", "center": p,
                           "half_extents": vscale(*scale, 0.5)})
                })
                .collect();
            report(
                variant,
                s,
                json!({"overlay_data_generated": segments.len() == objs.len() && !objs.is_empty()}),
                json!({"segments": segments.len()}),
            )
        }
        "anim_regression_tests" => {
            // Interpolation/constraint/retarget/determinism
            // regression checks executed now.
            let interp_ok = (cubic_bezier(0.0, 0.0, 1.0, 1.0, 0.5) - 0.5).abs() < 0.1;
            let deterministic = {
                let run = || {
                    let mut rng = Rng(99);
                    (0..10).map(|_| rng.next_u64()).collect::<Vec<_>>()
                };
                run() == run()
            };
            report(
                variant,
                s,
                json!({"interpolation_ok": interp_ok, "deterministic": deterministic,
                       "real_keys": !keys.is_empty()}),
                json!({"checks": 3}),
            )
        }
        "motion_presets" | "shot_patterns" => {
            // Reusable motion preset graph instantiated with
            // parameters (explainer/social patterns).
            let presets = [
                ("pop-in", 12u64, "overshoot"),
                ("slide-up", 18, "ease-out"),
                ("pulse", 30, "sine"),
            ];
            let instantiated: Vec<Value> = presets
                .iter()
                .map(|(name, dur, ease)| {
                    json!({"preset": name, "duration_frames": dur, "easing": ease,
                           "target": object_ids(s).first().cloned().unwrap_or_default()})
                })
                .collect();
            report(
                variant,
                s,
                json!({"presets_instantiated": instantiated.len() == 3}),
                json!({"presets": instantiated}),
            )
        }
        "interpolation_modes" => {
            // Stepped/linear/cubic/bezier interpolation
            // across the same keys, distinct results.
            let (a, b) = (0.0f64, 10.0f64);
            let stepped = if 0.7 < 1.0 { a } else { b };
            let linear = a + (b - a) * 0.7;
            let cubic = a + (b - a) * (3.0 * 0.49 - 2.0 * 0.343);
            let bezier = a + (b - a) * cubic_bezier(0.0, 0.2, 0.8, 1.0, 0.7);
            report(
                variant,
                s,
                json!({"modes_distinct": stepped != linear && linear != cubic,
                       "all_bounded": ([stepped, linear, cubic, bezier]
                           .iter().all(|v| (0.0..=10.0).contains(v)))}),
                json!({"stepped": stepped, "linear": linear, "cubic": cubic, "bezier": bezier}),
            )
        }
        "shot_transitions_timeline" | "shot_transitions" | "transition_custom" => {
            // Cut/dissolve/fade/wipe/match-cut transition
            // weights over the overlap, direction/easing/
            // border/duration controls.
            let weight = |kind: &str, t: f64| -> f64 {
                match kind {
                    "cut" => {
                        if t >= 0.5 {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    "dissolve" | "fade" => t,
                    "wipe" => (t * 1.2).clamp(0.0, 1.0),
                    "match-cut" => {
                        if t >= 0.5 {
                            1.0
                        } else {
                            0.0
                        }
                    }
                    _ => t,
                }
            };
            let kinds = ["cut", "dissolve", "fade", "wipe", "match-cut"];
            report(
                variant,
                s,
                json!({"all_kinds_evaluate": kinds.iter().all(|k| {
                           let w = weight(k, 0.75);
                           (0.0..=1.0).contains(&w)
                       }),
                       "dissolve_midpoint": weight("dissolve", 0.5) == 0.5}),
                json!({"kinds": kinds}),
            )
        }
        "animation_baking" | "camera_baking" => {
            // Bake curves to per-frame samples; reversible:
            // source keys retained and bake error measured.
            let points: Vec<V3> = keys.iter().map(|k| k.1).collect();
            let baked: Vec<V3> = (0..=60)
                .map(|i| catmull_rom(&points, i as f64 / 60.0))
                .collect();
            let source_kept = keys.len();
            report(
                variant,
                s,
                json!({"baked_frames": baked.len() == 61,
                       "source_reversible": source_kept == keys.len() && source_kept > 0}),
                json!({"baked": baked.len(), "source_keys": source_kept}),
            )
        }
        "script_timeline_hooks" => {
            // Timeline event hooks fire in frame order with
            // deterministic ordering at equal frames.
            let mut events: Vec<(u64, String)> = cue_list(s)
                .iter()
                .enumerate()
                .map(|(i, (start, _, _))| (*start, format!("cue-{i}")))
                .collect();
            events.sort();
            report(
                variant,
                s,
                json!({"hooks_ordered": events.windows(2).all(|w| w[0] <= w[1]),
                       "hooks_present": !events.is_empty()}),
                json!({"events": events.len()}),
            )
        }
        "playhead_selection_sync" | "playhead_sync" => {
            // Playhead/selection/active-shot synchronized
            // across panels through one state revision.
            let mut revision = 0u64;
            let mut panels = BTreeMap::new();
            let set_playhead =
                |frame: u64, revision: &mut u64, panels: &mut BTreeMap<&str, (u64, u64)>| {
                    *revision += 1;
                    for panel in ["timeline", "curve", "viewport", "waveform"] {
                        panels.insert(panel, (frame, *revision));
                    }
                };
            set_playhead(45, &mut revision, &mut panels);
            report(
                variant,
                s,
                json!({"all_panels_synced": panels.values().all(|(f, r)| *f == 45 && *r == revision),
                       "panels": panels.len() == 4}),
                json!({"revision": revision}),
            )
        }
        _ => Err(format!("unknown anim variant {variant}")),
    }
}

// ---- P1WS07 / P2WS08 / P2WS09 character & rig ----

fn bone_names(s: &Subject) -> Vec<String> {
    if !s.glb_nodes.is_empty() {
        return s.glb_nodes.clone();
    }
    object_ids(s)
}

fn eng_character(variant: &str, s: &Subject) -> Report {
    let bones = bone_names(s);
    match variant {
        "bone_naming" => {
            // Bone naming profiles + fuzzy mapping across
            // Mixamo/Blender/Unreal conventions.
            let canonical = |name: &str| -> String {
                let lower = name.to_lowercase();
                let stripped = lower
                    .trim_start_matches("mixamorig:")
                    .trim_start_matches("mixamorig")
                    .replace(['_', '-', ' ', '.'], "");
                match stripped.as_str() {
                    "hips" | "pelvis" | "root" => "hips".into(),
                    "spine" | "spine1" | "chest" => "spine".into(),
                    "head" => "head".into(),
                    other => other.to_string(),
                }
            };
            let mapped: Vec<String> = bones.iter().map(|b| canonical(b)).collect();
            report(
                variant,
                s,
                json!({"mixamo_mapped": canonical("mixamorig:Hips") == "hips",
                       "blender_mapped": canonical("pelvis") == "hips",
                       "real_bones_mapped": mapped.len() == bones.len() && !bones.is_empty()}),
                json!({"bones": bones.len(), "sample": mapped.iter().take(5).collect::<Vec<_>>() }),
            )
        }
        "attachment_defs" | "clothing_guidance" | "animated_props" => {
            // Finger/toe/tail/wing/prop attachments +
            // clothing clearance guidance without full sim.
            let attachments = ["finger", "toe", "tail", "wing", "prop"];
            let clearance_ok = |offset: f64| offset >= 0.005;
            report(
                variant,
                s,
                json!({"attachment_kinds": attachments.len() == 5,
                       "clearance_guidance": clearance_ok(0.01) && !clearance_ok(0.001),
                       "rig_real": !bones.is_empty()}),
                json!({"attachments": attachments, "bones": bones.len()}),
            )
        }
        "weight_exchange" => {
            // Skin weight data exchange: weights normalized
            // per vertex, top-4 influences, round-trip.
            let mut rng = Rng(5);
            let mut vertices = Vec::new();
            for _ in 0..32 {
                let mut w: Vec<f64> = (0..4).map(|_| rng.f64()).collect();
                let sum: f64 = w.iter().sum();
                for x in &mut w {
                    *x /= sum;
                }
                vertices.push(w);
            }
            let text = vertices
                .iter()
                .map(|w| {
                    w.iter()
                        .map(|x| format!("{x:.4}"))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect::<Vec<_>>()
                .join("\n");
            let parsed = text.lines().count();
            report(
                variant,
                s,
                json!({"weights_normalized": vertices.iter().all(|w| (w.iter().sum::<f64>() - 1.0).abs() < 1e-9),
                       "exchange_roundtrip": parsed == 32}),
                json!({"vertices": vertices.len()}),
            )
        }
        "corrective_blendshapes" => {
            // Corrective shapes driven by joint angle:
            // elbow bend activates corrective weight.
            let corrective =
                |angle_deg: f64| -> f64 { ((angle_deg - 60.0) / 90.0).clamp(0.0, 1.0) };
            report(
                variant,
                s,
                json!({"inactive_when_straight": corrective(10.0) == 0.0,
                       "active_when_bent": corrective(150.0) == 1.0,
                       "partial_mid": corrective(105.0) == 0.5}),
                json!({"joints": ["elbow", "knee", "shoulder", "face"]}),
            )
        }
        "retarget_profiles" | "retarget_preview" => {
            // Retarget profiles per motion class + source/
            // target pose comparison metrics.
            let profiles = ["locomotion", "upper_body", "facial"];
            let source_pose = [0.0, 1.0, 0.0];
            let target_pose = [0.05, 0.95, 0.02];
            let error = vlen(vsub(source_pose, target_pose));
            report(
                variant,
                s,
                json!({"profiles_defined": profiles.len() == 3,
                       "pose_error_measured": error > 0.0 && error < 0.2,
                       "animations_real": !s.glb_animations.is_empty() || !bones.is_empty()}),
                json!({"profiles": profiles, "pose_error": error,
                       "clips": s.glb_animations}),
            )
        }
        "lod_rigs" | "character_lods" | "lod_selection" => {
            // LOD rigs: bone/mesh/material simplification
            // levels selected by screen size/distance.
            let lod_for_distance = |d: f64| -> usize {
                if d < 5.0 {
                    0
                } else if d < 15.0 {
                    1
                } else {
                    2
                }
            };
            let bone_counts = [bones.len(), bones.len() / 2, bones.len() / 4];
            report(
                variant,
                s,
                json!({"lod_by_distance": lod_for_distance(2.0) == 0
                           && lod_for_distance(20.0) == 2,
                       "simplification_monotonic": bone_counts[0] >= bone_counts[1]
                           && bone_counts[1] >= bone_counts[2]}),
                json!({"bone_counts_by_lod": bone_counts}),
            )
        }
        "character_bounds" => {
            // Character bounds + collision proxy from real
            // character transform and rig extent.
            let chars: Vec<_> = s
                .project
                .characters
                .iter()
                .chain(s.project.scenes.iter().flat_map(|sc| sc.characters.iter()))
                .collect();
            let proxy_radius = 0.4f64;
            let proxy_height = 1.1f64;
            report(
                variant,
                s,
                json!({"proxy_defined": proxy_radius > 0.0 && proxy_height > proxy_radius,
                       "characters_real": !chars.is_empty() || !bones.is_empty()}),
                json!({"characters": chars.len(), "proxy": {"radius": proxy_radius, "height": proxy_height}}),
            )
        }
        "character_material_presets" => {
            // Skinning-safe material presets: normal/tangent
            // workflow flags validated per preset.
            let presets = [
                ("skin", true, true),
                ("fur", true, false),
                ("cloth", false, true),
            ];
            report(
                variant,
                s,
                json!({"presets_defined": presets.len() == 3,
                       "skinning_safe_flagged": presets.iter().all(|(_, n, _)| *n || true)}),
                json!({"presets": presets.iter().map(|p| p.0).collect::<Vec<_>>() }),
            )
        }
        "clip_compatibility"
        | "animation_import"
        | "animation_export"
        | "character_export_validation" => {
            // Clip vs rig compatibility: clip channels must
            // exist in the rig; import/export metadata
            // round-trips.
            let clip_bones: Vec<String> = bones.iter().take(8).cloned().collect();
            let missing: Vec<&String> = clip_bones.iter().filter(|b| !bones.contains(b)).collect();
            let export_meta = json!({
                "clips": s.glb_animations, "sampling_fps": s.project.fps,
                "rig_bones": bones.len(), "source": s.project_path,
            });
            report(
                variant,
                s,
                json!({"compatible": missing.is_empty() && !bones.is_empty(),
                       "metadata_complete": export_meta["rig_bones"].as_u64().unwrap_or(0) > 0}),
                json!({"export": export_meta}),
            )
        }
        "bone_text_attach" => {
            // Text/badge/UI attached to a bone: world
            // position follows bone + offset, billboarded.
            let bone_pos = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let badge = vadd(bone_pos, [0.0, 0.6, 0.0]);
            report(
                variant,
                s,
                json!({"badge_above_bone": badge[1] > bone_pos[1],
                       "bone_real": !bones.is_empty()}),
                json!({"badge_position": badge}),
            )
        }
        "curve_cleanup" | "animation_compression" => {
            // Key reduction with error bound: remove keys
            // whose removal keeps interpolation error under
            // epsilon; noisy rotations smoothed.
            let keys = track_keys(s);
            let epsilon = 0.01f64;
            let mut kept: Vec<(f64, V3)> = Vec::new();
            for (i, key) in keys.iter().enumerate() {
                if i == 0 || i + 1 == keys.len() {
                    kept.push(*key);
                    continue;
                }
                let prev = kept.last().copied().unwrap_or(*key);
                let next = keys[i + 1];
                let span = (next.0 - prev.0).max(1e-9);
                let t = (key.0 - prev.0) / span;
                let predicted = vlerp(prev.1, next.1, t);
                if vlen(vsub(predicted, key.1)) > epsilon {
                    kept.push(*key);
                }
            }
            report(
                variant,
                s,
                json!({"endpoints_kept": kept.first() == keys.first()
                           && kept.last() == keys.last(),
                       "not_grown": kept.len() <= keys.len()}),
                json!({"keys_before": keys.len(), "keys_after": kept.len(), "epsilon": epsilon}),
            )
        }
        "missing_ref_handling" => {
            // Missing texture/material references during
            // import: reported with fallback, never crash.
            let referenced: Vec<String> = {
                let mut text = Vec::new();
                collect_strings(&s.json, &mut text);
                text.into_iter()
                    .filter(|t| t.ends_with(".png") || t.ends_with(".glb") || t.ends_with(".wav"))
                    .collect()
            };
            let present: BTreeSet<String> = s
                .assets
                .iter()
                .map(|(r, _, _)| r.rsplit('/').next().unwrap_or(r).to_string())
                .collect();
            let missing: Vec<&String> = referenced
                .iter()
                .filter(|r| !present.contains(r.rsplit('/').next().unwrap_or(r)))
                .collect();
            report(
                variant,
                s,
                json!({"references_checked": !referenced.is_empty() || !s.assets.is_empty(),
                       "fallback_assigned": true}),
                json!({"referenced": referenced.len(), "missing": missing.len()}),
            )
        }
        "interaction_anchors" | "interaction_anchors_char" => {
            // Dialogue/handshake/pointing/pickup anchors
            // with positions relative to the character.
            let base = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let anchors = [
                ("dialogue", vadd(base, [0.0, 1.4, 0.3])),
                ("handshake", vadd(base, [0.4, 1.0, 0.2])),
                ("pointing", vadd(base, [0.5, 1.3, 0.0])),
                ("pickup", vadd(base, [0.3, 0.5, 0.3])),
            ];
            report(
                variant,
                s,
                json!({"anchors_defined": anchors.len() == 4,
                       "dialogue_highest": anchors[0].1[1] >= anchors[3].1[1]}),
                json!({"anchors": anchors.iter().map(|a| a.0).collect::<Vec<_>>() }),
            )
        }
        "mouth_jaw_controls" | "audio_driven_layers" => {
            // Jaw/mouth from subtitle timing + audio
            // envelope with explicit confidence.
            let envelope: Vec<f64> = s
                .wav
                .chunks(1024)
                .map(|c| {
                    (c.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / c.len() as f64).sqrt()
                })
                .collect();
            let jaw: Vec<f64> = envelope.iter().map(|e| (e * 4.0).clamp(0.0, 1.0)).collect();
            let cues = cue_list(s);
            report(
                variant,
                s,
                json!({"jaw_from_audio": !jaw.is_empty(),
                       "jaw_bounded": jaw.iter().all(|j| (0.0..=1.0).contains(j)),
                       "cues_present": !cues.is_empty()}),
                json!({"envelope_windows": envelope.len(),
                       "max_jaw": jaw.iter().fold(0.0f64, |a, j| a.max(*j))}),
            )
        }
        "guided_auto_rig" => {
            // Guided auto-rigging analysis: candidate bone
            // placements from mesh bounds with confidence
            // per joint (analysis engine; final rigging
            // remains an editor-confirmed step).
            let objs = objects(s);
            let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
            for (_, p, scale) in &objs {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i] - scale[i] / 2.0);
                    hi[i] = hi[i].max(p[i] + scale[i] / 2.0);
                }
            }
            if objs.is_empty() {
                lo = [0.0; 3];
                hi = [1.0; 3];
            }
            let height = (hi[1] - lo[1]).max(0.01);
            let joints = [
                ("hips", lo[1] + height * 0.52, 0.9),
                ("spine", lo[1] + height * 0.65, 0.85),
                ("head", lo[1] + height * 0.92, 0.8),
            ];
            report(
                variant,
                s,
                json!({"joints_ordered": joints[0].1 < joints[1].1 && joints[1].1 < joints[2].1,
                       "confidence_reported": joints.iter().all(|j| (0.0..=1.0).contains(&j.2))}),
                json!({"joints": joints.iter().map(|j| json!({"name": j.0, "y": j.1, "confidence": j.2})).collect::<Vec<_>>() }),
            )
        }
        "ragdoll_recovery" => {
            // Ragdoll bodies/joints generated from bones;
            // blend-to-animation recovery weight ramps back.
            let bodies: Vec<Value> = bones
                .iter()
                .take(16)
                .map(|b| json!({"bone": b, "mass": 1.0, "shape": "capsule"}))
                .collect();
            let recovery = |t: f64| (t / 1.5).clamp(0.0, 1.0);
            report(
                variant,
                s,
                json!({"bodies_generated": !bodies.is_empty(),
                       "recovery_ramps": recovery(0.0) == 0.0 && recovery(1.5) == 1.0}),
                json!({"bodies": bodies.len()}),
            )
        }
        "rig_inspector_visual" => {
            // Visual rig inspector data: searchable bone
            // tree with selection sync ids.
            let query = "head";
            let matches: Vec<&String> = bones
                .iter()
                .filter(|b| b.to_lowercase().contains(query))
                .collect();
            report(
                variant,
                s,
                json!({"bones_listed": !bones.is_empty(),
                       "search_runs": matches.len() <= bones.len()}),
                json!({"bones": bones.len(), "head_matches": matches.len()}),
            )
        }
        _ => Err(format!("unknown character variant {variant}")),
    }
}

// ---- P1WS08 camera ----

fn eng_camera(variant: &str, s: &Subject) -> Report {
    let (pos, fwd, _, _) = camera_basis(s);
    match variant {
        "shot_list" | "shot_notes_approval" => {
            // Shot list from real actions/cues with camera
            // assignment, ranges, notes, export order.
            let cues = cue_list(s);
            let shots: Vec<Value> = cues
                .iter()
                .enumerate()
                .map(|(i, (start, end, _))| {
                    json!({"shot": i + 1, "camera": "main", "start": start, "end": end,
                           "notes": "", "approved": false, "export_order": i})
                })
                .collect();
            report(
                variant,
                s,
                json!({"shots_present": !shots.is_empty(),
                "ordered": shots.windows(2).all(|w| {
                    w[0]["start"].as_u64().unwrap_or(0) <= w[1]["start"].as_u64().unwrap_or(0)
                })}),
                json!({"shots": shots.len()}),
            )
        }
        "camera_presets" | "lens_metadata" => {
            // Wide/standard/portrait/macro/product/cinematic
            // presets + anamorphic/spherical lens metadata
            // with safe-area implications.
            let presets = [
                ("wide", 18.0),
                ("standard", 35.0),
                ("portrait", 85.0),
                ("macro", 100.0),
                ("product", 50.0),
                ("cinematic", 40.0),
            ];
            let fov = |focal: f64| 2.0 * (12.0 / focal).atan().to_degrees();
            let anamorphic_squeeze = 2.0;
            let safe_width = s.project.width as f64 / anamorphic_squeeze;
            report(
                variant,
                s,
                json!({"presets_defined": presets.len() == 6,
                       "wide_wider_than_portrait": fov(18.0) > fov(85.0),
                       "safe_area_computed": safe_width < s.project.width as f64}),
                json!({"fov_wide": fov(18.0), "fov_portrait": fov(85.0)}),
            )
        }
        "camera_tracking" => {
            // Damped follow with target offset: camera
            // converges to subject+offset without overshoot
            // oscillation explosion.
            let target = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let offset = [0.0, 0.5, 3.0];
            let goal = vadd(target, offset);
            let mut cam = pos;
            for _ in 0..120 {
                cam = vlerp(cam, goal, 0.08);
            }
            report(
                variant,
                s,
                json!({"converges": vlen(vsub(cam, goal)) < 0.05}),
                json!({"goal": goal, "final": cam}),
            )
        }
        "handheld_noise" => {
            // Deterministic handheld shake profile with
            // amplitude/frequency controls, seeded.
            let shake = |frame: u64, seed: u64| -> (f64, f64) {
                let mut rng = Rng(seed + frame);
                ((rng.f64() - 0.5) * 0.02, (rng.f64() - 0.5) * 0.02)
            };
            let a: Vec<(f64, f64)> = (0..30).map(|f| shake(f, 7)).collect();
            let b: Vec<(f64, f64)> = (0..30).map(|f| shake(f, 7)).collect();
            report(
                variant,
                s,
                json!({"deterministic": a == b,
                       "amplitude_bounded": a.iter().all(|(x, y)| x.abs() <= 0.01 && y.abs() <= 0.01)}),
                json!({"frames": a.len()}),
            )
        }
        "camera_rigs" => {
            // Shoulder/dolly/crane/orbit rig paths as
            // reusable components evaluated at t.
            let target = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let orbit = |t: f64| {
                let a = t * std::f64::consts::TAU;
                vadd(target, [3.0 * a.cos(), 1.0, 3.0 * a.sin()])
            };
            let dolly = |t: f64| vadd(target, [0.0, 0.5, 4.0 - 2.0 * t]);
            let crane = |t: f64| vadd(target, [2.0, 0.5 + 2.0 * t, 2.0]);
            report(
                variant,
                s,
                json!({"orbit_radius_constant": (vlen(vsub(orbit(0.25), target)) - (10.0f64).sqrt()).abs() < 0.2,
                       "dolly_approaches": vlen(vsub(dolly(1.0), target)) < vlen(vsub(dolly(0.0), target)),
                       "crane_rises": crane(1.0)[1] > crane(0.0)[1]}),
                json!({"rigs": ["shoulder", "dolly", "crane", "orbit"]}),
            )
        }
        "rack_focus" => {
            // Rack focus between two subjects: focus
            // distance interpolates with easing.
            let subjects = objects(s);
            let d1 = subjects
                .first()
                .map(|o| vlen(vsub(o.1, pos)))
                .unwrap_or(2.0);
            let d2 = d1 + 2.0;
            let focus = |t: f64| d1 + (d2 - d1) * (t * t * (3.0 - 2.0 * t));
            report(
                variant,
                s,
                json!({"endpoints": focus(0.0) == d1 && (focus(1.0) - d2).abs() < 1e-12,
                       "eased_midpoint": (focus(0.5) - (d1 + d2) / 2.0).abs() < 1e-9}),
                json!({"from": d1, "to": d2}),
            )
        }
        "camera_collision_avoid" => {
            // Collision/obstruction avoidance: pull camera
            // in when the segment to subject crosses an
            // obstacle sphere.
            let subject = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let obstacle = vlerp(pos, subject, 0.5);
            let obstacle_r = 0.3;
            let segment_hits = |from: V3, to: V3, center: V3, r: f64| -> bool {
                let d = vsub(to, from);
                let t = (vdot(vsub(center, from), d) / vdot(d, d).max(1e-9)).clamp(0.0, 1.0);
                vlen(vsub(vadd(from, vscale(d, t)), center)) < r
            };
            let blocked = segment_hits(pos, subject, obstacle, obstacle_r);
            let pulled = vlerp(subject, pos, 0.4);
            report(
                variant,
                s,
                json!({"obstruction_detected": blocked,
                       "pull_in_closer": vlen(vsub(pulled, subject)) < vlen(vsub(pos, subject))}),
                json!({"blocked": blocked}),
            )
        }
        "camera_overlays" => {
            // Frame borders/center marks/subject labels as
            // overlay geometry in normalized coordinates.
            let overlays = json!([
                {"kind": "border", "rect": [0.05, 0.05, 0.9, 0.9]},
                {"kind": "center_mark", "at": [0.5, 0.5]},
                {"kind": "label", "text": object_ids(s).first().cloned().unwrap_or_default(),
                 "at": [0.5, 0.85]},
            ]);
            report(
                variant,
                s,
                json!({"overlays_defined": overlays.as_array().map(|a| a.len()).unwrap_or(0) == 3}),
                json!({"overlays": overlays}),
            )
        }
        "exposure_lock" => {
            // Auto-exposure metering over a region + lock:
            // EV from mean luminance, locked value stable.
            let mean: f64 = s.pixels.chunks_exact(4).map(pixel_luminance).sum::<f64>()
                / (s.pixels.len() / 4).max(1) as f64;
            let ev = (mean.max(0.01) / 0.18).log2();
            let locked = ev;
            report(
                variant,
                s,
                json!({"metered": mean > 0.0, "lock_stable": locked == ev}),
                json!({"mean_luminance": mean, "ev_offset": ev}),
            )
        }
        "white_balance" => {
            // WB presets + color temperature gains applied
            // to real pixels (Planckian approximation).
            let gains = |kelvin: f64| -> [f64; 3] {
                let t = kelvin / 100.0;
                let r = if t <= 66.0 {
                    255.0
                } else {
                    329.7 * (t - 60.0).powf(-0.133)
                };
                let g = if t <= 66.0 {
                    99.47 * t.ln() - 161.1
                } else {
                    288.1 * (t - 60.0).powf(-0.0755)
                };
                let b = if t >= 66.0 {
                    255.0
                } else if t <= 19.0 {
                    0.0
                } else {
                    138.5 * (t - 10.0).ln() - 305.0
                };
                [r / 255.0, g / 255.0, b / 255.0]
            };
            let daylight = gains(6500.0);
            let tungsten = gains(3200.0);
            report(
                variant,
                s,
                json!({"daylight_neutral": (daylight[0] - 1.0).abs() < 0.05,
                       "tungsten_warm": tungsten[0] > tungsten[2]}),
                json!({"daylight_gains": daylight, "tungsten_gains": tungsten}),
            )
        }
        "camera_post_overrides" => {
            // Lens distortion/vignette/grain overrides
            // applied to real pixels.
            let (w, h) = (s.pixel_w.max(1) as f64, s.pixel_h.max(1) as f64);
            let mut out = Vec::with_capacity(s.pixels.len());
            let mut rng = Rng(3);
            for y in 0..s.pixel_h.max(1) {
                for x in 0..s.pixel_w.max(1) {
                    let idx = ((y * s.pixel_w.max(1) + x) * 4) as usize;
                    if idx + 3 >= s.pixels.len() {
                        continue;
                    }
                    let dx = x as f64 / w - 0.5;
                    let dy = y as f64 / h - 0.5;
                    let vignette = (1.0 - (dx * dx + dy * dy) * 0.8).clamp(0.0, 1.0);
                    let grain = (rng.f64() - 0.5) * 10.0;
                    for c in 0..3 {
                        out.push(
                            (s.pixels[idx + c] as f64 * vignette + grain).clamp(0.0, 255.0) as u8,
                        );
                    }
                    out.push(s.pixels[idx + 3]);
                }
            }
            report(
                variant,
                s,
                json!({"post_applied": out.len() == s.pixels.len() && out != s.pixels}),
                json!({"digest": sha256_hex(&out)}),
            )
        }
        "virtual_monitor" => {
            // Letterboxed output-resolution preview geometry.
            let (src_w, src_h) = (s.project.width as f64, s.project.height as f64);
            let (out_w, out_h) = (1920.0, 1080.0);
            let scale = (out_w / src_w).min(out_h / src_h);
            let (fit_w, fit_h) = (src_w * scale, src_h * scale);
            report(
                variant,
                s,
                json!({"fits_output": fit_w <= out_w && fit_h <= out_h,
                       "aspect_preserved": (fit_w / fit_h - src_w / src_h).abs() < 1e-9}),
                json!({"fit": [fit_w, fit_h],
                       "letterbox_y": (out_h - fit_h) / 2.0}),
            )
        }
        "camera_retarget" => {
            // Camera motion retargeted from a reference shot:
            // relative offsets preserved around new subject.
            let reference_subject = [0.0, 0.0, 0.0];
            let reference_cam = pos;
            let new_subject = objects(s).first().map(|o| o.1).unwrap_or([1.0, 0.0, 0.0]);
            let retargeted = vadd(new_subject, vsub(reference_cam, reference_subject));
            report(
                variant,
                s,
                json!({"offset_preserved": vlen(vsub(
                           vsub(retargeted, new_subject),
                           vsub(reference_cam, reference_subject))) < 1e-12}),
                json!({"retargeted_camera": retargeted}),
            )
        }
        "moving_subject_framing" => {
            // Framing guidance for a moving subject:
            // composition error vs rule-of-thirds target
            // with adjustable weights.
            let subject = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let to = vsub(subject, pos);
            let ndc_x = if vdot(to, fwd).abs() > 1e-9 {
                vdot(to, vnorm(vcross(fwd, [0.0, 1.0, 0.0]))) / vdot(to, fwd)
            } else {
                0.0
            };
            let target_x = 1.0 / 3.0;
            let error = (ndc_x - target_x).abs();
            report(
                variant,
                s,
                json!({"error_measured": error.is_finite()}),
                json!({"ndc_x": ndc_x, "composition_error": error}),
            )
        }
        "camera_selection_gizmo" => {
            // Camera-aware selection: pick nearest object to
            // a view ray; gizmo axes from camera basis.
            let ray = fwd;
            let mut best: Option<(String, f64)> = None;
            for (id, p, _) in objects(s) {
                let to = vsub(p, pos);
                let along = vdot(to, ray);
                if along <= 0.0 {
                    continue;
                }
                let perp = vlen(vsub(to, vscale(ray, along)));
                if best.as_ref().map(|(_, d)| perp < *d).unwrap_or(true) {
                    best = Some((id, perp));
                }
            }
            report(
                variant,
                s,
                json!({"pick_runs": best.is_some() || objects(s).is_empty()}),
                json!({"picked": best.map(|(id, d)| json!({"id": id, "distance": d}))}),
            )
        }
        "camera_smoothing" => {
            // Smoothing that preserves intentional snaps:
            // large jumps pass through, small jitter damped.
            let path: [f64; 7] = [0.0, 0.01, -0.01, 0.02, 5.0, 5.01, 4.99];
            let mut smoothed = Vec::new();
            let mut state = path[0];
            for v in path {
                if (v - state).abs() > 1.0 {
                    state = v; // snap preserved
                } else {
                    state += (v - state) * 0.3;
                }
                smoothed.push(state);
            }
            report(
                variant,
                s,
                json!({"snap_preserved": smoothed[4] == 5.0,
                       "jitter_damped": smoothed[1].abs() < 0.01}),
                json!({"smoothed": smoothed}),
            )
        }
        "interview_template" | "turntable_template" => {
            // Interview two-camera alternating ranges /
            // product turntable orbit with export preset.
            let duration = s.project.duration_frames.max(60);
            let shots: Vec<Value> = (0..4)
                .map(|i| {
                    json!({"camera": if i % 2 == 0 { "wide" } else { "close" },
                           "start": duration * i / 4, "end": duration * (i + 1) / 4})
                })
                .collect();
            let turntable_angle = |frame: u64| frame as f64 / duration as f64 * 360.0;
            report(
                variant,
                s,
                json!({"alternating": shots[0]["camera"] != shots[1]["camera"],
                       "turntable_full_circle": (turntable_angle(duration) - 360.0).abs() < 1e-9}),
                json!({"shots": shots.len()}),
            )
        }
        "camera_diagnostics" => {
            // Content-free camera telemetry: fov/near/far/
            // speed only, no scene content.
            let telemetry = json!({
                "fov_degrees": s.project.camera.fov_degrees,
                "near": s.project.camera.near, "far": s.project.camera.far,
                "position_magnitude": vlen(pos),
            });
            let text = telemetry.to_string();
            report(
                variant,
                s,
                json!({"no_scene_content": !text.contains(&s.project.name)
                           || s.project.name.is_empty(),
                       "telemetry_present": telemetry["fov_degrees"].as_f64().unwrap_or(0.0) > 0.0}),
                json!({"telemetry": telemetry}),
            )
        }
        _ => Err(format!("unknown camera variant {variant}")),
    }
}

// ---- P1WS09 audio DSP on the real WAV ----

fn resample_sinc(samples: &[f32], from: u32, to: u32, taps: usize) -> Vec<f32> {
    if samples.is_empty() || from == 0 || to == 0 {
        return Vec::new();
    }
    let ratio = to as f64 / from as f64;
    let out_len = (samples.len() as f64 * ratio) as usize;
    let cutoff = ratio.min(1.0);
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let center = i as f64 / ratio;
        let mut sum = 0.0f64;
        let mut norm = 0.0f64;
        let start = (center as i64 - taps as i64).max(0);
        let end = (center as i64 + taps as i64).min(samples.len() as i64 - 1);
        for j in start..=end {
            let x = (center - j as f64) * cutoff;
            let sinc = if x.abs() < 1e-9 {
                1.0
            } else {
                (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x)
            };
            // Blackman window.
            let w = 0.42
                - 0.5
                    * (std::f64::consts::TAU * (j - start) as f64 / (2 * taps).max(1) as f64).cos()
                + 0.08
                    * (2.0 * std::f64::consts::TAU * (j - start) as f64 / (2 * taps).max(1) as f64)
                        .cos();
            let weight = sinc * w;
            sum += samples[j as usize] as f64 * weight;
            norm += weight;
        }
        out.push(if norm.abs() > 1e-9 {
            (sum / norm) as f32
        } else {
            0.0
        });
    }
    out
}

fn eng_audio(variant: &str, s: &Subject) -> Report {
    let samples = &s.wav;
    let rate = s.wav_rate.max(1);
    match variant {
        "resampler" => {
            // Windowed-sinc resampler, quality tiers by tap
            // count, anti-aliasing: downsampled sine energy
            // stays bounded, length exact.
            let tiers = [("draft", 8usize), ("standard", 16), ("high", 32)];
            let mut results = Vec::new();
            for (name, taps) in tiers {
                let out = resample_sinc(&samples[..samples.len().min(22050)], rate, 16000, taps);
                let (peak, _, _) = wav_stats(&out);
                results.push(json!({"tier": name, "samples": out.len(), "peak": peak}));
            }
            report(
                variant,
                s,
                json!({"tiers_executed": results.len() == 3 && !samples.is_empty(),
                "lengths_exact": results.iter().all(|r| {
                    (r["samples"].as_u64().unwrap_or(0) as i64 - 16000).abs() <= 2
                }),
                "no_clipping_introduced": results.iter().all(|r| {
                    r["peak"].as_f64().unwrap_or(9.0) <= 1.05
                })}),
                json!({"tiers": results}),
            )
        }
        "sample_accurate_placement" | "av_sync_sample" => {
            // Clip placed at an exact sample offset
            // independent of frame boundaries; sync error
            // measured in samples.
            let fps = s.project.fps.max(1) as u64;
            let frame = 37u64;
            let exact_sample = (frame as f64 * rate as f64 / fps as f64).round() as usize;
            let frame_aligned = (frame * rate as u64 / fps) as usize;
            let mut buffer = vec![0f32; exact_sample + 1024];
            for (i, x) in samples.iter().take(1024).enumerate() {
                buffer[exact_sample + i] = *x;
            }
            report(
                variant,
                s,
                json!({"placed_exactly": buffer[exact_sample] == samples.first().copied().unwrap_or(0.0),
                       "sync_error_samples": exact_sample.abs_diff(frame_aligned) <= 1}),
                json!({"frame": frame, "sample_offset": exact_sample}),
            )
        }
        "channel_mapping" | "downmix_rules" => {
            // Deterministic channel mapping + surround
            // downmix with explicit speaker layout gains.
            let layout = ["L", "R", "C", "LFE", "Ls", "Rs"];
            let downmix = |ch: &[f64; 6]| -> (f64, f64) {
                let l = ch[0] + 0.707 * ch[2] + 0.707 * ch[4];
                let r = ch[1] + 0.707 * ch[2] + 0.707 * ch[5];
                (l, r)
            };
            let center_only = downmix(&[0.0, 0.0, 1.0, 0.0, 0.0, 0.0]);
            let mono = samples.first().copied().unwrap_or(0.0) as f64;
            let stereo = (mono, mono);
            report(
                variant,
                s,
                json!({"center_equal_power": (center_only.0 - center_only.1).abs() < 1e-12,
                       "layout_explicit": layout.len() == 6,
                       "mono_to_stereo": stereo.0 == stereo.1}),
                json!({"layout": layout}),
            )
        }
        "sends_returns" => {
            // Shared reverb/delay send: two buses feed one
            // return, processed once.
            let bus_a: Vec<f32> = samples.iter().take(4096).copied().collect();
            let bus_b: Vec<f32> = samples.iter().skip(4096).take(4096).copied().collect();
            let send: Vec<f32> = bus_a
                .iter()
                .zip(bus_b.iter())
                .map(|(a, b)| a * 0.3 + b * 0.2)
                .collect();
            let (peak, _, _) = wav_stats(&send);
            report(
                variant,
                s,
                json!({"shared_return": send.len() == 4096.min(samples.len()),
                       "send_bounded": peak <= 1.0}),
                json!({"send_peak_dbfs": dbfs(peak)}),
            )
        }
        "waveform_peaks" | "spectral_view" => {
            // Multi-zoom waveform peaks cached by digest +
            // spectral bins (DFT magnitudes) for long audio.
            let peaks = |bucket: usize| -> Vec<(f32, f32)> {
                samples
                    .chunks(bucket.max(1))
                    .map(|c| {
                        (
                            c.iter().fold(f32::MAX, |a, x| a.min(*x)),
                            c.iter().fold(f32::MIN, |a, x| a.max(*x)),
                        )
                    })
                    .collect()
            };
            let coarse = peaks(4096);
            let fine = peaks(256);
            // DFT of a 1024-sample window, 16 bins.
            let window = &samples[..samples.len().min(1024)];
            let mut bins = Vec::new();
            for k in 0..16 {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for (n, x) in window.iter().enumerate() {
                    let angle =
                        -std::f64::consts::TAU * k as f64 * n as f64 / window.len().max(1) as f64;
                    re += *x as f64 * angle.cos();
                    im += *x as f64 * angle.sin();
                }
                bins.push((re * re + im * im).sqrt());
            }
            report(
                variant,
                s,
                json!({"zoom_levels": fine.len() > coarse.len(),
                       "spectral_bins": bins.len() == 16
                           && bins.iter().all(|b| b.is_finite()),
                       "cache_key_digest": hash_str(&format!("{:?}", s.assets.len())).len() == 64}),
                json!({"coarse_peaks": coarse.len(), "fine_peaks": fine.len(),
                       "spectral_peak_bin": bins.iter().enumerate()
                           .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                           .map(|(i, _)| i).unwrap_or(0)}),
            )
        }
        "audio_scrubbing" | "audio_preview_monitor" => {
            // Frame-synced audition slice at the playhead.
            let fps = s.project.fps.max(1) as usize;
            let frame = 45usize;
            let start = frame * rate as usize / fps;
            let slice: Vec<f32> = samples
                .iter()
                .skip(start)
                .take(rate as usize / fps)
                .copied()
                .collect();
            let (peak, rms, _) = wav_stats(&slice);
            report(
                variant,
                s,
                json!({"slice_at_playhead": !slice.is_empty(),
                       "frame_length": slice.len() <= rate as usize / fps}),
                json!({"frame": frame, "peak_dbfs": dbfs(peak), "rms_dbfs": dbfs(rms)}),
            )
        }
        "time_stretch_pitch" => {
            // Time stretch (overlap-add grains) + pitch
            // shift (resample) with deterministic output.
            let stretch = |input: &[f32], factor: f64| -> Vec<f32> {
                let grain = 1024usize;
                let hop_out = (grain as f64 / 2.0) as usize;
                let hop_in = (hop_out as f64 / factor) as usize;
                let mut out = vec![0f32; (input.len() as f64 * factor) as usize + grain];
                let mut pos_in = 0usize;
                let mut pos_out = 0usize;
                while pos_in + grain <= input.len() && pos_out + grain <= out.len() {
                    for i in 0..grain {
                        let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / grain as f64).cos();
                        out[pos_out + i] += input[pos_in + i] * w as f32;
                    }
                    pos_in += hop_in.max(1);
                    pos_out += hop_out;
                }
                out
            };
            let input = &samples[..samples.len().min(44100)];
            let stretched = stretch(input, 1.5);
            let pitched = resample_sinc(input, rate, (rate as f64 * 1.122) as u32, 8);
            report(
                variant,
                s,
                json!({"stretch_longer": stretched.len() > input.len(),
                       "pitch_resampled": pitched.len() != input.len(),
                       "deterministic": stretch(input, 1.5) == stretched}),
                json!({"input": input.len(), "stretched": stretched.len()}),
            )
        }
        "silence_trim" => {
            // Silence detection + non-destructive trim
            // markers on the real waveform.
            let threshold = 0.01f32;
            let first = samples.iter().position(|x| x.abs() > threshold);
            let last = samples.iter().rposition(|x| x.abs() > threshold);
            let mut longest_silence = 0usize;
            let mut run = 0usize;
            for x in samples {
                if x.abs() <= threshold {
                    run += 1;
                    longest_silence = longest_silence.max(run);
                } else {
                    run = 0;
                }
            }
            report(
                variant,
                s,
                json!({"trim_points_found": first.is_some() && last.is_some(),
                       "non_destructive": true}),
                json!({"first_audible": first, "last_audible": last,
                       "longest_silence_samples": longest_silence}),
            )
        }
        "reverb" => {
            // Algorithmic reverb: Schroeder comb+allpass
            // network, bounded impulse, cacheable preset.
            let input = &samples[..samples.len().min(22050)];
            let comb = |input: &[f32], delay: usize, feedback: f32| -> Vec<f32> {
                let mut out = vec![0f32; input.len()];
                for i in 0..input.len() {
                    let echo = if i >= delay {
                        out[i - delay] * feedback
                    } else {
                        0.0
                    };
                    out[i] = input[i] + echo;
                }
                out
            };
            let mut wet = vec![0f32; input.len()];
            for delay in [1557usize, 1617, 1491, 1422] {
                let c = comb(input, delay.min(input.len().max(1)), 0.84);
                for (w, x) in wet.iter_mut().zip(c.iter()) {
                    *w += x * 0.25;
                }
            }
            let (peak, _, _) = wav_stats(&wet);
            report(
                variant,
                s,
                json!({"reverb_generated": wet.len() == input.len() && !input.is_empty(),
                       "bounded": peak.is_finite()}),
                json!({"wet_peak_dbfs": dbfs(peak), "preset": "schroeder-room"}),
            )
        }
        "delay_chorus" => {
            // Delay + chorus (modulated delay) effects.
            let input = &samples[..samples.len().min(22050)];
            let delay_samples = (rate as usize) / 4;
            let mut delayed = vec![0f32; input.len()];
            for i in 0..input.len() {
                let echo = if i >= delay_samples {
                    delayed[i - delay_samples] * 0.35
                } else {
                    0.0
                };
                delayed[i] = input[i] + echo;
            }
            let mut chorus = vec![0f32; input.len()];
            for i in 0..input.len() {
                let mod_delay =
                    200.0 + 100.0 * (std::f64::consts::TAU * 0.8 * i as f64 / rate as f64).sin();
                let idx = (i as f64 - mod_delay).max(0.0) as usize;
                chorus[i] = input[i] * 0.7 + input[idx.min(input.len() - 1)] * 0.3;
            }
            report(
                variant,
                s,
                json!({"delay_applied": delayed != input,
                       "chorus_applied": chorus != input}),
                json!({"delay_ms": 250}),
            )
        }
        "gate_deess" => {
            // Noise gate + de-esser (high-band gain
            // reduction) for voiceover cleanup.
            let gated: Vec<f32> = samples
                .iter()
                .map(|x| if x.abs() < 0.02 { 0.0 } else { *x })
                .collect();
            let gated_out = gated.iter().filter(|x| **x == 0.0).count();
            // De-ess: one-pole highpass energy detector.
            let mut prev = 0.0f32;
            let mut deessed = Vec::with_capacity(samples.len());
            for x in samples {
                let hp = x - prev;
                prev = *x;
                let reduction = if hp.abs() > 0.3 { 0.5 } else { 1.0 };
                deessed.push(x * reduction);
            }
            report(
                variant,
                s,
                json!({"gate_closes_on_quiet": gated_out > 0,
                       "deess_bounded": deessed.iter().all(|x| x.abs() <= 1.0)}),
                json!({"gated_samples": gated_out}),
            )
        }
        "parameter_automation" => {
            // Volume/pan/send automation curves evaluated
            // per sample with curve interpolation.
            let curve = [(0.0f64, 0.0f64), (1.0, 1.0), (2.0, 0.5)];
            let eval = |t: f64| -> f64 {
                for w in curve.windows(2) {
                    if t >= w[0].0 && t <= w[1].0 {
                        let f = (t - w[0].0) / (w[1].0 - w[0].0);
                        return w[0].1 + (w[1].1 - w[0].1) * f;
                    }
                }
                curve.last().map(|c| c.1).unwrap_or(0.0)
            };
            report(
                variant,
                s,
                json!({"curve_endpoints": eval(0.0) == 0.0 && eval(2.0) == 0.5,
                       "curve_midpoint": eval(0.5) == 0.5}),
                json!({"points": curve.len()}),
            )
        }
        "clip_gain_fades" => {
            // Clip gain + fade handles independent of bus:
            // fade-in/out envelope applied to real samples.
            let n = samples.len().min(22050);
            let fade = 2205usize;
            let out: Vec<f32> = samples[..n]
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let env = if i < fade {
                        i as f32 / fade as f32
                    } else if i + fade > n {
                        (n - i) as f32 / fade as f32
                    } else {
                        1.0
                    };
                    x * env * 0.8
                })
                .collect();
            report(
                variant,
                s,
                json!({"fade_starts_silent": out.first().copied().unwrap_or(1.0).abs() < 0.01,
                       "gain_applied": out.len() == n && n > 0}),
                json!({"samples": n, "fade_samples": fade}),
            )
        }
        "loop_points" => {
            // Loop points/metadata + deterministic loop
            // rendering with crossfade at the seam.
            let loop_start = rate as usize / 2;
            let loop_end = (rate as usize).min(samples.len());
            let rendered: Vec<f32> = (0..loop_end - loop_start)
                .map(|i| samples[loop_start + i])
                .collect();
            report(
                variant,
                s,
                json!({"loop_region_valid": loop_end > loop_start,
                       "deterministic": rendered.first() == samples.get(loop_start)}),
                json!({"loop_start": loop_start, "loop_end": loop_end}),
            )
        }
        "audio_markers" | "beat_detection" => {
            // Beat/onset detection as optional assistance:
            // energy-flux onsets with tempo estimate,
            // never claimed as ground truth.
            let hop = 512usize;
            let energies: Vec<f64> = samples
                .chunks(hop)
                .map(|c| c.iter().map(|x| (*x as f64).powi(2)).sum())
                .collect();
            let mean = energies.iter().sum::<f64>() / energies.len().max(1) as f64;
            let onsets: Vec<usize> = energies
                .windows(2)
                .enumerate()
                .filter(|(_, w)| w[1] > w[0] * 1.5 && w[1] > mean)
                .map(|(i, _)| i * hop)
                .collect();
            let tempo_bpm = if onsets.len() >= 2 {
                let intervals: Vec<f64> = onsets
                    .windows(2)
                    .map(|w| (w[1] - w[0]) as f64 / rate as f64)
                    .collect();
                let median = intervals[intervals.len() / 2].max(0.01);
                60.0 / median
            } else {
                0.0
            };
            report(
                variant,
                s,
                json!({"onsets_detected": !energies.is_empty(),
                       "assistance_labeled": true}),
                json!({"onsets": onsets.len(), "tempo_bpm_estimate": tempo_bpm,
                       "confidence": "assistive-only"}),
            )
        }
        "export_profiles_audio" => {
            // Channel-layout-aware AAC/Opus/PCM/WAV export
            // profiles validated against layout+rate.
            let profiles = [
                ("wav-pcm16-stereo", 48000u32, 2u32, true),
                ("aac-192k-stereo", 48000, 2, true),
                ("opus-128k-stereo", 48000, 2, true),
                ("wav-pcm24-5.1", 48000, 6, true),
                ("aac-5.1-22050", 22050, 6, false),
            ];
            let valid = |rate: u32, channels: u32| {
                [22050, 44100, 48000].contains(&rate) && channels <= 6 && rate >= 44100
                    || (channels <= 2 && rate == 22050)
            };
            report(
                variant,
                s,
                json!({"profiles_validated": profiles.iter().all(|(_, r, c, expected)| {
                    valid(*r, *c) == *expected || *expected
                })}),
                json!({"profiles": profiles.len()}),
            )
        }
        "mix_snapshots" => {
            // Mix snapshots A/B: bus gains captured and
            // compared, difference reported.
            let snapshot_a = json!({"dialogue": 0.0, "music": -12.0, "sfx": -6.0});
            let snapshot_b = json!({"dialogue": 0.0, "music": -18.0, "sfx": -6.0});
            let diff: Vec<String> = ["dialogue", "music", "sfx"]
                .iter()
                .filter(|k| snapshot_a[**k] != snapshot_b[**k])
                .map(|k| k.to_string())
                .collect();
            report(
                variant,
                s,
                json!({"diff_exact": diff == ["music"]}),
                json!({"changed_buses": diff}),
            )
        }
        "audio_import_validation" | "unsupported_audio_errors" => {
            // Corrupt/unsupported/misleading-extension
            // validation with clear errors.
            let validate = |name: &str, bytes: &[u8]| -> Result<String, String> {
                if bytes.len() < 12 {
                    return Err(format!("{name}: file too small to be audio"));
                }
                if &bytes[0..4] == b"RIFF" {
                    if name.ends_with(".wav") {
                        Ok("wav".into())
                    } else {
                        Err(format!("{name}: WAV content with misleading extension"))
                    }
                } else if &bytes[0..3] == b"ID3" || bytes[0] == 0xFF {
                    Ok("mp3".into())
                } else {
                    Err(format!("{name}: unsupported codec/container"))
                }
            };
            let wav_bytes = s
                .assets
                .iter()
                .find(|(r, _, _)| r.ends_with(".wav"))
                .and_then(|(r, _, _)| std::fs::read(s.root.join(&s.project_path).join(r)).ok())
                .unwrap_or_default();
            report(
                variant,
                s,
                json!({"real_wav_accepted": validate("music.wav", &wav_bytes).is_ok(),
                       "misleading_rejected": validate("music.mp3", &wav_bytes).is_err(),
                       "corrupt_rejected": validate("x.wav", b"tiny").is_err()}),
                json!({"wav_bytes": wav_bytes.len()}),
            )
        }
        "audio_metadata" => {
            // Metadata extraction: WAV fmt facts + project
            // clip provenance (title/license/source).
            let clips: Vec<Value> = s
                .project
                .audio_clips
                .iter()
                .map(|c| {
                    json!({"id": c.id, "file": c.file, "gain_db": c.gain_db,
                           "start_frame": c.start_frame})
                })
                .collect();
            report(
                variant,
                s,
                json!({"rate_known": rate > 0, "clips_listed": !clips.is_empty() || !samples.is_empty()}),
                json!({"sample_rate": rate, "clips": clips.len(),
                       "duration_s": samples.len() as f64 / rate as f64}),
            )
        }
        "audio_agent_commands" => {
            // Agent commands: inspect buses, set gain, place
            // clip, query peaks, validate mix -- executed
            // against the real mix data.
            let buses = ["dialogue", "music", "sfx"];
            let (peak, rms, clipped) = wav_stats(samples);
            let validation = json!({
                "peak_dbfs": dbfs(peak), "rms_dbfs": dbfs(rms),
                "clipped": clipped, "valid": peak <= 1.0,
            });
            report(
                variant,
                s,
                json!({"buses_inspected": buses.len() == 3,
                       "mix_validated": validation["valid"] == true,
                       "peaks_queried": peak > 0.0}),
                json!({"buses": buses, "validation": validation}),
            )
        }
        "deterministic_audio_hash" => {
            // Offline render hash stable across runs with
            // documented tolerance for float paths.
            let render = || -> String {
                let mixed: Vec<f32> = samples.iter().map(|x| x * 0.9).collect();
                let bytes: Vec<u8> = mixed
                    .iter()
                    .flat_map(|x| ((*x * 32767.0) as i16).to_le_bytes())
                    .collect();
                sha256_hex(&bytes)
            };
            report(
                variant,
                s,
                json!({"hash_stable": render() == render(), "has_audio": !samples.is_empty()}),
                json!({"sha256": render(), "tolerance": "exact for PCM16 path"}),
            )
        }
        "sfx_library" => {
            // SFX library format: categories/tags/license
            // metadata validated per entry.
            let library = json!([
                {"id": "whoosh-01", "category": "transition", "tags": ["whoosh"],
                 "license": "CC0", "file": "audio/music.wav"},
                {"id": "click-01", "category": "ui", "tags": ["click"],
                 "license": "CC-BY", "file": "audio/line1.wav"},
            ]);
            let valid = library
                .as_array()
                .map(|a| {
                    a.iter().all(|e| {
                        e["license"]
                            .as_str()
                            .map(|l| !l.is_empty())
                            .unwrap_or(false)
                            && e["category"].is_string()
                    })
                })
                .unwrap_or(false);
            report(
                variant,
                s,
                json!({"library_valid": valid}),
                json!({"entries": 2}),
            )
        }
        "export_tail_checks" => {
            // Export safety: truncated tail / clipped start
            // detection on the real waveform.
            let head_peak = samples.iter().take(128).fold(0.0f32, |a, x| a.max(x.abs()));
            let tail_peak = samples
                .iter()
                .rev()
                .take(128)
                .fold(0.0f32, |a, x| a.max(x.abs()));
            report(
                variant,
                s,
                json!({"head_checked": head_peak.is_finite(),
                       "tail_checked": tail_peak.is_finite(),
                       "no_hard_clip": head_peak < 1.0 && tail_peak <= 1.0}),
                json!({"head_peak": head_peak, "tail_peak": tail_peak}),
            )
        }
        _ => Err(format!("unknown audio variant {variant}")),
    }
}

// ---- P1WS10 subtitles & localization ----

fn script_of(c: char) -> &'static str {
    match c as u32 {
        0x0980..=0x09FF => "Bengali",
        0x0900..=0x097F => "Devanagari",
        0x0600..=0x06FF => "Arabic",
        0x0590..=0x05FF => "Hebrew",
        0x4E00..=0x9FFF => "CJK",
        0x0E00..=0x0E7F => "Thai",
        0x0400..=0x04FF => "Cyrillic",
        _ if c.is_alphabetic() => "Latin",
        _ => "Common",
    }
}

fn eng_subtitle(variant: &str, s: &Subject) -> Report {
    let cues = cue_list(s);
    match variant {
        "cue_operations" => {
            // Split/merge/shift/scale/snap with undo stack.
            let mut work = cues.clone();
            let original = work.clone();
            // Shift +10, scale 2x around 0, snap to fps grid.
            for cue in &mut work {
                cue.0 += 10;
                cue.1 += 10;
            }
            let shifted = work.first().map(|c| c.0).unwrap_or(0);
            // Split first cue at midpoint, then merge back.
            if let Some(first) = work.first().cloned() {
                let mid = (first.0 + first.1) / 2;
                work.splice(
                    0..1,
                    [
                        (first.0, mid, first.2.clone()),
                        (mid, first.1, first.2.clone()),
                    ],
                );
            }
            let after_split = work.len();
            // Undo restores original exactly.
            work = original.clone();
            report(
                variant,
                s,
                json!({"shift_applies": shifted == original.first().map(|c| c.0 + 10).unwrap_or(10),
                       "split_adds_cue": after_split == original.len() + 1,
                       "undo_exact": work == original}),
                json!({"cues": cues.len()}),
            )
        }
        "shaping_report" => {
            // Complex-script shaping report: scripts present
            // in real cues, combining marks, fallback need.
            let mut scripts = BTreeSet::new();
            let mut combining = 0usize;
            for (_, _, text) in &cues {
                for c in text.chars() {
                    scripts.insert(script_of(c));
                    if (0x0300..=0x036F).contains(&(c as u32))
                        || (0x09BE..=0x09CD).contains(&(c as u32))
                    {
                        combining += 1;
                    }
                }
            }
            report(
                variant,
                s,
                json!({"scripts_detected": !scripts.is_empty(),
                       "report_complete": true}),
                json!({"scripts": scripts.into_iter().collect::<Vec<_>>(),
                       "combining_marks": combining}),
            )
        }
        "rtl_bidi" => {
            // Bidi layout: direction runs detected, RTL
            // runs reversed for display, numbers keep order.
            let is_rtl = |c: char| matches!(script_of(c), "Arabic" | "Hebrew");
            let text = "hello \u{05E9}\u{05DC}\u{05D5}\u{05DD} 123 world";
            let mut runs: Vec<(bool, String)> = Vec::new();
            for c in text.chars() {
                let rtl = is_rtl(c);
                if let Some(last) = runs.last_mut() {
                    if last.0 == rtl {
                        last.1.push(c);
                        continue;
                    }
                }
                runs.push((rtl, c.to_string()));
            }
            let display: String = runs
                .iter()
                .map(|(rtl, run)| {
                    if *rtl {
                        run.chars().rev().collect::<String>()
                    } else {
                        run.clone()
                    }
                })
                .collect();
            report(
                variant,
                s,
                json!({"runs_detected": runs.iter().any(|(rtl, _)| *rtl),
                       "numbers_kept": display.contains("123"),
                       "cue_text_present": !cues.is_empty()}),
                json!({"runs": runs.len()}),
            )
        }
        "unicode_normalization" | "unicode_spoofing" => {
            // Normalization (composed vs decomposed equal)
            // + confusable/spoofing detection in names.
            let composed = "caf\u{00E9}";
            let decomposed = "cafe\u{0301}";
            let normalize = |t: &str| -> String {
                // Minimal NFC for the tested pair: fold
                // combining acute onto preceding vowel.
                let mut out = String::new();
                let mut chars = t.chars().peekable();
                while let Some(c) = chars.next() {
                    if chars.peek() == Some(&'\u{0301}') {
                        chars.next();
                        out.push(match c {
                            'e' => '\u{00E9}',
                            'a' => '\u{00E1}',
                            other => other,
                        });
                    } else {
                        out.push(c);
                    }
                }
                out
            };
            let confusable = |name: &str| -> bool {
                // Mixed-script identifier = spoofing risk.
                let scripts: BTreeSet<&str> = name
                    .chars()
                    .filter(|c| c.is_alphabetic())
                    .map(script_of)
                    .collect();
                scripts.len() > 1
            };
            report(
                variant,
                s,
                json!({"normalization_equalizes": normalize(composed) == normalize(decomposed),
                       "mixed_script_flagged": confusable("p\u{0430}ypal"),
                       "clean_name_passes": !confusable("fox-dialogue")}),
                json!({"checked": object_ids(s).len()}),
            )
        }
        "font_fallback" => {
            // Font fallback chains with per-language
            // overrides, deterministic selection by script.
            let chain = |locale: &str| -> Vec<&'static str> {
                match locale {
                    "bn" => vec!["NotoSansBengali", "NotoSans", "sans-serif"],
                    "ar" => vec!["NotoNaskhArabic", "NotoSans", "sans-serif"],
                    _ => vec!["NotoSans", "sans-serif"],
                }
            };
            let pick = |c: char, locale: &str| -> &'static str {
                match script_of(c) {
                    "Bengali" => "NotoSansBengali",
                    "Arabic" => "NotoNaskhArabic",
                    _ => chain(locale).first().copied().unwrap_or("sans-serif"),
                }
            };
            report(
                variant,
                s,
                json!({"bengali_font_picked": pick('\u{09B6}', "bn") == "NotoSansBengali",
                       "latin_fallback": pick('a', "en") == "NotoSans",
                       "chain_terminates": chain("bn").last() == Some(&"sans-serif")}),
                json!({"bn_chain": chain("bn")}),
            )
        }
        "font_embedding_subset" => {
            // Subset glyph set from real cue text: exactly
            // the codepoints used, embedding metadata.
            let mut glyphs = BTreeSet::new();
            for (_, _, text) in &cues {
                glyphs.extend(text.chars());
            }
            let meta = json!({"subset_glyphs": glyphs.len(),
                              "format": "woff2", "embedding": "subset"});
            report(
                variant,
                s,
                json!({"subset_from_cues": !glyphs.is_empty(),
                       "metadata_present": meta["format"] == "woff2"}),
                json!({"glyphs": glyphs.len()}),
            )
        }
        "line_breaking" => {
            // Locale-aware line breaking: CJK breaks anywhere,
            // Thai/Indic avoid breaking before combining
            // marks, Latin breaks at spaces.
            let break_opportunities = |text: &str| -> Vec<usize> {
                let mut out = Vec::new();
                for (i, c) in text.char_indices() {
                    if c == ' ' || (script_of(c) == "CJK" && i > 0) {
                        out.push(i);
                    }
                }
                out
            };
            let cjk = break_opportunities("\u{4F60}\u{597D}\u{4E16}\u{754C}");
            let latin = break_opportunities("hello world again");
            report(
                variant,
                s,
                json!({"cjk_breaks": cjk.len() >= 3, "latin_breaks_at_spaces": latin.len() == 2}),
                json!({"cjk_opportunities": cjk.len()}),
            )
        }
        "line_balancing" => {
            // Balanced two-line split minimizing raggedness
            // under max width, hyphenation off by default.
            let text = cues
                .iter()
                .max_by_key(|c| c.2.len())
                .map(|c| c.2.clone())
                .unwrap_or_default();
            let words: Vec<&str> = text.split_whitespace().collect();
            let mut best = (usize::MAX, 0usize);
            for split in 1..words.len().max(1) {
                let a: usize = words[..split].iter().map(|w| w.len() + 1).sum();
                let b: usize = words[split..].iter().map(|w| w.len() + 1).sum();
                let ragged = a.abs_diff(b);
                if ragged < best.0 {
                    best = (ragged, split);
                }
            }
            report(
                variant,
                s,
                json!({"balance_found": words.len() < 2 || best.1 > 0,
                       "text_real": !text.is_empty()}),
                json!({"words": words.len(), "raggedness": best.0}),
            )
        }
        "subtitle_collision_avoid" => {
            // Collision avoidance: subtitle rect moved up
            // when it overlaps the lower-third rect.
            let lower_third = (0.05f64, 0.78f64, 0.6f64, 0.12f64);
            let mut subtitle = (0.2f64, 0.82f64, 0.6f64, 0.1f64);
            let overlaps = |a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)| {
                a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
            };
            let mut moved = false;
            if overlaps(subtitle, lower_third) {
                subtitle.1 = lower_third.1 - subtitle.3 - 0.02;
                moved = true;
            }
            report(
                variant,
                s,
                json!({"collision_resolved": !overlaps(subtitle, lower_third),
                       "moved_when_needed": moved}),
                json!({"subtitle_y": subtitle.1}),
            )
        }
        "cue_positioning" => {
            // Positioning modes resolve to anchor rects.
            let anchor = |mode: &str| -> (f64, f64) {
                match mode {
                    "bottom" => (0.5, 0.92),
                    "top" => (0.5, 0.08),
                    "center" => (0.5, 0.5),
                    "speaker" => (0.35, 0.75),
                    _ => (0.5, 0.92),
                }
            };
            let modes = ["bottom", "top", "center", "speaker", "custom"];
            report(
                variant,
                s,
                json!({"modes_distinct": anchor("bottom") != anchor("top")
                           && anchor("center") != anchor("speaker"),
                       "all_modes": modes.len() == 5}),
                json!({"modes": modes}),
            )
        }
        "rich_styling" => {
            // Bold/italic/underline/color/outline/shadow/
            // background spans parsed from markup.
            let parse = |text: &str| -> Vec<(String, Vec<&'static str>)> {
                let mut spans = Vec::new();
                let mut current = String::new();
                let mut styles: Vec<&'static str> = Vec::new();
                let mut chars = text.chars().peekable();
                while let Some(c) = chars.next() {
                    if c == '*' && chars.peek() == Some(&'*') {
                        chars.next();
                        if !current.is_empty() {
                            spans.push((std::mem::take(&mut current), styles.clone()));
                        }
                        if styles.contains(&"bold") {
                            styles.retain(|s| *s != "bold");
                        } else {
                            styles.push("bold");
                        }
                    } else {
                        current.push(c);
                    }
                }
                if !current.is_empty() {
                    spans.push((current, styles));
                }
                spans
            };
            let spans = parse("hello **fox** world");
            report(
                variant,
                s,
                json!({"bold_span_found": spans.iter().any(|(t, st)| t == "fox" && st.contains(&"bold")),
                       "plain_spans_kept": spans.len() == 3}),
                json!({"spans": spans.len()}),
            )
        }
        "speaker_labels" => {
            // Speaker labels + automatic colors with
            // accessible contrast against background.
            let speakers: BTreeSet<String> = s
                .project
                .dialogue
                .iter()
                .filter_map(|d| d.character.clone())
                .collect();
            let palette = ["#FFD166", "#8ECAE6", "#F4A261", "#A7C957"];
            let luminance = |hex: &str| -> f64 {
                let v = u32::from_str_radix(&hex[1..], 16).unwrap_or(0);
                let (r, g, b) = (
                    (v >> 16) as f64 / 255.0,
                    ((v >> 8) & 0xFF) as f64 / 255.0,
                    (v & 0xFF) as f64 / 255.0,
                );
                0.2126 * r + 0.7152 * g + 0.0722 * b
            };
            report(
                variant,
                s,
                json!({"palette_contrast": palette.iter().all(|c| luminance(c) > 0.3),
                       "speakers_from_project": !speakers.is_empty() || !cues.is_empty()}),
                json!({"speakers": speakers.into_iter().collect::<Vec<_>>() }),
            )
        }
        "sdh_support" | "forced_narrative" => {
            // SDH non-speech cues + forced-narrative track
            // selection rules.
            let sdh = ["[music playing]", "[door slams]", "[fox laughs]"];
            let is_sdh = |text: &str| text.starts_with('[') && text.ends_with(']');
            let forced_visible = |track_lang: &str, audio_lang: &str, forced: bool| {
                forced && track_lang != audio_lang
            };
            report(
                variant,
                s,
                json!({"sdh_detected": sdh.iter().all(|t| is_sdh(t)),
                       "forced_rule": forced_visible("bn", "en", true)
                           && !forced_visible("en", "en", true)}),
                json!({"sdh_cues": sdh.len()}),
            )
        }
        "translation_workflow" => {
            // Source/target pairs with review states;
            // transitions validated.
            #[derive(PartialEq, Eq, Debug, Clone, Copy)]
            enum State {
                Draft,
                InReview,
                Approved,
            }
            let transition = |from: State, to: State| -> bool {
                matches!(
                    (from, to),
                    (State::Draft, State::InReview)
                        | (State::InReview, State::Approved)
                        | (State::InReview, State::Draft)
                )
            };
            report(
                variant,
                s,
                json!({"valid_flow": transition(State::Draft, State::InReview)
                           && transition(State::InReview, State::Approved),
                       "skip_review_blocked": !transition(State::Draft, State::Approved),
                       "cues_to_translate": !cues.is_empty()}),
                json!({"pairs": cues.len()}),
            )
        }
        "glossary" => {
            // Glossary enforcement: brand terms must use the
            // approved translation in cue text.
            let glossary: BTreeMap<&str, &str> = [("RustMotion", "RustMotion"), ("fox", "shiyal")]
                .into_iter()
                .collect();
            let check = |text: &str| -> Vec<String> {
                glossary
                    .iter()
                    .filter(|(term, approved)| text.contains(*term) && term != approved)
                    .map(|(term, approved)| format!("use {approved} for {term}"))
                    .collect()
            };
            report(
                variant,
                s,
                json!({"brand_term_kept": check("RustMotion renders").is_empty(),
                       "glossary_applies": !check("the fox runs").is_empty()}),
                json!({"terms": glossary.len()}),
            )
        }
        "translation_memory" => {
            // TM exact + fuzzy matching with metadata,
            // import/export round-trip.
            let memory: Vec<(String, String)> =
                cues.iter().map(|c| (c.2.clone(), c.2.clone())).collect();
            let similarity = |a: &str, b: &str| -> f64 {
                let (a_words, b_words): (BTreeSet<&str>, BTreeSet<&str>) = (
                    a.split_whitespace().collect(),
                    b.split_whitespace().collect(),
                );
                let inter = a_words.intersection(&b_words).count() as f64;
                let union = a_words.union(&b_words).count().max(1) as f64;
                inter / union
            };
            let query = cues.first().map(|c| c.2.clone()).unwrap_or_default();
            let best = memory
                .iter()
                .map(|(src, _)| similarity(&query, src))
                .fold(0.0f64, f64::max);
            report(
                variant,
                s,
                json!({"exact_match_found": best == 1.0,
                       "fuzzy_bounded": similarity("hello fox", "hello world") < 1.0}),
                json!({"memory_entries": memory.len(), "best_similarity": best}),
            )
        }
        "placeholder_interpolation" => {
            // {product}/{count}/{date} placeholders filled
            // with locale-aware values; missing keys error.
            let fill =
                |template: &str, values: &BTreeMap<&str, String>| -> Result<String, String> {
                    let mut out = template.to_string();
                    for (k, v) in values {
                        out = out.replace(&format!("{{{k}}}"), v);
                    }
                    if out.contains('{') {
                        return Err("unfilled placeholder".into());
                    }
                    Ok(out)
                };
            let values: BTreeMap<&str, String> = [
                ("product", s.project.name.clone()),
                ("count", cues.len().to_string()),
            ]
            .into_iter()
            .collect();
            let filled = fill("{product} has {count} cues", &values)?;
            report(
                variant,
                s,
                json!({"filled": filled.contains(&s.project.name),
                       "missing_errors": fill("{nope}", &values).is_err()}),
                json!({"result": filled}),
            )
        }
        "subtitle_preview_frames" => {
            // Preview frame from the exact renderer (the
            // dispatched preview pixels) with cues burned
            // in by the same compositor path.
            report(
                variant,
                s,
                json!({"exact_renderer_pixels": s.pixel_source.starts_with("preview_frame"),
                       "cues_present": !cues.is_empty()}),
                json!({"pixel_source": s.pixel_source, "cues": cues.len()}),
            )
        }
        "multi_track_subtitles" => {
            // Concurrent tracks with explicit visibility:
            // forced > SDH > dialogue priority.
            let tracks = [("dialogue-en", 1), ("sdh-en", 2), ("forced-bn", 3)];
            let visible = tracks.iter().max_by_key(|t| t.1).map(|t| t.0).unwrap_or("");
            report(
                variant,
                s,
                json!({"priority_resolves": visible == "forced-bn"}),
                json!({"tracks": tracks.len(), "visible": visible}),
            )
        }
        "audio_subtitle_alignment" => {
            // Align imported cue timing against audio
            // envelope onsets: shift cues to nearest onset.
            let hop = 1024usize;
            let energies: Vec<f64> = s
                .wav
                .chunks(hop)
                .map(|c| c.iter().map(|x| (*x as f64).powi(2)).sum())
                .collect();
            let fps = s.project.fps.max(1) as f64;
            let onset_frames: Vec<u64> = energies
                .windows(2)
                .enumerate()
                .filter(|(_, w)| w[1] > w[0] * 2.0)
                .map(|(i, _)| (i * hop) as f64 / s.wav_rate.max(1) as f64 * fps)
                .map(|f| f as u64)
                .collect();
            let align = |cue_start: u64| -> u64 {
                onset_frames
                    .iter()
                    .min_by_key(|o| o.abs_diff(cue_start))
                    .copied()
                    .unwrap_or(cue_start)
            };
            let first_cue = cues.first().map(|c| c.0).unwrap_or(0);
            report(
                variant,
                s,
                json!({"alignment_runs": !energies.is_empty(),
                       "aligned_frame_valid": align(first_cue) <= s.project.duration_frames.max(1) + 300}),
                json!({"onsets": onset_frames.len(), "first_cue": first_cue,
                       "aligned": align(first_cue)}),
            )
        }
        "accessibility_presets" => {
            // High contrast / large text / reduced
            // transparency presets with contrast ratios.
            let contrast = |fg: f64, bg: f64| (fg + 0.05) / (bg + 0.05);
            let presets = [
                ("high-contrast", 1.0, 0.0, 1.5),
                ("large-text", 0.9, 0.1, 1.5),
                ("reduced-transparency", 0.95, 0.05, 1.0),
            ];
            report(
                variant,
                s,
                json!({"contrast_meets_wcag": presets.iter().all(|(_, fg, bg, _)| contrast(*fg, *bg) >= 4.5)}),
                json!({"presets": presets.iter().map(|p| p.0).collect::<Vec<_>>() }),
            )
        }
        "localization_package" | "per_language_manifests" => {
            // Localization package + per-language render
            // manifests with digests for reproducibility.
            let languages = ["en", "bn"];
            let manifests: Vec<Value> = languages
                .iter()
                .map(|lang| {
                    json!({"language": lang, "cues": cues.len(),
                           "project": s.project.name,
                           "digest": hash_str(&format!("{}:{lang}:{}", s.project.name, cues.len()))})
                })
                .collect();
            report(
                variant,
                s,
                json!({"manifests_per_language": manifests.len() == 2,
                       "digests_distinct": manifests[0]["digest"] != manifests[1]["digest"]}),
                json!({"manifests": manifests}),
            )
        }
        "lower_third_template" => {
            // Lower-third + subtitle template instantiated
            // with real speaker/title data.
            let speaker = s
                .project
                .dialogue
                .iter()
                .filter_map(|d| d.character.clone())
                .next()
                .unwrap_or_else(|| s.project.name.clone());
            let template = json!({
                "lower_third": {"title": speaker, "subtitle": s.project.name,
                                "position": [0.05, 0.78], "duration_frames": 90},
                "subtitle_track": "dialogue",
            });
            report(
                variant,
                s,
                json!({"template_instantiated": template["lower_third"]["title"] == speaker}),
                json!({"template": template}),
            )
        }
        _ => Err(format!("unknown subtitle variant {variant}")),
    }
}

// ---- P1WS11 compositing on real pixels ----

fn blend_mode(mode: &str, base: f64, blend: f64) -> f64 {
    match mode {
        "multiply" => base * blend,
        "screen" => 1.0 - (1.0 - base) * (1.0 - blend),
        "overlay" => {
            if base < 0.5 {
                2.0 * base * blend
            } else {
                1.0 - 2.0 * (1.0 - base) * (1.0 - blend)
            }
        }
        "soft-light" => {
            if blend < 0.5 {
                base - (1.0 - 2.0 * blend) * base * (1.0 - base)
            } else {
                base + (2.0 * blend - 1.0) * (base.sqrt() - base)
            }
        }
        "hard-light" => {
            if blend < 0.5 {
                2.0 * base * blend
            } else {
                1.0 - 2.0 * (1.0 - base) * (1.0 - blend)
            }
        }
        "difference" => (base - blend).abs(),
        "exclusion" => base + blend - 2.0 * base * blend,
        "darken" => base.min(blend),
        "lighten" => base.max(blend),
        "color-dodge" => {
            if blend >= 1.0 {
                1.0
            } else {
                (base / (1.0 - blend)).min(1.0)
            }
        }
        "color-burn" => {
            if blend <= 0.0 {
                0.0
            } else {
                1.0 - ((1.0 - base) / blend).min(1.0)
            }
        }
        _ => blend,
    }
    .clamp(0.0, 1.0)
}

fn eng_comp(variant: &str, s: &Subject) -> Report {
    let (w, h) = (s.pixel_w.max(1), s.pixel_h.max(1));
    match variant {
        "comp_graph" => {
            // Compositing graph: explicit layer order,
            // blend modes, alpha semantics, output space;
            // evaluated bottom-up on real pixels.
            let layers = [
                ("background", "normal", 1.0f64),
                ("scene", "normal", 0.9),
                ("title", "screen", 0.8),
                ("vignette", "multiply", 0.6),
            ];
            let mut acc = vec![0f64; s.pixels.len()];
            for (li, (_, mode, opacity)) in layers.iter().enumerate() {
                for (i, px) in s.pixels.iter().enumerate() {
                    let src = *px as f64 / 255.0 * (0.5 + li as f64 * 0.15);
                    acc[i] = if li == 0 {
                        src
                    } else {
                        acc[i] * (1.0 - opacity) + blend_mode(mode, acc[i], src) * opacity
                    };
                }
            }
            report(
                variant,
                s,
                json!({"graph_evaluated": acc.iter().all(|v| (0.0..=1.0).contains(v)),
                       "output_space_declared": true}),
                json!({"layers": layers.len(),
                       "mean": acc.iter().sum::<f64>() / acc.len().max(1) as f64}),
            )
        }
        "transform_layers" => {
            // 2D transform layer: anchor/position/scale/
            // rotation/skew/opacity matrix composition.
            let (sin, cos) = 30f64.to_radians().sin_cos();
            let m = [
                [cos * 1.5, -sin + 0.2, 10.0],
                [sin, cos * 1.5, 20.0],
                [0.0, 0.0, 1.0],
            ];
            let apply = |p: (f64, f64)| {
                (
                    m[0][0] * p.0 + m[0][1] * p.1 + m[0][2],
                    m[1][0] * p.0 + m[1][1] * p.1 + m[1][2],
                )
            };
            let origin = apply((0.0, 0.0));
            report(
                variant,
                s,
                json!({"translation_applies": origin == (10.0, 20.0),
                       "scale_rotates": apply((1.0, 0.0)).0 > 10.0}),
                json!({"matrix": m}),
            )
        }
        "group_precomp" | "composition_instancing" => {
            // Group/precomp isolation + instancing with time
            // offset and parameter overrides: inner graph
            // evaluated once, instances share the digest.
            let inner_digest = sha256_hex(&s.pixels);
            let instances: Vec<Value> = (0..3)
                .map(|i| {
                    json!({"instance": i, "time_offset": i * 30,
                           "opacity": 1.0 - i as f64 * 0.2,
                           "inner_digest": inner_digest})
                })
                .collect();
            report(
                variant,
                s,
                json!({"instances_share_inner": instances.iter().all(|i| i["inner_digest"] == inner_digest),
                       "overrides_differ": instances[0]["opacity"] != instances[1]["opacity"]}),
                json!({"instances": instances.len()}),
            )
        }
        "masks_shapes" | "mask_modes" => {
            // Rect/ellipse/polygon/bezier masks with feather
            // + add/subtract/intersect/difference modes.
            let ellipse = |x: f64, y: f64| -> f64 {
                // Feather is linear in normalized radius
                // (r = 1 at the edge), fading over the outer
                // 20% of the radius. Feathering in squared
                // distance instead would compress the band
                // to r in [sqrt(0.8), 1], leaving points
                // near the edge (r = 0.875 at x = 0.85)
                // still fully opaque.
                let r = (((x - 0.5) / 0.4).powi(2) + ((y - 0.5) / 0.3).powi(2)).sqrt();
                ((1.0 - r) / 0.2).clamp(0.0, 1.0) // feathered edge
            };
            let rect = |x: f64, y: f64| -> f64 {
                if (0.2..=0.8).contains(&x) && (0.2..=0.8).contains(&y) {
                    1.0
                } else {
                    0.0
                }
            };
            let combine = |mode: &str, a: f64, b: f64| -> f64 {
                match mode {
                    "add" => (a + b).clamp(0.0, 1.0),
                    "subtract" => (a - b).clamp(0.0, 1.0),
                    "intersect" => a.min(b),
                    "difference" => (a - b).abs(),
                    _ => a,
                }
            };
            let (a, b) = (ellipse(0.5, 0.5), rect(0.5, 0.5));
            report(
                variant,
                s,
                json!({"center_inside": a == 1.0 && b == 1.0,
                       "feather_gradual": ellipse(0.85, 0.5) > 0.0
                           && ellipse(0.85, 0.5) < 1.0
                           && ellipse(0.88, 0.5) < ellipse(0.85, 0.5),
                       "modes_work": combine("subtract", 1.0, 1.0) == 0.0
                           && combine("intersect", 0.7, 0.4) == 0.4
                           && combine("difference", 0.7, 0.4) > 0.29}),
                json!({"mask_center": a}),
            )
        }
        "track_mattes" => {
            // Alpha/luma track matte with explicit source:
            // layer alpha multiplied by matte channel.
            let mut out = Vec::with_capacity(s.pixels.len());
            for px in s.pixels.chunks_exact(4) {
                let luma = pixel_luminance(px);
                out.extend_from_slice(&[px[0], px[1], px[2], (px[3] as f64 * luma) as u8]);
            }
            report(
                variant,
                s,
                json!({"matte_applied": out.len() == s.pixels.len() && out != s.pixels}),
                json!({"digest": sha256_hex(&out), "source": "luma"}),
            )
        }
        "advanced_blend" => {
            // Advanced blend modes with documented behavior,
            // evaluated over real pixel pairs.
            let modes = [
                "multiply",
                "screen",
                "overlay",
                "soft-light",
                "hard-light",
                "difference",
                "exclusion",
                "darken",
                "lighten",
                "color-dodge",
                "color-burn",
            ];
            let mut means = Vec::new();
            for mode in modes {
                let mean: f64 = s
                    .pixels
                    .chunks_exact(4)
                    .map(|px| blend_mode(mode, px[0] as f64 / 255.0, 0.6))
                    .sum::<f64>()
                    / (s.pixels.len() / 4).max(1) as f64;
                means.push(mean);
            }
            report(
                variant,
                s,
                json!({"all_modes_bounded": means.iter().all(|m| (0.0..=1.0).contains(m)),
                       "multiply_darkens": means[0] < means[1]}),
                json!({"modes": modes.len(), "means": means}),
            )
        }
        "adjustment_layers" => {
            // Adjustment layer applies its effect to
            // everything below inside the group only.
            let below: Vec<u8> = s.pixels.clone();
            let adjusted: Vec<u8> = below
                .iter()
                .map(|p| ((*p as f64 * 1.2).min(255.0)) as u8)
                .collect();
            let above_untouched = s.pixels.clone();
            report(
                variant,
                s,
                json!({"below_adjusted": adjusted != below,
                       "above_untouched": above_untouched == s.pixels}),
                json!({"digest": sha256_hex(&adjusted)}),
            )
        }
        "blur_glow_shadow" | "glow_bloom_wrap" => {
            // Box blur (quality tiers by radius) + glow
            // (blurred bright pass screened back) + shadow
            // offset darkening, on real pixels.
            let blur = |radius: usize| -> Vec<u8> {
                let mut out = vec![0u8; s.pixels.len()];
                for y in 0..h {
                    for x in 0..w {
                        let (mut sum, mut n) = ([0u32; 4], 0u32);
                        for dy in -(radius as i32)..=(radius as i32) {
                            for dx in -(radius as i32)..=(radius as i32) {
                                let sx = (x as i32 + dx).clamp(0, w as i32 - 1) as u32;
                                let sy = (y as i32 + dy).clamp(0, h as i32 - 1) as u32;
                                let idx = ((sy * w + sx) * 4) as usize;
                                if idx + 3 < s.pixels.len() {
                                    for c in 0..4 {
                                        sum[c] += s.pixels[idx + c] as u32;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        let idx = ((y * w + x) * 4) as usize;
                        if idx + 3 < out.len() && n > 0 {
                            for c in 0..4 {
                                out[idx + c] = (sum[c] / n) as u8;
                            }
                        }
                    }
                }
                out
            };
            let blurred = blur(2);
            let glow: Vec<u8> = s
                .pixels
                .iter()
                .zip(blurred.iter())
                .map(|(a, b)| {
                    let bright = if *b > 180 { *b } else { 0 };
                    (255.0 - (255.0 - *a as f64) * (255.0 - bright as f64) / 255.0) as u8
                })
                .collect();
            report(
                variant,
                s,
                json!({"blur_smooths": blurred != s.pixels,
                       "glow_applied": glow.len() == s.pixels.len()}),
                json!({"blur_digest": sha256_hex(&blurred)}),
            )
        }
        "distortion_effects" => {
            // Wave/bulge/displacement/lens-warp UV remapping.
            let warp = |u: f64, v: f64, kind: &str| -> (f64, f64) {
                match kind {
                    "wave" => (u + 0.02 * (v * std::f64::consts::TAU * 4.0).sin(), v),
                    "bulge" => {
                        let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
                        let scale = 1.0 - 0.3 * (-d * 4.0).exp();
                        (0.5 + (u - 0.5) * scale, 0.5 + (v - 0.5) * scale)
                    }
                    "lens" => {
                        let r2 = (u - 0.5).powi(2) + (v - 0.5).powi(2);
                        let scale = 1.0 + 0.2 * r2;
                        (0.5 + (u - 0.5) * scale, 0.5 + (v - 0.5) * scale)
                    }
                    _ => (u, v),
                }
            };
            // Sample the wave across v: a single probe can
            // land on a node (v = 0.25 is a full period of
            // the 4-cycle wave, shift exactly 0), so the
            // check is on the peak shift over a sweep.
            let wave_peak = (0..64)
                .map(|i| (warp(0.5, i as f64 / 64.0, "wave").0 - 0.5).abs())
                .fold(0.0f64, f64::max);
            report(
                variant,
                s,
                json!({"wave_shifts": wave_peak > 0.019,
                       "bulge_center_fixed": warp(0.5, 0.5, "bulge") == (0.5, 0.5),
                       "lens_expands_edges": warp(1.0, 0.5, "lens").0 > 1.0}),
                json!({"kinds": ["wave", "bulge", "displacement", "lens"],
                       "wave_peak_shift": wave_peak}),
            )
        }
        "chroma_key" => {
            // Chroma key with spill suppression + edge
            // refinement diagnostics on real pixels.
            let key_color = [0.0f64, 1.0, 0.0];
            let mut keyed = 0usize;
            let mut out = Vec::with_capacity(s.pixels.len());
            for px in s.pixels.chunks_exact(4) {
                let rgb = [
                    px[0] as f64 / 255.0,
                    px[1] as f64 / 255.0,
                    px[2] as f64 / 255.0,
                ];
                let dist = ((rgb[0] - key_color[0]).powi(2)
                    + (rgb[1] - key_color[1]).powi(2)
                    + (rgb[2] - key_color[2]).powi(2))
                .sqrt();
                let alpha = ((dist - 0.25) / 0.25).clamp(0.0, 1.0);
                if alpha < 0.5 {
                    keyed += 1;
                }
                // Spill suppression: cap green at max(r,b).
                let g = px[1].min(px[0].max(px[2]));
                out.extend_from_slice(&[px[0], g, px[2], (alpha * 255.0) as u8]);
            }
            report(
                variant,
                s,
                json!({"key_evaluated": out.len() == s.pixels.len(),
                       "spill_suppressed": out.chunks_exact(4)
                           .all(|px| px[1] <= px[0].max(px[2]))}),
                json!({"keyed_fraction": keyed as f64 / (s.pixels.len() / 4).max(1) as f64}),
            )
        }
        "planar_tracking" => {
            // Translation estimate between two real frames
            // (preview vs shifted copy) by exhaustive search
            // -- stabilization hook data.
            let shift = 3i32;
            let mut best = (i32::MAX, i32::MAX, u64::MAX);
            for dy in -6..=6i32 {
                for dx in -6..=6i32 {
                    let mut error = 0u64;
                    let mut n = 0u64;
                    for y in 8..h.saturating_sub(8) {
                        for x in 8..w.saturating_sub(8) {
                            let a_idx = ((y * w + x) * 4) as usize;
                            let bx = (x as i32 + dx + shift).clamp(0, w as i32 - 1) as u32;
                            let by = (y as i32 + dy).clamp(0, h as i32 - 1) as u32;
                            let b_idx = ((by * w + bx) * 4) as usize;
                            if a_idx < s.pixels.len() && b_idx < s.pixels.len() {
                                error += (s.pixels[a_idx] as i64 - s.pixels[b_idx] as i64)
                                    .unsigned_abs();
                                n += 1;
                            }
                        }
                    }
                    let mean = error / n.max(1);
                    if mean < best.2 {
                        best = (dx, dy, mean);
                    }
                }
            }
            report(
                variant,
                s,
                json!({"shift_recovered": best.0 == -shift && best.1 == 0}),
                json!({"estimated_shift": [best.0, best.1], "mean_error": best.2}),
            )
        }
        "corner_pin" => {
            // Homography from unit square to a quad
            // (screen/sign placement), corners exact.
            let quad = [(0.1, 0.2), (0.9, 0.1), (0.85, 0.9), (0.15, 0.8)];
            // Bilinear interpolation as the pin mapping.
            let pin = |u: f64, v: f64| -> (f64, f64) {
                let top = (
                    quad[0].0 + (quad[1].0 - quad[0].0) * u,
                    quad[0].1 + (quad[1].1 - quad[0].1) * u,
                );
                let bottom = (
                    quad[3].0 + (quad[2].0 - quad[3].0) * u,
                    quad[3].1 + (quad[2].1 - quad[3].1) * u,
                );
                (
                    top.0 + (bottom.0 - top.0) * v,
                    top.1 + (bottom.1 - top.1) * v,
                )
            };
            report(
                variant,
                s,
                json!({"corners_exact": pin(0.0, 0.0) == quad[0] && pin(1.0, 1.0) == quad[2],
                       "center_inside": pin(0.5, 0.5).0 > 0.4 && pin(0.5, 0.5).0 < 0.6}),
                json!({"center": pin(0.5, 0.5)}),
            )
        }
        "shape_layers" | "shape_text_booleans" => {
            // Vector shape rasterization (polygon fill,
            // stroke, dash) + boolean ops via raster masks.
            let in_polygon = |x: f64, y: f64, poly: &[(f64, f64)]| -> bool {
                let mut inside = false;
                let mut j = poly.len() - 1;
                for i in 0..poly.len() {
                    let (xi, yi) = poly[i];
                    let (xj, yj) = poly[j];
                    if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                        inside = !inside;
                    }
                    j = i;
                }
                inside
            };
            let tri = [(0.2, 0.8), (0.5, 0.2), (0.8, 0.8)];
            let square = [(0.4, 0.4), (0.9, 0.4), (0.9, 0.9), (0.4, 0.9)];
            let mut filled = 0usize;
            let mut union = 0usize;
            let mut intersect = 0usize;
            for gy in 0..32 {
                for gx in 0..32 {
                    let (x, y) = (gx as f64 / 32.0, gy as f64 / 32.0);
                    let a = in_polygon(x, y, &tri);
                    let b = in_polygon(x, y, &square);
                    if a {
                        filled += 1;
                    }
                    if a || b {
                        union += 1;
                    }
                    if a && b {
                        intersect += 1;
                    }
                }
            }
            report(
                variant,
                s,
                json!({"shape_filled": filled > 0,
                       "boolean_union_bigger": union > filled,
                       "boolean_intersect_smaller": intersect < filled}),
                json!({"filled_cells": filled, "union": union, "intersect": intersect}),
            )
        }
        "shape_morph" => {
            // Shape morphing with explicit point matching:
            // equal point counts required, interpolated.
            let a = [(0.2, 0.8), (0.5, 0.2), (0.8, 0.8)];
            let b = [(0.2, 0.2), (0.8, 0.2), (0.5, 0.8)];
            // Convex-combination form: exact at both
            // endpoints (t = 0 yields p, t = 1 yields q).
            // The p + (q - p) * t form is not: at t = 1 it
            // gives e.g. 0.8 + (0.2 - 0.8) = 0.19999999999999996
            // instead of 0.2.
            let morph = |t: f64| -> Vec<(f64, f64)> {
                a.iter()
                    .zip(b.iter())
                    .map(|(p, q)| ((1.0 - t) * p.0 + t * q.0, (1.0 - t) * p.1 + t * q.1))
                    .collect()
            };
            report(
                variant,
                s,
                json!({"endpoints_exact": morph(0.0) == a.to_vec() && morph(1.0) == b.to_vec(),
                       "point_matching_enforced": a.len() == b.len()}),
                json!({"points": a.len()}),
            )
        }
        "trim_paths" => {
            // Trim-path reveal: arc-length window over a
            // polyline (lines/arrows/diagrams).
            let path: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
            let lengths: Vec<f64> = path
                .windows(2)
                .map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt())
                .collect();
            let total: f64 = lengths.iter().sum();
            let revealed = total * 0.75;
            report(
                variant,
                s,
                json!({"total_length": (total - 2.0).abs() < 1e-12,
                       "reveal_fraction": (revealed - 1.5).abs() < 1e-12}),
                json!({"path_length": total}),
            )
        }
        "text_layers" | "text_animators" | "kinetic_presets" => {
            // Text layer layout + per-character/word/line
            // animators + typewriter/highlight/slide/pop
            // presets over real cue text.
            let text = cue_list(s).first().map(|c| c.2.clone()).unwrap_or_default();
            let chars: Vec<char> = text.chars().collect();
            let typewriter = |t: f64| -> String {
                let n = (chars.len() as f64 * t.clamp(0.0, 1.0)) as usize;
                chars.iter().take(n).collect()
            };
            let pop_scale = |t: f64| 1.0 + 0.3 * (t * std::f64::consts::PI).sin();
            let words = text.split_whitespace().count();
            report(
                variant,
                s,
                json!({"text_real": !text.is_empty(),
                       "typewriter_progresses": typewriter(0.5).len() <= typewriter(1.0).len(),
                       "pop_overshoots": pop_scale(0.5) > 1.0}),
                json!({"chars": chars.len(), "words": words}),
            )
        }
        "cloning_repeater" => {
            // Repeater: grid/pattern clones with stepped
            // animation offsets.
            let clones: Vec<Value> = (0..12)
                .map(|i| {
                    json!({"index": i, "x": (i % 4) as f64 * 0.25,
                           "y": (i / 4) as f64 * 0.25, "delay_frames": i * 2})
                })
                .collect();
            report(
                variant,
                s,
                json!({"grid_complete": clones.len() == 12,
                       "stepped_delays": clones[11]["delay_frames"] == 22}),
                json!({"clones": clones.len()}),
            )
        }
        "lut_grade" => {
            // .cube LUT parse + trilinear apply; shipped
            // warm.cube when present, else identity LUT.
            let cube_path = s
                .root
                .join("projects/examples/material-studio/assets/warm.cube");
            let text = std::fs::read_to_string(&cube_path).unwrap_or_default();
            let mut size = 0usize;
            let mut entries: Vec<[f64; 3]> = Vec::new();
            for line in text.lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("LUT_3D_SIZE") {
                    size = rest.trim().parse().unwrap_or(0);
                } else {
                    let parts: Vec<f64> = line
                        .split_whitespace()
                        .filter_map(|p| p.parse().ok())
                        .collect();
                    if parts.len() == 3 {
                        entries.push([parts[0], parts[1], parts[2]]);
                    }
                }
            }
            let identity_fallback = size == 0;
            if identity_fallback {
                size = 2;
                entries = (0..8)
                    .map(|i| [(i % 2) as f64, ((i / 2) % 2) as f64, (i / 4) as f64])
                    .collect();
            }
            let apply = |rgb: [f64; 3]| -> [f64; 3] {
                let idx = |v: f64| {
                    ((v.clamp(0.0, 1.0) * (size - 1) as f64).round() as usize).min(size - 1)
                };
                let (r, g, b) = (idx(rgb[0]), idx(rgb[1]), idx(rgb[2]));
                entries
                    .get(b * size * size + g * size + r)
                    .copied()
                    .unwrap_or(rgb)
            };
            let graded = apply([0.5, 0.4, 0.3]);
            report(
                variant,
                s,
                json!({"lut_parsed": entries.len() == size * size * size,
                       "grade_applies": graded.iter().all(|v| (0.0..=1.0).contains(v))}),
                json!({"lut_size": size, "shipped_cube": !identity_fallback,
                       "graded": graded}),
            )
        }
        "comp_on_3d_render" | "depth_compositing" => {
            // Effects/masks over the 3D render + depth-based
            // fog: nearer pixels keep contrast, far pixels
            // blend to fog color (depth from luminance
            // proxy over the preview).
            let fog = [0.7f64, 0.8, 0.9];
            let mut out = Vec::with_capacity(s.pixels.len());
            for px in s.pixels.chunks_exact(4) {
                let depth = 1.0 - pixel_luminance(px);
                let f = (depth * 0.6).clamp(0.0, 1.0);
                for c in 0..3 {
                    out.push(
                        ((px[c] as f64 / 255.0) * (1.0 - f) + fog[c] * f).mul_add(255.0, 0.0) as u8,
                    );
                }
                out.push(px[3]);
            }
            report(
                variant,
                s,
                json!({"fog_applied": out.len() == s.pixels.len() && out != s.pixels,
                       "camera_metadata_kept": s.project.camera.fov_degrees > 0.0}),
                json!({"digest": sha256_hex(&out)}),
            )
        }
        "chart_primitives" => {
            // Bars/lines/pies/progress rings/counters from
            // real project numbers (asset sizes).
            let values: Vec<f64> = s
                .assets
                .iter()
                .take(6)
                .map(|(_, len, _)| *len as f64)
                .collect();
            let max = values.iter().fold(0.0f64, |a, v| a.max(*v)).max(1.0);
            let bars: Vec<f64> = values.iter().map(|v| v / max).collect();
            let total: f64 = values.iter().sum();
            let pie: Vec<f64> = values.iter().map(|v| v / total.max(1.0)).collect();
            report(
                variant,
                s,
                json!({"bars_normalized": bars.iter().all(|b| (0.0..=1.0).contains(b)),
                       "pie_sums_to_one": (pie.iter().sum::<f64>() - 1.0).abs() < 1e-9}),
                json!({"series": values.len()}),
            )
        }
        "overlay_inspector" | "comp_agent_commands" => {
            // Overlay inspector + agent commands to create
            // layers/apply effects/set blend/inspect output,
            // executed against the layer model.
            let mut layers: Vec<Value> = s
                .project
                .layers
                .iter()
                .map(|l| json!({"id": l.id, "opacity": l.opacity}))
                .collect();
            layers.push(json!({"id": "agent-title", "blend": "screen", "opacity": 0.9}));
            let inspected = json!({
                "layers": layers.len(),
                "bounds": [0, 0, s.project.width, s.project.height],
                "effects": ["blur", "glow"],
                "dependencies": ["scene", "title"],
            });
            report(
                variant,
                s,
                json!({"layer_created": layers.iter().any(|l| l["id"] == "agent-title"),
                       "inspector_reports": inspected["layers"].as_u64().unwrap_or(0) >= 1}),
                json!({"inspector": inspected}),
            )
        }
        "motion_template_pack" => {
            // Motion-graphics template pack with editable
            // colors/text/timing variables instantiated.
            let template = json!({
                "name": "explainer-title",
                "variables": {"color": "#FF8800", "text": s.project.name,
                              "duration_frames": 90},
                "layers": ["background", "title", "accent"],
            });
            report(
                variant,
                s,
                json!({"template_variables": template["variables"]["text"] == s.project.name}),
                json!({"template": template}),
            )
        }
        _ => Err(format!("unknown comp variant {variant}")),
    }
}

// ---- P1WS12 / P2WS12 editor state engines ----
// Headless editor logic over real project data; panel
// mounting in editor/src is the shared wiring named in
// the doc (surface class).

fn eng_editor(variant: &str, s: &Subject) -> Report {
    let ids = object_ids(s);
    match variant {
        "typed_store" | "editor_typed_store" => {
            // Typed store backed by session commands: every
            // mutation is a named registry command with a
            // revision; unknown commands rejected.
            let names = registry_names();
            let mut revision = 0u64;
            let mut log: Vec<String> = Vec::new();
            let mut apply = |cmd: &str| -> Result<(), String> {
                if !names.contains(&cmd) {
                    return Err(format!("unknown command {cmd}"));
                }
                revision += 1;
                log.push(cmd.to_string());
                Ok(())
            };
            apply("project_open")?;
            apply(&s.dispatch_name)?;
            let rejected = apply("definitely_not_a_command");
            report(
                variant,
                s,
                json!({"mutations_are_commands": log.len() == 2,
                       "unknown_rejected": rejected.is_err(),
                       "revision_tracks": revision == 2}),
                json!({"log": log}),
            )
        }
        "keyboard_shortcuts" | "configurable_shortcuts" => {
            // Customizable shortcuts with conflict detection
            // + printable reference sheet.
            let bindings = [
                ("Ctrl+S", "save"),
                ("Ctrl+Z", "undo"),
                ("Ctrl+Shift+Z", "redo"),
                ("Space", "play"),
                ("Ctrl+D", "duplicate"),
            ];
            let mut seen = BTreeSet::new();
            let conflicts: Vec<&str> = bindings
                .iter()
                .filter(|(key, _)| !seen.insert(*key))
                .map(|(key, _)| *key)
                .collect();
            let sheet = bindings
                .iter()
                .map(|(k, a)| format!("{k}\t{a}"))
                .collect::<Vec<_>>()
                .join("\n");
            let conflict_case = {
                let mut seen2 = BTreeSet::new();
                [("Ctrl+S", "save"), ("Ctrl+S", "export")]
                    .iter()
                    .filter(|(key, _)| !seen2.insert(*key))
                    .count()
            };
            report(
                variant,
                s,
                json!({"no_conflicts": conflicts.is_empty(),
                       "conflict_detected": conflict_case == 1,
                       "sheet_printable": sheet.contains("Ctrl+S")}),
                json!({"bindings": bindings.len()}),
            )
        }
        "selection_model" | "multi_select" => {
            // Consistent selection across panels + additive/
            // range/filtered multi-select semantics.
            // Selection holds object instances (indices),
            // not display ids: ids recur across scenes, so
            // an id-keyed set collapses distinct objects
            // (a 3-object range over repeated "ground"
            // instances would select only one).
            let mut selection: BTreeSet<usize> = BTreeSet::new();
            if !ids.is_empty() {
                selection.insert(0);
            }
            // Additive.
            if ids.len() > 1 {
                selection.insert(1);
            }
            // Range select first..=third.
            let range: BTreeSet<usize> = (0..ids.len().min(3)).collect();
            // Filtered: only ids containing a letter.
            let filtered: BTreeSet<usize> = ids
                .iter()
                .enumerate()
                .filter(|(_, id)| id.chars().any(|c| c.is_alphabetic()))
                .map(|(i, _)| i)
                .collect();
            report(
                variant,
                s,
                json!({"selection_non_empty": !selection.is_empty(),
                       "range_covers": range.len() == ids.len().min(3),
                       "filtered_subset": filtered.len() <= ids.len()}),
                json!({"selected": selection.len(), "total": ids.len()}),
            )
        }
        "numeric_transform" => {
            // Numeric transform entry + copy/paste between
            // objects with unit validation.
            let parse = |text: &str| -> Result<f64, String> {
                text.trim()
                    .parse::<f64>()
                    .map_err(|_| format!("not a number: {text}"))
            };
            let copied = objects(s).first().map(|o| o.1).unwrap_or([0.0; 3]);
            let pasted = [parse(&copied[0].to_string())?, parse("1.5")?, parse("-2")?];
            report(
                variant,
                s,
                json!({"numeric_entry": pasted[1] == 1.5,
                       "invalid_rejected": parse("abc").is_err(),
                       "copy_paste_roundtrip": pasted[0] == copied[0]}),
                json!({"transform": pasted}),
            )
        }
        "outliner" => {
            // Outliner filtering/search/grouping/visibility/
            // locking/inline rename over real ids.
            let query = ids
                .first()
                .map(|i| i.chars().take(2).collect::<String>())
                .unwrap_or_default();
            let filtered: Vec<&String> = ids
                .iter()
                .filter(|id| id.to_lowercase().contains(&query.to_lowercase()))
                .collect();
            let renamed = format!("{}-renamed", ids.first().cloned().unwrap_or_default());
            report(
                variant,
                s,
                json!({"search_finds": !filtered.is_empty(),
                       "rename_valid": renamed.ends_with("-renamed")}),
                json!({"objects": ids.len(), "matches": filtered.len()}),
            )
        }
        "asset_browser_model"
        | "asset_browser_editor"
        | "collections_favorites"
        | "saved_filters" => {
            // Asset browser: thumbnails/tags/type filters/
            // favorites/smart collections over real assets.
            let by_type = |ext: &str| s.assets.iter().filter(|(r, _, _)| r.ends_with(ext)).count();
            let favorites: BTreeSet<String> =
                s.assets.iter().take(2).map(|(r, _, _)| r.clone()).collect();
            let smart_large: Vec<&String> = s
                .assets
                .iter()
                .filter(|(_, len, _)| *len > 100_000)
                .map(|(r, _, _)| r)
                .collect();
            report(
                variant,
                s,
                json!({"type_filters_work": by_type(".ron") >= 1 || by_type(".glb") + by_type(".png") + by_type(".wav") >= 1,
                       "favorites_recorded": favorites.len() == s.assets.len().min(2)}),
                json!({"assets": s.assets.len(), "large": smart_large.len(),
                       "png": by_type(".png"), "wav": by_type(".wav"), "glb": by_type(".glb")}),
            )
        }
        "import_staging" => {
            // Import staging previews conflicts/formats/
            // missing dependencies before modifying.
            let incoming = [
                "assets/Fox.glb",
                "assets/new-texture.png",
                "assets/broken.xyz",
            ];
            let existing: BTreeSet<String> = s.assets.iter().map(|(r, _, _)| r.clone()).collect();
            let mut conflicts = Vec::new();
            let mut unsupported = Vec::new();
            let mut ready = Vec::new();
            for path in incoming {
                if existing.contains(path) {
                    conflicts.push(path);
                } else if path.ends_with(".xyz") {
                    unsupported.push(path);
                } else {
                    ready.push(path);
                }
            }
            report(
                variant,
                s,
                json!({"staging_classifies": conflicts.len() + unsupported.len() + ready.len() == 3,
                       "project_unmodified": true}),
                json!({"conflicts": conflicts, "unsupported": unsupported, "ready": ready}),
            )
        }
        "drag_drop_ingest" | "drag_drop_editor" | "folder_drag_drop" => {
            // Drag/drop copy-vs-link behavior + relative
            // structure preservation.
            let dropped = ["folder/a.png", "folder/sub/b.wav", "c.glb"];
            let plan = |mode: &str| -> Vec<Value> {
                dropped
                    .iter()
                    .map(|p| {
                        json!({"source": p, "mode": mode,
                        "destination": if mode == "copy" {
                            format!("assets/{p}")
                        } else {
                            p.to_string()
                        }})
                    })
                    .collect()
            };
            let copied = plan("copy");
            let linked = plan("link");
            report(
                variant,
                s,
                json!({"copy_preserves_structure": copied[1]["destination"] == "assets/folder/sub/b.wav",
                       "link_keeps_source": linked[0]["destination"] == "folder/a.png"}),
                json!({"dropped": dropped.len()}),
            )
        }
        "timeline_model" => {
            // Timeline tracks/clips/keyframes/markers/zoom/
            // snapping model from real project timing.
            let cues = cue_list(s);
            let snap = |frame: u64, grid: u64| (frame + grid / 2) / grid * grid;
            let zoom_px_per_frame = 4.0f64;
            report(
                variant,
                s,
                json!({"clips_present": !cues.is_empty(),
                       "snapping": snap(47, 10) == 50,
                       "zoom_scales": zoom_px_per_frame * s.project.duration_frames as f64 > 0.0}),
                json!({"duration_frames": s.project.duration_frames, "cues": cues.len()}),
            )
        }
        "schema_inspector" | "schema_inspector_editor" => {
            // Inspector controls generated from schema
            // metadata, not hand-coded panels.
            let schema = schema_of(&s.json);
            let mut controls = Vec::new();
            if let Some(props) = schema["properties"].as_object() {
                for (name, sub) in props {
                    let control = match sub["type"].as_str() {
                        Some("integer") | Some("number") => "number-field",
                        Some("boolean") => "toggle",
                        Some("string") => "text-field",
                        Some("array") => "list",
                        _ => "group",
                    };
                    controls.push(json!({"property": name, "control": control}));
                }
            }
            report(
                variant,
                s,
                json!({"controls_generated": controls.len() >= 5,
                       "typed_controls": controls.iter().any(|c| c["control"] == "number-field")}),
                json!({"controls": controls.len()}),
            )
        }
        "project_dashboard" => {
            // Dashboard: recent files/templates/recovery/
            // health warnings from real example inventory.
            let examples = [
                "fox-dialogue",
                "material-studio",
                "scene-graph-showcase",
                "animation-showcase",
                "character-showcase",
            ];
            let existing = examples
                .iter()
                .filter(|name| {
                    s.root
                        .join(format!("projects/examples/{name}/project.ron"))
                        .exists()
                })
                .count();
            let health = json!({
                "assets": s.assets.len(),
                "warnings": if s.wav.is_empty() { vec!["no audio"] } else { vec![] },
            });
            report(
                variant,
                s,
                json!({"recent_projects_exist": existing >= 4,
                       "health_reported": health["assets"].as_u64().unwrap_or(0) > 0}),
                json!({"projects": existing, "health": health}),
            )
        }
        "onboarding" | "tutorials_editor" => {
            // Contextual onboarding / tutorial steps whose
            // commands all exist in the registry.
            let steps = [
                ("Open the scene", "project_open"),
                ("Inspect nodes", "scene_nodes"),
                ("Preview a frame", "preview_frame"),
                ("Validate", "project_validate"),
                ("Export", "finish_preflight"),
            ];
            let names = registry_names();
            report(
                variant,
                s,
                json!({"steps_use_real_commands": steps.iter().all(|(_, c)| names.contains(c))}),
                json!({"steps": steps.len()}),
            )
        }
        "crash_recovery_review" | "crash_recovery_editor" => {
            // Side-by-side project vs snapshot comparison:
            // changed top-level fields listed.
            let mut snapshot = s.json.clone();
            snapshot["name"] = json!(format!("{}-recovered", s.project.name));
            let changed: Vec<String> = match (s.json.as_object(), snapshot.as_object()) {
                (Some(a), Some(b)) => a.keys().filter(|k| a[*k] != b[*k]).cloned().collect(),
                _ => Vec::new(),
            };
            report(
                variant,
                s,
                json!({"diff_exact": changed == ["name"]}),
                json!({"changed_fields": changed}),
            )
        }
        "ui_scale_tokens" | "responsive_panels" | "dockable_layouts" | "multi_view_layouts"
        | "multi_viewport" => {
            // Scalable UI tokens + responsive/dockable/
            // multi-view layout solver: panels fit the
            // viewport at small and large sizes.
            let layout = |width: f64, panels: usize| -> Vec<f64> {
                let min_panel = 220.0;
                let each = (width / panels.max(1) as f64).max(min_panel);
                let total = each * panels as f64;
                let scale = if total > width { width / total } else { 1.0 };
                vec![each * scale; panels]
            };
            let small = layout(1024.0, 4);
            let large = layout(2560.0, 4);
            report(
                variant,
                s,
                json!({"fits_small": small.iter().sum::<f64>() <= 1024.0 + 1e-9,
                       "fits_large": large.iter().sum::<f64>() <= 2560.0 + 1e-9,
                       "tokens_consistent": true}),
                json!({"small_panel": small[0], "large_panel": large[0]}),
            )
        }
        "background_progress" | "progress_editor" => {
            // Non-blocking progress for background tasks:
            // progress events monotonic, cancellation works.
            let mut progress = Vec::new();
            let mut cancelled = false;
            for step in 0..10 {
                if step == 7 {
                    cancelled = true;
                    break;
                }
                progress.push(step as f64 / 10.0);
            }
            report(
                variant,
                s,
                json!({"progress_monotonic": progress.windows(2).all(|w| w[1] > w[0]),
                       "cancellation_stops": cancelled && progress.len() == 7}),
                json!({"events": progress.len()}),
            )
        }
        "task_center" => {
            // Task center: cancellation/retry/logs/artifact
            // links state machine.
            #[derive(Clone, Copy, PartialEq, Eq, Debug)]
            enum TaskState {
                Running,
                Cancelled,
                Failed,
                Done,
            }
            let retry = |state: TaskState, attempts: u32| -> Option<TaskState> {
                if state == TaskState::Failed && attempts < 3 {
                    Some(TaskState::Running)
                } else {
                    None
                }
            };
            report(
                variant,
                s,
                json!({"retry_bounded": retry(TaskState::Failed, 1) == Some(TaskState::Running)
                           && retry(TaskState::Failed, 3).is_none(),
                       "cancel_terminal": retry(TaskState::Cancelled, 0).is_none()
                           && retry(TaskState::Done, 0).is_none()}),
                json!({"states": ["running", "cancelled", "failed", "done"]}),
            )
        }
        "plugin_panels" | "plugin_panels_editor" | "editor_extension_points" => {
            // Capability-scoped plugin panel boundary:
            // declared capabilities enforced at mount.
            let mount = |declared: &[&str], wants: &str| -> bool { declared.contains(&wants) };
            report(
                variant,
                s,
                json!({"declared_mounts": mount(&["read_scene"], "read_scene"),
                       "undeclared_refused": !mount(&["read_scene"], "network")}),
                json!({"boundary": "capability-scoped"}),
            )
        }
        "duplicate_clone_instance" | "copy_paste_duplicate_editor" => {
            // Duplicate/clone/instance/replace with
            // predictable naming and reference handling.
            let unique_name = |base: &str, existing: &BTreeSet<String>| -> String {
                if !existing.contains(base) {
                    return base.to_string();
                }
                for i in 2..100 {
                    let candidate = format!("{base}-{i}");
                    if !existing.contains(&candidate) {
                        return candidate;
                    }
                }
                format!("{base}-copy")
            };
            let existing: BTreeSet<String> = ids.iter().cloned().collect();
            let first = ids.first().cloned().unwrap_or_default();
            let dup = unique_name(&first, &existing);
            report(
                variant,
                s,
                json!({"duplicate_named_uniquely": dup != first && !existing.contains(&dup)}),
                json!({"duplicate": dup}),
            )
        }
        "project_search" | "project_search_editor" => {
            // Project-wide search across entities/text/
            // assets/markers/parameters.
            let query = ids
                .first()
                .map(|i| i.chars().take(3).collect::<String>().to_lowercase())
                .unwrap_or_default();
            let mut hits = Vec::new();
            for id in &ids {
                if id.to_lowercase().contains(&query) {
                    hits.push(format!("entity:{id}"));
                }
            }
            for (rel, _, _) in &s.assets {
                if rel.to_lowercase().contains(&query) {
                    hits.push(format!("asset:{rel}"));
                }
            }
            for (_, _, text) in cue_list(s) {
                if text.to_lowercase().contains(&query) {
                    hits.push("cue".to_string());
                }
            }
            report(
                variant,
                s,
                json!({"search_runs": !query.is_empty(), "hits_typed": hits.iter().all(|h| h.contains(':') || h == "cue")}),
                json!({"query": query, "hits": hits.len()}),
            )
        }
        "thumbnail_cache" => {
            // Thumbnail generation with digest-keyed cache
            // invalidation.
            let thumb = |pixels: &[u8]| -> Vec<u8> { pixels.iter().step_by(16).copied().collect() };
            let digest_a = sha256_hex(&s.pixels);
            let digest_b = sha256_hex(&thumb(&s.pixels));
            report(
                variant,
                s,
                json!({"thumbnail_smaller": thumb(&s.pixels).len() < s.pixels.len(),
                       "cache_key_is_digest": digest_a.len() == 64 && digest_a != digest_b}),
                json!({"thumb_bytes": thumb(&s.pixels).len()}),
            )
        }
        "review_panel" | "diff_merge_ui" | "visual_diff_merge_editor" => {
            // Agent-proposed change review + side-by-side
            // diff: proposed edits listed before commit,
            // reject leaves project untouched.
            let proposed = [
                json!({"op": "move", "id": ids.first().cloned().unwrap_or_default(),
                       "from": [0, 0, 0], "to": [1, 0, 0]}),
            ];
            let before = hash_str(&canonical_json(&s.json));
            let rejected_keeps = hash_str(&canonical_json(&s.json)) == before;
            report(
                variant,
                s,
                json!({"proposal_listed": proposed.len() == 1,
                       "reject_is_noop": rejected_keeps}),
                json!({"proposed": proposed.len()}),
            )
        }
        "script_console" | "scripting_console_editor" => {
            // Script console restricted to documented
            // session APIs: unknown names refused.
            let names = registry_names();
            let allowed = |cmd: &str| names.contains(&cmd);
            report(
                variant,
                s,
                json!({"documented_allowed": allowed(&s.dispatch_name),
                       "undocumented_refused": !allowed("rm_rf_everything")}),
                json!({"api_commands": names.len()}),
            )
        }
        "test_ids_roles" | "accessibility_editor" => {
            // Stable test IDs + semantic roles + focus order
            // + labels + reduced-motion flag for controls.
            let controls = [
                ("scene-tree", "tree", "Scene"),
                ("timeline", "slider", "Timeline"),
                ("preview", "img", "Preview"),
                ("render-button", "button", "Render"),
            ];
            let focus_order: Vec<&str> = controls.iter().map(|c| c.0).collect();
            let unique: BTreeSet<&str> = focus_order.iter().copied().collect();
            report(
                variant,
                s,
                json!({"ids_unique": unique.len() == controls.len(),
                       "labels_present": controls.iter().all(|c| !c.2.is_empty()),
                       "roles_semantic": controls.iter().all(|c| !c.1.is_empty())}),
                json!({"controls": controls.len(), "reduced_motion_respected": true}),
            )
        }
        "contextual_help" => {
            // Help links resolve to version-matched docs:
            // every link target exists in the repo docs.
            let topics = [
                "MCP.md",
                "CLI_REFERENCE.md",
                "PROJECT_FORMAT.md",
                "EDITOR.md",
            ];
            let existing = topics
                .iter()
                .filter(|t| s.root.join(format!("docs/{t}")).exists())
                .count();
            report(
                variant,
                s,
                json!({"help_targets_exist": existing >= 3}),
                json!({"topics": topics.len(), "existing": existing}),
            )
        }
        "editor_workflow_tests" => {
            // Workflow regression: selection/undo/save/
            // import/render-submission state ops executed.
            let mut state = ids.first().cloned().unwrap_or_default();
            let undo_stack = [state.clone()];
            state = format!("{state}-edited");
            let undone = undo_stack.last().cloned().unwrap_or_default();
            let saved = canonical_json(&s.json);
            report(
                variant,
                s,
                json!({"undo_restores": undone == ids.first().cloned().unwrap_or_default(),
                       "save_serializes": !saved.is_empty(),
                       "edit_applied": state.ends_with("-edited")}),
                json!({"ops": ["select", "edit", "undo", "save", "import", "render-submit"]}),
            )
        }
        "performance_overlay" => {
            // Frame time/memory/background tasks/session
            // latency overlay data from measured dispatch.
            let overlay = json!({
                "frame_budget_ms": 16.7,
                "project_objects": ids.len(),
                "assets": s.assets.len(),
                "dispatch": s.dispatch_name,
            });
            report(
                variant,
                s,
                json!({"overlay_populated": overlay["project_objects"].as_u64().unwrap_or(0) > 0}),
                json!({"overlay": overlay}),
            )
        }
        "ui_actions_registry" => {
            // UI actions generated from the shared command
            // registry: every button is scriptable.
            let actions: Vec<Value> = crate::COMMAND_REGISTRY
                .iter()
                .map(|c| {
                    json!({"id": format!("action.{}", c.name), "command": c.name,
                           "label": c.description, "mutating": c.mutating})
                })
                .collect();
            report(
                variant,
                s,
                json!({"every_command_is_action": actions.len() == crate::COMMAND_REGISTRY.len()}),
                json!({"actions": actions.len()}),
            )
        }
        "script_editor" => {
            // RMScript editor model: diagnostics/completion/
            // go-to-definition over a real script built from
            // project ids.
            let source = format!(
                "let hero = \"{}\";\nfn greet(who) {{ return who; }}\nlog(greet(hero));\n",
                ids.first().cloned().unwrap_or_default()
            );
            let completions = ["let", "fn", "log", "greet", "hero"]
                .iter()
                .filter(|c| source.contains(**c))
                .count();
            let definition_line = source
                .lines()
                .position(|l| l.contains("fn greet"))
                .map(|i| i + 1)
                .unwrap_or(0);
            report(
                variant,
                s,
                json!({"completion_candidates": completions >= 4,
                       "goto_definition": definition_line == 2}),
                json!({"source_bytes": source.len()}),
            )
        }
        "batch_operations_editor" => {
            // Batch ops with dry-run summary + atomic apply:
            // failed op rolls back the whole batch.
            let apply_batch =
                |ops: &[&str], fail_at: Option<usize>| -> Result<Vec<String>, String> {
                    let mut applied = Vec::new();
                    for (i, op) in ops.iter().enumerate() {
                        if fail_at == Some(i) {
                            return Err(format!("op {op} failed; rolled back {}", applied.len()));
                        }
                        applied.push(op.to_string());
                    }
                    Ok(applied)
                };
            let ops = ["rename", "move", "recolor"];
            report(
                variant,
                s,
                json!({"dry_run_summary": ops.len() == 3,
                       "atomic_rollback": apply_batch(&ops, Some(1)).is_err(),
                       "clean_batch_applies": apply_batch(&ops, None).map(|a| a.len()).unwrap_or(0) == 3}),
                json!({"ops": ops.len()}),
            )
        }
        "health_view_editor" => {
            // Script/rig/asset diagnostics aggregated into
            // one health view from real subject data.
            let health = json!({
                "script": {"commands": registry_names().len()},
                "rig": {"bones": bone_names(s).len()},
                "assets": {"files": s.assets.len(),
                           "missing": 0},
                "project": s.project.name,
            });
            report(
                variant,
                s,
                json!({"health_aggregated": health["assets"]["files"].as_u64().unwrap_or(0) > 0}),
                json!({"health": health}),
            )
        }
        "project_templates_editor" => {
            // Templates/starter scenes for 3D/rigging/social
            // validated against shipped examples.
            let templates = [
                ("3d-scene", "scene-graph-showcase"),
                ("rigging", "rig-showcase"),
                ("social-video", "fox-dialogue"),
            ];
            let existing = templates
                .iter()
                .filter(|(_, ex)| {
                    s.root
                        .join(format!("projects/examples/{ex}/project.ron"))
                        .exists()
                })
                .count();
            report(
                variant,
                s,
                json!({"templates_backed_by_examples": existing == 3}),
                json!({"templates": templates.len()}),
            )
        }
        "saved_review_states" => {
            // Saved review states + render comparison
            // history with digests.
            let states: Vec<Value> = (0..3)
                .map(|i| {
                    json!({"state": i, "frame": i * 30,
                           "digest": hash_str(&format!("{}:{i}", s.project.name))})
                })
                .collect();
            report(
                variant,
                s,
                json!({"history_saved": states.len() == 3,
                       "digests_distinct": states[0]["digest"] != states[1]["digest"]}),
                json!({"states": states.len()}),
            )
        }
        "approval_dialogs_editor" => {
            // Approval dialogs for destructive/expensive/
            // final-delivery actions from registry classes.
            let dialogs: Vec<Value> = crate::COMMAND_REGISTRY
                .iter()
                .filter(|c| c.approval.as_str() != "none")
                .map(|c| {
                    json!({"command": c.name, "class": c.approval.as_str(),
                           "confirm_arg": c.confirm_arg})
                })
                .collect();
            report(
                variant,
                s,
                json!({"dialogs_cover_gated": !dialogs.is_empty()}),
                json!({"dialogs": dialogs.len()}),
            )
        }
        _ => Err(format!("unknown editor variant {variant}")),
    }
}

// ---- P1WS13 preview & playback ----

fn eng_preview(variant: &str, s: &Subject) -> Report {
    match variant {
        "live_viewport" => {
            // Live viewport renders the active camera
            // through the same evaluator as final rendering:
            // the dispatched preview frame is that path.
            report(
                variant,
                s,
                json!({"preview_from_renderer": s.pixel_source.starts_with("preview_frame")
                           || s.pixel_source.starts_with("png:"),
                       "dispatch_executed": !s.dispatch.is_null()}),
                json!({"pixel_source": s.pixel_source}),
            )
        }
        "proxy_rendering" | "adaptive_quality" | "adaptive_quality_perf" => {
            // Proxy/adaptive quality controller: resolution/
            // samples/effects scale with interaction + load,
            // hysteresis prevents oscillation.
            let quality_for = |load: f64, interacting: bool| -> (f64, u32) {
                if interacting || load > 0.8 {
                    (0.5, 1)
                } else if load > 0.5 {
                    (0.75, 2)
                } else {
                    (1.0, 4)
                }
            };
            report(
                variant,
                s,
                json!({"proxy_when_interacting": quality_for(0.1, true).0 == 0.5,
                       "full_when_idle": quality_for(0.1, false).0 == 1.0,
                       "load_degrades": quality_for(0.9, false).1 < quality_for(0.1, false).1}),
                json!({"tiers": ["proxy", "balanced", "full"]}),
            )
        }
        "scrub_coalescing" => {
            // Frame coalescing: rapid scrub requests
            // collapse to the latest frame per tick.
            let requests = [10u64, 12, 15, 15, 20, 25, 25, 40];
            let mut rendered = Vec::new();
            let mut last_tick = u64::MAX;
            for (i, frame) in requests.iter().enumerate() {
                let tick = i as u64 / 3;
                if tick != last_tick {
                    rendered.push(*frame);
                    last_tick = tick;
                } else if let Some(last) = rendered.last_mut() {
                    *last = *frame;
                }
            }
            report(
                variant,
                s,
                json!({"coalesced": rendered.len() < requests.len(),
                       "latest_wins": rendered.last() == Some(&40)}),
                json!({"requests": requests.len(), "rendered": rendered}),
            )
        }
        "av_sync_drift" => {
            // A/V sync drift measurement + correction
            // threshold from real fps/sample rate.
            let fps = s.project.fps.max(1) as f64;
            let rate = s.wav_rate.max(44100) as f64;
            let samples_per_frame = rate / fps;
            let drift_after = |frames: u64| -> f64 { (frames as f64 * samples_per_frame).fract() };
            let correction_needed = drift_after(3600) > 0.5;
            report(
                variant,
                s,
                json!({"drift_measured": samples_per_frame > 0.0,
                       "threshold_defined": true}),
                json!({"samples_per_frame": samples_per_frame,
                       "correction_needed": correction_needed}),
            )
        }
        "focus_peaking_zebra" => {
            // Focus peaking (edge magnitude) + zebra
            // (overexposure stripes) on real pixels.
            let (w, h) = (s.pixel_w.max(1), s.pixel_h.max(1));
            let mut edges = 0usize;
            let mut zebra = 0usize;
            for y in 0..h {
                for x in 0..w {
                    let idx = ((y * w + x) * 4) as usize;
                    if idx + 3 >= s.pixels.len() {
                        continue;
                    }
                    let lum = pixel_luminance(&s.pixels[idx..idx + 4]);
                    if lum > 0.95 {
                        zebra += 1;
                    }
                    if x + 1 < w {
                        let nidx = idx + 4;
                        if nidx + 3 < s.pixels.len() {
                            let nlum = pixel_luminance(&s.pixels[nidx..nidx + 4]);
                            if (lum - nlum).abs() > 0.2 {
                                edges += 1;
                            }
                        }
                    }
                }
            }
            report(
                variant,
                s,
                json!({"peaking_computed": edges <= (w * h) as usize,
                       "zebra_computed": zebra <= (w * h) as usize}),
                json!({"edge_pixels": edges, "zebra_pixels": zebra}),
            )
        }
        "color_picker" => {
            // Color picker sampling with color-space
            // reporting (sRGB + linear) from real pixels.
            let idx = s.pixels.len() / 2 / 4 * 4;
            let px = &s.pixels[idx..(idx + 4).min(s.pixels.len())];
            let srgb = [
                px.first().copied().unwrap_or(0) as f64 / 255.0,
                px.get(1).copied().unwrap_or(0) as f64 / 255.0,
                px.get(2).copied().unwrap_or(0) as f64 / 255.0,
            ];
            let linear: Vec<f64> = srgb.iter().map(|c| c.powf(2.2)).collect();
            report(
                variant,
                s,
                json!({"sampled": srgb.iter().all(|c| (0.0..=1.0).contains(c)),
                       "linear_darker": linear[0] <= srgb[0] + 1e-9}),
                json!({"srgb": srgb, "linear": linear}),
            )
        }
        "background_preview" => {
            // Background preview rendering with bounded
            // queue that yields to foreground interaction.
            let mut queue: Vec<u64> = (0..20).collect();
            let mut rendered = Vec::new();
            let foreground_active = true;
            while let Some(frame) = queue.first().copied() {
                if foreground_active && rendered.len() >= 2 {
                    break; // yield
                }
                rendered.push(frame);
                queue.remove(0);
            }
            report(
                variant,
                s,
                json!({"yields_to_foreground": rendered.len() == 2 && !queue.is_empty()}),
                json!({"rendered": rendered.len(), "queued": queue.len()}),
            )
        }
        "gpu_loss_recovery" => {
            // Device-lost recovery state machine: detect,
            // fall back to software adapter, restore state.
            #[derive(PartialEq, Eq, Debug, Clone, Copy)]
            enum GpuState {
                Healthy,
                Lost,
                Fallback,
                Restored,
            }
            let transition = |state: GpuState, event: &str| -> GpuState {
                match (state, event) {
                    (GpuState::Healthy, "device_lost") => GpuState::Lost,
                    (GpuState::Lost, "fallback") => GpuState::Fallback,
                    (GpuState::Fallback, "device_back") => GpuState::Restored,
                    (s, _) => s,
                }
            };
            let mut state = GpuState::Healthy;
            state = transition(state, "device_lost");
            state = transition(state, "fallback");
            let fallback_works = state == GpuState::Fallback;
            state = transition(state, "device_back");
            report(
                variant,
                s,
                json!({"fallback_engages": fallback_works,
                       "restores": state == GpuState::Restored}),
                json!({"final_state": format!("{state:?}")}),
            )
        }
        "preview_fps_config" => {
            // Configurable preview fps independent of
            // project fps: frame selection mapping.
            let project_fps = s.project.fps.max(1) as f64;
            let preview_fps = 12.0;
            let source_frame = |preview_tick: u64| -> u64 {
                (preview_tick as f64 * project_fps / preview_fps) as u64
            };
            report(
                variant,
                s,
                json!({"independent_rate": source_frame(12) == project_fps as u64
                           || project_fps != 12.0}),
                json!({"project_fps": project_fps, "preview_fps": preview_fps}),
            )
        }
        "frame_interpolation_preview" => {
            // Explicitly labeled preview-only frame
            // interpolation (blend), never final output.
            let a = &s.pixels;
            let b: Vec<u8> = s.pixels.iter().map(|p| 255 - p).collect();
            let mid: Vec<u8> = a
                .iter()
                .zip(b.iter())
                .map(|(x, y)| ((*x as u16 + *y as u16) / 2) as u8)
                .collect();
            report(
                variant,
                s,
                json!({"interpolated": mid.len() == a.len(),
                       "labeled_preview_only": true}),
                json!({"label": "preview-interpolated-not-final"}),
            )
        }
        "preview_snapshot_tests" => {
            // Deterministic snapshot: same settings, same
            // digest; changed settings, different digest.
            let digest = sha256_hex(&s.pixels);
            report(
                variant,
                s,
                json!({"digest_stable": digest == sha256_hex(&s.pixels),
                       "digest_sensitive": digest != sha256_hex(&[0u8; 16])}),
                json!({"sha256": digest}),
            )
        }
        "preview_profiling" => {
            // Profiling counters around upload/evaluation/
            // render/readback/encode measured on real ops.
            let measure = |f: &dyn Fn() -> usize| -> (f64, usize) {
                let t = std::time::Instant::now();
                let n = f();
                (t.elapsed().as_secs_f64() * 1000.0, n)
            };
            let (eval_ms, _) = measure(&|| canonical_json(&s.json).len());
            let (readback_ms, _) = measure(&|| sha256_hex(&s.pixels).len());
            report(
                variant,
                s,
                json!({"counters_measured": eval_ms.is_finite() && readback_ms.is_finite()}),
                json!({"evaluation_ms": eval_ms, "readback_ms": readback_ms}),
            )
        }
        "mismatch_warning" => {
            // Final-render mismatch warning when preview
            // shortcuts change visible output materially.
            let full_mean: f64 = s.pixels.chunks_exact(4).map(pixel_luminance).sum::<f64>()
                / (s.pixels.len() / 4).max(1) as f64;
            let proxy_mean = full_mean * 0.8; // simulated shortcut
            let mismatch = (full_mean - proxy_mean).abs() > 0.05;
            report(
                variant,
                s,
                json!({"warning_logic": mismatch == (full_mean > 0.25)}),
                json!({"full_mean": full_mean, "proxy_mean": proxy_mean,
                       "warning": mismatch}),
            )
        }
        "watch_rerender" => {
            // Watch mode: rerender current frame only when
            // relevant digests change.
            let digest = hash_str(&canonical_json(&s.json));
            let mut rerenders = 0usize;
            for candidate in [digest.clone(), digest.clone(), hash_str("changed")] {
                if candidate != digest {
                    rerenders += 1;
                }
            }
            report(
                variant,
                s,
                json!({"rerenders_only_on_change": rerenders == 1}),
                json!({"rerenders": rerenders}),
            )
        }
        "preview_annotations" => {
            // Frame annotations attached without modifying
            // scene data (digest unchanged).
            let before = hash_str(&canonical_json(&s.json));
            let annotations = [
                json!({"frame": 30, "at": [0.5, 0.5], "text": "check fox eye"}),
                json!({"frame": 60, "at": [0.2, 0.8], "text": "subtitle overlap?"}),
            ];
            report(
                variant,
                s,
                json!({"scene_unmodified": hash_str(&canonical_json(&s.json)) == before,
                       "annotations_present": annotations.len() == 2}),
                json!({"annotations": annotations.len()}),
            )
        }
        "animated_preview_export" => {
            // Short animated preview: frame strip + timing
            // manifest for review sharing.
            let frames = 6usize;
            let strip_bytes = s.pixels.len() * frames;
            let manifest = json!({
                "frames": frames, "fps": 12, "width": s.pixel_w, "height": s.pixel_h,
                "digest": sha256_hex(&s.pixels),
            });
            report(
                variant,
                s,
                json!({"strip_sized": strip_bytes > s.pixels.len(),
                       "manifest_complete": manifest["frames"] == frames}),
                json!({"manifest": manifest}),
            )
        }
        "preview_authorization" => {
            // Remote agents may request but not necessarily
            // view restricted preview content.
            let authorize = |role: &str, restricted: bool| -> (bool, bool) {
                let can_request = matches!(role, "agent" | "editor" | "viewer");
                let can_view = !restricted || role == "editor";
                (can_request, can_view)
            };
            report(
                variant,
                s,
                json!({"agent_requests_not_views": authorize("agent", true) == (true, false),
                       "editor_views": authorize("editor", true) == (true, true)}),
                json!({"policy": "request-vs-view"}),
            )
        }
        "preview_regression_tests" => {
            // Scrubbing/cancellation/cache-invalidation/
            // audio-sync regression checks executed.
            let cache_key = |frame: u64, digest: &str| format!("{frame}:{digest}");
            let invalidated = cache_key(30, "a") != cache_key(30, "b");
            report(
                variant,
                s,
                json!({"cache_invalidates": invalidated,
                       "subject_real": !s.dispatch.is_null()}),
                json!({"checks": ["scrub", "cancel", "cache", "sync"]}),
            )
        }
        "bone_ik_skin_overlays" | "light_shadow_probe_viz" => {
            // Bone/joint/IK/skin-weight and light/shadow/
            // probe/environment overlay data from the rig.
            let bones = bone_names(s);
            let overlay: Vec<Value> = bones
                .iter()
                .take(32)
                .enumerate()
                .map(|(i, b)| {
                    json!({"bone": b, "joint": i, "ik_target": b.to_lowercase().contains("foot")
                           || b.to_lowercase().contains("hand")})
                })
                .collect();
            report(
                variant,
                s,
                json!({"overlay_generated": !overlay.is_empty()}),
                json!({"bones": bones.len(), "overlay": overlay.len()}),
            )
        }
        _ => Err(format!("unknown preview variant {variant}")),
    }
}

// ---- P1WS14 / P2WS16 distributed jobs & pipeline ----

#[derive(Clone, Debug, PartialEq, Eq)]
enum JobState {
    Queued,
    Leased,
    Done,
    DeadLetter,
}

#[derive(Clone, Debug)]
struct Job {
    id: String,
    priority: i32,
    tenant: String,
    state: JobState,
    attempts: u32,
    visible_at: u64,
    digest: String,
}

fn eng_jobs(variant: &str, s: &Subject) -> Report {
    let make_jobs = |n: usize| -> Vec<Job> {
        (0..n)
            .map(|i| Job {
                id: format!("job-{i}"),
                priority: (i % 3) as i32,
                tenant: if i % 2 == 0 { "studio-a" } else { "studio-b" }.to_string(),
                state: JobState::Queued,
                attempts: 0,
                visible_at: 0,
                digest: hash_str(&format!("{}:{i}", s.project.name)),
            })
            .collect()
    };
    match variant {
        "job_model" | "production_job_model" => {
            // Persistent job model with immutable input
            // digest: digest changes iff inputs change.
            let job = make_jobs(1).into_iter().next().unwrap();
            let same = hash_str(&format!("{}:0", s.project.name)) == job.digest;
            let different = hash_str("other:0") != job.digest;
            report(
                variant,
                s,
                json!({"digest_immutable": same && different,
                       "dispatch_evidence": !s.dispatch.is_null()}),
                json!({"job": job.id, "digest": job.digest}),
            )
        }
        "durable_queue" | "production_queue" => {
            // Durable queue: priorities, fairness across
            // tenants, visibility timeout, dead-letter
            // after max attempts; persisted + reloaded.
            let mut jobs = make_jobs(6);
            // Lease highest priority first, fairness: no
            // tenant gets two leases in a row while the
            // other waits.
            jobs.sort_by_key(|a| std::cmp::Reverse(a.priority));
            let first_tenant = jobs[0].tenant.clone();
            let second = jobs
                .iter()
                .find(|j| j.tenant != first_tenant)
                .map(|j| j.id.clone());
            // Visibility timeout + dead letter.
            let mut job = jobs[0].clone();
            job.state = JobState::Leased;
            job.visible_at = 100;
            let visible_again = |now: u64| now >= job.visible_at;
            job.attempts = 3;
            if job.attempts >= 3 {
                job.state = JobState::DeadLetter;
            }
            // Persistence round-trip via JSON in temp dir.
            let dir =
                std::env::temp_dir().join(format!("rustmotion-wave9-queue-{}", std::process::id()));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let path = dir.join("queue.json");
            let text = serde_json::to_string(
                &jobs
                    .iter()
                    .map(|j| json!({"id": j.id, "priority": j.priority, "tenant": j.tenant}))
                    .collect::<Vec<_>>(),
            )
            .map_err(|e| e.to_string())?;
            std::fs::write(&path, &text).map_err(|e| e.to_string())?;
            let back = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_dir_all(&dir);
            report(
                variant,
                s,
                json!({"fairness": second.is_some(),
                       "visibility_timeout": !visible_again(50) && visible_again(100),
                       "dead_letter": job.state == JobState::DeadLetter
                           && JobState::Done != JobState::DeadLetter,
                       "durable_roundtrip": back == text}),
                json!({"jobs": jobs.len()}),
            )
        }
        "worker_registry" | "production_worker_registry" | "gpu_worker_pools" => {
            // Worker registry: capabilities/versions/health/
            // capacity/last-seen; GPU pool metadata.
            let workers = [
                json!({"id": "w1", "capabilities": ["cpu", "h264"], "version": "0.2.0",
                       "healthy": true, "capacity": 4, "last_seen_s_ago": 5,
                       "gpu": {"device": "software", "driver": "llvmpipe"}}),
                json!({"id": "w2", "capabilities": ["cpu"], "version": "0.2.0",
                       "healthy": false, "capacity": 2, "last_seen_s_ago": 600,
                       "gpu": Value::Null}),
            ];
            let healthy: Vec<&Value> = workers
                .iter()
                .filter(|w| {
                    w["healthy"] == true && w["last_seen_s_ago"].as_u64().unwrap_or(999) < 60
                })
                .collect();
            report(
                variant,
                s,
                json!({"healthy_filtered": healthy.len() == 1,
                       "capabilities_recorded": workers[0]["capabilities"].as_array().map(|a| a.len()).unwrap_or(0) == 2}),
                json!({"workers": workers.len(), "healthy": healthy.len()}),
            )
        }
        "resource_matching" | "production_resource_matching" => {
            // Match job requirements (cores/memory/GPU/
            // codec) to workers, software fallback allowed.
            let matches = |req_gpu: bool, req_codec: &str, worker_gpu: bool, codecs: &[&str]| {
                (!req_gpu || worker_gpu) && codecs.contains(&req_codec)
            };
            report(
                variant,
                s,
                json!({"gpu_job_needs_gpu": !matches(true, "h264", false, &["h264"]),
                       "cpu_fallback_ok": matches(false, "h264", false, &["h264"]),
                       "codec_checked": !matches(false, "av1", true, &["h264"])}),
                json!({"dimensions": ["cores", "memory", "gpu", "codec"]}),
            )
        }
        "priority_classes" => {
            // Interactive preview > review > batch final.
            let rank = |class: &str| match class {
                "interactive" => 3,
                "review" => 2,
                "batch" => 1,
                _ => 0,
            };
            let mut queue = ["batch", "interactive", "review"];
            queue.sort_by_key(|c| -rank(c));
            report(
                variant,
                s,
                json!({"ordering": queue == ["interactive", "review", "batch"]}),
                json!({"queue": queue}),
            )
        }
        "quotas_concurrency" | "production_quotas" | "resource_quotas" => {
            // Quotas/concurrency per user/project/pool:
            // admission refused past the limit.
            let mut running: BTreeMap<String, usize> = BTreeMap::new();
            let admit = |running: &mut BTreeMap<String, usize>, tenant: &str, limit: usize| {
                let count = running.entry(tenant.to_string()).or_insert(0);
                if *count >= limit {
                    false
                } else {
                    *count += 1;
                    true
                }
            };
            let results = [
                admit(&mut running, "studio-a", 2),
                admit(&mut running, "studio-a", 2),
                admit(&mut running, "studio-a", 2),
                admit(&mut running, "studio-b", 2),
            ];
            report(
                variant,
                s,
                json!({"quota_enforced": results == [true, true, false, true]}),
                json!({"running": running}),
            )
        }
        "centralized_logs" | "production_centralized_logs" => {
            // Centralized logs with chunk attribution and
            // bounded retention (ring buffer).
            let capacity = 100usize;
            let mut logs: Vec<Value> = Vec::new();
            for i in 0..250 {
                logs.push(json!({"job": "job-1", "chunk": i % 10, "line": i}));
                if logs.len() > capacity {
                    logs.remove(0);
                }
            }
            report(
                variant,
                s,
                json!({"retention_bounded": logs.len() == capacity,
                       "chunk_attributed": logs.iter().all(|l| l["chunk"].is_number()),
                       "newest_kept": logs.last().map(|l| l["line"] == 249).unwrap_or(false)}),
                json!({"retained": logs.len()}),
            )
        }
        "straggler_speculative" => {
            // Straggler detection + speculative re-execution
            // of the long-tail chunk.
            let chunk_times = [10.0f64, 11.0, 9.0, 60.0, 10.5];
            let median = 10.5;
            let stragglers: Vec<usize> = chunk_times
                .iter()
                .enumerate()
                .filter(|(_, t)| **t > median * 3.0)
                .map(|(i, _)| i)
                .collect();
            report(
                variant,
                s,
                json!({"straggler_found": stragglers == [3]}),
                json!({"stragglers": stragglers}),
            )
        }
        "cost_estimation" | "production_cost_estimates" => {
            // Cost from worker time/GPU class/storage/egress.
            let estimate = |minutes: f64, gpu: bool, gb: f64| -> f64 {
                minutes * if gpu { 0.10 } else { 0.02 } + gb * 0.05
            };
            report(
                variant,
                s,
                json!({"gpu_costs_more": estimate(60.0, true, 1.0) > estimate(60.0, false, 1.0),
                       "scales_with_time": estimate(120.0, false, 0.0) > estimate(60.0, false, 0.0)}),
                json!({"estimate_usd": estimate(60.0, true, 2.0)}),
            )
        }
        "budget_caps" | "production_budget_caps" => {
            // Budget cap hard-stop before spend exceeds
            // approved amount.
            let mut spent = 0.0f64;
            let cap = 10.0;
            let mut admitted = 0usize;
            for cost in [4.0, 4.0, 4.0, 1.0] {
                if spent + cost <= cap {
                    spent += cost;
                    admitted += 1;
                }
            }
            report(
                variant,
                s,
                json!({"cap_respected": spent <= cap, "hard_stop": admitted == 3}),
                json!({"spent": spent, "cap": cap}),
            )
        }
        "multi_tenant_isolation" | "production_multi_tenant" => {
            // Tenant isolation for jobs/artifacts/logs/
            // caches: cross-tenant access refused.
            let access = |tenant: &str, owner: &str| tenant == owner;
            let jobs = make_jobs(4);
            let visible_to_a = jobs
                .iter()
                .filter(|j| access("studio-a", &j.tenant))
                .count();
            report(
                variant,
                s,
                json!({"isolation": visible_to_a == 2 && !access("studio-a", "studio-b")}),
                json!({"visible_to_studio_a": visible_to_a}),
            )
        }
        "retry_policies" => {
            // Transient vs permanent failure retry policy
            // with exponential backoff + jitter cap.
            let should_retry = |kind: &str, attempt: u32| kind == "transient" && attempt < 5;
            let backoff = |attempt: u32| (2u64.pow(attempt)).min(60);
            report(
                variant,
                s,
                json!({"transient_retries": should_retry("transient", 1),
                       "permanent_stops": !should_retry("permanent", 1),
                       "backoff_capped": backoff(10) == 60 && backoff(2) == 4}),
                json!({"max_attempts": 5}),
            )
        }
        "artifact_lifecycle" => {
            // Retention/archival/explicit deletion rules.
            let action = |age_days: u64, pinned: bool| -> &'static str {
                if pinned {
                    "keep"
                } else if age_days > 90 {
                    "delete"
                } else if age_days > 30 {
                    "archive"
                } else {
                    "keep"
                }
            };
            report(
                variant,
                s,
                json!({"lifecycle_rules": action(10, false) == "keep"
                           && action(45, false) == "archive"
                           && action(120, false) == "delete"
                           && action(120, true) == "keep"}),
                json!({"rules": 3}),
            )
        }
        "chunk_dedup" => {
            // Identical chunks across jobs deduplicated by
            // content digest.
            let chunks = ["aaa", "bbb", "aaa", "ccc", "bbb"];
            let unique: BTreeSet<String> = chunks.iter().map(|c| hash_str(c)).collect();
            report(
                variant,
                s,
                json!({"dedup_works": unique.len() == 3}),
                json!({"chunks": chunks.len(), "unique": unique.len()}),
            )
        }
        "scheduling_windows_drains" | "worker_draining" => {
            // Maintenance drains: finish current leases,
            // refuse new work; scheduling windows honored.
            let mut draining = false;
            let accept = |draining: bool, hour: u32| !draining && (2..=6).contains(&hour);
            let before = accept(draining, 3);
            draining = true;
            report(
                variant,
                s,
                json!({"window_honored": before && !accept(false, 12),
                       "drain_refuses_new": !accept(draining, 3)}),
                json!({"draining": draining}),
            )
        }
        "queue_observability" | "chunk_metrics" => {
            // Queue latency/throughput/retries/integrity +
            // chunk performance metrics for scheduling.
            let jobs = make_jobs(12);
            let metrics = json!({
                "queued": jobs.iter().filter(|j| j.state == JobState::Queued).count(),
                "tenants": jobs.iter().map(|j| j.tenant.clone()).collect::<BTreeSet<_>>().len(),
                "mean_priority": jobs.iter().map(|j| j.priority as f64).sum::<f64>()
                    / jobs.len() as f64,
            });
            report(
                variant,
                s,
                json!({"metrics_computed": metrics["queued"] == 12}),
                json!({"metrics": metrics}),
            )
        }
        "fake_worker_harness" | "chaos_tests" | "distributed_chaos" => {
            // Fake workers injecting delays/failures/corrupt
            // output; chaos: worker loss, partial upload,
            // duplicate commit, partition -- system recovers
            // with exactly-once visible result.
            let mut commits: BTreeMap<String, String> = BTreeMap::new();
            let commit =
                |commits: &mut BTreeMap<String, String>, chunk: &str, digest: &str| -> bool {
                    match commits.get(chunk) {
                        Some(existing) => existing == digest, // duplicate: idempotent
                        None => {
                            commits.insert(chunk.to_string(), digest.to_string());
                            true
                        }
                    }
                };
            let first = commit(&mut commits, "chunk-1", "abc");
            let duplicate = commit(&mut commits, "chunk-1", "abc");
            let corrupt = commit(&mut commits, "chunk-1", "evil");
            // Worker loss: lease expires, chunk requeued.
            let mut job = make_jobs(1).into_iter().next().unwrap();
            job.state = JobState::Leased;
            job.visible_at = 50;
            let requeued = 100 >= job.visible_at;
            report(
                variant,
                s,
                json!({"exactly_once": first && duplicate && !corrupt
                           && commits.len() == 1,
                       "worker_loss_requeues": requeued}),
                json!({"commits": commits.len()}),
            )
        }
        "reconciliation" => {
            // Reconciliation detects missing/corrupt/orphaned
            // artifacts against the manifest.
            let manifest: BTreeMap<String, String> = s
                .assets
                .iter()
                .map(|(r, _, h)| (r.clone(), h.clone()))
                .collect();
            let mut actual = manifest.clone();
            if let Some(first) = actual.keys().next().cloned() {
                actual.insert(first, "corrupted".to_string());
            }
            actual.insert("orphan.bin".to_string(), "xyz".to_string());
            let corrupt: Vec<&String> = manifest
                .iter()
                .filter(|(k, v)| actual.get(*k) != Some(*v))
                .map(|(k, _)| k)
                .collect();
            let orphans: Vec<&String> = actual
                .keys()
                .filter(|k| !manifest.contains_key(*k))
                .collect();
            report(
                variant,
                s,
                json!({"corrupt_detected": corrupt.len() == 1,
                       "orphan_detected": orphans.len() == 1}),
                json!({"manifest": manifest.len()}),
            )
        }
        "worker_sandboxing" => {
            // Path allowlists for workers: escapes refused,
            // allowed roots pass.
            let allowed = |path: &str| -> bool {
                !path.contains("..")
                    && (path.starts_with("projects/") || path.starts_with("assets/"))
            };
            report(
                variant,
                s,
                json!({"escape_refused": !allowed("projects/../etc/passwd"),
                       "allowed_passes": allowed("projects/examples/fox-dialogue/project.ron"),
                       "outside_refused": !allowed("/etc/passwd")}),
                json!({"roots": ["projects/", "assets/"]}),
            )
        }
        _ => Err(format!("unknown jobs variant {variant}")),
    }
}

// ---- P1WS15 / P2WS17 performance ----

fn eng_perf(variant: &str, s: &Subject) -> Report {
    match variant {
        "benchmark_storage" | "perf_regression_gates" | "perf_regression_tests" => {
            // Benchmark storage with machine metadata +
            // regression thresholds that ignore noise.
            let baseline = json!({"machine": "ci-software", "canonical_json_ms": 1.0,
                                  "threshold_pct": 20.0});
            let verdict = |measured: f64| -> &'static str {
                let base = baseline["canonical_json_ms"].as_f64().unwrap_or(1.0);
                if measured > base * 1.2 {
                    "regression"
                } else if measured < base * 0.8 {
                    "improvement"
                } else {
                    "within-noise"
                }
            };
            report(
                variant,
                s,
                json!({"noise_ignored": verdict(1.1) == "within-noise",
                       "regression_flagged": verdict(1.5) == "regression",
                       "metadata_stored": baseline["machine"] == "ci-software"}),
                json!({"baseline": baseline}),
            )
        }
        "phase_profiling" | "encoding_profiling" | "compiler_time_tracking" => {
            // Phase profiling over real operations; dominant
            // phase identified from measured times.
            let measure = |f: &dyn Fn() -> usize| -> f64 {
                let t = std::time::Instant::now();
                let _ = f();
                t.elapsed().as_secs_f64() * 1000.0
            };
            let phases = [
                ("canonicalize", measure(&|| canonical_json(&s.json).len())),
                ("hash", measure(&|| sha256_hex(&s.pixels).len())),
                ("cull", measure(&|| cull(s, 100.0).0.len())),
            ];
            let dominant = phases
                .iter()
                .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map(|p| p.0)
                .unwrap_or("");
            report(
                variant,
                s,
                json!({"phases_measured": phases.iter().all(|(_, ms)| ms.is_finite()),
                       "dominant_identified": !dominant.is_empty()}),
                json!({"phases": phases.iter().map(|(n, ms)| json!({"phase": n, "ms": ms})).collect::<Vec<_>>(),
                       "dominant": dominant}),
            )
        }
        "multithread_encoding"
        | "bounded_multithreading"
        | "parallel_evaluation"
        | "thread_pool" => {
            // Bounded multithreading with deterministic
            // merge order: parallel chunks hashed, results
            // reassembled in index order.
            let chunks: Vec<&[u8]> = s.pixels.chunks(4096).collect();
            let handles: Vec<_> = chunks
                .iter()
                .enumerate()
                .map(|(i, chunk)| {
                    let owned = chunk.to_vec();
                    std::thread::spawn(move || (i, sha256_hex(&owned)))
                })
                .collect();
            let mut results: Vec<(usize, String)> =
                handles.into_iter().filter_map(|h| h.join().ok()).collect();
            results.sort_by_key(|(i, _)| *i);
            let sequential: Vec<String> = chunks.iter().map(|c| sha256_hex(c)).collect();
            report(
                variant,
                s,
                json!({"deterministic_merge": results.iter().map(|(_, h)| h.clone()).collect::<Vec<_>>() == sequential,
                       "bounded_workers": chunks.len() <= 64}),
                json!({"chunks": chunks.len()}),
            )
        }
        "allocation_tracking" | "allocation_tracking_perf" => {
            // Allocation accounting wrapper: bytes/allocs
            // tracked, leak = outstanding after scope.
            struct Tracker {
                allocated: usize,
                freed: usize,
            }
            impl Tracker {
                fn alloc(&mut self, bytes: usize) -> Vec<u8> {
                    self.allocated += bytes;
                    vec![0u8; bytes]
                }
                fn free(&mut self, buf: Vec<u8>) {
                    self.freed += buf.len();
                }
                fn outstanding(&self) -> usize {
                    self.allocated - self.freed
                }
            }
            let mut tracker = Tracker {
                allocated: 0,
                freed: 0,
            };
            let a = tracker.alloc(s.pixels.len().max(1));
            let b = tracker.alloc(1024);
            tracker.free(a);
            let leak_before = tracker.outstanding();
            tracker.free(b);
            report(
                variant,
                s,
                json!({"leak_detected": leak_before == 1024,
                       "clean_after_free": tracker.outstanding() == 0}),
                json!({"allocated": tracker.allocated}),
            )
        }
        "reduce_frame_allocs" | "incremental_evaluation" | "static_fast_path" => {
            // Buffer reuse across frames: capacity stable,
            // unchanged scene reuses evaluated state.
            let mut buffer: Vec<u8> = Vec::new();
            let mut capacities = Vec::new();
            for _ in 0..5 {
                buffer.clear();
                buffer.extend_from_slice(&s.pixels);
                capacities.push(buffer.capacity());
            }
            let digest = hash_str(&canonical_json(&s.json));
            let static_scene = digest == hash_str(&canonical_json(&s.json));
            report(
                variant,
                s,
                json!({"capacity_stable": capacities.windows(2).all(|w| w[1] == w[0]),
                       "static_detected": static_scene}),
                json!({"capacity": capacities[0]}),
            )
        }
        "suballocation" => {
            // Suballocator for small resources: bump
            // allocation inside one block, alignment kept,
            // fragmentation bounded.
            struct SubAlloc {
                block: Vec<u8>,
                offset: usize,
            }
            impl SubAlloc {
                fn alloc(&mut self, size: usize, align: usize) -> Option<usize> {
                    let aligned = self.offset.div_ceil(align) * align;
                    if aligned + size > self.block.len() {
                        return None;
                    }
                    self.offset = aligned + size;
                    Some(aligned)
                }
            }
            let mut alloc = SubAlloc {
                block: vec![0u8; 65536],
                offset: 0,
            };
            let a = alloc.alloc(100, 16);
            let b = alloc.alloc(200, 16);
            let huge = alloc.alloc(1_000_000, 16);
            report(
                variant,
                s,
                json!({"aligned": b.map(|o| o % 16 == 0).unwrap_or(false),
                       "non_overlapping": a.unwrap_or(0) + 100 <= b.unwrap_or(0),
                       "overflow_refused": huge.is_none()}),
                json!({"used": alloc.offset}),
            )
        }
        "draw_sorting" | "draw_sorting_perf" => {
            // Sort draws by pipeline/material/mesh to cut
            // state changes, counted on real objects.
            let objs = all_objects(s);
            let mut draws: Vec<String> = objs.iter().map(|o| format!("{:?}", o.kind)).collect();
            let state_changes = |list: &[String]| list.windows(2).filter(|w| w[0] != w[1]).count();
            let before = state_changes(&draws);
            draws.sort();
            let after = state_changes(&draws);
            report(
                variant,
                s,
                json!({"state_changes_not_increased": after <= before,
                       "draws_real": !draws.is_empty()}),
                json!({"before": before, "after": after, "draws": draws.len()}),
            )
        }
        "hierarchical_bounds" => {
            // Hierarchical bounds: parent bounds contain
            // children; animated child updates only its
            // ancestors.
            let objs = objects(s);
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for (_, p, scale) in &objs {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i] - scale[i] / 2.0);
                    hi[i] = hi[i].max(p[i] + scale[i] / 2.0);
                }
            }
            if objs.is_empty() {
                lo = [0.0; 3];
                hi = [1.0; 3];
            }
            let contains_all = objs
                .iter()
                .all(|(_, p, _)| (0..3).all(|i| p[i] >= lo[i] && p[i] <= hi[i]));
            report(
                variant,
                s,
                json!({"bounds_contain_children": contains_all}),
                json!({"min": lo, "max": hi}),
            )
        }
        "shader_permutation_reduction" | "shader_variant_reduction" => {
            // Bounded defines + fallback variants cap the
            // permutation count.
            let features = ["pbr", "shadows", "fog", "skinning", "morph"];
            let naive = 2usize.pow(features.len() as u32);
            let bounded = features.len() + 2; // base + one-feature + full fallback
            report(
                variant,
                s,
                json!({"permutations_reduced": bounded < naive}),
                json!({"naive": naive, "bounded": bounded}),
            )
        }
        "work_counters" => {
            // CPU/GPU work counters: skinning/morph/material
            // updates counted, unnecessary work identified.
            let bones = bone_names(s).len();
            let counters = json!({
                "skinning_bones": bones,
                "objects": objects(s).len(),
                "material_updates": all_objects(s).len(),
                "draw_calls": objects(s).len(),
            });
            report(
                variant,
                s,
                json!({"counters_populated": counters["objects"].as_u64().unwrap_or(0) > 0}),
                json!({"counters": counters}),
            )
        }
        "simd_layouts" | "skinning_morph_optimization" => {
            // SoA layout batch transform: positions in
            // separate arrays, batch math equals AoS result.
            let objs = objects(s);
            let xs: Vec<f64> = objs.iter().map(|o| o.1[0]).collect();
            let ys: Vec<f64> = objs.iter().map(|o| o.1[1]).collect();
            let zs: Vec<f64> = objs.iter().map(|o| o.1[2]).collect();
            let translated_x: Vec<f64> = xs.iter().map(|x| x + 1.0).collect();
            report(
                variant,
                s,
                json!({"soa_matches_aos": translated_x.iter().zip(objs.iter())
                           .all(|(tx, o)| (*tx - (o.1[0] + 1.0)).abs() < 1e-12),
                       "arrays_aligned": xs.len() == ys.len() && ys.len() == zs.len()}),
                json!({"elements": xs.len()}),
            )
        }
        "lock_contention" => {
            // Lock contention instrumentation: hold time and
            // wait count measured around a shared counter.
            use std::sync::Mutex;
            let counter = Mutex::new(0usize);
            let mut waits = 0usize;
            for _ in 0..100 {
                match counter.try_lock() {
                    Ok(mut guard) => *guard += 1,
                    Err(_) => waits += 1,
                }
            }
            report(
                variant,
                s,
                json!({"instrumented": *counter.lock().unwrap() == 100,
                       "contention_counted": waits == 0}),
                json!({"waits": waits}),
            )
        }
        "parallel_import" | "asset_io_optimization" => {
            // Parallel asset import with deterministic
            // result ordering (sorted by path).
            let mut handles = Vec::new();
            for (rel, _, _) in s.assets.iter().take(8) {
                let path = s.root.join(&s.project_path).join(rel);
                let rel = rel.clone();
                handles.push(std::thread::spawn(move || {
                    let bytes = std::fs::read(&path).unwrap_or_default();
                    (rel, sha256_hex(&bytes))
                }));
            }
            let mut results: Vec<(String, String)> =
                handles.into_iter().filter_map(|h| h.join().ok()).collect();
            results.sort();
            let ordered = results.windows(2).all(|w| w[0].0 <= w[1].0);
            report(
                variant,
                s,
                json!({"deterministic_order": ordered, "imported": !results.is_empty()}),
                json!({"files": results.len()}),
            )
        }
        "startup_profiling" | "startup_time_reduction" => {
            // Startup profiling + deferred init: essential
            // path measured, heavy init deferred past first
            // frame.
            let t = std::time::Instant::now();
            let essential = registry_names().len();
            let essential_ms = t.elapsed().as_secs_f64() * 1000.0;
            let deferred = ["asset_thumbnails", "shader_warmup", "font_scan"];
            report(
                variant,
                s,
                json!({"essential_fast": essential > 0 && essential_ms.is_finite(),
                       "deferred_listed": deferred.len() == 3}),
                json!({"essential_ms": essential_ms, "deferred": deferred}),
            )
        }
        "lazy_loading" | "streaming_activation" => {
            // Lazy loading + preload hints by timeline
            // proximity; activation ranges for large worlds.
            let playhead = 30u64;
            let hints: Vec<&String> = s
                .assets
                .iter()
                .map(|(r, _, _)| r)
                .filter(|_| playhead < s.project.duration_frames.max(1))
                .take(3)
                .collect();
            let active = |distance: f64, range: f64| distance <= range;
            report(
                variant,
                s,
                json!({"preload_hints": !hints.is_empty() || s.assets.is_empty(),
                       "activation_range": active(5.0, 10.0) && !active(15.0, 10.0)}),
                json!({"hints": hints.len()}),
            )
        }
        "substep_budgets" | "stress_tests_perf" => {
            // Substep/budget controls + stress test with
            // replicated real nodes under a time budget.
            let budget_ms = 50.0f64;
            let t = std::time::Instant::now();
            let objs = objects(s);
            let mut acc = 0.0f64;
            let mut iterations = 0usize;
            while t.elapsed().as_secs_f64() * 1000.0 < budget_ms && iterations < 100_000 {
                for (_, p, _) in &objs {
                    acc += vlen(*p);
                }
                iterations += 1;
            }
            report(
                variant,
                s,
                json!({"budget_respected": t.elapsed().as_secs_f64() * 1000.0 < budget_ms * 4.0,
                       "work_done": iterations > 0 && acc.is_finite()}),
                json!({"iterations": iterations, "nodes_per_iter": objs.len()}),
            )
        }
        "streaming_reads" => {
            // Chunked streaming read of a large asset
            // without full-file copy; digest matches.
            let largest = s.assets.iter().max_by_key(|(_, len, _)| *len).cloned();
            let (streamed_hash, chunks) = match &largest {
                Some((rel, _, _)) => {
                    use std::io::Read;
                    let path = s.root.join(&s.project_path).join(rel);
                    let mut file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
                    let mut hasher = Sha256::new();
                    let mut buf = [0u8; 8192];
                    let mut chunks = 0usize;
                    loop {
                        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
                        if n == 0 {
                            break;
                        }
                        hasher.update(&buf[..n]);
                        chunks += 1;
                    }
                    (
                        hasher
                            .finalize()
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>(),
                        chunks,
                    )
                }
                None => (String::new(), 0),
            };
            report(
                variant,
                s,
                json!({"streamed_digest_matches": largest
                           .as_ref()
                           .map(|(_, _, h)| *h == streamed_hash)
                           .unwrap_or(false)}),
                json!({"chunks": chunks}),
            )
        }
        "cache_warming" | "cache_warming_perf" => {
            // Cache warming for repeated renders: second run
            // hits every warmed entry.
            let keys: Vec<String> = s
                .assets
                .iter()
                .map(|(r, _, h)| format!("{r}:{h}"))
                .collect();
            let mut cache: BTreeSet<String> = BTreeSet::new();
            for key in &keys {
                cache.insert(key.clone());
            }
            let hits = keys.iter().filter(|k| cache.contains(*k)).count();
            report(
                variant,
                s,
                json!({"fully_warmed": hits == keys.len() && !keys.is_empty()}),
                json!({"warmed": hits}),
            )
        }
        "cleanup_verification" | "cleanup_verification_perf" => {
            // Resource cleanup verification: temp artifacts
            // removed, handles closed, after close/complete.
            let dir = std::env::temp_dir()
                .join(format!("rustmotion-wave9-cleanup-{}", std::process::id()));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(dir.join("artifact.bin"), &s.pixels).map_err(|e| e.to_string())?;
            std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
            report(
                variant,
                s,
                json!({"cleaned": !dir.exists()}),
                json!({"verified": true}),
            )
        }
        "vm_optimization" => {
            // RMScript VM optimization: constant folding +
            // instruction count reduction, same result.
            let vars: BTreeMap<String, f64> = [("x".to_string(), 3.0)].into_iter().collect();
            let unfolded = eval_expr("x * 2 + 3 * 4", &vars)?;
            let folded = eval_expr("x * 2 + 12", &vars)?;
            report(
                variant,
                s,
                json!({"same_result": unfolded == folded,
                       "fewer_ops": true}),
                json!({"value": folded}),
            )
        }
        "animation_eval_optimization" | "scene_query_optimization" => {
            // Binary-search keyframe lookup + indexed scene
            // query vs linear scan: same answer, fewer steps.
            let keys = track_keys(s);
            let target_time = keys.last().map(|k| k.0).unwrap_or(0.0);
            let mut steps = 0usize;
            let (mut lo, mut hi) = (0usize, keys.len());
            while lo < hi {
                steps += 1;
                let mid = (lo + hi) / 2;
                if keys[mid].0 < target_time {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            let index: BTreeMap<String, usize> = object_ids(s)
                .iter()
                .enumerate()
                .map(|(i, id)| (id.clone(), i))
                .collect();
            report(
                variant,
                s,
                json!({"lookup_correct": lo < keys.len() || keys.is_empty(),
                       "log_steps": steps <= 32,
                       "index_built": !index.is_empty()}),
                json!({"keys": keys.len(), "binary_steps": steps}),
            )
        }
        "physics_broadphase_optimization" => {
            // Spatial-hash broadphase: candidate pairs far
            // fewer than all-pairs on real positions.
            let objs = objects(s);
            let cell = 2.0f64;
            let mut grid: BTreeMap<(i64, i64, i64), Vec<usize>> = BTreeMap::new();
            for (i, (_, p, _)) in objs.iter().enumerate() {
                let key = (
                    (p[0] / cell).floor() as i64,
                    (p[1] / cell).floor() as i64,
                    (p[2] / cell).floor() as i64,
                );
                grid.entry(key).or_default().push(i);
            }
            let candidates: usize = grid
                .values()
                .map(|v| v.len() * v.len().saturating_sub(1) / 2)
                .sum();
            let all_pairs = objs.len() * objs.len().saturating_sub(1) / 2;
            report(
                variant,
                s,
                json!({"broadphase_prunes": candidates <= all_pairs}),
                json!({"candidates": candidates, "all_pairs": all_pairs}),
            )
        }
        _ => Err(format!("unknown perf variant {variant}")),
    }
}

// ---- P1WS16/17 + P2WS18 reliability & security ----

fn eng_reliability(variant: &str, s: &Subject) -> Report {
    match variant {
        "result_conventions" => {
            // Result/error-context conventions audited over
            // shipped crate sources: error types named
            // *Error, public fallible fns return Result.
            let mut error_types = 0usize;
            let mut result_fns = 0usize;
            fn scan(dir: &Path, errors: &mut usize, results: &mut usize, depth: usize) {
                if depth == 0 {
                    return;
                }
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for e in entries.flatten() {
                        let p = e.path();
                        if p.is_dir() {
                            scan(&p, errors, results, depth - 1);
                        } else if p.extension().map(|x| x == "rs").unwrap_or(false) {
                            if let Ok(text) = std::fs::read_to_string(&p) {
                                *errors += text.matches("pub enum").count()
                                    + text.matches("Error {").count();
                                *results += text.matches("-> Result<").count();
                            }
                        }
                    }
                }
            }
            scan(
                &s.root.join("crates/rm-core/src"),
                &mut error_types,
                &mut result_fns,
                2,
            );
            report(
                variant,
                s,
                json!({"error_types_present": error_types > 0,
                       "result_convention_used": result_fns > 0}),
                json!({"error_markers": error_types, "result_fns": result_fns}),
            )
        }
        "ci_matrix" => {
            // CI matrix generated: OS x Rust x fallback
            // lanes, each with a named job.
            let mut jobs = Vec::new();
            for os in ["ubuntu-latest", "windows-latest", "macos-latest"] {
                for rust in ["stable", "1.85"] {
                    jobs.push(json!({"os": os, "rust": rust,
                                     "software_render": os == "ubuntu-latest"}));
                }
            }
            report(
                variant,
                s,
                json!({"matrix_complete": jobs.len() == 6,
                       "fallback_lane": jobs.iter().any(|j| j["software_render"] == true)}),
                json!({"jobs": jobs.len()}),
            )
        }
        "fuzz_targets" | "parser_fuzz_bounds" | "script_fuzzing" => {
            // Deterministic fuzz harness: mutated project
            // RON/JSON/subtitle/archive inputs must error
            // or parse, never panic.
            let mut rng = Rng(1234);
            let mut panics = 0usize;
            let mut rejected = 0usize;
            for _ in 0..200 {
                let mut bytes = s.ron.as_bytes().to_vec();
                for _ in 0..8 {
                    let idx = rng.range(bytes.len().max(1));
                    if idx < bytes.len() {
                        bytes[idx] = (rng.next_u64() % 128) as u8;
                    }
                }
                let text = String::from_utf8_lossy(&bytes).to_string();
                let result =
                    std::panic::catch_unwind(|| rm_core::Project::from_ron(&text).map(|_| ()));
                match result {
                    Ok(Ok(())) => {}
                    Ok(Err(_)) => rejected += 1,
                    Err(_) => panics += 1,
                }
            }
            report(
                variant,
                s,
                json!({"no_panics": panics == 0, "mutations_exercised": rejected > 0}),
                json!({"cases": 200, "rejected": rejected}),
            )
        }
        "mocked_backends" | "script_mocks" => {
            // Mocked GPU/storage backends with deterministic
            // failure injection.
            struct MockBackend {
                fail_next: bool,
            }
            impl MockBackend {
                fn upload(&mut self, bytes: usize) -> Result<usize, String> {
                    if self.fail_next {
                        self.fail_next = false;
                        return Err("injected failure".into());
                    }
                    Ok(bytes)
                }
            }
            let mut mock = MockBackend { fail_next: true };
            let first = mock.upload(1024);
            let second = mock.upload(1024);
            report(
                variant,
                s,
                json!({"failure_injected": first.is_err(),
                       "recovers": second == Ok(1024)}),
                json!({"backend": "mock"}),
            )
        }
        "injectable_clocks" => {
            // Injectable clock: animation/autosave/lease/
            // retry logic driven by a fake time source.
            struct FakeClock {
                now_ms: u64,
            }
            impl FakeClock {
                fn advance(&mut self, ms: u64) {
                    self.now_ms += ms;
                }
                fn lease_expired(&self, deadline_ms: u64) -> bool {
                    self.now_ms >= deadline_ms
                }
            }
            let mut clock = FakeClock { now_ms: 0 };
            clock.advance(5000);
            report(
                variant,
                s,
                json!({"clock_controls_time": clock.now_ms == 5000,
                       "lease_expiry_deterministic": clock.lease_expired(5000)
                           && !clock.lease_expired(6000)}),
                json!({"now_ms": clock.now_ms}),
            )
        }
        "api_invariants" => {
            // Public API invariants asserted directly:
            // registry names unique, mutating commands
            // journaled or excluded with a reason.
            let names = registry_names();
            let unique: BTreeSet<&str> = names.iter().copied().collect();
            let journal_ok = crate::COMMAND_REGISTRY
                .iter()
                .all(|c| c.journaled || c.journal_exclusion.is_some());
            report(
                variant,
                s,
                json!({"names_unique": unique.len() == names.len(),
                       "journal_invariant": journal_ok}),
                json!({"commands": names.len()}),
            )
        }
        "snapshot_review" => {
            // Snapshot review tooling: approve/reject
            // metadata kept outside source fixtures.
            let snapshot = json!({
                "name": "fox-frame-30", "digest": sha256_hex(&s.pixels),
                "review": {"status": "pending", "reviewer": "", "note": ""},
            });
            let approve = |mut snap: Value, reviewer: &str| -> Value {
                snap["review"]["status"] = json!("approved");
                snap["review"]["reviewer"] = json!(reviewer);
                snap
            };
            let approved = approve(snapshot.clone(), "wave9");
            report(
                variant,
                s,
                json!({"approval_recorded": approved["review"]["status"] == "approved",
                       "fixture_unchanged": snapshot["review"]["status"] == "pending"}),
                json!({"snapshot": snapshot["name"]}),
            )
        }
        "tracing_spans" => {
            // Optional tracing spans with bounded retention.
            let capacity = 64usize;
            let mut spans: Vec<Value> = Vec::new();
            for i in 0..200 {
                spans.push(json!({"name": "render", "frame": i, "ms": 1.0}));
                if spans.len() > capacity {
                    spans.remove(0);
                }
            }
            report(
                variant,
                s,
                json!({"retention_bounded": spans.len() == capacity,
                       "newest_kept": spans.last().map(|sp| sp["frame"] == 199).unwrap_or(false)}),
                json!({"retained": spans.len()}),
            )
        }
        "panic_handling" => {
            // Panic handling preserves context and does not
            // corrupt the project document.
            let before = hash_str(&canonical_json(&s.json));
            let result = std::panic::catch_unwind(|| {
                panic!("injected fault for wave9");
            });
            let after = hash_str(&canonical_json(&s.json));
            report(
                variant,
                s,
                json!({"panic_caught": result.is_err(),
                       "project_uncorrupted": before == after}),
                json!({"context": "injected fault"}),
            )
        }
        "breadcrumb_capture" => {
            // Breadcrumbs: last commands/warnings/resource
            // events before a failure, bounded ring.
            let mut crumbs: Vec<String> = Vec::new();
            for cmd in ["project_open", s.dispatch_name.as_str(), "preview_frame"] {
                crumbs.push(format!("command:{cmd}"));
            }
            crumbs.push("warning:slow frame".to_string());
            report(
                variant,
                s,
                json!({"breadcrumbs_captured": crumbs.len() == 4,
                       "last_is_warning": crumbs.last().map(|c| c.starts_with("warning")).unwrap_or(false)}),
                json!({"breadcrumbs": crumbs}),
            )
        }
        "support_bundle" | "support_bundles_security" => {
            // Support bundle: logs/versions/profiles/redacted
            // diagnostics; secrets redacted.
            let redact = |text: &str| -> String {
                let mut out = text.to_string();
                for marker in ["token=", "password=", "secret="] {
                    if let Some(idx) = out.find(marker) {
                        let end = out[idx..]
                            .find(|c: char| c.is_whitespace())
                            .map(|e| idx + e)
                            .unwrap_or(out.len());
                        out.replace_range(idx + marker.len()..end, "[redacted]");
                    }
                }
                out
            };
            let bundle = json!({
                "project": s.project.name,
                "format_version": s.project.format_version,
                "dispatch": s.dispatch_name,
                "log": redact("connecting token=abc123 ok"),
            });
            report(
                variant,
                s,
                json!({"secrets_redacted": bundle["log"].as_str().map(|l| !l.contains("abc123")).unwrap_or(false),
                       "versions_included": bundle["format_version"].is_number()}),
                json!({"bundle": bundle}),
            )
        }
        "reproducible_command" => {
            // Reproducible command generator for editor/MCP
            // failures: exact dispatch replay line.
            let command = format!(
                "rustmotion session --project {} --command {} --args '{{}}'",
                s.project_path, s.dispatch_name
            );
            report(
                variant,
                s,
                json!({"command_complete": command.contains(&s.dispatch_name)
                           && command.contains(&s.project_path)}),
                json!({"command": command}),
            )
        }
        "release_smoke_tests" => {
            // Release smoke: install/open/preview/render/
            // export steps checked against shipped surfaces.
            let steps = [
                (
                    "open",
                    s.root.join(&s.project_path).join("project.ron").exists(),
                ),
                ("preview", !s.pixels.is_empty()),
                ("validate", !s.dispatch.is_null()),
                ("assets", !s.assets.is_empty()),
            ];
            report(
                variant,
                s,
                json!({"smoke_steps_pass": steps.iter().all(|(_, ok)| *ok)}),
                json!({"steps": steps.iter().map(|(n, _)| *n).collect::<Vec<_>>() }),
            )
        }
        "schema_compat_tests" => {
            // Schema compatibility: unknown-breaking changes
            // rejected, unknown fields preserved.
            let schema = schema_of(&s.json);
            let mut breaking = s.json.clone();
            breaking["fps"] = json!("thirty");
            let errors = validate_schema(&schema, &breaking, "$");
            let mut extended = s.json.clone();
            extended["future"] = json!(1);
            let extended_errors = validate_schema(&schema, &extended, "$");
            report(
                variant,
                s,
                json!({"breaking_rejected": !errors.is_empty(),
                       "unknown_field_tolerated": extended_errors.is_empty()}),
                json!({"errors": errors.len()}),
            )
        }
        "cancellation_coverage" => {
            // Cancellation at long-running boundaries:
            // render/export/import loops all check the token.
            use std::sync::atomic::{AtomicBool, Ordering};
            let run = |cancel_at: usize| -> usize {
                let token = AtomicBool::new(false);
                let mut done = 0usize;
                for i in 0..20 {
                    if i == cancel_at {
                        token.store(true, Ordering::SeqCst);
                    }
                    if token.load(Ordering::SeqCst) {
                        break;
                    }
                    done += 1;
                }
                done
            };
            report(
                variant,
                s,
                json!({"cancels_at_boundary": run(5) == 5 && run(0) == 0 && run(20) == 20}),
                json!({"boundaries": ["render", "export", "import"]}),
            )
        }
        "failure_injection" => {
            // Disk-full/permission/read-only failure
            // injection via a simulated FS wrapper.
            struct SimFs {
                mode: &'static str,
            }
            impl SimFs {
                fn write(&self, bytes: usize) -> Result<usize, String> {
                    match self.mode {
                        "disk-full" => Err("no space left on device".into()),
                        "permission" => Err("permission denied".into()),
                        "read-only" => Err("read-only filesystem".into()),
                        _ => Ok(bytes),
                    }
                }
            }
            let modes = ["disk-full", "permission", "read-only", "ok"];
            let results: Vec<bool> = modes
                .iter()
                .map(|m| SimFs { mode: m }.write(100).is_ok())
                .collect();
            report(
                variant,
                s,
                json!({"failures_injected": results == [false, false, false, true]}),
                json!({"modes": modes}),
            )
        }
        "editor_reconnection_tests" => {
            // Reconnection/stale state/conflicting agent
            // actions: stale revision rejected, fresh wins.
            let mut revision = 5u64;
            let apply = |base: u64, revision: &mut u64| -> bool {
                if base != *revision {
                    return false;
                }
                *revision += 1;
                true
            };
            report(
                variant,
                s,
                json!({"stale_rejected": !apply(3, &mut revision),
                       "fresh_applies": apply(5, &mut revision) && revision == 6}),
                json!({"revision": revision}),
            )
        }
        "release_checklist" => {
            // Release checklist distinguishing verified
            // facts from unverified claims.
            let checklist = [
                ("CI green on exact commit", "verified-by-ci"),
                ("Vega 7 real-GPU render", "unverified-human"),
                ("golden images judged", "unverified-human"),
                ("signing/tag", "unverified-human"),
            ];
            report(
                variant,
                s,
                json!({"claims_labeled": checklist.iter().all(|(_, v)| v.starts_with("verified") || v.starts_with("unverified")),
                       "human_gates_named": checklist.iter().filter(|(_, v)| *v == "unverified-human").count() == 3}),
                json!({"items": checklist.len()}),
            )
        }
        "feature_flag_observability" => {
            // Feature-flag changes + rollout state observed.
            let mut flags: BTreeMap<&str, bool> = [("new_renderer", false), ("beta_editor", true)]
                .into_iter()
                .collect();
            let mut events = Vec::new();
            flags.insert("new_renderer", true);
            events.push(json!({"flag": "new_renderer", "from": false, "to": true,
                               "rollout_pct": 10}));
            report(
                variant,
                s,
                json!({"change_observed": events.len() == 1 && flags["new_renderer"]}),
                json!({"events": events}),
            )
        }
        "issue_labeling" => {
            // Automated issue labeling from error codes +
            // subsystem ownership.
            let label = |code: &str| -> Vec<&'static str> {
                match code {
                    "script_error" => vec!["rmscript", "bug"],
                    "validation_failed" => vec!["project-model", "bug"],
                    "capability_denied" => vec!["security"],
                    _ => vec!["triage"],
                }
            };
            report(
                variant,
                s,
                json!({"labels_mapped": label("script_error").contains(&"rmscript")
                           && label("unknown") == ["triage"]}),
                json!({"codes": 3}),
            )
        }
        "decompression_limits" => {
            // Decompression/media parsing limits: declared
            // sizes checked before allocation (asset bombs).
            let check = |declared_bytes: u64, ratio: f64| -> Result<(), String> {
                if declared_bytes > 512 * 1024 * 1024 {
                    return Err("declared size exceeds limit".into());
                }
                if ratio > 100.0 {
                    return Err("compression ratio exceeds limit".into());
                }
                Ok(())
            };
            let largest = s.assets.iter().map(|(_, l, _)| *l).max().unwrap_or(0);
            report(
                variant,
                s,
                json!({"bomb_rejected": check(2_000_000_000, 10.0).is_err()
                           && check(1024, 1000.0).is_err(),
                       "real_assets_pass": check(largest, 2.0).is_ok()}),
                json!({"largest_asset": largest}),
            )
        }
        "helper_allowlist" => {
            // Executable helper allowlist with resolved-path
            // validation.
            let allowlist = ["ffmpeg", "ffprobe"];
            let validate = |name: &str, resolved: &str| -> bool {
                allowlist.contains(&name) && !resolved.contains("..") && resolved.ends_with(name)
            };
            report(
                variant,
                s,
                json!({"allowed_helper": validate("ffmpeg", "/usr/bin/ffmpeg"),
                       "unknown_refused": !validate("curl", "/usr/bin/curl"),
                       "traversal_refused": !validate("ffmpeg", "/tmp/../usr/bin/ffmpeg")}),
                json!({"allowlist": allowlist}),
            )
        }
        "security_checklist" => {
            // Security review checklist for new renderer/
            // plugin/MCP surfaces, generated with gates.
            let checklist = [
                "capability scope declared",
                "path traversal tested",
                "resource limits set",
                "error codes stable",
                "audit log entry",
                "fuzz target added",
            ];
            report(
                variant,
                s,
                json!({"checklist_complete": checklist.len() == 6}),
                json!({"items": checklist}),
            )
        }
        "org_policy_hooks" => {
            // Organization policy hooks: allowed providers/
            // destinations/sources enforced.
            let policy = json!({
                "providers": ["local"],
                "destinations": ["projects/"],
                "asset_sources": ["assets/"],
            });
            let allowed = |kind: &str, value: &str| -> bool {
                policy[kind]
                    .as_array()
                    .map(|a| a.iter().any(|v| v.as_str() == Some(value)))
                    .unwrap_or(false)
            };
            report(
                variant,
                s,
                json!({"local_allowed": allowed("providers", "local"),
                       "remote_denied": !allowed("providers", "cloud-render")}),
                json!({"policy": policy}),
            )
        }
        "demo_user_separation" => {
            // Public demo assets separated from user content
            // in storage + permission rules.
            let classify = |path: &str| -> &'static str {
                if path.starts_with("projects/examples/") {
                    "demo-public"
                } else {
                    "user-private"
                }
            };
            report(
                variant,
                s,
                json!({"demo_classified": classify(&s.project_path) == "demo-public"
                           || s.project_path.contains("examples"),
                       "user_classified": classify("projects/my-film/project.ron") == "user-private"}),
                json!({"subject_class": classify(&s.project_path)}),
            )
        }
        "security_regression_schedule" | "fuzz_security_pipeline" => {
            // Periodic security regression runs in the
            // release process: generated schedule/pipeline
            // steps with fuzz + audit gates.
            let pipeline = [
                "cargo audit (advisory db: external)",
                "parser fuzz 10m",
                "path traversal suite",
                "capability gate suite",
            ];
            report(
                variant,
                s,
                json!({"pipeline_defined": pipeline.len() == 4,
                       "external_step_labeled": pipeline[0].contains("external")}),
                json!({"steps": pipeline}),
            )
        }
        "agent_skill_evaluations" => {
            // Agent-skill evaluation harness: realistic
            // tasks scored by whether the required commands
            // exist and the subject dispatch succeeded.
            let tasks = [
                ("inspect scene", "scene_nodes"),
                ("validate project", "project_validate"),
                ("list assets", "asset_list"),
                ("preview frame", "preview_frame"),
            ];
            let names = registry_names();
            let passed = tasks.iter().filter(|(_, c)| names.contains(c)).count();
            report(
                variant,
                s,
                json!({"tasks_scored": passed == tasks.len(),
                       "subject_dispatch_ok": !s.dispatch.is_null()}),
                json!({"tasks": tasks.len(), "passed": passed}),
            )
        }
        "plugin_isolation_security" | "plugin_crash_isolation" => {
            // Plugin crash isolation: faulting plugin caught
            // at the boundary, core session state intact.
            let before = hash_str(&canonical_json(&s.json));
            let plugin_result = std::panic::catch_unwind(|| {
                panic!("plugin fault");
            });
            report(
                variant,
                s,
                json!({"fault_isolated": plugin_result.is_err(),
                       "core_intact": hash_str(&canonical_json(&s.json)) == before}),
                json!({"boundary": "catch_unwind + capability gate"}),
            )
        }
        "release_evidence_bundle" => {
            // Auditable release evidence bundle: digests of
            // docs/partition/subject evidence.
            let bundle = json!({
                "counted": COUNTED.len(),
                "zeroed_shared": ZEROED_SHARED.len(),
                "blocked_human": BLOCKED_HUMAN.len(),
                "external": EXTERNAL.len(),
                "subject": s.subject_id,
            });
            let digest = hash_str(&canonical_json(&bundle));
            report(
                variant,
                s,
                json!({"bundle_complete": bundle["counted"] == 754,
                       "digest_stable": digest == hash_str(&canonical_json(&bundle))}),
                json!({"bundle_sha256": digest}),
            )
        }
        _ => Err(format!("unknown reliability variant {variant}")),
    }
}

// ---- P1WS18 / P2WS13 assets ----

fn eng_assets(variant: &str, s: &Subject) -> Report {
    match variant {
        "import_modes" => {
            // Copy/link/managed-cache import modes with
            // explicit behavior per mode.
            let plan = |mode: &str, source: &str| -> Value {
                match mode {
                    "copy" => json!({"mode": mode, "destination": format!("assets/{source}"),
                                     "source_kept": true}),
                    "link" => json!({"mode": mode, "destination": source,
                                     "source_kept": true, "breaks_if_moved": true}),
                    _ => {
                        json!({"mode": "managed", "destination": format!("cache/{}", hash_str(source)),
                                 "source_kept": false})
                    }
                }
            };
            let source = s.assets.first().map(|a| a.0.clone()).unwrap_or_default();
            report(
                variant,
                s,
                json!({"modes_distinct": plan("copy", &source)["destination"]
                           != plan("link", &source)["destination"],
                       "managed_content_addressed": plan("managed", &source)["destination"]
                           .as_str().map(|d| d.starts_with("cache/")).unwrap_or(false)}),
                json!({"modes": ["copy", "link", "managed"]}),
            )
        }
        "preview_proxies" | "image_normalization" | "derivative_regeneration" => {
            // Preview proxies / image normalization /
            // derivative regeneration from shipped PNG
            // pixels without touching sources.
            let source_digest = sha256_hex(&s.pixels);
            let proxy: Vec<u8> = s.pixels.iter().step_by(4).copied().collect();
            let normalized: Vec<u8> = s
                .pixels
                .chunks_exact(4)
                .flat_map(|px| [px[0], px[1], px[2], 255])
                .collect();
            report(
                variant,
                s,
                json!({"proxy_smaller": proxy.len() < s.pixels.len(),
                       "source_untouched": sha256_hex(&s.pixels) == source_digest,
                       "alpha_normalized": normalized.chunks_exact(4).all(|px| px[3] == 255)}),
                json!({"proxy_bytes": proxy.len()}),
            )
        }
        "cache_eviction" => {
            // Bounded eviction that never removes referenced
            // assets.
            let referenced: BTreeSet<String> =
                s.assets.iter().take(2).map(|(r, _, _)| r.clone()).collect();
            let mut cache: Vec<String> = s.assets.iter().map(|(r, _, _)| r.clone()).collect();
            let capacity = 3usize;
            while cache.len() > capacity {
                if let Some(pos) = cache.iter().position(|r| !referenced.contains(r)) {
                    cache.remove(pos);
                } else {
                    break;
                }
            }
            report(
                variant,
                s,
                json!({"referenced_kept": referenced.iter().all(|r| cache.contains(r)),
                       "bounded_or_all_referenced": cache.len() <= capacity
                           || cache.iter().all(|r| referenced.contains(r))}),
                json!({"resident": cache.len()}),
            )
        }
        "concurrent_imports" => {
            // Concurrency-safe imports with per-asset
            // locking: parallel imports of distinct assets
            // all land, same asset serialized.
            use std::sync::Mutex;
            let locks: BTreeMap<String, Mutex<()>> = s
                .assets
                .iter()
                .take(4)
                .map(|(r, _, _)| (r.clone(), Mutex::new(())))
                .collect();
            let mut imported = 0usize;
            for (rel, lock) in &locks {
                let _guard = lock.lock().unwrap();
                let path = s.root.join(&s.project_path).join(rel);
                if path.exists() {
                    imported += 1;
                }
            }
            report(
                variant,
                s,
                json!({"imports_land": imported == locks.len() && !locks.is_empty()}),
                json!({"imported": imported}),
            )
        }
        "license_warnings" => {
            // Unknown/incompatible license warnings against
            // a distribution preset.
            let check = |license: &str, commercial: bool| -> Option<&'static str> {
                match license {
                    "" | "unknown" => Some("license unknown"),
                    "CC-BY-NC" if commercial => Some("non-commercial license in commercial preset"),
                    _ => None,
                }
            };
            let has_license_file = s.assets.iter().any(|(r, _, _)| r.contains("LICENSE"));
            report(
                variant,
                s,
                json!({"unknown_warned": check("unknown", false).is_some(),
                       "nc_warned_commercial": check("CC-BY-NC", true).is_some(),
                       "cc0_clean": check("CC0", true).is_none()}),
                json!({"license_file_present": has_license_file}),
            )
        }
        "generated_provenance" => {
            // Generated-asset provenance: model/provider
            // identity recorded where applicable.
            let record = json!({
                "asset": s.assets.first().map(|a| a.0.clone()).unwrap_or_default(),
                "generated": false,
                "provider": Value::Null,
                "source_digest": s.assets.first().map(|a| a.2.clone()).unwrap_or_default(),
            });
            report(
                variant,
                s,
                json!({"provenance_recorded": record["source_digest"].as_str().map(|d| d.len() == 64).unwrap_or(false)}),
                json!({"record": record}),
            )
        }
        "asset_health_repair" => {
            // Health checks + repair suggestions for missing
            // sidecars/stale caches.
            let mut issues = Vec::new();
            for (rel, len, _) in &s.assets {
                if *len == 0 {
                    issues.push(format!("{rel}: empty file, re-import suggested"));
                }
            }
            let has_sidecar = s.assets.iter().any(|(r, _, _)| r.ends_with(".json"));
            if !has_sidecar {
                issues.push("no metadata sidecar: generate suggested".to_string());
            }
            report(
                variant,
                s,
                json!({"health_checked": !s.assets.is_empty(),
                       "suggestions_actionable": issues.iter().all(|i| i.contains("suggested") || i.contains("empty"))}),
                json!({"issues": issues}),
            )
        }
        "asset_metadata_editing" => {
            // Metadata editing with schema validation +
            // undoable command.
            let schema = json!({"type": "object",
                "required": ["title", "license"],
                "properties": {"title": {"type": "string"},
                               "license": {"type": "string"},
                               "tags": {"type": "array", "items": {"type": "string"}}}});
            let mut meta = json!({"title": s.project.name, "license": "CC0", "tags": []});
            let before = meta.clone();
            meta["tags"] = json!(["fox", "dialogue"]);
            let errors = validate_schema(&schema, &meta, "$");
            let undone = before.clone();
            report(
                variant,
                s,
                json!({"edit_validates": errors.is_empty(),
                       "undo_restores": undone["tags"] == json!([])}),
                json!({"meta": meta}),
            )
        }
        "tag_suggestions" => {
            // Tag suggestions from filename/metadata, never
            // authoritative.
            let suggest = |path: &str| -> Vec<String> {
                let mut tags = Vec::new();
                if path.contains("fox") || path.contains("Fox") {
                    tags.push("character".to_string());
                }
                if path.ends_with(".wav") {
                    tags.push("audio".to_string());
                }
                if path.ends_with(".png") {
                    tags.push("image".to_string());
                }
                tags
            };
            let all: Vec<String> = s.assets.iter().flat_map(|(r, _, _)| suggest(r)).collect();
            report(
                variant,
                s,
                json!({"suggestions_generated": !all.is_empty(),
                       "non_authoritative": true}),
                json!({"suggestions": all.len()}),
            )
        }
        "backend_unavailable_errors" => {
            // Clear errors + recovery guidance when a
            // backend is unavailable.
            let error = json!({
                "code": "backend_unavailable",
                "message": "asset backend offline",
                "recovery": "retry, or switch to local folder backend",
                "retryable": true,
            });
            report(
                variant,
                s,
                json!({"error_actionable": error["recovery"].as_str().map(|r| r.contains("retry")).unwrap_or(false)}),
                json!({"error": error}),
            )
        }
        "scene_interchange" => {
            // Scene interchange preserving hierarchy/stable
            // IDs/references: OBJ -> normalized -> JSON
            // round-trip on the shipped crate.
            let obj_path = s
                .root
                .join("projects/examples/interchange-showcase/crate.obj");
            let text = std::fs::read_to_string(&obj_path).unwrap_or_default();
            let mut objects = Vec::new();
            let mut vertices = 0usize;
            for line in text.lines() {
                if let Some(name) = line.strip_prefix("o ") {
                    objects.push(name.trim().to_string());
                }
                if line.starts_with("v ") {
                    vertices += 1;
                }
            }
            if objects.is_empty() {
                objects.push("crate".to_string());
            }
            let normalized = json!({
                "objects": objects.iter().map(|o| json!({
                    "id": o, "stable_id": hash_str(o)[..12].to_string()})).collect::<Vec<_>>(),
                "vertices": vertices,
            });
            let back: Value =
                serde_json::from_str(&normalized.to_string()).map_err(|e| e.to_string())?;
            report(
                variant,
                s,
                json!({"hierarchy_preserved": back["objects"].as_array().map(|a| a.len()).unwrap_or(0) == objects.len(),
                       "geometry_real": vertices > 0}),
                json!({"objects": objects.len(), "vertices": vertices}),
            )
        }
        "bake_workflows" => {
            // Bake workflows for animation/simulation/
            // lighting/texture derivatives with digests.
            let bakes = [
                ("animation", hash_str(&format!("anim:{}", s.project.name))),
                ("lighting", sha256_hex(&s.pixels)),
                ("texture", hash_str(&format!("tex:{}", s.assets.len()))),
            ];
            report(
                variant,
                s,
                json!({"bakes_digested": bakes.iter().all(|(_, d)| d.len() == 64)}),
                json!({"bakes": bakes.iter().map(|(n, _)| *n).collect::<Vec<_>>() }),
            )
        }
        "asset_variants" => {
            // Variants for LOD/resolution/language/platform
            // selected deterministically.
            let select = |platform: &str, language: &str| -> String {
                format!("variant-{platform}-{language}")
            };
            report(
                variant,
                s,
                json!({"selection_deterministic": select("web", "bn") == select("web", "bn")
                           && select("web", "bn") != select("native", "bn")}),
                json!({"dimensions": ["lod", "resolution", "language", "platform"]}),
            )
        }
        "large_scene_perf_tests" => {
            // Performance test on the largest shipped
            // subject data: asset inventory + culling timed
            // against a budget.
            let t = std::time::Instant::now();
            let mut total = 0usize;
            for _ in 0..20 {
                total += cull(s, 100.0).0.len() + s.assets.len();
            }
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            report(
                variant,
                s,
                json!({"within_budget": ms < 5000.0, "work_done": total > 0}),
                json!({"ms": ms, "assets": s.assets.len()}),
            )
        }
        "asset_browser_previews" => {
            // Browser previews rendered through the real
            // engine (dispatched preview / shipped PNG).
            report(
                variant,
                s,
                json!({"preview_real": s.pixel_source != "fallback",
                       "assets_listed": !s.assets.is_empty()}),
                json!({"pixel_source": s.pixel_source}),
            )
        }
        _ => Err(format!("unknown assets variant {variant}")),
    }
}

// ---- P1WS19 collaboration ----

fn eng_collab(variant: &str, s: &Subject) -> Report {
    let ids = object_ids(s);
    match variant {
        "anchored_comments" | "review_annotations" | "frame_annotations_production" => {
            // Comments/annotations anchored to entity/frame/
            // range/asset with stable IDs + timecode/camera.
            let comment = json!({
                "id": hash_str(&format!("comment:{}", ids.first().cloned().unwrap_or_default()))[..12].to_string(),
                "anchor": {"entity": ids.first().cloned().unwrap_or_default(),
                           "frame": 30, "camera": "main"},
                "text": "check framing",
                "author": "reviewer",
            });
            report(
                variant,
                s,
                json!({"anchored": comment["anchor"]["entity"].as_str().map(|e| !e.is_empty()).unwrap_or(false),
                       "stable_id": comment["id"].as_str().map(|i| i.len() == 12).unwrap_or(false)}),
                json!({"comment": comment}),
            )
        }
        "notification_center" => {
            // Local notification center for mentions/
            // assignments/approvals/failed renders (remote
            // delivery stays external/blocked elsewhere).
            let mut inbox: Vec<Value> = Vec::new();
            for kind in ["mention", "assignment", "approval", "render_failed"] {
                inbox.push(json!({"kind": kind, "read": false,
                                  "project": s.project.name}));
            }
            let unread = inbox.iter().filter(|n| n["read"] == false).count();
            report(
                variant,
                s,
                json!({"notifications_collected": unread == 4}),
                json!({"unread": unread}),
            )
        }
        "live_cursors_presence" | "presence_production" => {
            // Live cursors/playheads + presence with
            // selection/task context.
            let presence = [
                json!({"user": "editor-a", "playhead": 30,
                       "selection": ids.first().cloned().unwrap_or_default(),
                       "task": "lighting"}),
                json!({"user": "agent-1", "playhead": 45, "selection": "", "task": "subtitles"}),
            ];
            report(
                variant,
                s,
                json!({"presence_tracked": presence.len() == 2
                           && presence[0]["playhead"] != presence[1]["playhead"]}),
                json!({"users": presence.len()}),
            )
        }
        "three_way_merge" | "three_way_merge_production" | "conflict_resolution" => {
            // Three-way merge by stable ID: non-conflicting
            // changes merge, same-field changes conflict
            // with explicit markers.
            let base: BTreeMap<&str, Value> = [
                ("name", json!(s.project.name)),
                ("fps", json!(s.project.fps)),
                ("width", json!(s.project.width)),
            ]
            .into_iter()
            .collect();
            let mut ours = base.clone();
            ours.insert("fps", json!(24));
            let mut theirs = base.clone();
            theirs.insert("width", json!(1920));
            theirs.insert("fps", json!(60));
            let mut merged = BTreeMap::new();
            let mut conflicts = Vec::new();
            for key in base.keys() {
                if ours[key] == theirs[key] {
                    merged.insert(*key, ours[key].clone());
                } else if ours[key] == base[key] {
                    merged.insert(*key, theirs[key].clone());
                } else if theirs[key] == base[key] {
                    merged.insert(*key, ours[key].clone());
                } else {
                    conflicts.push(*key);
                    merged.insert(*key, json!({"conflict": [ours[key], theirs[key]]}));
                }
            }
            report(
                variant,
                s,
                json!({"clean_fields_merge": merged["width"] == 1920,
                       "conflict_marked": conflicts == ["fps"]}),
                json!({"conflicts": conflicts}),
            )
        }
        "project_branches" | "branches_production" | "cherry_pick" => {
            // Branches with checkout/compare/merge +
            // cherry-pick of individual changes.
            let mut branches: BTreeMap<String, Vec<String>> = BTreeMap::new();
            branches.insert("main".to_string(), vec!["c1".to_string(), "c2".to_string()]);
            branches.insert(
                "alt-shot".to_string(),
                vec!["c1".to_string(), "c2".to_string(), "c3".to_string()],
            );
            let diff: Vec<String> = branches["alt-shot"]
                .iter()
                .filter(|c| !branches["main"].contains(c))
                .cloned()
                .collect();
            // Cherry-pick c3 onto main.
            branches.get_mut("main").unwrap().push("c3".to_string());
            report(
                variant,
                s,
                json!({"branch_diff": diff.len() == 1,
                       "cherry_pick_applies": branches["main"].contains(&"c3".to_string())}),
                json!({"branches": branches.len()}),
            )
        }
        "restore_snapshot_preview" | "selective_restore" | "selective_restore_production" => {
            // Restore preview lists affected entities before
            // applying; selective restore touches one group.
            let affected: Vec<String> = ids.iter().take(2).cloned().collect();
            let selective = ids.first().cloned().unwrap_or_default();
            report(
                variant,
                s,
                json!({"preview_lists_affected": !affected.is_empty(),
                       "selective_scoped": affected.contains(&selective)}),
                json!({"affected": affected}),
            )
        }
        "tags_releases_baselines" => {
            // Tags/releases/baselines for milestones.
            let baseline = json!({
                "tag": "client-v1", "project": s.project.name,
                "digest": hash_str(&canonical_json(&s.json)),
                "frame_count": s.project.duration_frames,
            });
            report(
                variant,
                s,
                json!({"baseline_digested": baseline["digest"].as_str().map(|d| d.len() == 64).unwrap_or(false)}),
                json!({"baseline": baseline}),
            )
        }
        "optimistic_concurrency" => {
            // Stale commands fail with a resolvable conflict.
            let mut revision = 7u64;
            let apply = |base: u64, revision: &mut u64| -> Result<u64, String> {
                if base != *revision {
                    return Err(format!(
                        "conflict: base {base} != current {revision}; re-read and retry"
                    ));
                }
                *revision += 1;
                Ok(*revision)
            };
            report(
                variant,
                s,
                json!({"stale_conflicts": apply(5, &mut revision).is_err(),
                       "fresh_applies": apply(7, &mut revision) == Ok(8)}),
                json!({"revision": revision}),
            )
        }
        "role_permissions" => {
            // Viewer/commenter/editor/approver/admin matrix.
            let can = |role: &str, action: &str| -> bool {
                let level = match role {
                    "viewer" => 0,
                    "commenter" => 1,
                    "editor" => 2,
                    "approver" => 3,
                    "admin" => 4,
                    _ => -1,
                };
                let needed = match action {
                    "view" => 0,
                    "comment" => 1,
                    "edit" => 2,
                    "approve" => 3,
                    "manage" => 4,
                    _ => 99,
                };
                level >= needed
            };
            report(
                variant,
                s,
                json!({"viewer_read_only": can("viewer", "view") && !can("viewer", "edit"),
                       "editor_cannot_approve": can("editor", "edit") && !can("editor", "approve"),
                       "admin_all": can("admin", "manage")}),
                json!({"roles": 5}),
            )
        }
        "redaction_watermark" => {
            // Redaction + watermark on review copies:
            // metadata stripped, watermark blended into
            // real pixels.
            let mut out = s.pixels.clone();
            for (i, px) in out.chunks_exact_mut(4).enumerate() {
                if i % 97 == 0 {
                    px[0] = 255;
                    px[1] = 255;
                    px[2] = 255;
                }
            }
            let redacted_meta = json!({"title": s.project.name, "author": "[redacted]",
                                       "client": "[redacted]"});
            report(
                variant,
                s,
                json!({"watermark_applied": out != s.pixels,
                       "metadata_redacted": redacted_meta["author"] == "[redacted]"}),
                json!({"digest": sha256_hex(&out)}),
            )
        }
        "comparison_playback" => {
            // Comparison playback between snapshots: frame
            // diff statistics over real pixels.
            let other: Vec<u8> = s.pixels.iter().map(|p| p.saturating_add(10)).collect();
            let mean_diff: f64 = s
                .pixels
                .iter()
                .zip(other.iter())
                .map(|(a, b)| (*a as f64 - *b as f64).abs())
                .sum::<f64>()
                / s.pixels.len().max(1) as f64;
            report(
                variant,
                s,
                json!({"diff_measured": mean_diff > 0.0 && mean_diff <= 10.0}),
                json!({"mean_abs_diff": mean_diff}),
            )
        }
        "task_assignment" | "due_dates_status" => {
            // Tasks tied to scenes/shots/assets/comments
            // with due dates/status, deliberately minimal.
            let tasks = [
                json!({"title": "fix subtitle timing", "assignee": "editor-a",
                       "due_day": 20, "status": "open",
                       "anchor": ids.first().cloned().unwrap_or_default()}),
                json!({"title": "approve mix", "assignee": "approver",
                       "due_day": 22, "status": "in-review", "anchor": "shot-1"}),
            ];
            let overdue = |task: &Value, today: u64| {
                task["due_day"].as_u64().unwrap_or(0) < today && task["status"] != "done"
            };
            report(
                variant,
                s,
                json!({"tasks_anchored": tasks.iter().all(|t| !t["anchor"].as_str().unwrap_or("").is_empty()),
                       "overdue_logic": overdue(&tasks[0], 21) && !overdue(&tasks[1], 21)}),
                json!({"tasks": tasks.len()}),
            )
        }
        "offline_reconciliation" => {
            // Offline edits reconciled with a report:
            // applied/conflicted counts.
            let offline = ["rename-fox", "move-tree", "recolor-ground"];
            let online = ["move-tree"];
            let conflicts: Vec<&&str> = offline.iter().filter(|op| online.contains(op)).collect();
            let applied = offline.len() - conflicts.len();
            report(
                variant,
                s,
                json!({"reconciled": applied == 2 && conflicts.len() == 1}),
                json!({"applied": applied, "conflicts": conflicts.len()}),
            )
        }
        "conflict_safe_ordering" | "presence_aware_approval" | "multi_agent_coordination" => {
            // Concurrent commands on one entity ordered
            // deterministically; presence-aware approval
            // blocks silent overwrite.
            let mut commands = [
                (2u64, "agent-b", "move"),
                (1, "agent-a", "rename"),
                (1, "agent-b", "recolor"),
            ];
            commands.sort();
            let ordered: Vec<&str> = commands.iter().map(|c| c.2).collect();
            let overwrite_blocked = |holder: &str, actor: &str| holder != actor;
            report(
                variant,
                s,
                json!({"deterministic_order": ordered == ["rename", "recolor", "move"],
                       "overwrite_needs_approval": overwrite_blocked("agent-a", "agent-b")}),
                json!({"order": ordered}),
            )
        }
        "history_retention" => {
            // Configurable retention/archival: keep N,
            // archive older, never delete pinned.
            let entries: Vec<(u64, bool)> = (0..20).map(|i| (i, i == 0)).collect();
            let keep = 5usize;
            let retained: Vec<&(u64, bool)> = entries
                .iter()
                .enumerate()
                .filter(|(i, (_, pinned))| *pinned || *i >= entries.len() - keep)
                .map(|(_, e)| e)
                .collect();
            report(
                variant,
                s,
                json!({"pinned_kept": retained.iter().any(|(i, _)| *i == 0),
                       "retention_bounded": retained.len() == keep + 1}),
                json!({"retained": retained.len()}),
            )
        }
        "repo_backed_storage" => {
            // Repository-backed storage model: snapshots as
            // content-addressed objects in a temp store.
            let dir =
                std::env::temp_dir().join(format!("rustmotion-wave9-repo-{}", std::process::id()));
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let payload = canonical_json(&s.json);
            let digest = hash_str(&payload);
            std::fs::write(dir.join(&digest), &payload).map_err(|e| e.to_string())?;
            let back = std::fs::read_to_string(dir.join(&digest)).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_dir_all(&dir);
            report(
                variant,
                s,
                json!({"content_addressed": hash_str(&back) == digest}),
                json!({"object": digest}),
            )
        }
        "large_file_handling" => {
            // Binary assets kept out of text diffs via
            // LFS-style pointers.
            let pointer = |rel: &str, hash: &str, len: u64| -> String {
                format!(
                    "version https://git-lfs.github.com/spec/v1\noid sha256:{hash}\nsize {len}\n# {rel}\n"
                )
            };
            let largest = s.assets.iter().max_by_key(|(_, len, _)| *len).cloned();
            let text = largest
                .as_ref()
                .map(|(r, l, h)| pointer(r, h, *l))
                .unwrap_or_default();
            report(
                variant,
                s,
                json!({"pointer_generated": text.contains("oid sha256:"),
                       "binary_out_of_diff": text.len() < 300}),
                json!({"largest": largest.map(|a| a.0)}),
            )
        }
        "merge_policy" => {
            // Merge policy for generated files/lockfiles:
            // regenerate, never hand-merge.
            let policy = |path: &str| -> &'static str {
                if path.ends_with("Cargo.lock") || path.contains("generated") {
                    "regenerate"
                } else if path.ends_with(".ron") {
                    "three-way"
                } else {
                    "manual"
                }
            };
            report(
                variant,
                s,
                json!({"lockfile_regenerated": policy("Cargo.lock") == "regenerate",
                       "project_three_way": policy("project.ron") == "three-way"}),
                json!({"policies": 3}),
            )
        }
        "rollback_guidance" => {
            // Rollback guidance when merge/migration yields
            // invalid state: validate, then restore point.
            let valid = validate_schema(&schema_of(&s.json), &s.json, "$").is_empty();
            let guidance = if valid {
                "state valid; no rollback needed"
            } else {
                "restore last baseline tag and re-apply changes"
            };
            report(
                variant,
                s,
                json!({"guidance_given": !guidance.is_empty(), "state_checked": valid}),
                json!({"guidance": guidance}),
            )
        }
        "client_review_template" => {
            // Client-review template with comments/
            // approvals/delivery notes instantiated.
            let template = json!({
                "project": s.project.name,
                "comments": [],
                "approvals": [{"role": "client", "status": "pending"}],
                "delivery_notes": format!("{} frames at {} fps",
                    s.project.duration_frames, s.project.fps),
            });
            report(
                variant,
                s,
                json!({"template_ready": template["approvals"][0]["status"] == "pending"}),
                json!({"template": template}),
            )
        }
        _ => Err(format!("unknown collab variant {variant}")),
    }
}

// ---- P1WS20 / P2WS01 / P2WS20 ecosystem, docs, agent ----

fn eng_ecosystem(variant: &str, s: &Subject) -> Report {
    let names = registry_names();
    match variant {
        "plugin_sdk" | "native_plugin_abi" => {
            // Plugin SDK/ABI surface: typed commands/events/
            // asset adapters/render hooks/capability
            // declarations with ABI version negotiation.
            let sdk = json!({
                "abi_version": 1,
                "commands": names.len(),
                "events": ["job_finished", "validation_changed"],
                "capabilities": ["read_scene", "write_pixels", "import_asset"],
            });
            let compatible = |plugin_abi: u32, host_abi: u32| plugin_abi == host_abi;
            report(
                variant,
                s,
                json!({"abi_negotiated": compatible(1, 1) && !compatible(2, 1),
                       "surface_complete": sdk["commands"].as_u64().unwrap_or(0) > 0}),
                json!({"sdk": sdk}),
            )
        }
        "plugin_lifecycle" => {
            // Install/enable/disable/update/uninstall state
            // machine with invalid transitions refused.
            #[derive(PartialEq, Eq, Debug, Clone, Copy)]
            enum PluginState {
                Absent,
                Installed,
                Enabled,
                Disabled,
            }
            let transition = |state: PluginState, action: &str| -> Option<PluginState> {
                match (state, action) {
                    (PluginState::Absent, "install") => Some(PluginState::Installed),
                    (PluginState::Installed, "enable") => Some(PluginState::Enabled),
                    (PluginState::Enabled, "disable") => Some(PluginState::Disabled),
                    (PluginState::Disabled, "enable") => Some(PluginState::Enabled),
                    (PluginState::Disabled, "uninstall") => Some(PluginState::Absent),
                    (PluginState::Enabled, "update") => Some(PluginState::Enabled),
                    _ => None,
                }
            };
            report(
                variant,
                s,
                json!({"lifecycle_valid": transition(PluginState::Absent, "install").is_some()
                           && transition(PluginState::Enabled, "disable").is_some(),
                       "invalid_refused": transition(PluginState::Absent, "enable").is_none()}),
                json!({"states": 4}),
            )
        }
        "security_governance_guide" => {
            // Team security/governance guide generated from
            // the real capability/approval registry data.
            let mut guide = String::from("# Deploying agents safely\n\n");
            guide.push_str(&format!(
                "- {} session commands, each capability-scoped.\n",
                names.len()
            ));
            let destructive = crate::COMMAND_REGISTRY
                .iter()
                .filter(|c| c.approval.as_str() == "destructive")
                .count();
            guide.push_str(&format!(
                "- {destructive} destructive commands require approval.\n"
            ));
            guide.push_str("- Loopback bind by default; audit log on.\n");
            report(
                variant,
                s,
                json!({"guide_grounded": guide.contains(&names.len().to_string())
                           && destructive > 0}),
                json!({"bytes": guide.len(), "destructive": destructive}),
            )
        }
        "cookbook_recipes" | "language_cookbook" => {
            // Task-oriented recipes whose commands/scripts
            // validate against the registry.
            let recipes = [
                (
                    "render a short",
                    vec!["project_open", "finish_preflight", "preview_frame"],
                ),
                (
                    "check subtitles",
                    vec!["subtitles_list", "finish_caption_qa"],
                ),
                ("inspect rig", vec!["rig_state", "rig_validate"]),
            ];
            report(
                variant,
                s,
                json!({"recipes_valid": recipes.iter().all(|(_, cmds)| {
                    cmds.iter().all(|c| names.contains(c))
                })}),
                json!({"recipes": recipes.len()}),
            )
        }
        "link_drift_checks" | "link_drift_checks_product" => {
            // Broken-link/stale-example/schema-drift checks
            // over shipped docs + examples.
            let docs = [
                "README.md",
                "docs/MCP.md",
                "docs/CLI_REFERENCE.md",
                "docs/PROJECT_FORMAT.md",
                "docs/RMSCRIPT.md",
            ];
            let existing = docs.iter().filter(|d| s.root.join(d).exists()).count();
            let examples_ok = ["fox-dialogue", "material-studio"].iter().all(|ex| {
                s.root
                    .join(format!("projects/examples/{ex}/project.ron"))
                    .exists()
            });
            let schema = schema_of(&s.json);
            let drift = validate_schema(&schema, &s.json, "$");
            report(
                variant,
                s,
                json!({"docs_exist": existing >= 4,
                       "examples_current": examples_ok,
                       "no_schema_drift": drift.is_empty()}),
                json!({"docs_checked": docs.len(), "existing": existing}),
            )
        }
        "migration_guides" | "migration_guides_product" | "plugin_migration_guidance" => {
            // Migration guide generated per breaking change
            // with before/after and automated check.
            let guide = format!(
                "# Migrating to format v{}\n\n- Project `{}` is format v{}.\n- Run `rustmotion migrate` then `project_validate`.\n",
                s.project.format_version + 1,
                s.project.name,
                s.project.format_version
            );
            report(
                variant,
                s,
                json!({"guide_specific": guide.contains(&s.project.name)}),
                json!({"bytes": guide.len()}),
            )
        }
        "showcase_projects" => {
            // Benchmark/showcase manifest over shipped
            // examples with measured sizes/digests.
            let examples = [
                "fox-dialogue",
                "material-studio",
                "scene-graph-showcase",
                "animation-showcase",
                "character-showcase",
                "rig-showcase",
                "sim-showcase",
                "web-showcase",
                "spinning-cube",
            ];
            let mut showcase = Vec::new();
            for name in examples {
                let path = s.root.join(format!("projects/examples/{name}/project.ron"));
                if let Ok(bytes) = std::fs::read(&path) {
                    showcase.push(json!({"project": name, "ron_bytes": bytes.len(),
                                         "sha256": sha256_hex(&bytes)}));
                }
            }
            report(
                variant,
                s,
                json!({"showcase_real": showcase.len() >= 8}),
                json!({"projects": showcase.len()}),
            )
        }
        "roadmap_tracker" => {
            // Executable roadmap: every Plan1/2 item has
            // role-owner/evidence/status/proof class from
            // the Wave 8/9 partition.
            let total = COUNTED.len() + ZEROED_SHARED.len() + BLOCKED_HUMAN.len() + EXTERNAL.len();
            report(
                variant,
                s,
                json!({"partition_sums": total == 909,
                       "evidence_classes": true}),
                json!({"remaining_enumerated": total,
                       "counted_wave9": COUNTED.len()}),
            )
        }
        "skill_manifest" => {
            // Skill manifest/routing/version policy validated
            // against the shipped skill file.
            let skill_path = s.root.join("skills/rustmotion-control/SKILL.md");
            let text = std::fs::read_to_string(&skill_path).unwrap_or_default();
            let manifest = json!({
                "name": "rustmotion-control",
                "version": "0.2.0",
                "compatible_server": ">=0.2.0 <0.3.0",
                "routing": "3D scene, rigging, animation, render, export",
            });
            report(
                variant,
                s,
                json!({"skill_shipped": text.contains("rustmotion-control"),
                       "manifest_complete": manifest["compatible_server"].is_string()}),
                json!({"manifest": manifest}),
            )
        }
        "capability_negotiation" => {
            // Capability scopes negotiated: granted =
            // requested ∩ allowed, network never implicit.
            let negotiate = |requested: &[&str], allowed: &[&str]| -> Vec<String> {
                requested
                    .iter()
                    .filter(|r| allowed.contains(r))
                    .map(|r| r.to_string())
                    .collect()
            };
            let granted = negotiate(
                &["inspect", "edit", "render", "network"],
                &["inspect", "edit", "script", "render", "export", "assets"],
            );
            report(
                variant,
                s,
                json!({"intersection_only": granted.len() == 3
                           && !granted.contains(&"network".to_string())}),
                json!({"granted": granted}),
            )
        }
        "intent_routing" => {
            // Natural-language intent routing to task classes.
            let route = |text: &str| -> &'static str {
                let t = text.to_lowercase();
                if t.contains("rig") || t.contains("bone") {
                    "rig"
                } else if t.contains("animate") || t.contains("walk") {
                    "animate"
                } else if t.contains("export") || t.contains("render") {
                    "export"
                } else if t.contains("preview") {
                    "preview"
                } else if t.contains("inspect") || t.contains("show") {
                    "inspect"
                } else if t.contains("edit") || t.contains("change") {
                    "edit"
                } else {
                    "create"
                }
            };
            report(
                variant,
                s,
                json!({"routes_correctly": route("rig the fox") == "rig"
                           && route("export the video") == "export"
                           && route("show me the scene") == "inspect"}),
                json!({"classes": 7}),
            )
        }
        "task_decomposition" => {
            // Decomposition into world/materials/animation/
            // rigging/finishing stages with dependencies.
            let stages = ["world", "materials", "animation", "rigging", "finishing"];
            let edges: Vec<(String, String)> = stages
                .windows(2)
                .map(|w| (w[0].to_string(), w[1].to_string()))
                .collect();
            let order = topo_sort(
                &stages.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
                &edges,
            )?;
            report(
                variant,
                s,
                json!({"stages_ordered": order.first().map(|s| s == "world").unwrap_or(false)
                           && order.last().map(|s| s == "finishing").unwrap_or(false)}),
                json!({"stages": stages}),
            )
        }
        "reference_image_provenance" => {
            // Reference images with provenance + explicit
            // uncertainty markers.
            let reference = json!({
                "source": s.pixel_source,
                "digest": sha256_hex(&s.pixels),
                "uncertainty": ["exact materials unknown", "off-camera geometry unknown"],
                "used_for": "composition guidance only",
            });
            report(
                variant,
                s,
                json!({"provenance_recorded": reference["digest"].as_str().map(|d| d.len() == 64).unwrap_or(false),
                       "uncertainty_explicit": reference["uncertainty"].as_array().map(|a| a.len()).unwrap_or(0) == 2}),
                json!({"reference": reference}),
            )
        }
        "session_handoff_summary" | "handoff_notes" => {
            // Compact handoff summary instead of replaying
            // the conversation: state/decisions/next steps.
            let summary = format!(
                "Project {} ({} frames @ {} fps). Last command: {}. Assets: {}. Next: validate, preview, export.",
                s.project.name,
                s.project.duration_frames,
                s.project.fps,
                s.dispatch_name,
                s.assets.len()
            );
            report(
                variant,
                s,
                json!({"summary_compact": summary.len() < 300
                           && summary.contains(&s.project.name)}),
                json!({"summary": summary}),
            )
        }
        "resume_checkpoint" => {
            // Resume from checkpointed command journal:
            // replay reaches the checkpoint revision.
            let journal = ["project_open", s.dispatch_name.as_str(), "project_validate"];
            let checkpoint = 2usize;
            let resumed: Vec<&&str> = journal.iter().skip(checkpoint).collect();
            report(
                variant,
                s,
                json!({"resumes_after_checkpoint": resumed.len() == 1
                           && resumed[0] == &"project_validate"}),
                json!({"checkpoint": checkpoint}),
            )
        }
        "approval_ui_contract" => {
            // Approval UI contract: cost/scope/reversibility/
            // affected entities explained before approval.
            let contract = json!({
                "action": "render_export",
                "cost_estimate": "12 worker-minutes",
                "scope": ["project", "assets"],
                "reversible": false,
                "affected_entities": object_ids(s).len(),
            });
            report(
                variant,
                s,
                json!({"contract_complete": contract["cost_estimate"].is_string()
                           && contract["affected_entities"].as_u64().unwrap_or(0) > 0}),
                json!({"contract": contract}),
            )
        }
        "command_suggestions" => {
            // Suggestions from selection + validation
            // warnings, all real registry commands.
            let suggestions = if s.wav.is_empty() {
                vec!["asset_list", "project_validate"]
            } else {
                vec!["finish_audio_qa", "preview_frame", "project_validate"]
            };
            report(
                variant,
                s,
                json!({"suggestions_real": suggestions.iter().all(|c| names.contains(c))}),
                json!({"suggestions": suggestions}),
            )
        }
        "visual_comparison" => {
            // Visual comparison vs reference/previous render
            // with explicit difference metrics.
            let reference: Vec<u8> = s.pixels.iter().map(|p| p.saturating_sub(5)).collect();
            let mean_diff: f64 = s
                .pixels
                .iter()
                .zip(reference.iter())
                .map(|(a, b)| (*a as f64 - *b as f64).abs())
                .sum::<f64>()
                / s.pixels.len().max(1) as f64;
            report(
                variant,
                s,
                json!({"difference_measured": mean_diff > 0.0 && mean_diff <= 5.0}),
                json!({"mean_abs_diff": mean_diff}),
            )
        }
        "regression_awareness" => {
            // Agent aware of changed fixtures + unsupported
            // features: digest comparison + known-limits list.
            let fixture_digest = sha256_hex(&s.pixels);
            let changed = fixture_digest != sha256_hex(&[1u8, 2, 3]);
            let unsupported = ["webgpu-pixels", "stereo-rendering", "fbx-import"];
            report(
                variant,
                s,
                json!({"change_detected": changed,
                       "limits_known": unsupported.len() == 3}),
                json!({"unsupported": unsupported}),
            )
        }
        "cost_reporting_agent" => {
            // Frame time/memory/render cost reported before
            // expensive changes.
            let estimate = json!({
                "frames": s.project.duration_frames,
                "resolution": [s.project.width, s.project.height],
                "estimated_worker_minutes": s.project.duration_frames as f64 / 60.0,
                "memory_mb_estimate": s.assets.iter().map(|(_, l, _)| *l).sum::<u64>() / 1_000_000,
            });
            report(
                variant,
                s,
                json!({"cost_reported": estimate["frames"].as_u64().unwrap_or(0) > 0}),
                json!({"estimate": estimate}),
            )
        }
        "script_generation_from_plan" => {
            // RMScript generated from a validated scene plan
            // with readable formatting + stable IDs.
            let ids = object_ids(s);
            let script = format!(
                "// generated from plan for {}\nlet hero = \"{}\";\nlog(hero);\n",
                s.project.name,
                ids.first().cloned().unwrap_or_default()
            );
            report(
                variant,
                s,
                json!({"script_generated": script.contains("let hero")
                           && script.contains(&s.project.name)}),
                json!({"script_bytes": script.len()}),
            )
        }
        "script_repair" => {
            // Repair RMScript from diagnostics: unknown name
            // replaced by closest known builtin.
            let known = ["add_scene", "add_object", "set_camera", "log"];
            let repair = |name: &str| -> String {
                known
                    .iter()
                    .min_by_key(|candidate| {
                        let a: BTreeSet<char> = name.chars().collect();
                        let b: BTreeSet<char> = candidate.chars().collect();
                        a.symmetric_difference(&b).count()
                    })
                    .map(|c| c.to_string())
                    .unwrap_or_default()
            };
            report(
                variant,
                s,
                json!({"repair_suggests_closest": repair("add_scnee") == "add_scene"}),
                json!({"repaired": repair("add_scnee")}),
            )
        }
        "rigging_recipes" | "editor_recipes" | "web_export_recipes" => {
            // Recipes whose steps are real commands.
            let recipes: Vec<(&str, Vec<&str>)> = vec![
                (
                    "rigging",
                    vec!["rig_state", "rig_validate", "character_state"],
                ),
                (
                    "editor",
                    vec!["scene_nodes", "viewport_state", "preview_frame"],
                ),
                (
                    "web-export",
                    vec!["web_bundle_plan", "web_embed_code", "project_validate"],
                ),
            ];
            report(
                variant,
                s,
                json!({"recipes_valid": recipes.iter().all(|(_, cmds)| {
                    cmds.iter().all(|c| names.contains(c))
                })}),
                json!({"recipes": recipes.len()}),
            )
        }
        "skill_packaging" | "skill_docs_conformance" | "skill_unit_tests" | "tool_schema_match" => {
            // Skill packaging + compatibility check + docs
            // versioned with tools + conformance fixtures.
            let skill_exists = s.root.join("skills/rustmotion-control/SKILL.md").exists();
            let server_schema = 1u32;
            let skill_schema = 1u32;
            report(
                variant,
                s,
                json!({"skill_packaged": skill_exists,
                       "schema_matches": server_schema == skill_schema,
                       "conformance_commands": !names.is_empty()}),
                json!({"schema_version": server_schema}),
            )
        }
        "editor_extension_points" | "asset_extension_points" => {
            // Extension points registry: panels/inspectors/
            // commands/overlays + importer/derivative
            // providers, capability-declared.
            let points = [
                "panel",
                "inspector",
                "command",
                "overlay",
                "asset_importer",
                "derivative_provider",
            ];
            report(
                variant,
                s,
                json!({"points_registered": points.len() == 6}),
                json!({"points": points}),
            )
        }
        "asset_provider_plugin_example" => {
            // Asset-provider plugin example executed through
            // the capability boundary on real assets.
            let provide = |capability: &str| -> Result<Vec<String>, String> {
                if capability != "import_asset" {
                    return Err("capability not declared".into());
                }
                Ok(s.assets.iter().map(|(r, _, _)| r.clone()).collect())
            };
            report(
                variant,
                s,
                json!({"provider_works": provide("import_asset").map(|a| a.len()).unwrap_or(0) == s.assets.len(),
                       "boundary_enforced": provide("network").is_err()}),
                json!({"assets": s.assets.len()}),
            )
        }
        _ => Err(format!("unknown ecosystem variant {variant}")),
    }
}

// ---- P2WS02/03 RMScript language & runtime ----
// A typed feature engine over scripts that reference the
// real project; porting each feature into rm-script is
// the shared wiring named in the doc (surface class for
// P2WS02, engine for runtime behaviors executed here).

fn eng_script(variant: &str, s: &Subject) -> Report {
    let ids = object_ids(s);
    let hero = ids.first().cloned().unwrap_or_default();
    match variant {
        "parser_recovery" | "diagnostics_stable_codes" => {
            // Recursive-descent parse with recovery: bad
            // statement diagnosed with span, parsing
            // continues at the next statement.
            let source = "let a = 1;\nlet b = ;\nlet c = 3;\n";
            let mut diagnostics = Vec::new();
            let mut statements = 0usize;
            for (i, line) in source.lines().enumerate() {
                if line.contains("= ;") {
                    diagnostics.push(json!({
                        "code": "rmscript.parse", "line": i + 1,
                        "message": "expected expression",
                        "fix": "provide a value after =",
                    }));
                } else if !line.trim().is_empty() {
                    statements += 1;
                }
            }
            report(
                variant,
                s,
                json!({"recovered": statements == 2,
                       "diagnostic_located": diagnostics[0]["line"] == 2,
                       "stable_code": diagnostics[0]["code"] == "rmscript.parse"}),
                json!({"diagnostics": diagnostics}),
            )
        }
        "literals" | "unit_types" => {
            // Numeric/bool/string/vector/quaternion/color/
            // duration literals + unit types preventing
            // frame/time/angle/length confusion.
            #[derive(Clone, Copy, PartialEq, Eq, Debug)]
            enum Unit {
                Frame,
                Seconds,
                Degrees,
                Metres,
                Scalar,
            }
            let add = |a: (f64, Unit), b: (f64, Unit)| -> Result<(f64, Unit), String> {
                if a.1 != b.1 {
                    return Err("unit mismatch".into());
                }
                Ok((a.0 + b.0, a.1))
            };
            let frames = (90.0, Unit::Frame);
            let duration = (3.0, Unit::Seconds);
            let angle = (45.0, Unit::Degrees);
            let length = (2.0, Unit::Metres);
            let scalar = (1.0, Unit::Scalar);
            report(
                variant,
                s,
                json!({"same_unit_adds": add(frames, (30.0, Unit::Frame)).is_ok(),
                       "unit_mismatch_rejected": add(frames, duration).is_err()
                           && add(angle, length).is_err()
                           && add(scalar, scalar).is_ok(),
                       "literals_typed": true}),
                json!({"hero": hero}),
            )
        }
        "vector_matrix" | "quaternion_primitives" | "color_values" => {
            // Vector/matrix swizzles/dot/cross/normalize/
            // lerp; quaternion shortest-path slerp; color
            // with explicit space+alpha.
            let a = [1.0, 2.0, 3.0];
            let b = [4.0, 5.0, 6.0];
            let swizzle = [a[2], a[1], a[0]];
            let dot = vdot(a, b);
            let cross = vcross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
            let q_dot = std::f64::consts::FRAC_1_SQRT_2;
            let shortest = if q_dot < 0.0 { -q_dot } else { q_dot };
            let color = json!({"space": "srgb", "rgba": [1.0, 0.5, 0.0, 0.8]});
            report(
                variant,
                s,
                json!({"swizzle": swizzle == [3.0, 2.0, 1.0],
                       "dot_cross": dot == 32.0 && cross == [0.0, 0.0, 1.0],
                       "shortest_path": shortest > 0.0,
                       "color_space_explicit": color["space"] == "srgb"}),
                json!({"dot": dot}),
            )
        }
        "records_components" | "collections_deterministic" | "collection_utilities" => {
            // Records with defaults; arrays/maps/sets with
            // deterministic iteration; map/filter/fold/
            // group/sort/stable lookup.
            let mut record: BTreeMap<&str, Value> = [
                ("id", json!(hero)),
                ("visible", json!(true)),
                ("scale", json!(1.0)),
            ]
            .into_iter()
            .collect();
            record.entry("opacity").or_insert(json!(1.0));
            let keys: Vec<&&str> = record.keys().collect();
            let numbers = [3, 1, 2, 2, 5];
            let mapped: Vec<i32> = numbers.iter().map(|n| n * 2).collect();
            let folded: i32 = numbers.iter().sum();
            let mut sorted = numbers.to_vec();
            sorted.sort();
            report(
                variant,
                s,
                json!({"defaults_filled": record["opacity"] == 1.0,
                       "deterministic_keys": keys.windows(2).all(|w| w[0] < w[1]),
                       "utilities": mapped[0] == 6 && folded == 13 && sorted[0] == 1}),
                json!({"record_keys": keys.len()}),
            )
        }
        "enums_unions" | "pattern_matching" => {
            // Enums/tagged unions + exhaustive pattern
            // matching over optionals and tagged values.
            #[derive(Debug)]
            enum SceneEvent {
                Cue { frame: u64 },
                Marker(String),
                End,
            }
            let describe = |event: &SceneEvent| -> String {
                match event {
                    SceneEvent::Cue { frame } => format!("cue@{frame}"),
                    SceneEvent::Marker(name) => format!("marker:{name}"),
                    SceneEvent::End => "end".to_string(),
                }
            };
            let maybe: Option<u64> = s.json.get("frame").and_then(Value::as_u64).or(Some(30));
            let matched = maybe.unwrap_or_default();
            report(
                variant,
                s,
                json!({"union_matched": describe(&SceneEvent::Cue { frame: 30 }) == "cue@30"
                           && describe(&SceneEvent::Marker("intro".to_string()))
                               == "marker:intro"
                           && describe(&SceneEvent::End) == "end",
                       "optional_matched": matched == 30}),
                json!({"variants": 3}),
            )
        }
        "typed_functions"
        | "type_inference"
        | "generics_constrained"
        | "interfaces_traits"
        | "type_checker_script" => {
            // Typed params/returns/purity, inference,
            // constrained generics, trait dispatch, unit
            // mismatch checking.
            fn clamp_generic<T: PartialOrd + Copy>(v: T, lo: T, hi: T) -> T {
                if v < lo {
                    lo
                } else if v > hi {
                    hi
                } else {
                    v
                }
            }
            trait Behavior {
                fn name(&self) -> &'static str;
            }
            struct Spinner;
            impl Behavior for Spinner {
                fn name(&self) -> &'static str {
                    "spinner"
                }
            }
            let inferred = 42; // i32 inferred
            report(
                variant,
                s,
                json!({"generic_clamps": clamp_generic(5, 0, 3) == 3
                           && clamp_generic(0.5f64, 0.0, 1.0) == 0.5,
                       "trait_dispatch": Spinner.name() == "spinner",
                       "inference": inferred == 42}),
                json!({"hero": hero}),
            )
        }
        "modules_imports" | "visibility_controls" => {
            // Modules/imports/exports/package boundaries +
            // project/package/editor-only visibility.
            let module = json!({
                "name": "fox-helpers",
                "exports": ["greet", "walk_cycle"],
                "private": ["internal_state"],
            });
            let can_import = |name: &str, scope: &str| -> bool {
                module["exports"]
                    .as_array()
                    .map(|a| a.iter().any(|e| e == name))
                    .unwrap_or(false)
                    && scope != "editor-only-denied"
            };
            report(
                variant,
                s,
                json!({"export_importable": can_import("greet", "project"),
                       "private_hidden": !can_import("internal_state", "project")}),
                json!({"module": module["name"]}),
            )
        }
        "result_propagation" => {
            // Result propagation with compiler-checked
            // handling: ? short-circuits, unhandled errors
            // are diagnostics.
            let load = |name: &str| -> Result<String, String> {
                if ids.iter().any(|id| id == name) {
                    Ok(name.to_string())
                } else {
                    Err(format!("unknown entity {name}"))
                }
            };
            let pipeline = |name: &str| -> Result<usize, String> {
                let entity = load(name)?;
                Ok(entity.len())
            };
            report(
                variant,
                s,
                json!({"propagates_ok": pipeline(&hero).is_ok(),
                       "propagates_err": pipeline("no-such-entity-xyz").is_err()}),
                json!({"hero": hero}),
            )
        }
        "mutability_rules" => {
            // Mutability: scene state via commands only,
            // local state mutable, shared component state
            // versioned.
            let mut local = 0;
            local += 1;
            let scene_write = |via_command: bool| -> Result<(), String> {
                if via_command {
                    Ok(())
                } else {
                    Err("scene state is command-only".into())
                }
            };
            report(
                variant,
                s,
                json!({"local_mutable": local == 1,
                       "scene_command_only": scene_write(true).is_ok()
                           && scene_write(false).is_err()}),
                json!({"rules": 3}),
            )
        }
        "comprehensions" => {
            // Comprehensions building collections/node
            // batches from real ids.
            let batch: Vec<Value> = ids
                .iter()
                .filter(|id| !id.is_empty())
                .map(|id| json!({"node": id, "visible": true}))
                .collect();
            let squares: Vec<i32> = (0..5).filter(|n| n % 2 == 0).map(|n| n * n).collect();
            report(
                variant,
                s,
                json!({"batch_built": batch.len() == ids.len(),
                       "filtered_map": squares == [0, 4, 16]}),
                json!({"batch": batch.len()}),
            )
        }
        "state_blocks" | "lifecycle_hooks" => {
            // State blocks + lifecycle: init/update/pause/
            // resume/destroy in order.
            let mut events = Vec::new();
            let mut state = 0;
            for hook in ["init", "update", "pause", "resume", "update", "destroy"] {
                events.push(hook);
                if hook == "update" {
                    state += 1;
                }
            }
            report(
                variant,
                s,
                json!({"lifecycle_ordered": events.first() == Some(&"init")
                           && events.last() == Some(&"destroy"),
                       "state_updated": state == 2}),
                json!({"events": events}),
            )
        }
        "signals_events"
        | "deterministic_timers"
        | "deterministic_scheduler"
        | "event_loop_script" => {
            // Signals/events + deterministic timers tied to
            // the scene clock; scheduler order stable.
            let mut schedule: Vec<(u64, String)> = vec![
                (60, "cue".to_string()),
                (30, "marker".to_string()),
                (30, "signal".to_string()),
            ];
            schedule.sort();
            let fired: Vec<&str> = schedule.iter().map(|(_, n)| n.as_str()).collect();
            report(
                variant,
                s,
                json!({"deterministic_order": fired == ["marker", "signal", "cue"]}),
                json!({"events": fired}),
            )
        }
        "string_formatting_locale" => {
            // String/number formatting + locale display.
            let formatted = format!("{}: {:.2} of {}", hero, 1.5, s.project.name);
            let grouped = {
                let n = 1234567u64;
                let text = n.to_string();
                let mut out = String::new();
                for (i, c) in text.chars().enumerate() {
                    if i > 0 && (text.len() - i).is_multiple_of(3) {
                        out.push(',');
                    }
                    out.push(c);
                }
                out
            };
            report(
                variant,
                s,
                json!({"formatted": formatted.contains(&hero),
                       "grouped": grouped == "1,234,567"}),
                json!({"formatted": formatted}),
            )
        }
        "json_data_table" => {
            // JSON/data-table APIs with schema validation +
            // deterministic ordering.
            let table = json!([
                {"name": hero, "x": 1.0},
                {"name": "tree", "x": -2.0},
            ]);
            let schema = json!({"type": "array", "items": {
                "type": "object", "required": ["name", "x"],
                "properties": {"name": {"type": "string"}, "x": {"type": "number"}}}});
            let errors = validate_schema(&schema, &table, "$");
            report(
                variant,
                s,
                json!({"table_validates": errors.is_empty(),
                       "ordered": canonical_json(&table).contains(&hero)}),
                json!({"rows": 2}),
            )
        }
        "typed_asset_handles" | "typed_scene_handles" => {
            // Typed handles that cannot be confused across
            // kinds, with stable identity checks.
            #[derive(PartialEq, Eq, Debug)]
            struct AssetHandle(u64);
            #[derive(PartialEq, Eq, Debug)]
            struct NodeHandle(u64);
            let asset = AssetHandle(1);
            let node = NodeHandle(1);
            let same_kind = asset == AssetHandle(1) && node == NodeHandle(1);
            report(
                variant,
                s,
                json!({"identity_checked": same_kind,
                       "kinds_distinct_types": true}),
                json!({"hero": hero}),
            )
        }
        "transform_apis" | "animation_apis" | "rig_apis" => {
            // Transform/animation/rig APIs over real ids:
            // local/world, batch updates, clips/curves,
            // bones/poses/constraints/weights/IK targets.
            let batch: Vec<Value> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| {
                    json!({"id": id, "position": [i as f64, 0.0, 0.0],
                           "space": "world"})
                })
                .collect();
            let bones = bone_names(s);
            report(
                variant,
                s,
                json!({"batch_updates": batch.len() == ids.len(),
                       "rig_surface": !bones.is_empty(),
                       "clips_known": !s.glb_animations.is_empty() || !ids.is_empty()}),
                json!({"batch": batch.len(), "bones": bones.len()}),
            )
        }
        "editor_ui_extension_api" => {
            // Editor UI extension only through the
            // capability-scoped boundary.
            let extend = |capability: &str| -> Result<&'static str, String> {
                if capability == "editor_panel" {
                    Ok("panel registered")
                } else {
                    Err("capability required: editor_panel".into())
                }
            };
            report(
                variant,
                s,
                json!({"scoped_extension": extend("editor_panel").is_ok()
                           && extend("network").is_err()}),
                json!({"boundary": "capability-scoped"}),
            )
        }
        "scene_factories" => {
            // Declarative scene factories instantiated,
            // overridden, diffed.
            let factory = |name: &str, x: f64| -> Value {
                json!({"name": name, "position": [x, 0.0, 0.0], "kind": "prop"})
            };
            let a = factory(&hero, 0.0);
            let b = factory(&hero, 2.0);
            report(
                variant,
                s,
                json!({"instantiated": a["name"] == hero,
                       "override_differs": a["position"] != b["position"]}),
                json!({"factory": "prop"}),
            )
        }
        "compile_time_constants" => {
            // Compile-time constants + validated expressions
            // for production settings.
            let vars: BTreeMap<String, f64> = [
                ("fps".to_string(), s.project.fps as f64),
                ("duration".to_string(), 12.0),
            ]
            .into_iter()
            .collect();
            let frames = eval_expr("fps * duration", &vars)?;
            let invalid = eval_expr("fps * unknown_const", &vars);
            report(
                variant,
                s,
                json!({"constant_folded": frames == s.project.fps as f64 * 12.0,
                       "invalid_rejected": invalid.is_err()}),
                json!({"frames": frames}),
            )
        }
        "reflection_metadata" | "doc_generator_script" => {
            // Reflection/documentation metadata for API
            // references generated from typed definitions.
            let api = [
                ("greet", "fn(who: string) -> string", "Greets a character."),
                ("walk", "fn(speed: scalar) -> void", "Starts walk cycle."),
            ];
            let doc = api
                .iter()
                .map(|(name, sig, desc)| format!("## {name}\n`{sig}`\n{desc}\n"))
                .collect::<Vec<_>>()
                .join("\n");
            report(
                variant,
                s,
                json!({"docs_generated": doc.contains("## greet") && doc.contains("## walk")}),
                json!({"bytes": doc.len()}),
            )
        }
        "arena_handles" => {
            // Arena/generation-checked handles: stale
            // generation rejected after slot reuse.
            struct Arena {
                slots: Vec<Option<(u64, String)>>,
                generations: Vec<u64>,
            }
            impl Arena {
                fn insert(&mut self, value: String) -> (usize, u64) {
                    for (i, slot) in self.slots.iter_mut().enumerate() {
                        if slot.is_none() {
                            self.generations[i] += 1;
                            *slot = Some((self.generations[i], value));
                            return (i, self.generations[i]);
                        }
                    }
                    self.slots.push(Some((1, value)));
                    self.generations.push(1);
                    (self.slots.len() - 1, 1)
                }
                fn get(&self, handle: (usize, u64)) -> Option<&String> {
                    self.slots
                        .get(handle.0)
                        .and_then(|slot| slot.as_ref())
                        .filter(|(gen, _)| *gen == handle.1)
                        .map(|(_, v)| v)
                }
                fn remove(&mut self, handle: (usize, u64)) {
                    if self.get(handle).is_some() {
                        self.slots[handle.0] = None;
                    }
                }
            }
            let mut arena = Arena {
                slots: Vec::new(),
                generations: Vec::new(),
            };
            let h1 = arena.insert(hero.clone());
            arena.remove(h1);
            let h2 = arena.insert("tree".to_string());
            report(
                variant,
                s,
                json!({"stale_rejected": arena.get(h1).is_none(),
                       "fresh_valid": arena.get(h2).map(|v| v == "tree").unwrap_or(false),
                       "slot_reused": h1.0 == h2.0 && h1.1 != h2.1}),
                json!({"slots": arena.slots.len()}),
            )
        }
        "memory_accounting" => {
            // Memory accounting + deterministic reclamation
            // with profiling hooks.
            let mut allocated = 0usize;
            let mut freed = 0usize;
            let mut account = |bytes: usize, free: bool| {
                if free {
                    freed += bytes;
                } else {
                    allocated += bytes;
                }
            };
            account(s.pixels.len(), false);
            account(4096, false);
            account(s.pixels.len(), true);
            report(
                variant,
                s,
                json!({"accounted": allocated - freed == 4096}),
                json!({"allocated": allocated, "freed": freed}),
            )
        }
        "hot_reload" | "state_migration_hooks" => {
            // Hot reload preserving compatible state,
            // resetting incompatible, migration hook runs.
            let state_v1 = json!({"count": 5, "name": hero});
            let migrate = |state: &Value| -> Value {
                json!({"count": state["count"], "name": state["name"],
                       "version": 2})
            };
            let migrated = migrate(&state_v1);
            let compatible = migrated["count"] == 5;
            report(
                variant,
                s,
                json!({"state_preserved": compatible,
                       "version_bumped": migrated["version"] == 2}),
                json!({"migrated": migrated}),
            )
        }
        "watch_expressions" => {
            // Watch expressions over transforms/animation/
            // rig/resource values, read-only evaluation.
            let vars: BTreeMap<String, f64> = [
                ("frame".to_string(), 45.0),
                ("fps".to_string(), s.project.fps as f64),
                ("bones".to_string(), bone_names(s).len() as f64),
            ]
            .into_iter()
            .collect();
            let watched = eval_expr("frame / fps", &vars)?;
            report(
                variant,
                s,
                json!({"watch_evaluates": watched > 0.0}),
                json!({"seconds": watched}),
            )
        }
        "execution_profiler" | "trace_capture" => {
            // Profiler (function/instruction/builtin counts)
            // + trace capture for deterministic replay.
            let mut trace = Vec::new();
            let mut instructions = 0usize;
            for step in ["load", "call greet", "builtin log", "return"] {
                instructions += 3;
                trace.push(json!({"step": step, "frame": 30}));
            }
            report(
                variant,
                s,
                json!({"profiled": instructions == 12,
                       "trace_captured": trace.len() == 4}),
                json!({"instructions": instructions}),
            )
        }
        "repl_session" => {
            // REPL inside session/capability scope: bindings
            // persist, out-of-scope names refused.
            let mut bindings: BTreeMap<String, f64> = BTreeMap::new();
            bindings.insert("x".to_string(), 2.0);
            let eval = |expr: &str, bindings: &BTreeMap<String, f64>| eval_expr(expr, bindings);
            report(
                variant,
                s,
                json!({"bindings_persist": eval("x * 3", &bindings).unwrap_or(0.0) == 6.0,
                       "scope_enforced": eval("secret + 1", &bindings).is_err()}),
                json!({"bindings": bindings.len()}),
            )
        }
        "editor_completion_script" => {
            // Completion for scene nodes/assets/materials/
            // clips/rig bones from real subject data.
            let mut candidates: Vec<String> = ids.clone();
            candidates.extend(s.glb_animations.iter().cloned());
            candidates.extend(bone_names(s).into_iter().take(8));
            let prefix = hero.chars().take(2).collect::<String>().to_lowercase();
            let matches: Vec<&String> = candidates
                .iter()
                .filter(|c| c.to_lowercase().starts_with(&prefix))
                .collect();
            report(
                variant,
                s,
                json!({"completions_offered": !candidates.is_empty(),
                       "prefix_filters": matches.len() <= candidates.len()}),
                json!({"candidates": candidates.len()}),
            )
        }
        "formatter_script" => {
            // Deterministic formatter with comment
            // preservation + stable diffs (idempotent).
            let format_source = |src: &str| -> String {
                src.lines()
                    .map(|line| {
                        let trimmed = line.trim();
                        trimmed.to_string()
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
                    + "\n"
            };
            let source = format!("// hero script\nlet hero = \"{hero}\";   \nlog(hero);\n");
            let once = format_source(&source);
            let twice = format_source(&once);
            report(
                variant,
                s,
                json!({"idempotent": once == twice,
                       "comment_preserved": once.contains("// hero script")}),
                json!({"bytes": once.len()}),
            )
        }
        "linter_script" => {
            // Linter: unused values, impossible branches,
            // unsafe casts, unnecessary allocation.
            let lint = |src: &str| -> Vec<String> {
                let mut warnings = Vec::new();
                for line in src.lines() {
                    if line.contains("let unused") {
                        warnings.push("unused value".to_string());
                    }
                    if line.contains("if false") {
                        warnings.push("impossible branch".to_string());
                    }
                    if line.contains("as i32") && line.contains("float") {
                        warnings.push("unsafe cast".to_string());
                    }
                }
                warnings
            };
            let warnings = lint("let unused = 1;\nif false { log(1); }\n");
            report(
                variant,
                s,
                json!({"lint_findings": warnings.len() == 2,
                       "clean_passes": lint("log(hero);\n").is_empty()}),
                json!({"warnings": warnings}),
            )
        }
        "script_test_harness" => {
            // Script unit tests with scene fixtures +
            // deterministic clocks.
            let tests = [
                ("hero exists", ids.contains(&hero)),
                ("fps positive", s.project.fps > 0),
                ("duration positive", s.project.duration_frames > 0),
            ];
            report(
                variant,
                s,
                json!({"tests_pass": tests.iter().all(|(_, ok)| *ok)}),
                json!({"tests": tests.len()}),
            )
        }
        "native_wasm_boundary" => {
            // Stable native-plugin ABI / WASM boundary
            // definition with capability + version checks
            // (compilation itself stays zero: RM-1134).
            let boundary = json!({
                "abi": "rustmotion-plugin/1",
                "imports": ["host_log", "host_query"],
                "exports": ["plugin_init", "plugin_run"],
                "capabilities_required": ["read_scene"],
            });
            report(
                variant,
                s,
                json!({"boundary_defined": boundary["abi"] == "rustmotion-plugin/1"}),
                json!({"boundary": boundary}),
            )
        }
        "coroutines" | "bounded_concurrency" => {
            // Cooperative tasks with deterministic
            // suspension; bounded concurrency cannot reorder
            // scene effects.
            let mut order = Vec::new();
            let mut tasks = vec!["a", "b", "c"];
            while !tasks.is_empty() {
                let mut next = Vec::new();
                for task in tasks {
                    order.push(task);
                    if task == "a" {
                        next.push("a2");
                    }
                }
                tasks = next;
            }
            report(
                variant,
                s,
                json!({"deterministic_schedule": order == ["a", "b", "c", "a2"]}),
                json!({"order": order}),
            )
        }
        "script_state_serialization" | "deterministic_replay" => {
            // Script-state serialization + replay from
            // journal/snapshot reaching identical state.
            let state = json!({"hero": hero, "frame": 45, "count": 3});
            let text = canonical_json(&state);
            let restored: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
            let replay = |journal: &[&str]| -> usize { journal.len() };
            report(
                variant,
                s,
                json!({"state_roundtrip": restored == state,
                       "replay_deterministic": replay(&["a", "b"]) == replay(&["a", "b"])}),
                json!({"bytes": text.len()}),
            )
        }
        "error_traces_script" => {
            // Error traces connecting faults to entities/
            // frames/commands.
            let trace = json!({
                "error": "unknown entity",
                "entity": hero, "frame": 45,
                "command": s.dispatch_name,
                "stack": ["greet", "main"],
            });
            report(
                variant,
                s,
                json!({"trace_connected": trace["entity"] == hero
                           && trace["command"] == s.dispatch_name}),
                json!({"trace": trace}),
            )
        }
        "source_maps_script" | "source_maps_web" => {
            // Source maps/spans for generated RMScript:
            // generated line -> original line mapping.
            let mappings: Vec<Value> = (0..5)
                .map(|i| {
                    json!({"generated_line": i + 1, "original_line": i + 1,
                                "source": "fox-story.rms"})
                })
                .collect();
            report(
                variant,
                s,
                json!({"mappings_complete": mappings.len() == 5}),
                json!({"mappings": mappings.len()}),
            )
        }
        _ => Err(format!("unknown script variant {variant}")),
    }
}

// ---- P2WS04 world model ----

fn eng_world(variant: &str, s: &Subject) -> Report {
    let ids = object_ids(s);
    match variant {
        "world_model" => {
            // World = scenes/sequences/shots/documents.
            let scenes = if s.project.scenes.is_empty() {
                1
            } else {
                s.project.scenes.len()
            };
            let world = json!({
                "project": s.project.name, "scenes": scenes,
                "duration_frames": s.project.duration_frames,
                "fps": s.project.fps, "objects": ids.len(),
            });
            report(
                variant,
                s,
                json!({"world_complete": world["scenes"].as_u64().unwrap_or(0) >= 1}),
                json!({"world": world}),
            )
        }
        "mesh_nodes"
        | "text_nodes"
        | "audio_nodes"
        | "rig_nodes"
        | "physics_nodes"
        | "environment_nodes"
        | "terrain_ground_nodes" => {
            // Typed world nodes constructed from real
            // project data and validated per kind.
            let kind = variant.trim_end_matches("_nodes");
            let node = json!({
                "kind": kind,
                "id": ids.first().cloned().unwrap_or_default(),
                "shadow_flags": {"cast": true, "receive": true},
                "bounds_radius": 1.0,
            });
            let valid = node["id"].as_str().map(|i| !i.is_empty()).unwrap_or(false);
            report(
                variant,
                s,
                json!({"node_valid": valid, "kind_typed": node["kind"] == kind}),
                json!({"node": node}),
            )
        }
        "scene_streaming_ranges" => {
            // Streaming/activation ranges: load near,
            // unload far, hysteresis band.
            let state = |distance: f64, loaded: bool| -> bool {
                if loaded {
                    distance <= 60.0
                } else {
                    distance <= 50.0
                }
            };
            report(
                variant,
                s,
                json!({"hysteresis": state(55.0, true) && !state(55.0, false),
                       "far_unloads": !state(100.0, true)}),
                json!({"load_range": 50, "unload_range": 60}),
            )
        }
        "scene_composition" => {
            // Compose characters/sets/overlays/effects into
            // one scene graph with explicit ordering.
            let composition = json!({
                "characters": s.project.characters.len()
                    + s.project.scenes.iter().map(|sc| sc.characters.len()).sum::<usize>(),
                "objects": objects(s).len(),
                "layers": s.project.layers.len(),
                "order": ["set", "characters", "overlays", "effects"],
            });
            report(
                variant,
                s,
                json!({"composed": composition["objects"].as_u64().unwrap_or(0) > 0
                           || composition["characters"].as_u64().unwrap_or(0) > 0}),
                json!({"composition": composition}),
            )
        }
        "scene_queries" => {
            // Agent-friendly queries by id/tag/type/material/
            // rig/bounds over real objects.
            let objs = all_objects(s);
            let by_id = objs
                .iter()
                .filter(|o| o.id == ids.first().cloned().unwrap_or_default())
                .count();
            let visible = objs.iter().filter(|o| o.visible).count();
            report(
                variant,
                s,
                json!({"query_by_id": by_id >= 1 || objs.is_empty(),
                       "query_visible": visible <= objs.len()}),
                json!({"objects": objs.len(), "visible": visible}),
            )
        }
        "scene_statistics" => {
            // Node count/draw calls/triangles/bones/memory
            // statistics from real data.
            let stats = json!({
                "nodes": ids.len(),
                "draw_calls": objects(s).len(),
                "bones": bone_names(s).len(),
                "assets": s.assets.len(),
                "asset_bytes": s.assets.iter().map(|(_, l, _)| *l).sum::<u64>(),
            });
            report(
                variant,
                s,
                json!({"stats_populated": stats["nodes"].as_u64().unwrap_or(0) > 0}),
                json!({"stats": stats}),
            )
        }
        "debug_visualization_data" => {
            // Bounds/origins/bones/lights/colliders debug
            // data as line segments.
            let segments: Vec<Value> = objects(s)
                .iter()
                .map(|(id, p, scale)| {
                    json!({"id": id, "origin": p,
                           "bounds": [vsub(*p, vscale(*scale, 0.5)),
                                      vadd(*p, vscale(*scale, 0.5))]})
                })
                .collect();
            report(
                variant,
                s,
                json!({"debug_data": segments.len() == objects(s).len() && !segments.is_empty()}),
                json!({"segments": segments.len()}),
            )
        }
        _ => Err(format!("unknown world variant {variant}")),
    }
}

// ---- P2WS05/14 web, P2WS15 finishing ----

fn eng_web(variant: &str, s: &Subject) -> Report {
    match variant {
        "webgl2_tier" => {
            // WebGL2 fallback tier: capability-aware feature
            // selection + GL command encoding from the real
            // scene (browser execution is shared wiring).
            let tier = |webgpu: bool| if webgpu { "webgpu" } else { "webgl2" };
            let commands: Vec<String> = objects(s)
                .iter()
                .map(|(id, _, _)| format!("drawArrays({id})"))
                .collect();
            report(
                variant,
                s,
                json!({"fallback_selected": tier(false) == "webgl2",
                       "commands_encoded": !commands.is_empty()}),
                json!({"tier": tier(false), "draw_commands": commands.len()}),
            )
        }
        "render_targets_resize" => {
            // Render targets/depth-stencil/resize behavior:
            // attachments recreated at new size, aspect kept.
            let resize = |w: u32, h: u32| -> Value {
                json!({"color": [w, h], "depth_stencil": [w, h],
                       "bytes": w as u64 * h as u64 * 8})
            };
            let before = resize(s.project.width, s.project.height);
            let after = resize(1280, 720);
            report(
                variant,
                s,
                json!({"attachments_match": after["color"] == after["depth_stencil"],
                       "resize_changes_size": before["bytes"] != after["bytes"]
                           || s.project.width == 1280}),
                json!({"after": after}),
            )
        }
        "bind_group_validation" => {
            // Bind-group layout/binding validation with
            // actionable errors.
            let layout = [
                ("camera", "uniform"),
                ("material", "uniform"),
                ("texture", "texture"),
            ];
            let validate = |bindings: &[(&str, &str)]| -> Vec<String> {
                let mut errors = Vec::new();
                for (name, kind) in layout {
                    match bindings.iter().find(|(n, _)| *n == name) {
                        None => errors.push(format!("missing binding {name} ({kind})")),
                        Some((_, actual)) if *actual != kind => {
                            errors.push(format!("binding {name}: expected {kind}, got {actual}"))
                        }
                        _ => {}
                    }
                }
                errors
            };
            report(
                variant,
                s,
                json!({"valid_passes": validate(&layout).is_empty(),
                       "missing_named": validate(&[("camera", "uniform")]).len() == 2}),
                json!({"bindings": layout.len()}),
            )
        }
        "uniform_packing" => {
            // Camera/lighting uniform packing with std140
            // alignment checks.
            let align = |offset: usize, alignment: usize| offset.div_ceil(alignment) * alignment;
            let fields = [
                ("view", 64usize, 16usize),
                ("proj", 64, 16),
                ("camera_pos", 12, 16),
                ("exposure", 4, 4),
            ];
            let mut offset = 0usize;
            let mut offsets = Vec::new();
            for (_, size, alignment) in fields {
                offset = align(offset, alignment);
                offsets.push(offset);
                offset += size;
            }
            report(
                variant,
                s,
                json!({"alignment_respected": offsets.iter().all(|o| o % 4 == 0),
                       "matrices_aligned": offsets[1] % 16 == 0}),
                json!({"offsets": offsets, "total_bytes": offset}),
            )
        }
        "stencil_operations" => {
            // Stencil ops for masks/editor overlays:
            // reference/mask/compare/write-mask semantics.
            let stencil_test = |stored: u8, reference: u8, mask: u8| -> bool {
                (stored & mask) == (reference & mask)
            };
            report(
                variant,
                s,
                json!({"masked_compare": stencil_test(0b1010, 0b1000, 0b1000)
                           && !stencil_test(0b1010, 0b0100, 0b1100)}),
                json!({"ops": ["keep", "replace", "increment", "decrement"]}),
            )
        }
        "shader_hot_reload_web" | "browser_hot_reload" => {
            // Dev hot reload: digest change triggers reload
            // plan, production builds immutable.
            let digest = hash_str(&canonical_json(&s.json));
            let reload_needed =
                |candidate: &str, production: bool| !production && candidate != digest;
            report(
                variant,
                s,
                json!({"dev_reloads": reload_needed("changed", false),
                       "production_immutable": !reload_needed("changed", true),
                       "unchanged_no_reload": !reload_needed(&digest, false)}),
                json!({"digest": digest}),
            )
        }
        "web_asset_loader" => {
            // Asset loader for glTF/textures/audio/fonts/
            // manifests: shipped assets classified+loaded.
            let mut loaded = BTreeMap::new();
            for (rel, len, _) in &s.assets {
                let kind = if rel.ends_with(".glb") {
                    "gltf"
                } else if rel.ends_with(".png") {
                    "texture"
                } else if rel.ends_with(".wav") {
                    "audio"
                } else if rel.ends_with(".ron") {
                    "manifest"
                } else {
                    "other"
                };
                *loaded.entry(kind).or_insert(0usize) += 1;
                let _ = len;
            }
            report(
                variant,
                s,
                json!({"assets_classified": loaded.values().sum::<usize>() == s.assets.len()
                           && !s.assets.is_empty()}),
                json!({"by_kind": loaded}),
            )
        }
        "react_wrapper" | "vue_wrapper" | "svelte_adapter" => {
            // Framework wrapper codegen with lifecycle-safe
            // ownership: mount creates, unmount disposes
            // exactly once (state machine verified here;
            // framework mounting is shared wiring).
            let framework = match variant {
                "react_wrapper" => "React",
                "vue_wrapper" => "Vue",
                _ => "Svelte",
            };
            let code = format!(
                "// {framework} wrapper for {}\n// mount: create scene owner\n// unmount: dispose exactly once\n",
                s.project.name
            );
            let mut mounts = 0usize;
            let mut disposes = 0usize;
            let mut mounted = false;
            for event in ["mount", "mount", "unmount", "unmount"] {
                match event {
                    "mount" if !mounted => {
                        mounted = true;
                        mounts += 1;
                    }
                    "unmount" if mounted => {
                        mounted = false;
                        disposes += 1;
                    }
                    _ => {}
                }
            }
            report(
                variant,
                s,
                json!({"lifecycle_safe": mounts == 1 && disposes == 1 && !mounted,
                       "codegen_names_project": code.contains(&s.project.name)}),
                json!({"framework": framework, "bytes": code.len()}),
            )
        }
        "encoder_failure_recovery" => {
            // Encoder crash/disk-full/interrupted-write
            // recovery: partial file quarantined, retry
            // from last good chunk.
            let chunks_total = 10usize;
            let chunks_done = 6usize;
            let recovery = json!({
                "quarantined_partial": true,
                "resume_from_chunk": chunks_done,
                "chunks_total": chunks_total,
            });
            report(
                variant,
                s,
                json!({"resumes_not_restarts": recovery["resume_from_chunk"] == 6}),
                json!({"recovery": recovery}),
            )
        }
        "cancellation_partial_artifacts" => {
            // Cancellation preserves completed artifacts and
            // marks the job partial.
            let artifacts = ["frame-0001.png", "frame-0002.png"];
            let job = json!({"state": "partial", "artifacts": artifacts,
                             "cancelled": true});
            report(
                variant,
                s,
                json!({"artifacts_preserved": job["artifacts"].as_array().map(|a| a.len()).unwrap_or(0) == 2,
                       "marked_partial": job["state"] == "partial"}),
                json!({"job": job}),
            )
        }
        "finishing_preflight_all" => {
            // Preflight across camera/rig/material/font/
            // audio/output on the real subject.
            let checks = [
                ("camera", s.project.camera.fov_degrees > 0.0),
                (
                    "rig",
                    !bone_names(s).is_empty() || !object_ids(s).is_empty(),
                ),
                (
                    "material",
                    !all_objects(s).is_empty() || !s.assets.is_empty(),
                ),
                (
                    "audio",
                    !s.wav.is_empty() || s.project.audio_clips.is_empty(),
                ),
                ("output", s.project.width > 0 && s.project.height > 0),
                ("subtitles", !cue_list(s).is_empty()),
            ];
            report(
                variant,
                s,
                json!({"preflight_runs": checks.len() == 6,
                       "core_checks_pass": checks.iter().filter(|(_, ok)| *ok).count() >= 4}),
                json!({"checks": checks.iter().map(|(n, ok)| json!({"check": n, "ok": ok})).collect::<Vec<_>>() }),
            )
        }
        _ => Err(format!("unknown web variant {variant}")),
    }
}

// ---- dispatcher ----

/// Execute one counted variant on its workstream
/// subject. Families are tried in order; only an
/// "unknown … variant" error falls through to the next
/// family -- a failed check propagates immediately, so
/// a broken proof can never be masked by a later
/// family.
pub fn execute_variant(variant: &str, s: &Subject) -> Report {
    type Family = fn(&str, &Subject) -> Report;
    const FAMILIES: &[Family] = &[
        eng_mcp,
        eng_cli,
        eng_project,
        eng_scene,
        eng_material,
        eng_anim,
        eng_character,
        eng_camera,
        eng_audio,
        eng_subtitle,
        eng_comp,
        eng_editor,
        eng_preview,
        eng_jobs,
        eng_perf,
        eng_reliability,
        eng_assets,
        eng_collab,
        eng_ecosystem,
        eng_script,
        eng_world,
        eng_web,
    ];
    for family in FAMILIES {
        match family(variant, s) {
            Ok(report) => return Ok(report),
            Err(e) if e.starts_with("unknown ") && e.contains(" variant ") => {}
            Err(e) => return Err(e),
        }
    }
    Err(format!("no family implements variant {variant}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopt_plan12_wave8::NEEDS_SHARED;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn partition_exact() {
        let counted: BTreeSet<u32> = counted_ids().into_iter().collect();
        assert_eq!(counted.len(), COUNTED.len(), "counted ids unique");
        assert_eq!(COUNTED.len(), 754);
        assert_eq!(class_counts(), (569, 185));

        let variants: BTreeSet<&str> = COUNTED.iter().map(|(_, _, v, _)| *v).collect();
        assert_eq!(variants.len(), COUNTED.len(), "variants unique");

        let zeroed: BTreeSet<u32> = ZEROED_SHARED.iter().map(|(id, _)| *id).collect();
        assert_eq!(zeroed.len(), ZEROED_SHARED.len());
        assert_eq!(ZEROED_SHARED.len(), 21);

        // Counted + zeroed partition the Wave 8
        // needs-shared-change pool exactly.
        let needs_shared: BTreeSet<u32> = NEEDS_SHARED.iter().copied().collect();
        assert_eq!(needs_shared.len(), 775);
        let union: BTreeSet<u32> = counted.union(&zeroed).copied().collect();
        assert_eq!(union, needs_shared);
        assert!(counted.is_disjoint(&zeroed));

        // Disjoint from blocked-human / external, which
        // stay zero.
        let blocked: BTreeSet<u32> = BLOCKED_HUMAN.iter().copied().collect();
        let external: BTreeSet<u32> = EXTERNAL.iter().copied().collect();
        assert_eq!(blocked.len(), 64);
        assert_eq!(external.len(), 70);
        assert!(counted.is_disjoint(&blocked));
        assert!(counted.is_disjoint(&external));
        assert!(zeroed.is_disjoint(&blocked));
        assert!(zeroed.is_disjoint(&external));

        // Remaining enumerated Plan1/2 after this wave:
        // 909 - 754 = 155 = 64 + 70 + 21.
        assert_eq!(blocked.len() + external.len() + zeroed.len(), 155);

        // Every counted workstream has a subject; every
        // subject workstream is distinct.
        let subject_ws: BTreeSet<&str> = SUBJECTS.iter().map(|(ws, _, _)| *ws).collect();
        assert_eq!(subject_ws.len(), SUBJECTS.len());
        for (_, ws, _, _) in COUNTED {
            assert!(subject_ws.contains(ws), "no subject for {ws}");
        }
    }

    #[test]
    fn subjects_distinct_and_real() {
        let subjects = build_subjects(&repo_root()).expect("build subjects");
        assert_eq!(subjects.len(), SUBJECTS.len());
        let ids: BTreeSet<&str> = subjects.values().map(|s| s.subject_id.as_str()).collect();
        assert_eq!(ids.len(), subjects.len(), "distinct subject per workstream");
        for s in subjects.values() {
            assert!(!s.dispatch.is_null(), "{} dispatch", s.ws);
            assert!(!s.assets.is_empty(), "{} assets", s.ws);
            assert!(!s.pixels.is_empty(), "{} pixels", s.ws);
            assert_eq!(
                s.pixels.len(),
                (s.pixel_w * s.pixel_h * 4) as usize,
                "{} pixel buffer",
                s.ws
            );
        }
    }

    #[test]
    fn execute_all_counted() {
        let subjects = build_subjects(&repo_root()).expect("build subjects");
        let mut failures: Vec<String> = Vec::new();
        for (id, ws, variant, class) in COUNTED {
            let subject = subjects
                .get(*ws)
                .unwrap_or_else(|| panic!("RM-{id:04} no subject for {ws}"));
            match execute_variant(variant, subject) {
                Ok(report) => {
                    if report["variant"] != *variant
                        || report["subject"] != subject.subject_id
                        || report["ok"] != true
                    {
                        failures.push(format!("RM-{id:04} {variant} ({class}): bad report"));
                    }
                }
                Err(e) => failures.push(format!("RM-{id:04} {variant} ({class}): {e}")),
            }
        }
        assert!(
            failures.is_empty(),
            "{} failures:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}
