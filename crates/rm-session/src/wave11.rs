//! Wave 11 materials/lighting/post commands (RM-1251..1300):
//! material presets/inspect/set/validate, texture + instance
//! library, light mixer, lighting/environment presets, post
//! stack + debug view, material thumbnails and pass outputs
//! through the real engine, A/B frame comparison, material
//! graph compile and WGSL validation.
//!
//! Mutations build typed bridge `Edit`s (undo/redo,
//! validation-before-commit, audit, journal). Queries answer
//! from the same deterministic core model the renderer uses.

use rm_core::materials::{
    alpha_sort_rule, compare_frames_threshold, kelvin_to_rgb, light_mixer_entries, parse_cube_lut,
    resolve_material, resolve_post_stack, set_light_group, validate_look_and_lights,
    validate_material, validate_wgsl, DebugView, EnvironmentPreset, EnvironmentSettings,
    LightingPreset, MaterialInstance, MaterialOverrides, MaterialPreset, NamedMaterial,
    PostEffectKind, PostStackEntry, TextureAsset,
};
use rm_core::{Lights, LookSettings, Material, Project};
use rm_editor_bridge::Edit;
use serde_json::{json, Value};

use crate::{
    arg_bool, arg_str, arg_str_opt, arg_u64_opt, invalid, SessionManager, SessionResult,
    StructuredError,
};

fn to_json<T: serde::Serialize>(value: T) -> SessionResult<Value> {
    serde_json::to_value(value).map_err(|e| StructuredError::new("serialize_failed", e.to_string()))
}

fn material_error(error: rm_core::materials::MaterialError) -> StructuredError {
    StructuredError::new(&error.code, error.message.clone())
}

fn parse<T: serde::de::DeserializeOwned>(value: &Value, what: &str) -> SessionResult<T> {
    serde_json::from_value(value.clone()).map_err(|e| invalid(format!("invalid {what}: {e}")))
}

impl SessionManager {
    fn project_clone(&mut self, session_id: &str) -> SessionResult<Project> {
        let session = self.session_mut(session_id);
        Ok(session.editor()?.project().clone())
    }

    fn apply_wave11(
        &mut self,
        session_id: &str,
        args: &Value,
        edit: Edit,
        global: bool,
        reason: &str,
    ) -> SessionResult<Value> {
        self.apply_wave11_batch(session_id, args, vec![edit], global, reason)
    }

    fn apply_wave11_batch(
        &mut self,
        session_id: &str,
        args: &Value,
        edits: Vec<Edit>,
        global: bool,
        reason: &str,
    ) -> SessionResult<Value> {
        self.require("write")?;
        let session = self.session_mut(session_id);
        let multi = session.editor()?.project().is_multi_scene();
        let edits: Vec<Edit> = if multi && !global {
            let scene = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
            edits
                .into_iter()
                .map(|edit| Edit::InScene {
                    scene,
                    edit: Box::new(edit),
                })
                .collect()
        } else {
            edits
        };
        session
            .editor_mut()?
            .apply_batch(&edits)
            .map_err(StructuredError::from)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(session_id, "state_changed", json!({"reason": reason}));
        Ok(value)
    }

    /// Built-in material presets with their full material
    /// definitions (RM-1299). No project required.
    pub(crate) fn cmd_material_presets(&mut self, _args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let presets: Vec<Value> = MaterialPreset::all()
            .iter()
            .map(|preset| {
                json!({
                    "name": preset.as_str(),
                    "material": preset.material(),
                })
            })
            .collect();
        Ok(json!({
            "schema_version": rm_core::MATERIAL_SCHEMA_VERSION,
            "presets": presets,
            "lighting_presets": LightingPreset::all().iter().map(|p| p.as_str()).collect::<Vec<_>>(),
            "environment_presets": EnvironmentPreset::all().iter().map(|p| p.as_str()).collect::<Vec<_>>(),
            "debug_views": DebugView::all().iter().map(|d| d.as_str()).collect::<Vec<_>>(),
            "pass_outputs": DebugView::pass_outputs().iter().map(|d| d.as_str()).collect::<Vec<_>>(),
        }))
    }

    /// Inspect one object's resolved material (instance
    /// resolution included), a preset, or a library instance.
    pub(crate) fn cmd_material_inspect(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        if let Some(name) = arg_str_opt(args, "preset") {
            let preset = MaterialPreset::parse(name).map_err(material_error)?;
            let material = preset.material();
            return Ok(json!({
                "source": format!("preset:{name}"),
                "material": material,
                "advanced_features": material.advanced_features(),
            }));
        }
        let project = self.project_clone(session_id)?;
        if let Some(instance_id) = arg_str_opt(args, "instance") {
            let instance = project
                .material_instances
                .iter()
                .find(|i| i.id == instance_id)
                .ok_or_else(|| {
                    StructuredError::new(
                        "material_instance_unknown",
                        format!("unknown material instance '{instance_id}'"),
                    )
                })?;
            let resolved = instance
                .resolve(&project.materials)
                .map_err(material_error)?;
            return Ok(json!({
                "source": format!("instance:{instance_id}"),
                "base": instance.base,
                "overrides": instance.overrides,
                "material": resolved,
                "advanced_features": resolved.advanced_features(),
            }));
        }
        let object_id = arg_str(args, "object")?;
        let object = project
            .objects
            .iter()
            .find(|o| o.id == object_id)
            .ok_or_else(|| {
                StructuredError::new("not_found", format!("unknown object '{object_id}'"))
            })?;
        let resolved = resolve_material(
            &object.material,
            object.material_instance.as_deref(),
            &project.materials,
            &project.material_instances,
            &format!("object '{object_id}'"),
        )
        .map_err(material_error)?;
        let (sort_class, depth_write) =
            alpha_sort_rule(resolved.alpha_mode, resolved.premultiplied);
        Ok(json!({
            "source": format!("object:{object_id}"),
            "material_instance": object.material_instance,
            "inline_material": object.material,
            "material": resolved,
            "advanced_features": resolved.advanced_features(),
            "alpha_sort_class": sort_class,
            "depth_write": depth_write,
            "library": {
                "textures": project.textures.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
                "materials": project.materials.iter().map(|m| m.id.clone()).collect::<Vec<_>>(),
                "instances": project.material_instances.iter().map(|i| i.id.clone()).collect::<Vec<_>>(),
            },
        }))
    }

    /// Set an object's material from a preset, a full material
    /// object, an instance reference, and/or parameter
    /// overrides merged onto the current resolved material.
    pub(crate) fn cmd_material_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let object_id = arg_str(args, "object")?.to_string();
        let project = self.project_clone(session_id)?;
        let object = project
            .objects
            .iter()
            .find(|o| o.id == object_id)
            .ok_or_else(|| {
                StructuredError::new("not_found", format!("unknown object '{object_id}'"))
            })?
            .clone();
        let mut material = object.material.clone();
        let mut instance_ref = object.material_instance.clone();
        if let Some(name) = arg_str_opt(args, "preset") {
            material = MaterialPreset::parse(name)
                .map_err(material_error)?
                .material();
            instance_ref = None;
        }
        if let Some(raw) = args.get("material") {
            material = parse::<Material>(raw, "material")?;
            instance_ref = None;
        }
        if let Some(instance) = arg_str_opt(args, "instance") {
            instance_ref = Some(instance.to_string());
        }
        if arg_bool(args, "clear_instance", false) {
            instance_ref = None;
        }
        if let Some(raw) = args.get("overrides") {
            let overrides = parse::<MaterialOverrides>(raw, "overrides")?;
            let resolved = resolve_material(
                &material,
                instance_ref.as_deref(),
                &project.materials,
                &project.material_instances,
                &format!("object '{object_id}'"),
            )
            .map_err(material_error)?;
            material = overrides.apply_to(&resolved);
            instance_ref = None;
        }
        validate_material(&material, &format!("object '{object_id}'")).map_err(material_error)?;
        // Transmission/iridescence require the PBR path; enable
        // it in the same batch instead of failing validation.
        let resolved = resolve_material(
            &material,
            instance_ref.as_deref(),
            &project.materials,
            &project.material_instances,
            &format!("object '{object_id}'"),
        )
        .map_err(material_error)?;
        let mut edits = Vec::new();
        if (resolved.transmission > 0.0 || resolved.iridescence > 0.0) && !project.look.pbr_enabled
        {
            let mut look = project.look.clone();
            look.pbr_enabled = true;
            edits.push(Edit::SetLook { look });
        }
        edits.push(Edit::SetObjectMaterialFull {
            id: object_id,
            material,
            material_instance: instance_ref,
        });
        self.apply_wave11_batch(session_id, args, edits, false, "material_set")
    }

    /// Replace/extend the project material library (textures,
    /// named materials, instances). With `merge: true` entries
    /// upsert by id; otherwise the given lists replace.
    pub(crate) fn cmd_material_library_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.project_clone(session_id)?;
        let merge = arg_bool(args, "merge", true);
        let mut textures: Vec<TextureAsset> = if merge {
            project.textures.clone()
        } else {
            Vec::new()
        };
        let mut materials: Vec<NamedMaterial> = if merge {
            project.materials.clone()
        } else {
            Vec::new()
        };
        let mut instances: Vec<MaterialInstance> = if merge {
            project.material_instances.clone()
        } else {
            Vec::new()
        };
        if let Some(raw) = args.get("textures") {
            for asset in parse::<Vec<TextureAsset>>(raw, "textures")? {
                textures.retain(|t| t.id != asset.id);
                textures.push(asset);
            }
        }
        if let Some(raw) = args.get("materials") {
            for named in parse::<Vec<NamedMaterial>>(raw, "materials")? {
                materials.retain(|m| m.id != named.id);
                materials.push(named);
            }
        }
        if let Some(raw) = args.get("instances") {
            for instance in parse::<Vec<MaterialInstance>>(raw, "instances")? {
                instances.retain(|i| i.id != instance.id);
                instances.push(instance);
            }
        }
        self.apply_wave11(
            session_id,
            args,
            Edit::SetMaterialLibrary {
                textures,
                materials,
                material_instances: instances,
            },
            true,
            "material_library_set",
        )
    }

    /// Validate the whole visual configuration (materials,
    /// textures, instances, look, lights) with typed codes.
    pub(crate) fn cmd_visual_validate(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.project_clone(session_id)?;
        let mut errors = Vec::new();
        if let Err(e) = project.validate() {
            errors.push(json!({"code": "project_invalid", "message": e.to_string()}));
        }
        if let Err(e) = validate_look_and_lights(&project.look, &project.lights, false, false) {
            errors.push(json!({"code": e.code, "message": e.message}));
        }
        Ok(json!({
            "valid": errors.is_empty(),
            "errors": errors,
            "schema_version": rm_core::MATERIAL_SCHEMA_VERSION,
            "counts": {
                "textures": project.textures.len(),
                "materials": project.materials.len(),
                "instances": project.material_instances.len(),
                "area_lights": project.lights.area.len(),
                "light_probes": project.look.light_probes.len(),
            },
            "post_stack_resolved": resolve_post_stack(&project.look.post_stack)
                .map(|order| order.iter().map(|e| e.as_str()).collect::<Vec<_>>())
                .unwrap_or_default(),
        }))
    }

    /// Light mixer state (RM-1273): every light with label,
    /// group, solo/mute/shadow flags.
    pub(crate) fn cmd_light_mixer(
        &mut self,
        session_id: &str,
        _args: &Value,
    ) -> SessionResult<Value> {
        self.require("read")?;
        let project = self.project_clone(session_id)?;
        Ok(json!({
            "units": to_json(project.lights.units)?,
            "lights": light_mixer_entries(&project.lights),
        }))
    }

    /// Mixer mutation: set solo/mute/shadow on one light id or
    /// a whole group.
    pub(crate) fn cmd_light_mixer_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.project_clone(session_id)?;
        let mut lights: Lights = project.lights.clone();
        let solo = args.get("solo").and_then(Value::as_bool);
        let muted = args.get("muted").and_then(Value::as_bool);
        let cast_shadow = args.get("cast_shadow").and_then(Value::as_bool);
        if let Some(group) = arg_str_opt(args, "group") {
            set_light_group(&mut lights, group, muted, solo, cast_shadow);
        } else {
            let id = arg_str(args, "light")?;
            let mut found = false;
            let mut apply = |entry_id: &str,
                             entry_solo: &mut bool,
                             entry_muted: &mut bool,
                             entry_shadow: Option<&mut bool>| {
                if entry_id == id {
                    found = true;
                    if let Some(v) = solo {
                        *entry_solo = v;
                    }
                    if let Some(v) = muted {
                        *entry_muted = v;
                    }
                    if let (Some(v), Some(shadow)) = (cast_shadow, entry_shadow) {
                        *shadow = v;
                    }
                }
            };
            if let Some(light) = &mut lights.directional {
                let lid = if light.id.is_empty() {
                    "directional".to_string()
                } else {
                    light.id.clone()
                };
                apply(
                    &lid,
                    &mut light.solo,
                    &mut light.muted,
                    Some(&mut light.cast_shadow),
                );
            }
            apply(
                "ambient",
                &mut lights.ambient.solo,
                &mut lights.ambient.muted,
                None,
            );
            if let Some(light) = &mut lights.hemisphere {
                apply("hemisphere", &mut light.solo, &mut light.muted, None);
            }
            for (index, light) in lights.point.iter_mut().enumerate() {
                let lid = if light.id.is_empty() {
                    format!("point-{index}")
                } else {
                    light.id.clone()
                };
                apply(
                    &lid,
                    &mut light.solo,
                    &mut light.muted,
                    Some(&mut light.cast_shadow),
                );
            }
            for (index, light) in lights.spot.iter_mut().enumerate() {
                let lid = if light.id.is_empty() {
                    format!("spot-{index}")
                } else {
                    light.id.clone()
                };
                apply(
                    &lid,
                    &mut light.solo,
                    &mut light.muted,
                    Some(&mut light.cast_shadow),
                );
            }
            for (index, light) in lights.area.iter_mut().enumerate() {
                let lid = if light.id.is_empty() {
                    format!("area-{index}")
                } else {
                    light.id.clone()
                };
                apply(
                    &lid,
                    &mut light.solo,
                    &mut light.muted,
                    Some(&mut light.cast_shadow),
                );
            }
            if !found {
                return Err(StructuredError::new(
                    "not_found",
                    format!("unknown light '{id}' (see light_mixer)"),
                ));
            }
        }
        self.apply_wave11(
            session_id,
            args,
            Edit::SetLights { lights },
            false,
            "light_mixer_set",
        )
    }

    /// Apply a lighting preset (replaces lights) and/or an
    /// environment preset (sets look.environment).
    pub(crate) fn cmd_lighting_preset_apply(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.project_clone(session_id)?;
        let mut edits = Vec::new();
        if let Some(name) = arg_str_opt(args, "lighting") {
            let preset = LightingPreset::parse(name).map_err(material_error)?;
            edits.push(Edit::SetLights {
                lights: preset.lights(),
            });
        }
        if let Some(name) = arg_str_opt(args, "environment") {
            let preset = EnvironmentPreset::parse(name).map_err(material_error)?;
            let mut look: LookSettings = project.look.clone();
            look.environment = Some(EnvironmentSettings {
                preset,
                intensity: args
                    .get("intensity")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32)
                    .unwrap_or(1.0),
                rotation_degrees: args
                    .get("rotation_degrees")
                    .and_then(Value::as_f64)
                    .map(|v| v as f32)
                    .unwrap_or(0.0),
                show_background: arg_bool(args, "show_background", false),
                ..EnvironmentSettings::default()
            });
            look.pbr_enabled = true;
            edits.push(Edit::SetLook { look });
        }
        if edits.is_empty() {
            return Err(invalid(
                "lighting_preset_apply needs 'lighting' and/or 'environment'",
            ));
        }
        self.require("write")?;
        let session = self.session_mut(session_id);
        let multi = session.editor()?.project().is_multi_scene();
        let edits: Vec<Edit> = if multi {
            let scene = arg_u64_opt(args, "scene").unwrap_or(0) as usize;
            edits
                .into_iter()
                .map(|edit| Edit::InScene {
                    scene,
                    edit: Box::new(edit),
                })
                .collect()
        } else {
            edits
        };
        session
            .editor_mut()?
            .apply_batch(&edits)
            .map_err(StructuredError::from)?;
        let value = self.state_json_for(session_id, false)?;
        self.emit(
            session_id,
            "state_changed",
            json!({"reason": "lighting_preset_apply"}),
        );
        Ok(value)
    }

    /// Post stack + debug view control (RM-1289/1293).
    pub(crate) fn cmd_post_stack_set(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        let project = self.project_clone(session_id)?;
        let mut look: LookSettings = project.look.clone();
        if let Some(raw) = args.get("stack") {
            look.post_stack = parse::<Vec<PostStackEntry>>(raw, "stack")?;
            resolve_post_stack(&look.post_stack).map_err(material_error)?;
        }
        if let Some(name) = arg_str_opt(args, "debug_view") {
            look.debug_view = DebugView::parse(name).map_err(material_error)?;
        }
        if let Some(raw) = args.get("look_patch") {
            // Merge a partial look object over the current look.
            let mut base = to_json(&look)?;
            if let (Value::Object(base_map), Value::Object(patch)) = (&mut base, raw) {
                for (key, value) in patch {
                    base_map.insert(key.clone(), value.clone());
                }
            }
            look = parse::<LookSettings>(&base, "look")?;
        }
        let resolved = resolve_post_stack(&look.post_stack).map_err(material_error)?;
        let value = self.apply_wave11(
            session_id,
            args,
            Edit::SetLook { look },
            false,
            "post_stack_set",
        )?;
        Ok(json!({
            "state": value,
            "resolved_order": resolved.iter().map(|e: &PostEffectKind| e.as_str()).collect::<Vec<_>>(),
        }))
    }

    /// Material thumbnail via the real engine (RM-1292),
    /// written as PNG under the workspace root.
    pub(crate) fn cmd_material_thumbnail(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("export")?;
        let material = if let Some(name) = arg_str_opt(args, "preset") {
            MaterialPreset::parse(name)
                .map_err(material_error)?
                .material()
        } else if let Some(raw) = args.get("material") {
            parse::<Material>(raw, "material")?
        } else {
            let project = self.project_clone(session_id)?;
            let object_id = arg_str(args, "object")?;
            let object = project
                .objects
                .iter()
                .find(|o| o.id == object_id)
                .ok_or_else(|| {
                    StructuredError::new("not_found", format!("unknown object '{object_id}'"))
                })?;
            resolve_material(
                &object.material,
                object.material_instance.as_deref(),
                &project.materials,
                &project.material_instances,
                &format!("object '{object_id}'"),
            )
            .map_err(material_error)?
        };
        let size = arg_u64_opt(args, "size").unwrap_or(256) as u32;
        let output = self.resolve_in_root(arg_str(args, "output")?)?;
        let renderer = rm_render::Renderer::new(arg_bool(
            args,
            "force_fallback_adapter",
            self.force_fallback_adapter,
        ))
        .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        let frame = rm_render::render_material_thumbnail(&renderer, &material, size)
            .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        if let Some(parent) = output.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| StructuredError::new("io_failed", e.to_string()))?;
        }
        frame
            .save_png(&output)
            .map_err(|e| StructuredError::new("io_failed", e.to_string()))?;
        Ok(json!({
            "output": output.display().to_string(),
            "width": frame.width,
            "height": frame.height,
            "adapter": renderer.capability_report().selected,
            "diagnostics": renderer.last_diagnostics(),
        }))
    }

    /// Pass outputs (RM-1291): render beauty/depth/normals/
    /// alpha/shadow/object-id/velocity PNGs for one frame.
    pub(crate) fn cmd_pass_outputs(
        &mut self,
        session_id: &str,
        args: &Value,
    ) -> SessionResult<Value> {
        self.require("export")?;
        let project = self.project_clone(session_id)?;
        let session = self.session_mut(session_id);
        let frame_no = arg_u64_opt(args, "frame").unwrap_or(session.playhead_frame);
        let project_dir = session.editor()?.state().project_dir;
        let output_dir = self.resolve_in_root(arg_str(args, "output_dir")?)?;
        std::fs::create_dir_all(&output_dir)
            .map_err(|e| StructuredError::new("io_failed", e.to_string()))?;
        let width = arg_u64_opt(args, "width").unwrap_or(project.width as u64) as u32;
        let height = arg_u64_opt(args, "height").unwrap_or(project.height as u64) as u32;
        let renderer = rm_render::Renderer::new(arg_bool(
            args,
            "force_fallback_adapter",
            self.force_fallback_adapter,
        ))
        .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        let assets = rm_render::LoadedAssets::load(&project, std::path::Path::new(&project_dir))
            .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
        let mut outputs = Vec::new();
        for view in DebugView::pass_outputs() {
            let mut variant = project.clone();
            variant.look.debug_view = view;
            let frame = renderer
                .render_frame_with_assets(&variant, &assets, frame_no, width, height)
                .map_err(|e| StructuredError::new("render_failed", e.to_string()))?;
            let path = output_dir.join(format!("pass-{}.png", view.as_str()));
            frame
                .save_png(&path)
                .map_err(|e| StructuredError::new("io_failed", e.to_string()))?;
            outputs.push(json!({
                "pass": view.as_str(),
                "path": path.display().to_string(),
                "hash": rm_render::frame_hash(&frame),
            }));
        }
        Ok(json!({
            "frame": frame_no,
            "outputs": outputs,
            "adapter": renderer.capability_report().selected,
        }))
    }

    /// A/B frame comparison (RM-1290) over two PNG files.
    pub(crate) fn cmd_frame_compare(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let a_path = self.resolve_in_root(arg_str(args, "a")?)?;
        let b_path = self.resolve_in_root(arg_str(args, "b")?)?;
        let load = |path: &std::path::Path| -> SessionResult<(u32, u32, Vec<u8>)> {
            let image = image::open(path)
                .map_err(|e| StructuredError::new("io_failed", e.to_string()))?
                .to_rgba8();
            let (w, h) = image.dimensions();
            Ok((w, h, image.into_raw()))
        };
        let (aw, ah, a) = load(&a_path)?;
        let (bw, bh, b) = load(&b_path)?;
        if (aw, ah) != (bw, bh) {
            return Err(invalid(format!(
                "frame sizes differ: {aw}x{ah} vs {bw}x{bh}"
            )));
        }
        let threshold = args.get("threshold").and_then(Value::as_u64).unwrap_or(0) as u8;
        let comparison =
            compare_frames_threshold(&a, &b, aw, ah, threshold).map_err(material_error)?;
        to_json(comparison)
    }

    /// Material graph compile to IR + WGSL (RM-1268) and/or
    /// WGSL validation diagnostics (RM-1269).
    pub(crate) fn cmd_shader_inspect(&mut self, args: &Value) -> SessionResult<Value> {
        self.require("read")?;
        let mut out = json!({});
        if let Some(raw) = args.get("graph") {
            let graph = parse::<rm_core::materials::MaterialGraph>(raw, "graph")?;
            let compiled = graph.compile().map_err(material_error)?;
            out["graph"] = to_json(compiled)?;
            // Graph WGSL is a library function: no entry point
            // is expected.
            let diagnostics: Vec<_> = validate_wgsl(out["graph"]["wgsl"].as_str().unwrap_or(""))
                .into_iter()
                .filter(|d| d.code != "shader_missing_entry_point")
                .collect();
            out["wgsl_diagnostics"] = to_json(diagnostics)?;
        }
        if let Some(source) = arg_str_opt(args, "wgsl") {
            out["wgsl_diagnostics"] = to_json(validate_wgsl(source))?;
        }
        if let Some(kelvin) = args.get("kelvin").and_then(Value::as_f64) {
            out["kelvin_rgb"] = to_json(kelvin_to_rgb(kelvin as f32).map_err(material_error)?)?;
        }
        if let Some(text) = arg_str_opt(args, "cube_lut") {
            let lut = parse_cube_lut(text).map_err(material_error)?;
            out["lut"] = json!({"size": lut.size, "title": lut.title});
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capabilities, SessionConfig};

    fn manager_with_project() -> (SessionManager, std::path::PathBuf) {
        static COUNTER: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("rm-wave11-session-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let mut manager = SessionManager::new(SessionConfig {
            workspace_root: dir.clone(),
            capabilities: Capabilities {
                read: true,
                write: true,
                export: true,
            },
            ..SessionConfig::new(dir.clone())
        })
        .expect("manager");
        manager
            .dispatch("project_create", &json!({"path": "demo", "name": "demo"}))
            .expect("create");
        (manager, dir)
    }

    #[test]
    fn material_preset_set_inspect_validate_flow() {
        let (mut manager, _dir) = manager_with_project();
        let presets = manager
            .dispatch("material_presets", &json!({}))
            .expect("presets");
        assert_eq!(presets["presets"].as_array().map(|a| a.len()), Some(9));
        // Scaffold objects: find one id from state.
        let state = manager
            .dispatch("project_state", &json!({"mode": "full"}))
            .expect("state");
        let object_id = state["project"]["objects"][0]["id"]
            .as_str()
            .expect("object id")
            .to_string();
        manager
            .dispatch(
                "material_set",
                &json!({"object": object_id, "preset": "glass"}),
            )
            .expect("set glass");
        let inspected = manager
            .dispatch("material_inspect", &json!({"object": object_id}))
            .expect("inspect");
        assert!(
            inspected["material"]["transmission"]
                .as_f64()
                .unwrap_or(0.0)
                > 0.9
        );
        // Instance library + reference.
        manager
            .dispatch(
                "material_library_set",
                &json!({"instances": [{
                    "id": "hero-metal",
                    "base": "preset:metal",
                    "overrides": {"roughness": 0.2}
                }]}),
            )
            .expect("library");
        manager
            .dispatch(
                "material_set",
                &json!({"object": object_id, "instance": "hero-metal"}),
            )
            .expect("instance set");
        let inspected = manager
            .dispatch("material_inspect", &json!({"object": object_id}))
            .expect("inspect instance");
        let roughness = inspected["material"]["roughness"].as_f64().unwrap_or(-1.0);
        assert!((roughness - 0.2).abs() < 1e-6, "{roughness}");
        let validation = manager
            .dispatch("visual_validate", &json!({}))
            .expect("validate");
        assert_eq!(validation["valid"], json!(true), "{validation}");
    }

    #[test]
    fn mixer_and_lighting_preset_flow() {
        let (mut manager, _dir) = manager_with_project();
        manager
            .dispatch(
                "lighting_preset_apply",
                &json!({"lighting": "product-softbox", "environment": "studio", "show_background": true}),
            )
            .expect("preset apply");
        let mixer = manager.dispatch("light_mixer", &json!({})).expect("mixer");
        let lights = mixer["lights"].as_array().expect("lights");
        assert!(lights.iter().any(|l| l["kind"] == "area"), "{mixer}");
        let area_id = lights
            .iter()
            .find(|l| l["kind"] == "area")
            .and_then(|l| l["id"].as_str())
            .expect("area id")
            .to_string();
        manager
            .dispatch("light_mixer_set", &json!({"light": area_id, "muted": true}))
            .expect("mute");
        let mixer = manager.dispatch("light_mixer", &json!({})).expect("mixer2");
        assert!(mixer["lights"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["muted"] == json!(true)));
        // Post stack duplicate is a typed error.
        let error = manager
            .dispatch(
                "post_stack_set",
                &json!({"stack": [
                    {"effect": "Bloom"},
                    {"effect": "Bloom"}
                ]}),
            )
            .expect_err("duplicate stack entry");
        assert_eq!(error.code, "post_stack_duplicate");
    }
}
