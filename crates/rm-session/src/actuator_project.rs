//! Phase D writer 2: project/session-setting actuators
//! (render look, facial pose, editor layout, perf profile, web
//! quality). Render settings become typed [`Edit`]s against the
//! real project look; the rest are session settings validated
//! against real project/catalog state where one exists.

use std::collections::BTreeMap;

use rm_core::{Project, ToneMapping};
use rm_editor_bridge::Edit;
use serde_json::{json, Value};

use crate::actuator_common::{
    blocked, effect_obj, opt_str, req_str, req_str_array, EditorLayoutState, EffectActuation,
    Inverse, PackState, PerfProfileState,
};
use crate::SessionResult;

/// Editor panels mirrored from `cmdpack_editor::PANELS`.
const PANELS: &[&str] = &[
    "viewport",
    "outliner",
    "inspector",
    "timeline",
    "curve_editor",
    "material_graph",
    "rig_editor",
    "asset_browser",
    "script_ide",
    "console",
    "command_palette",
    "collab_review",
];

pub fn set_render_pack_settings(
    effect: &Value,
    project: Option<&Project>,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["tone_mapper", "exposure"])?;
    let tone_mapper = req_str(obj, "tone_mapper")?;
    // The pack vocabulary (none|reinhard|aces|agx|neutral) is
    // wider than the project model's ToneMapping
    // (none|aces|reinhard). AgX/Neutral have no faithful
    // project representation yet; mapping them to ACES would
    // silently change the render, so they block until the
    // model grows those variants (renderer host work).
    let tone_mapping = match tone_mapper {
        "none" => ToneMapping::None,
        "aces" => ToneMapping::Aces,
        "reinhard" => ToneMapping::Reinhard,
        "agx" | "neutral" => {
            return Err(blocked(format!(
                "tone mapper '{tone_mapper}' has no project-model representation (none|aces|reinhard); refusing to substitute a different mapper"
            )))
        }
        other => return Err(blocked(format!("unknown tone_mapper '{other}'"))),
    };
    let exposure = obj
        .get("exposure")
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite() && *v > 0.0 && *v <= 64.0)
        .ok_or_else(|| blocked("render exposure must be finite and in (0, 64]"))?
        as f32;
    let project = project.ok_or_else(|| blocked("render settings need an open project"))?;

    // Settings are project-global intent: single-scene sets the
    // top-level look; multi-scene sets every scene's look (a
    // bare SetLook is rejected there), preserving all other
    // look fields per scene.
    let mut edits = Vec::new();
    let mut inverses = Vec::new();
    if project.is_multi_scene() {
        for (index, scene) in project.scenes.iter().enumerate() {
            let mut look = scene.look.clone();
            inverses.push(Inverse::RestoreLook {
                scene: Some(index),
                prior: Box::new(look.clone()),
            });
            look.tone_mapping = tone_mapping;
            look.exposure = exposure;
            edits.push(Edit::InScene {
                scene: index,
                edit: Box::new(Edit::SetLook { look }),
            });
        }
    } else {
        let mut look = project.look.clone();
        inverses.push(Inverse::RestoreLook {
            scene: None,
            prior: Box::new(look.clone()),
        });
        look.tone_mapping = tone_mapping;
        look.exposure = exposure;
        edits.push(Edit::SetLook { look });
    }
    let edit_count = edits.len();
    Ok(EffectActuation::applied(
        "set_render_pack_settings",
        json!({
            "tone_mapper": tone_mapper,
            "exposure": exposure,
            "edit_count": edit_count,
            "scenes": if project.is_multi_scene() { project.scenes.len() } else { 1 },
        }),
        inverses[0].clone(),
    )
    .with_edits(edits, inverses))
}

pub fn set_facial_pose(
    effect: &Value,
    state: &mut PackState,
    project: Option<&Project>,
) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["character", "values"])?;
    let character = req_str(obj, "character")?.to_string();
    let project = project.ok_or_else(|| blocked("facial pose needs an open project"))?;
    let known = project.characters.iter().any(|c| c.id == character)
        || project
            .scenes
            .iter()
            .any(|s| s.characters.iter().any(|c| c.id == character));
    if !known {
        return Err(blocked(format!(
            "character '{character}' is not in the open project"
        )));
    }
    let values = obj
        .get("values")
        .and_then(Value::as_object)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| blocked("facial pose values must be a non-empty object"))?;
    let channels = rm_character::pack_facial::standard_channels();
    let mut pose: BTreeMap<String, f32> = BTreeMap::new();
    for (id, value) in values {
        let channel = channels
            .iter()
            .find(|c| &c.id == id)
            .ok_or_else(|| blocked(format!("unknown facial channel '{id}'")))?;
        let v = value
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| blocked(format!("facial channel '{id}' must be a finite number")))?
            as f32;
        // The handler clamps before planning; actuation refuses
        // out-of-range values instead of clamping a second time
        // (a tampered plan must not silently become a pose).
        if channel.clamp_value(v) != v {
            return Err(blocked(format!(
                "facial channel '{id}' value {v} is outside its {} range",
                if channel.bipolar { "-1..1" } else { "0..1" }
            )));
        }
        pose.insert(id.clone(), v);
    }
    let prior = state.facial_poses.get(&character).cloned();
    let entry = state.facial_poses.entry(character.clone()).or_default();
    let before = entry.clone();
    entry.extend(pose.iter().map(|(k, v)| (k.clone(), *v)));
    let detail = json!({
        "character": character,
        "channels_set": pose.len(),
        "pose": entry,
    });
    let inverse = Inverse::RestoreFacialPose { character, prior };
    if *entry == before {
        Ok(EffectActuation::noop("set_facial_pose", detail, inverse))
    } else {
        Ok(EffectActuation::applied("set_facial_pose", detail, inverse))
    }
}

pub fn set_editor_layout(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["layout_name", "visible_panels", "hidden_panels"])?;
    let layout_name = opt_str(obj, "layout_name")?.map(str::to_string);
    let visible = req_str_array(obj, "visible_panels")?;
    let hidden = req_str_array(obj, "hidden_panels")?;
    if visible.is_empty() {
        return Err(blocked("editor layout visible_panels must not be empty"));
    }
    for panel in visible.iter().chain(hidden.iter()) {
        if !PANELS.contains(&panel.as_str()) {
            return Err(blocked(format!("unknown editor panel '{panel}'")));
        }
    }
    if !visible.iter().any(|p| p == "viewport") {
        return Err(blocked("viewport panel cannot be hidden"));
    }
    let expected_hidden: Vec<&str> = PANELS
        .iter()
        .filter(|p| !visible.iter().any(|v| v == *p))
        .copied()
        .collect();
    if hidden.iter().map(String::as_str).collect::<Vec<_>>() != expected_hidden {
        return Err(blocked(
            "editor layout hidden_panels is not the complement of visible_panels",
        ));
    }
    let prior = state.editor_layout.clone();
    let layout = EditorLayoutState {
        layout_name,
        visible_panels: visible,
        hidden_panels: hidden,
    };
    let inverse = Inverse::RestoreEditorLayout {
        prior: prior.clone(),
    };
    if prior.as_ref() == Some(&layout) {
        return Ok(EffectActuation::noop(
            "set_editor_layout",
            json!({"layout_name": layout.layout_name, "visible_panels": layout.visible_panels}),
            inverse,
        ));
    }
    let detail = json!({
        "layout_name": layout.layout_name,
        "visible_panels": layout.visible_panels,
        "hidden_panels": layout.hidden_panels,
    });
    state.editor_layout = Some(layout);
    Ok(EffectActuation::applied(
        "set_editor_layout",
        detail,
        inverse,
    ))
}

pub fn set_perf_profile(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["profile", "tier"])?;
    let profile = req_str(obj, "profile")?;
    let tier = req_str(obj, "tier")?;
    let profiles = rm_core::perf_budgets::named_profiles();
    let found = profiles
        .iter()
        .find(|(name, _)| *name == profile)
        .ok_or_else(|| blocked(format!("unknown perf profile '{profile}'")))?;
    if format!("{:?}", found.1.tier) != tier {
        return Err(blocked(format!(
            "perf tier '{tier}' does not match profile '{profile}'"
        )));
    }
    let prior = state.perf_profile.clone();
    let next = PerfProfileState {
        profile: profile.to_string(),
        tier: tier.to_string(),
    };
    let inverse = Inverse::RestorePerfProfile {
        prior: prior.clone(),
    };
    if prior.as_ref() == Some(&next) {
        return Ok(EffectActuation::noop(
            "set_perf_profile",
            json!({"profile": profile, "tier": tier}),
            inverse,
        ));
    }
    state.perf_profile = Some(next);
    Ok(EffectActuation::applied(
        "set_perf_profile",
        json!({"profile": profile, "tier": tier, "measured": false}),
        inverse,
    ))
}

pub fn set_web_quality(effect: &Value, state: &mut PackState) -> SessionResult<EffectActuation> {
    let obj = effect_obj(effect, &["bundle_id", "quality"])?;
    let bundle_id = req_str(obj, "bundle_id")?.to_string();
    if !rm_web::pack_api::valid_id(&bundle_id) {
        return Err(blocked(format!("invalid bundle_id '{bundle_id}'")));
    }
    let quality = req_str(obj, "quality")?;
    if !matches!(quality, "low" | "medium" | "high" | "auto") {
        return Err(blocked(format!("unknown web quality '{quality}'")));
    }
    let prior = state.web_quality.get(&bundle_id).cloned();
    let inverse = Inverse::RestoreWebQuality {
        bundle_id: bundle_id.clone(),
        prior: prior.clone(),
    };
    if prior.as_deref() == Some(quality) {
        return Ok(EffectActuation::noop(
            "set_web_quality",
            json!({"bundle_id": bundle_id, "quality": quality}),
            inverse,
        ));
    }
    state
        .web_quality
        .insert(bundle_id.clone(), quality.to_string());
    Ok(EffectActuation::applied(
        "set_web_quality",
        json!({"bundle_id": bundle_id, "quality": quality}),
        inverse,
    ))
}

#[cfg(test)]
mod tests {
    use crate::actuator_common::test_support::{minimal_project, record_for};
    use crate::actuator_common::{apply_record, commit_undo, plan_actuation, plan_undo, PackState};
    use rm_core::{Project, ToneMapping};
    use rm_editor_bridge::Edit;
    use serde_json::json;

    #[test]
    fn render_settings_become_set_look_edit_with_undo() {
        let project = minimal_project();
        let record = record_for(
            "render_pack_settings_apply",
            json!({"tone_mapper": "reinhard", "exposure": 1.5}),
        );
        let mut state = PackState::default();
        let plan = plan_actuation(&state, &record, Some(&project)).unwrap();
        assert_eq!(plan.edits.len(), 1);
        match &plan.edits[0] {
            Edit::SetLook { look } => {
                assert_eq!(look.tone_mapping, ToneMapping::Reinhard);
                assert_eq!(look.exposure, 1.5);
            }
            other => panic!("expected SetLook, got {other:?}"),
        }
        crate::actuator_common::commit_actuation(&mut state, plan);
        let undo = plan_undo(&state).unwrap();
        assert_eq!(undo.edits.len(), 1);
        match &undo.edits[0] {
            Edit::SetLook { look } => assert_eq!(look, &project.look),
            other => panic!("expected SetLook undo, got {other:?}"),
        }
        commit_undo(&mut state).unwrap();
    }

    #[test]
    fn agx_blocks_instead_of_substituting() {
        let project = minimal_project();
        let record = record_for(
            "render_pack_settings_apply",
            json!({"tone_mapper": "agx", "exposure": 1.0}),
        );
        let mut state = PackState::default();
        let err = apply_record(&mut state, &record, Some(&project)).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
        assert!(err.message.contains("agx"));
        assert_eq!(state, PackState::default());
    }

    #[test]
    fn facial_pose_validates_character_and_range() {
        let project = Project::from_ron(
            r#"(
                format_version: 2,
                name: "facial-test",
                width: 640,
                height: 360,
                fps: 30,
                duration_frames: 60,
                objects: [],
                tracks: [],
                characters: [(id: "hero", asset: "assets/hero.glb")],
            )"#,
        )
        .expect("project with character parses");
        let channel = rm_character::pack_facial::standard_channels()[0].id.clone();
        let mut values = serde_json::Map::new();
        values.insert(channel.clone(), json!(0.5));
        let record = record_for(
            "rig_pack_facial_apply",
            json!({"character": "hero", "values": values}),
        );
        let mut state = PackState::default();
        apply_record(&mut state, &record, Some(&project)).unwrap();
        assert_eq!(state.facial_poses["hero"][&channel], 0.5);

        let mut values = serde_json::Map::new();
        values.insert(channel, json!(0.5));
        let ghost = record_for(
            "rig_pack_facial_apply",
            json!({"character": "ghost", "values": values}),
        );
        let err = apply_record(&mut state, &ghost, Some(&project)).unwrap_err();
        assert_eq!(err.code, "actuation_blocked");
    }

    #[test]
    fn layout_perf_web_settings_and_undo() {
        let mut state = PackState::default();
        let layout = record_for(
            "editor_pack_layout_apply",
            json!({"visible_panels": ["viewport", "timeline"], "layout_name": "edit"}),
        );
        apply_record(&mut state, &layout, None).unwrap();
        let layout = state.editor_layout.as_ref().unwrap();
        assert_eq!(layout.visible_panels, vec!["viewport", "timeline"]);
        assert!(layout.hidden_panels.iter().any(|p| p == "inspector"));

        let web = record_for(
            "web_pack_quality_apply",
            json!({"bundle_id": "demo", "quality": "low"}),
        );
        apply_record(&mut state, &web, None).unwrap();
        assert_eq!(state.web_quality["demo"], "low");
        commit_undo(&mut state).unwrap();
        assert!(state.web_quality.is_empty());
        commit_undo(&mut state).unwrap();
        assert!(state.editor_layout.is_none());
    }
}
