//! Wave 19 — shared web runtime (RM-1651..1700).
//!
//! One deterministic evaluation core for native tests, the
//! wasm32 browser build, and any embedder: a project (RON or
//! JSON) is loaded once, then `evaluate(frame)` produces a
//! flat-shaded world-space triangle draw list plus view/proj
//! matrices, active subtitle, overlays, and stats. The JS host
//! (`web/src/rustmotion.js`) presents that draw list through
//! WebGPU, WebGL2, or Canvas2D — the tiers differ only in
//! presentation, never in scene semantics. Character meshes
//! are represented by an honest placement proxy in this tier
//! (full skinned rendering stays native; see docs/WEB.md).

use std::collections::BTreeMap;

use rm_core::world::NodeKind;
use rm_core::{Color, LayerKind, PrimitiveKind, Project, Transform, Vec3};
use serde_json::{json, Value};

/// Runtime state shared by the wasm ABI and native tests.
#[derive(Default)]
pub struct WebRuntime {
    project: Option<Project>,
    frame: u64,
    parameters: BTreeMap<String, Value>,
    evaluations: u64,
}

fn err(code: &str, message: impl Into<String>) -> Value {
    json!({"ok": false, "error": {"code": code, "message": message.into()}})
}

/// Linear -> sRGB for presentation (draw list colors are sRGB).
fn linear_to_srgb(c: f32) -> f32 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

fn present_color(c: Color, shade: f32) -> [f32; 4] {
    [
        linear_to_srgb(c.r * shade),
        linear_to_srgb(c.g * shade),
        linear_to_srgb(c.b * shade),
        c.a.clamp(0.0, 1.0),
    ]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
fn dot(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
fn normalize(v: Vec3) -> Vec3 {
    let len = v.length();
    if len > 1e-9 {
        v.scale(1.0 / len)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    }
}

/// Rotate a point by Euler degrees, X then Y then Z (model order).
fn rotate(p: Vec3, euler_deg: Vec3) -> Vec3 {
    let (sx, cx) = euler_deg.x.to_radians().sin_cos();
    let p = Vec3::new(p.x, p.y * cx - p.z * sx, p.y * sx + p.z * cx);
    let (sy, cy) = euler_deg.y.to_radians().sin_cos();
    let p = Vec3::new(p.x * cy + p.z * sy, p.y, -p.x * sy + p.z * cy);
    let (sz, cz) = euler_deg.z.to_radians().sin_cos();
    Vec3::new(p.x * cz - p.y * sz, p.x * sz + p.y * cz, p.z)
}

fn apply_transform(p: Vec3, t: &Transform) -> Vec3 {
    let scaled = Vec3::new(p.x * t.scale.x, p.y * t.scale.y, p.z * t.scale.z);
    let rotated = rotate(scaled, t.rotation_euler_deg);
    Vec3::new(
        rotated.x + t.position.x,
        rotated.y + t.position.y,
        rotated.z + t.position.z,
    )
}

/// Unit primitive triangles (positions only), deterministic.
fn primitive_triangles(kind: PrimitiveKind, quality: &str) -> Vec<[Vec3; 3]> {
    match kind {
        PrimitiveKind::Plane => {
            let a = Vec3::new(-0.5, 0.0, -0.5);
            let b = Vec3::new(0.5, 0.0, -0.5);
            let c = Vec3::new(0.5, 0.0, 0.5);
            let d = Vec3::new(-0.5, 0.0, 0.5);
            vec![[a, c, b], [a, d, c]]
        }
        PrimitiveKind::Cube => {
            let faces: [[Vec3; 4]; 6] = [
                // +z, -z, +x, -x, +y, -y (outward winding)
                [
                    Vec3::new(-0.5, -0.5, 0.5),
                    Vec3::new(0.5, -0.5, 0.5),
                    Vec3::new(0.5, 0.5, 0.5),
                    Vec3::new(-0.5, 0.5, 0.5),
                ],
                [
                    Vec3::new(0.5, -0.5, -0.5),
                    Vec3::new(-0.5, -0.5, -0.5),
                    Vec3::new(-0.5, 0.5, -0.5),
                    Vec3::new(0.5, 0.5, -0.5),
                ],
                [
                    Vec3::new(0.5, -0.5, 0.5),
                    Vec3::new(0.5, -0.5, -0.5),
                    Vec3::new(0.5, 0.5, -0.5),
                    Vec3::new(0.5, 0.5, 0.5),
                ],
                [
                    Vec3::new(-0.5, -0.5, -0.5),
                    Vec3::new(-0.5, -0.5, 0.5),
                    Vec3::new(-0.5, 0.5, 0.5),
                    Vec3::new(-0.5, 0.5, -0.5),
                ],
                [
                    Vec3::new(-0.5, 0.5, 0.5),
                    Vec3::new(0.5, 0.5, 0.5),
                    Vec3::new(0.5, 0.5, -0.5),
                    Vec3::new(-0.5, 0.5, -0.5),
                ],
                [
                    Vec3::new(-0.5, -0.5, -0.5),
                    Vec3::new(0.5, -0.5, -0.5),
                    Vec3::new(0.5, -0.5, 0.5),
                    Vec3::new(-0.5, -0.5, 0.5),
                ],
            ];
            let mut out = Vec::with_capacity(12);
            for f in faces {
                out.push([f[0], f[1], f[2]]);
                out.push([f[0], f[2], f[3]]);
            }
            out
        }
        PrimitiveKind::Sphere => {
            let (rings, sectors) = match quality {
                "low" => (6usize, 10usize),
                "high" => (18usize, 28usize),
                _ => (10usize, 16usize),
            };
            let point = |ring: usize, sector: usize| -> Vec3 {
                let phi = std::f32::consts::PI * ring as f32 / rings as f32;
                let theta = 2.0 * std::f32::consts::TAU * sector as f32 / sectors as f32;
                Vec3::new(
                    0.5 * phi.sin() * theta.cos(),
                    0.5 * phi.cos(),
                    0.5 * phi.sin() * theta.sin(),
                )
            };
            let mut out = Vec::new();
            for ring in 0..rings {
                for sector in 0..sectors {
                    let a = point(ring, sector);
                    let b = point(ring, sector + 1);
                    let c = point(ring + 1, sector + 1);
                    let d = point(ring + 1, sector);
                    if ring > 0 {
                        out.push([a, d, b]);
                    }
                    if ring + 1 < rings {
                        out.push([b, d, c]);
                    }
                }
            }
            out
        }
    }
}

struct DrawList {
    vertices: Vec<f32>,
    draw_calls: u32,
}

impl DrawList {
    #[allow(clippy::too_many_arguments)]
    fn push_primitive(
        &mut self,
        kind: PrimitiveKind,
        transform: &Transform,
        color: Color,
        emissive: Color,
        light_dir: Vec3,
        ambient: f32,
        quality: &str,
    ) {
        for tri in primitive_triangles(kind, quality) {
            let world = [
                apply_transform(tri[0], transform),
                apply_transform(tri[1], transform),
                apply_transform(tri[2], transform),
            ];
            let normal = normalize(cross(sub(world[1], world[0]), sub(world[2], world[0])));
            let diffuse = dot(normal, light_dir).max(0.0);
            let shade = (ambient + diffuse).clamp(0.0, 1.6);
            let lit = Color::new(
                color.r * shade + emissive.r,
                color.g * shade + emissive.g,
                color.b * shade + emissive.b,
                color.a,
            );
            let presented = present_color(lit, 1.0);
            for v in world {
                self.vertices.extend_from_slice(&[
                    v.x,
                    v.y,
                    v.z,
                    presented[0],
                    presented[1],
                    presented[2],
                    presented[3],
                ]);
            }
        }
        self.draw_calls += 1;
    }
}

/// Column-major view matrix (right-handed, camera looks -Z).
fn view_matrix(position: Vec3, look_at: Vec3) -> [f32; 16] {
    let forward = normalize(sub(look_at, position));
    let right = normalize(cross(forward, Vec3::new(0.0, 1.0, 0.0)));
    let up = cross(right, forward);
    // Column-major storage of rows right / up / -forward.
    [
        right.x,
        up.x,
        -forward.x,
        0.0,
        right.y,
        up.y,
        -forward.y,
        0.0,
        right.z,
        up.z,
        -forward.z,
        0.0,
        -dot(right, position),
        -dot(up, position),
        dot(forward, position),
        1.0,
    ]
}

/// Column-major perspective projection (WebGPU/WebGL clip z 0..1
/// is handled host-side; we emit GL-style -1..1 and the WebGPU
/// host remaps — documented in docs/WEB.md).
fn proj_matrix(fov_degrees: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] {
    let f = 1.0 / (fov_degrees.clamp(1.0, 179.0).to_radians() * 0.5).tan();
    let near = near.max(0.001);
    let far = far.max(near + 0.001);
    let mut m = [0.0f32; 16];
    m[0] = f / aspect.max(0.01);
    m[5] = f;
    m[10] = (far + near) / (near - far);
    m[11] = -1.0;
    m[14] = 2.0 * far * near / (near - far);
    m
}

fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut table = [255u8; 256];
    for (i, c) in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .iter()
        .enumerate()
    {
        table[*c as usize] = i as u8;
    }
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for byte in input.bytes() {
        if byte == b'=' || byte.is_ascii_whitespace() {
            continue;
        }
        let value = table[byte as usize];
        if value == 255 {
            return Err(format!("invalid base64 byte {byte}"));
        }
        acc = (acc << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Ok(out)
}

impl WebRuntime {
    pub fn new() -> WebRuntime {
        WebRuntime::default()
    }

    /// JSON command dispatch — the whole JS bridge surface.
    pub fn handle(&mut self, request: &Value) -> Value {
        let cmd = request.get("cmd").and_then(Value::as_str).unwrap_or("");
        match cmd {
            "capabilities" => self.cmd_capabilities(request),
            "load_project" => self.cmd_load(request),
            "evaluate" => self.cmd_evaluate(request),
            "set_parameter" => self.cmd_set_parameter(request),
            "get_state" => self.cmd_state(),
            "hash_bytes" => self.cmd_hash(request),
            "three_convert" => self.cmd_three_convert(request),
            "run_script" => crate::script::run_script(request, self.project.clone()),
            "check_script" => crate::script::check_script(request),
            "dispose" => {
                *self = WebRuntime::default();
                json!({"ok": true})
            }
            // Phase C pack commands (read-only decisions).
            _ if crate::register_pack_commands::is_pack_command(cmd) => {
                crate::register_pack_commands::handle_pack_command(request)
                    .expect("pack command is dispatchable")
            }
            other => err(
                "unknown_command",
                format!("unknown web runtime command '{other}'"),
            ),
        }
    }

    pub fn handle_json(&mut self, text: &str) -> String {
        let response = match serde_json::from_str::<Value>(text) {
            Ok(request) => self.handle(&request),
            Err(e) => err("parse_error", format!("invalid JSON request: {e}")),
        };
        response.to_string()
    }

    fn cmd_capabilities(&self, request: &Value) -> Value {
        let webgpu = request
            .get("webgpu")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let webgl2 = request
            .get("webgl2")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let tier = if webgpu {
            "webgpu"
        } else if webgl2 {
            "webgl2"
        } else {
            "canvas2d"
        };
        json!({
            "ok": true,
            "abi": crate::ABI_VERSION,
            "tier": tier,
            "features": {
                "webgpu": webgpu,
                "webgl2": webgl2,
                "canvas2d": true,
                "workers": request.get("workers").and_then(Value::as_bool).unwrap_or(false),
                "storage": request.get("storage").and_then(Value::as_bool).unwrap_or(false),
                "deterministic_evaluation": true,
                "simulation": true,
                "captions": true,
                "character_mesh": "placement_proxy",
                "rmscript": true,
                "rmscript_evaluation": !cfg!(target_arch = "wasm32"),
                "shadows": false,
                "post_processing": false
            },
            "wasm_budget": crate::budget::WasmBudget::default(),
            "limits": {
                "max_vertices": 2_000_000,
                "max_canvas_width": 7680,
                "max_canvas_height": 4320
            }
        })
    }

    fn cmd_load(&mut self, request: &Value) -> Value {
        let project = if let Some(ron) = request.get("ron").and_then(Value::as_str) {
            match Project::from_ron(ron) {
                Ok(p) => p,
                Err(e) => return err("project_parse_error", e.to_string()),
            }
        } else if let Some(value) = request.get("json") {
            match serde_json::from_value::<Project>(value.clone()) {
                Ok(p) => match p.validate() {
                    Ok(()) => p,
                    Err(e) => return err("project_validation_error", e.to_string()),
                },
                Err(e) => return err("project_parse_error", e.to_string()),
            }
        } else {
            return err("invalid_argument", "load_project needs 'ron' or 'json'");
        };
        let starts = project.scene_starts();
        let scenes: Vec<Value> = if project.scenes.is_empty() {
            vec![json!({
                "id": "main", "name": project.name,
                "start_frame": 0, "duration_frames": project.duration_frames
            })]
        } else {
            project
                .scenes
                .iter()
                .enumerate()
                .map(|(i, scene)| {
                    json!({
                        "id": scene.id, "name": scene.name,
                        "start_frame": starts[i],
                        "duration_frames": scene.duration_frames
                    })
                })
                .collect()
        };
        let assets: Vec<Value> = project
            .assets
            .iter()
            .map(|asset| json!({"path": asset.path, "sha256": asset.sha256, "kind": asset.kind}))
            .collect();
        let hash = rm_core::sha256_hex(
            serde_json::to_string(&project)
                .unwrap_or_default()
                .as_bytes(),
        );
        let response = json!({
            "ok": true,
            "name": project.name,
            "width": project.width,
            "height": project.height,
            "fps": project.fps,
            "duration_frames": project.computed_duration_frames(),
            "format_version": project.format_version,
            "scenes": scenes,
            "assets": assets,
            "hash": hash
        });
        self.project = Some(project);
        self.frame = 0;
        response
    }

    fn parameter_bool(&self, name: &str) -> Option<bool> {
        self.parameters.get(name).and_then(Value::as_bool)
    }

    fn cmd_evaluate(&mut self, request: &Value) -> Value {
        let Some(project) = self.project.clone() else {
            return err("no_project", "load_project must be called before evaluate");
        };
        let frame = request.get("frame").and_then(Value::as_u64).unwrap_or(0);
        self.frame = frame;
        self.evaluations += 1;
        let quality = self
            .parameters
            .get("quality")
            .and_then(Value::as_str)
            .unwrap_or("standard")
            .to_string();
        let captions_enabled = self.parameter_bool("captions.enabled").unwrap_or(true);

        let location = project.locate_frame(frame);
        let scene = project.materialize_scene(location.scene_index);
        let local = location.local_frame;

        let lights = scene.effective_lights(local);
        let (light_dir, ambient) = match &lights.directional {
            Some(dir) if !dir.muted => (
                normalize(dir.direction),
                lights.ambient.intensity.clamp(0.0, 1.0),
            ),
            _ => (normalize(Vec3::new(0.5, 1.0, 0.3)), 0.35),
        };

        let mut draw = DrawList {
            vertices: Vec::new(),
            draw_calls: 0,
        };
        let mut object_count = 0u32;
        for object in &scene.objects {
            if !scene.entity_visible(object.visible, object.parent.as_deref()) {
                continue;
            }
            if self.parameter_bool(&format!("object.{}.visible", object.id)) == Some(false) {
                continue;
            }
            let mut color = object.material.base_color;
            if let Some(rgb) = self
                .parameters
                .get(&format!("object.{}.color", object.id))
                .and_then(Value::as_array)
            {
                if rgb.len() >= 3 {
                    color = Color::new(
                        rgb[0].as_f64().unwrap_or(0.0) as f32,
                        rgb[1].as_f64().unwrap_or(0.0) as f32,
                        rgb[2].as_f64().unwrap_or(0.0) as f32,
                        color.a,
                    );
                }
            }
            let transform = scene.evaluated_transform(object, local);
            draw.push_primitive(
                object.kind,
                &transform,
                color,
                object.material.emissive,
                light_dir,
                ambient,
                &quality,
            );
            object_count += 1;
        }

        // Scene-graph mesh / instanced nodes (Wave 9 world model).
        let evaluation = scene.node_evaluation(local);
        let mut node_count = 0u32;
        for node in &evaluation.nodes {
            if !node.visible || !node.render_enabled {
                continue;
            }
            match &node.kind {
                NodeKind::Mesh {
                    geometry, material, ..
                } => {
                    draw.push_primitive(
                        *geometry,
                        &node.world_transform,
                        material.base_color,
                        material.emissive,
                        light_dir,
                        ambient,
                        &quality,
                    );
                    node_count += 1;
                }
                NodeKind::InstancedMesh {
                    geometry,
                    material,
                    instances,
                } => {
                    for instance in instances {
                        let local_t = Transform {
                            position: instance.position,
                            rotation_euler_deg: instance.rotation_euler_deg,
                            scale: instance.scale,
                        };
                        let world = Transform {
                            position: apply_transform(local_t.position, &node.world_transform),
                            rotation_euler_deg: Vec3::new(
                                node.world_transform.rotation_euler_deg.x
                                    + local_t.rotation_euler_deg.x,
                                node.world_transform.rotation_euler_deg.y
                                    + local_t.rotation_euler_deg.y,
                                node.world_transform.rotation_euler_deg.z
                                    + local_t.rotation_euler_deg.z,
                            ),
                            scale: Vec3::new(
                                node.world_transform.scale.x * local_t.scale.x,
                                node.world_transform.scale.y * local_t.scale.y,
                                node.world_transform.scale.z * local_t.scale.z,
                            ),
                        };
                        let color = Color::new(
                            material.base_color.r * instance.color.r,
                            material.base_color.g * instance.color.g,
                            material.base_color.b * instance.color.b,
                            material.base_color.a * instance.color.a,
                        );
                        draw.push_primitive(
                            *geometry,
                            &world,
                            color,
                            material.emissive,
                            light_dir,
                            ambient,
                            &quality,
                        );
                    }
                    node_count += 1;
                }
                _ => {}
            }
        }

        // Characters: honest placement proxy (docs/WEB.md).
        let mut character_count = 0u32;
        for character in &scene.characters {
            if !character.visible {
                continue;
            }
            let transform = scene.world_transform(character.transform, character.parent.as_deref());
            let proxy = Transform {
                position: Vec3::new(
                    transform.position.x,
                    transform.position.y + 0.5 * transform.scale.y,
                    transform.position.z,
                ),
                rotation_euler_deg: transform.rotation_euler_deg,
                scale: Vec3::new(
                    0.4 * transform.scale.x,
                    1.0 * transform.scale.y,
                    0.4 * transform.scale.z,
                ),
            };
            draw.push_primitive(
                PrimitiveKind::Cube,
                &proxy,
                Color::new(0.9, 0.45, 0.15, 1.0),
                Color::new(0.0, 0.0, 0.0, 1.0),
                light_dir,
                ambient,
                &quality,
            );
            character_count += 1;
        }

        // Simulation primitives (particles/cloth/hair/ragdoll...).
        let mut sim_hash: Option<String> = None;
        if !scene.simulation.bodies.is_empty() || !scene.simulation.emitters.is_empty() {
            if let Ok(evaluated) = scene.simulation.evaluate(local, scene.fps.max(1)) {
                sim_hash = Some(evaluated.hash.clone());
                for primitive in &evaluated.primitives {
                    let transform = Transform {
                        position: primitive.position,
                        rotation_euler_deg: primitive.rotation_euler_deg,
                        scale: primitive.scale,
                    };
                    draw.push_primitive(
                        PrimitiveKind::Cube,
                        &transform,
                        primitive.color,
                        Color::new(
                            primitive.color.r * primitive.emissive,
                            primitive.color.g * primitive.emissive,
                            primitive.color.b * primitive.emissive,
                            1.0,
                        ),
                        light_dir,
                        ambient,
                        &quality,
                    );
                }
            }
        }

        let mut camera = scene.evaluated_camera(local);
        if let Some(fov) = self
            .parameters
            .get("camera.fov_degrees")
            .and_then(Value::as_f64)
        {
            camera.fov_degrees = (fov as f32).clamp(1.0, 179.0);
        }
        let aspect = scene.width.max(1) as f32 / scene.height.max(1) as f32;

        let subtitle = if captions_enabled {
            scene
                .subtitle_cues
                .iter()
                .find(|cue| local >= cue.start_frame && local < cue.end_frame)
                .map(|cue| json!({"text": cue.text, "language": cue.language}))
                .or_else(|| {
                    scene
                        .dialogue
                        .iter()
                        .find(|line| local >= line.start_frame && local < line.end_frame())
                        .map(|line| json!({"text": line.subtitle(), "language": line.language}))
                })
        } else {
            None
        };

        let mut overlays: Vec<Value> = Vec::new();
        for layer in &scene.layers {
            if local < layer.start_frame || local >= layer.start_frame + layer.duration_frames {
                continue;
            }
            match &layer.kind {
                LayerKind::Text {
                    text,
                    font_size_px,
                    color,
                    align,
                    ..
                } => overlays.push(json!({
                    "kind": "text", "text": text,
                    "x": layer.position.x, "y": layer.position.y,
                    // Fraction of canvas height for the JS host.
                    "size": font_size_px / scene.height.max(1) as f32,
                    "color": [color.r as f32 / 255.0, color.g as f32 / 255.0,
                              color.b as f32 / 255.0,
                              color.a as f32 / 255.0 * layer.opacity],
                    "align": format!("{align:?}").to_lowercase()
                })),
                LayerKind::Rect { color } => {
                    let size = layer.size.unwrap_or(rm_core::Vec2::new(100.0, 40.0));
                    overlays.push(json!({
                        "kind": "rect",
                        "x": layer.position.x, "y": layer.position.y,
                        "w": size.x / scene.width.max(1) as f32,
                        "h": size.y / scene.height.max(1) as f32,
                        "color": [color.r as f32 / 255.0, color.g as f32 / 255.0,
                                  color.b as f32 / 255.0,
                                  color.a as f32 / 255.0 * layer.opacity]
                    }));
                }
                _ => {}
            }
        }

        let vertex_count = draw.vertices.len() / 7;
        let view = view_matrix(camera.position, camera.look_at);
        let proj = proj_matrix(camera.fov_degrees, aspect, camera.near, camera.far);
        // Deterministic frame hash over quantized vertices plus
        // camera matrices, so parameter changes (fov, orbit
        // targets) change the hash even when geometry does not.
        let mut hash_input = String::with_capacity(draw.vertices.len() * 6 + 256);
        for value in draw.vertices.iter().chain(view.iter()).chain(proj.iter()) {
            hash_input.push_str(&format!("{:.4},", value));
        }
        let hash = rm_core::sha256_hex(hash_input.as_bytes());

        json!({
            "ok": true,
            "frame": frame,
            "scene_index": location.scene_index,
            "local_frame": local,
            "background": present_color(scene.background, 1.0),
            "view": view,
            "proj": proj,
            "vertices": draw.vertices,
            "vertex_count": vertex_count,
            "triangle_count": vertex_count / 3,
            "subtitle": subtitle,
            "overlays": overlays,
            "stats": {
                "objects": object_count,
                "nodes": node_count,
                "characters": character_count,
                "draw_calls": draw.draw_calls,
                "evaluations": self.evaluations,
                "simulation_hash": sim_hash
            },
            "hash": hash
        })
    }

    fn cmd_set_parameter(&mut self, request: &Value) -> Value {
        let Some(name) = request.get("name").and_then(Value::as_str) else {
            return err("invalid_argument", "set_parameter needs 'name'");
        };
        let value = request.get("value").cloned().unwrap_or(Value::Null);
        self.parameters.insert(name.to_string(), value);
        json!({"ok": true, "parameters": self.parameters})
    }

    fn cmd_state(&self) -> Value {
        json!({
            "ok": true,
            "loaded": self.project.is_some(),
            "name": self.project.as_ref().map(|p| p.name.clone()),
            "frame": self.frame,
            "fps": self.project.as_ref().map(|p| p.fps),
            "duration_frames": self.project.as_ref().map(|p| p.computed_duration_frames()),
            "parameters": self.parameters,
            "evaluations": self.evaluations
        })
    }

    fn cmd_hash(&self, request: &Value) -> Value {
        let Some(data) = request.get("data_base64").and_then(Value::as_str) else {
            return err("invalid_argument", "hash_bytes needs 'data_base64'");
        };
        match base64_decode(data) {
            Ok(bytes) => {
                let actual = rm_core::sha256_hex(&bytes);
                let expected = request.get("sha256").and_then(Value::as_str).unwrap_or("");
                json!({
                    "ok": true,
                    "match": !expected.is_empty() && actual.eq_ignore_ascii_case(expected),
                    "actual": actual,
                    "bytes": bytes.len()
                })
            }
            Err(e) => err("invalid_argument", e),
        }
    }

    /// Three.js scene JSON subset -> project RON (RM-1680).
    /// Supported: Scene/Object3D groups, Mesh with
    /// Box/Sphere/Plane geometry, MeshStandard/Basic material
    /// color, position/rotation/scale, PerspectiveCamera,
    /// Directional/Ambient lights. Anything else is reported
    /// in `report.skipped`, never silently faked.
    fn cmd_three_convert(&self, request: &Value) -> Value {
        let Some(scene) = request.get("scene") else {
            return err("invalid_argument", "three_convert needs 'scene'");
        };
        match convert_three_scene(scene) {
            Ok((ron, report)) => json!({"ok": true, "ron": ron, "report": report}),
            Err(e) => err("three_unsupported", e),
        }
    }
}

fn three_vec3(value: Option<&Value>, fallback: [f64; 3]) -> [f64; 3] {
    match value {
        Some(Value::Array(items)) if items.len() >= 3 => [
            items[0].as_f64().unwrap_or(fallback[0]),
            items[1].as_f64().unwrap_or(fallback[1]),
            items[2].as_f64().unwrap_or(fallback[2]),
        ],
        Some(Value::Object(map)) => [
            map.get("x").and_then(Value::as_f64).unwrap_or(fallback[0]),
            map.get("y").and_then(Value::as_f64).unwrap_or(fallback[1]),
            map.get("z").and_then(Value::as_f64).unwrap_or(fallback[2]),
        ],
        _ => fallback,
    }
}

fn convert_three_scene(scene: &Value) -> Result<(String, Value), String> {
    let mut objects: Vec<Value> = Vec::new();
    let mut converted: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut camera: Option<Value> = None;
    let mut directional: Option<Value> = None;
    let mut ambient_intensity = 0.25f64;

    #[allow(clippy::too_many_arguments)]
    fn walk(
        node: &Value,
        objects: &mut Vec<Value>,
        converted: &mut Vec<String>,
        skipped: &mut Vec<String>,
        camera: &mut Option<Value>,
        directional: &mut Option<Value>,
        ambient: &mut f64,
        counter: &mut usize,
    ) {
        let kind = node.get("type").and_then(Value::as_str).unwrap_or("");
        let name = node
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(kind)
            .to_string();
        match kind {
            "Scene" | "Object3D" | "Group" => {}
            "Mesh" => {
                let geometry = node
                    .get("geometry")
                    .and_then(|g| g.get("type"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let primitive = match geometry {
                    "BoxGeometry" | "BoxBufferGeometry" => Some("Cube"),
                    "SphereGeometry" | "SphereBufferGeometry" => Some("Sphere"),
                    "PlaneGeometry" | "PlaneBufferGeometry" => Some("Plane"),
                    _ => None,
                };
                match primitive {
                    Some(primitive) => {
                        *counter += 1;
                        let id = if name.is_empty() || name == "Mesh" {
                            format!("mesh{counter}")
                        } else {
                            name.clone()
                        };
                        let color_hex = node
                            .get("material")
                            .and_then(|m| m.get("color"))
                            .and_then(Value::as_u64)
                            .unwrap_or(0xcccccc);
                        let srgb = [
                            ((color_hex >> 16) & 0xff) as f64 / 255.0,
                            ((color_hex >> 8) & 0xff) as f64 / 255.0,
                            (color_hex & 0xff) as f64 / 255.0,
                        ];
                        // sRGB -> linear for the project model.
                        let linear: Vec<f64> = srgb
                            .iter()
                            .map(|c| {
                                if *c <= 0.04045 {
                                    c / 12.92
                                } else {
                                    ((c + 0.055) / 1.055).powf(2.4)
                                }
                            })
                            .collect();
                        let position = three_vec3(node.get("position"), [0.0, 0.0, 0.0]);
                        let rotation = three_vec3(node.get("rotation"), [0.0, 0.0, 0.0]);
                        let scale = three_vec3(node.get("scale"), [1.0, 1.0, 1.0]);
                        objects.push(json!({
                            "id": id,
                            "kind": primitive,
                            "position": position,
                            "rotation_deg": [
                                rotation[0].to_degrees(),
                                rotation[1].to_degrees(),
                                rotation[2].to_degrees()
                            ],
                            "scale": scale,
                            "color": linear
                        }));
                        converted.push(format!("Mesh {id} ({geometry})"));
                    }
                    None => skipped.push(format!("Mesh {name}: geometry {geometry} unsupported")),
                }
            }
            "PerspectiveCamera" => {
                let position = three_vec3(node.get("position"), [0.0, 2.0, 6.0]);
                *camera = Some(json!({
                    "position": position,
                    "fov": node.get("fov").and_then(Value::as_f64).unwrap_or(45.0)
                }));
                converted.push("PerspectiveCamera".into());
            }
            "DirectionalLight" => {
                let position = three_vec3(node.get("position"), [0.5, 1.0, 0.3]);
                *directional = Some(json!({
                    "direction": position,
                    "intensity": node.get("intensity").and_then(Value::as_f64).unwrap_or(1.0)
                }));
                converted.push("DirectionalLight".into());
            }
            "AmbientLight" => {
                *ambient = node
                    .get("intensity")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.25);
                converted.push("AmbientLight".into());
            }
            other => skipped.push(format!("{other} {name}: unsupported in web bridge subset")),
        }
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for child in children {
                walk(
                    child,
                    objects,
                    converted,
                    skipped,
                    camera,
                    directional,
                    ambient,
                    counter,
                );
            }
        }
    }

    let mut counter = 0usize;
    walk(
        scene,
        &mut objects,
        &mut converted,
        &mut skipped,
        &mut camera,
        &mut directional,
        &mut ambient_intensity,
        &mut counter,
    );
    if objects.is_empty() {
        return Err("no convertible Mesh objects in Three.js scene".into());
    }

    let mut ron = String::from(
        "(format_version: 4, name: \"three-migration\", width: 960, height: 540, fps: 30, duration_frames: 180, background: (r: 0.02, g: 0.02, b: 0.04, a: 1.0),\n",
    );
    if let Some(cam) = &camera {
        let p = &cam["position"];
        ron.push_str(&format!(
            "camera: (position: (x: {}, y: {}, z: {}), look_at: (x: 0.0, y: 0.5, z: 0.0), fov_degrees: {}),\n",
            p[0], p[1], p[2], cam["fov"]
        ));
    }
    ron.push_str("lights: (");
    if let Some(dir) = &directional {
        let d = &dir["direction"];
        ron.push_str(&format!(
            "directional: Some((direction: (x: {}, y: {}, z: {}), intensity: {})), ",
            d[0], d[1], d[2], dir["intensity"]
        ));
    }
    ron.push_str(&format!(
        "ambient: (intensity: {ambient_intensity})),\nobjects: [\n"
    ));
    for object in &objects {
        let p = &object["position"];
        let r = &object["rotation_deg"];
        let s = &object["scale"];
        let c = &object["color"];
        ron.push_str(&format!(
            "(id: {:?}, kind: {}, transform: (position: (x: {}, y: {}, z: {}), rotation_euler_deg: (x: {}, y: {}, z: {}), scale: (x: {}, y: {}, z: {})), material: (base_color: (r: {}, g: {}, b: {}, a: 1.0))),\n",
            object["id"].as_str().unwrap_or("mesh"),
            object["kind"].as_str().unwrap_or("Cube"),
            p[0], p[1], p[2], r[0], r[1], r[2], s[0], s[1], s[2], c[0], c[1], c[2]
        ));
    }
    ron.push_str("])\n");
    // The generated RON must parse in our own model.
    Project::from_ron(&ron).map_err(|e| format!("converted project invalid: {e}"))?;
    Ok((ron, json!({"converted": converted, "skipped": skipped})))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROJECT: &str = r#"(
        format_version: 4, name: "web-test", width: 640, height: 360, fps: 30,
        duration_frames: 90,
        background: (r: 0.01, g: 0.02, b: 0.05, a: 1.0),
        camera: (position: (x: 0.0, y: 1.6, z: 6.0), look_at: (x: 0.0, y: 0.5, z: 0.0), fov_degrees: 45.0),
        objects: [
            (id: "ground", kind: Plane,
             transform: (position: (x: 0.0, y: 0.0, z: 0.0), scale: (x: 12.0, y: 1.0, z: 12.0)),
             material: (base_color: (r: 0.1, g: 0.2, b: 0.1, a: 1.0))),
            (id: "hero", kind: Cube,
             transform: (position: (x: 0.0, y: 0.5, z: 0.0)),
             material: (base_color: (r: 0.8, g: 0.2, b: 0.1, a: 1.0))),
            (id: "orb", kind: Sphere,
             transform: (position: (x: 1.4, y: 0.9, z: 0.0), scale: (x: 0.8, y: 0.8, z: 0.8)),
             material: (base_color: (r: 0.1, g: 0.3, b: 0.9, a: 1.0))),
        ],
        tracks: [
            (target: "hero", property: RotationEulerDeg, keys: [
                (time: 0.0, value: (x: 0.0, y: 0.0, z: 0.0)),
                (time: 3.0, value: (x: 0.0, y: 360.0, z: 0.0)),
            ]),
        ],
        subtitle_cues: [
            (start_frame: 10, end_frame: 80, text: "আমি স্কুলে যাচ্ছি", language: "bn"),
        ],
    )"#;

    #[test]
    fn view_matrix_maps_look_at_to_negative_z() {
        let view = view_matrix(Vec3::new(3.4, 2.1, 5.2), Vec3::new(0.0, 0.4, 0.0));
        // Column-major transform of the look-at point.
        let p = [0.0f32, 0.4, 0.0];
        let x = view[0] * p[0] + view[4] * p[1] + view[8] * p[2] + view[12];
        let y = view[1] * p[0] + view[5] * p[1] + view[9] * p[2] + view[13];
        let z = view[2] * p[0] + view[6] * p[1] + view[10] * p[2] + view[14];
        assert!(x.abs() < 1e-4, "x={x}");
        assert!(y.abs() < 1e-4, "y={y}");
        assert!(z < -5.0, "z={z} (in front of camera)");
    }

    #[test]
    fn load_evaluate_deterministic_with_subtitle() {
        let mut runtime = WebRuntime::new();
        let loaded = runtime.handle(&json!({"cmd": "load_project", "ron": PROJECT}));
        assert_eq!(loaded["ok"], true, "{loaded}");
        assert_eq!(loaded["duration_frames"], 90);
        let first = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
        let second = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
        assert_eq!(first["ok"], true, "{first}");
        assert_eq!(first["hash"], second["hash"], "deterministic draw list");
        assert!(first["triangle_count"].as_u64().unwrap() > 100);
        assert_eq!(first["subtitle"]["text"], "আমি স্কুলে যাচ্ছি");
        let later = runtime.handle(&json!({"cmd": "evaluate", "frame": 45}));
        assert_ne!(first["hash"], later["hash"], "animation moves the cube");
    }

    #[test]
    fn parameters_change_evaluation() {
        let mut runtime = WebRuntime::new();
        runtime.handle(&json!({"cmd": "load_project", "ron": PROJECT}));
        let before = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
        runtime.handle(&json!({
            "cmd": "set_parameter", "name": "object.hero.visible", "value": false
        }));
        let after = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
        assert!(
            after["triangle_count"].as_u64().unwrap() < before["triangle_count"].as_u64().unwrap()
        );
        runtime.handle(&json!({
            "cmd": "set_parameter", "name": "captions.enabled", "value": false
        }));
        let no_captions = runtime.handle(&json!({"cmd": "evaluate", "frame": 30}));
        assert!(no_captions["subtitle"].is_null());
    }

    #[test]
    fn capabilities_and_errors_are_structured() {
        let mut runtime = WebRuntime::new();
        let caps = runtime.handle(&json!({"cmd": "capabilities", "webgpu": false, "webgl2": true}));
        assert_eq!(caps["tier"], "webgl2");
        let caps = runtime.handle(&json!({"cmd": "capabilities"}));
        assert_eq!(caps["tier"], "canvas2d");
        let no_project = runtime.handle(&json!({"cmd": "evaluate", "frame": 0}));
        assert_eq!(no_project["error"]["code"], "no_project");
        let unknown = runtime.handle(&json!({"cmd": "nope"}));
        assert_eq!(unknown["error"]["code"], "unknown_command");
        let bad = runtime.handle(&json!({"cmd": "load_project", "ron": "(format_version: 99)"}));
        assert_eq!(bad["ok"], false);
    }

    #[test]
    fn pack_commands_dispatch_through_runtime_handle() {
        let mut runtime = WebRuntime::new();
        let out = runtime.handle(&json!({
            "cmd": "pack_select_tier", "wasm": true, "webgl2_context": true, "canvas2d": true
        }));
        assert_eq!(out["ok"], true, "{out}");
        // Every catalogued pack command and every known live
        // command is recognized (never unknown_command).
        for entry in crate::register_pack_commands::PACK_COMMANDS {
            let out = runtime.handle(&json!({"cmd": entry.name}));
            assert_ne!(
                out["error"]["code"], "unknown_command",
                "{} must dispatch",
                entry.name
            );
        }
        for name in crate::pack_api::KNOWN_COMMANDS {
            let out = runtime.handle(&json!({"cmd": name}));
            assert_ne!(
                out["error"]["code"], "unknown_command",
                "{name} must dispatch"
            );
        }
        assert_eq!(
            crate::pack_api::KNOWN_COMMANDS,
            crate::register_pack_commands::RUNTIME_COMMANDS
        );
    }

    #[test]
    fn hash_bytes_verifies_manifest_entries() {
        let mut runtime = WebRuntime::new();
        // base64("rustmotion") = cnVzdG1vdGlvbg==
        let expected = rm_core::sha256_hex(b"rustmotion");
        let result = runtime.handle(&json!({
            "cmd": "hash_bytes", "data_base64": "cnVzdG1vdGlvbg==", "sha256": expected
        }));
        assert_eq!(result["match"], true, "{result}");
        let wrong = runtime.handle(&json!({
            "cmd": "hash_bytes", "data_base64": "cnVzdG1vdGlvbg==", "sha256": "00"
        }));
        assert_eq!(wrong["match"], false);
    }

    #[test]
    fn three_convert_subset_and_skips() {
        let mut runtime = WebRuntime::new();
        let result = runtime.handle(&json!({
            "cmd": "three_convert",
            "scene": {
                "type": "Scene",
                "children": [
                    {"type": "Mesh", "name": "box",
                     "geometry": {"type": "BoxGeometry"},
                     "material": {"type": "MeshStandardMaterial", "color": 16711680},
                     "position": [0, 0.5, 0], "rotation": [0, 0.5, 0], "scale": [1, 1, 1]},
                    {"type": "Mesh", "name": "torus",
                     "geometry": {"type": "TorusGeometry"}},
                    {"type": "PerspectiveCamera", "position": [0, 2, 6], "fov": 50},
                    {"type": "DirectionalLight", "position": [1, 2, 1], "intensity": 1.2}
                ]
            }
        }));
        assert_eq!(result["ok"], true, "{result}");
        assert_eq!(result["report"]["converted"].as_array().unwrap().len(), 3);
        assert_eq!(result["report"]["skipped"].as_array().unwrap().len(), 1);
        let ron = result["ron"].as_str().unwrap();
        let loaded = runtime.handle(&json!({"cmd": "load_project", "ron": ron}));
        assert_eq!(loaded["ok"], true, "{loaded}");
        let frame = runtime.handle(&json!({"cmd": "evaluate", "frame": 0}));
        assert!(frame["triangle_count"].as_u64().unwrap() >= 12);
    }
}
