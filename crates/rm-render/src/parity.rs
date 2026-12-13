//! Wave 10 — Three.js parity fixtures, migration bridge, and
//! renderer benchmarks (RM-1233..1242, RM-1249).
//!
//! The migration bridge converts a documented subset of
//! Three.js scene JSON (the shape `Object3D.toJSON()`-style
//! exports and hand-written scene descriptions share) into a
//! RustMotion project + equivalent RMScript. Anything outside
//! the subset is a typed error naming the JSON path — never a
//! silent drop.

use std::time::Instant;

use rm_core::render_graph::hex_srgb_to_linear;
use rm_core::{
    Camera, CameraProjection, Color, DirectionalLight, Fog, FogMode, HemisphereLight, InstanceData,
    Lights, LookSettings, Material, MaterialAlphaMode, NodeKind, PointLight, PrimitiveKind,
    Project, RenderProfile, SceneNode, SpotLight, ToneMapping, Transform, Vec3,
};
use serde::Serialize;
use serde_json::{json, Value};

use crate::{frame_hash, LoadedAssets, RenderError, Renderer};

/// Typed migration failure with the JSON path that caused it.
#[derive(Debug, Clone, PartialEq)]
pub struct ParityError {
    pub code: &'static str,
    pub path: String,
    pub message: String,
}

impl std::fmt::Display for ParityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}: {}", self.code, self.path, self.message)
    }
}
impl std::error::Error for ParityError {}

fn err(path: &str, message: impl Into<String>) -> ParityError {
    ParityError {
        code: "three_unsupported",
        path: path.to_string(),
        message: message.into(),
    }
}

pub struct ConvertedScene {
    pub project: Project,
    pub rmscript: String,
    pub warnings: Vec<String>,
}

fn num(value: Option<&Value>) -> Option<f32> {
    value.and_then(Value::as_f64).map(|v| v as f32)
}

fn vec3(value: Option<&Value>, default: Vec3) -> Vec3 {
    match value {
        Some(Value::Array(items)) if items.len() == 3 => Vec3::new(
            num(items.first()).unwrap_or(default.x),
            num(items.get(1)).unwrap_or(default.y),
            num(items.get(2)).unwrap_or(default.z),
        ),
        Some(Value::Object(map)) => Vec3::new(
            num(map.get("x")).unwrap_or(default.x),
            num(map.get("y")).unwrap_or(default.y),
            num(map.get("z")).unwrap_or(default.z),
        ),
        _ => default,
    }
}

/// Three.js colors: hex number (sRGB), "#rrggbb", or [r,g,b]
/// linear floats.
fn color(value: Option<&Value>, path: &str) -> Result<Color, ParityError> {
    match value {
        None => Ok(Color::default()),
        Some(Value::Number(n)) => {
            let hex = n
                .as_u64()
                .ok_or_else(|| err(path, "color number must be a hex integer"))?;
            Ok(hex_srgb_to_linear(hex as u32))
        }
        Some(Value::String(text)) => {
            let trimmed = text.trim_start_matches('#');
            let hex = u32::from_str_radix(trimmed, 16)
                .map_err(|_| err(path, format!("color string '{text}' is not #rrggbb")))?;
            Ok(hex_srgb_to_linear(hex))
        }
        Some(Value::Array(items)) if items.len() >= 3 => Ok(Color::new(
            num(items.first()).unwrap_or(0.0),
            num(items.get(1)).unwrap_or(0.0),
            num(items.get(2)).unwrap_or(0.0),
            num(items.get(3)).unwrap_or(1.0),
        )),
        Some(other) => Err(err(path, format!("unsupported color form {other}"))),
    }
}

fn transform_of(node: &Value) -> Transform {
    let rotation_rad = vec3(node.get("rotation"), Vec3::ZERO);
    Transform {
        position: vec3(node.get("position"), Vec3::ZERO),
        // Three.js Euler radians (XYZ) -> degrees.
        rotation_euler_deg: Vec3::new(
            rotation_rad.x.to_degrees(),
            rotation_rad.y.to_degrees(),
            rotation_rad.z.to_degrees(),
        ),
        scale: vec3(node.get("scale"), Vec3::ONE),
    }
}

fn material_of(
    node: &Value,
    path: &str,
    warnings: &mut Vec<String>,
) -> Result<Material, ParityError> {
    let Some(material) = node.get("material") else {
        return Ok(Material::default());
    };
    let kind = material
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("MeshStandardMaterial");
    match kind {
        "MeshStandardMaterial" | "MeshPhysicalMaterial" | "MeshPhongMaterial"
        | "MeshLambertMaterial" | "MeshBasicMaterial" => {}
        other => {
            return Err(err(
                &format!("{path}.material.type"),
                format!("material type '{other}' is outside the migration subset (MeshStandardMaterial, MeshPhysicalMaterial, MeshPhongMaterial, MeshLambertMaterial, MeshBasicMaterial)"),
            ))
        }
    }
    if material.get("map").is_some() {
        warnings.push(format!(
            "{path}.material.map: texture maps are not converted (base color only); re-attach the texture as a character/material asset"
        ));
    }
    let mut base = color(material.get("color"), &format!("{path}.material.color"))?;
    let opacity = num(material.get("opacity")).unwrap_or(1.0);
    base.a = opacity.clamp(0.0, 1.0);
    let transparent = material
        .get("transparent")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let alpha_test = num(material.get("alphaTest")).unwrap_or(0.0);
    let (alpha_mode, alpha_cutoff) = if transparent || opacity < 1.0 {
        (MaterialAlphaMode::Blend, 0.5)
    } else if alpha_test > 0.0 {
        (MaterialAlphaMode::Mask, alpha_test)
    } else {
        (MaterialAlphaMode::Opaque, 0.5)
    };
    // Missing emissive is black; color(None) defaults grey.
    let emissive = match material.get("emissive") {
        Some(_) => color(
            material.get("emissive"),
            &format!("{path}.material.emissive"),
        )?,
        None => Color::new(0.0, 0.0, 0.0, 1.0),
    };
    let emissive_intensity = num(material.get("emissiveIntensity")).unwrap_or(1.0);
    Ok(Material {
        base_color: base,
        metallic: num(material.get("metalness"))
            .unwrap_or(0.0)
            .clamp(0.0, 1.0),
        roughness: num(material.get("roughness"))
            .unwrap_or(0.85)
            .clamp(0.0, 1.0),
        emissive: Color::new(
            emissive.r * emissive_intensity,
            emissive.g * emissive_intensity,
            emissive.b * emissive_intensity,
            1.0,
        ),
        alpha_mode,
        alpha_cutoff,
        double_sided: material.get("side").and_then(Value::as_u64) == Some(2),
        cast_shadow: node
            .get("castShadow")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        receive_shadow: node
            .get("receiveShadow")
            .and_then(Value::as_bool)
            .unwrap_or(true),
        premultiplied: material
            .get("premultipliedAlpha")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        ..Material::default()
    })
}

fn geometry_of(node: &Value, path: &str) -> Result<(PrimitiveKind, Vec3), ParityError> {
    let Some(geometry) = node.get("geometry") else {
        return Ok((PrimitiveKind::Cube, Vec3::ONE));
    };
    let kind = geometry
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("BoxGeometry");
    match kind {
        "BoxGeometry" | "BoxBufferGeometry" => Ok((
            PrimitiveKind::Cube,
            Vec3::new(
                num(geometry.get("width")).unwrap_or(1.0),
                num(geometry.get("height")).unwrap_or(1.0),
                num(geometry.get("depth")).unwrap_or(1.0),
            ),
        )),
        "SphereGeometry" | "SphereBufferGeometry" => {
            let diameter = num(geometry.get("radius")).unwrap_or(0.5) * 2.0;
            Ok((PrimitiveKind::Sphere, Vec3::new(diameter, diameter, diameter)))
        }
        "PlaneGeometry" | "PlaneBufferGeometry" => Ok((
            PrimitiveKind::Plane,
            Vec3::new(
                num(geometry.get("width")).unwrap_or(1.0),
                1.0,
                num(geometry.get("height")).unwrap_or(1.0),
            ),
        )),
        other => Err(err(
            &format!("{path}.geometry.type"),
            format!("geometry type '{other}' is outside the migration subset (BoxGeometry, SphereGeometry, PlaneGeometry)"),
        )),
    }
}

struct Converter {
    nodes: Vec<SceneNode>,
    lights: Lights,
    camera: Option<Camera>,
    warnings: Vec<String>,
    counter: usize,
}

impl Converter {
    fn unique_name(&mut self, node: &Value, fallback: &str) -> String {
        self.counter += 1;
        let base = node
            .get("name")
            .and_then(Value::as_str)
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(fallback)
            .to_string();
        if self.nodes.iter().any(|n| n.name == base) {
            format!("{base}-{}", self.counter)
        } else {
            base
        }
    }

    fn convert_node(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
    ) -> Result<(), ParityError> {
        let kind = node
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("Object3D");
        let transform = transform_of(node);
        match kind {
            "Scene" | "Object3D" | "Group" => {
                let name = self.unique_name(node, "group");
                let mut scene_node = SceneNode::new(&name, NodeKind::Group);
                scene_node.parent = parent;
                scene_node.transform = transform;
                scene_node.visible = node.get("visible").and_then(Value::as_bool).unwrap_or(true);
                self.nodes.push(scene_node);
                self.convert_children(node, path, Some(name))
            }
            "Mesh" => {
                let name = self.unique_name(node, "mesh");
                let (geometry, size) = geometry_of(node, path)?;
                let material = material_of(node, path, &mut self.warnings)?;
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::Mesh {
                        geometry,
                        material,
                        skin: None,
                        morph_weights: Vec::new(),
                        lod: Vec::new(),
                    },
                );
                scene_node.parent = parent;
                scene_node.transform = Transform {
                    scale: Vec3::new(
                        transform.scale.x * size.x,
                        transform.scale.y * size.y,
                        transform.scale.z * size.z,
                    ),
                    ..transform
                };
                scene_node.visible = node.get("visible").and_then(Value::as_bool).unwrap_or(true);
                self.nodes.push(scene_node);
                self.convert_children(node, path, Some(name))
            }
            "InstancedMesh" => {
                let name = self.unique_name(node, "instanced");
                let (geometry, size) = geometry_of(node, path)?;
                let material = material_of(node, path, &mut self.warnings)?;
                let mut instances = Vec::new();
                if let Some(list) = node.get("instances").and_then(Value::as_array) {
                    for (i, instance) in list.iter().enumerate() {
                        let t = transform_of(instance);
                        instances.push(InstanceData {
                            position: t.position,
                            rotation_euler_deg: t.rotation_euler_deg,
                            scale: Vec3::new(
                                t.scale.x * size.x,
                                t.scale.y * size.y,
                                t.scale.z * size.z,
                            ),
                            color: color(
                                instance.get("color"),
                                &format!("{path}.instances[{i}].color"),
                            )?,
                        });
                    }
                } else if let Some(count) = node.get("count").and_then(Value::as_u64) {
                    self.warnings.push(format!(
                        "{path}: InstancedMesh count {count} without instance matrices; converted with identity instances"
                    ));
                    instances = vec![InstanceData::default(); count as usize];
                }
                let mut scene_node = SceneNode::new(
                    &name,
                    NodeKind::InstancedMesh {
                        geometry,
                        material,
                        instances,
                    },
                );
                scene_node.parent = parent;
                scene_node.transform = transform;
                self.nodes.push(scene_node);
                self.convert_children(node, path, Some(name))
            }
            "DirectionalLight" => {
                let direction = vec3(node.get("position"), Vec3::new(0.5, 1.0, 0.3));
                self.lights.directional = Some(DirectionalLight {
                    direction,
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    cast_shadow: node
                        .get("castShadow")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                    shadow_bias: 0.0005,
                    shadow_extent: 8.0,
                    ..Default::default()
                });
                Ok(())
            }
            "PointLight" => {
                let id = self.unique_name(node, "point-light");
                self.lights.point.push(PointLight {
                    uid: String::new(),
                    id,
                    position: transform.position,
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    range: num(node.get("distance")).unwrap_or(0.0),
                    ..Default::default()
                });
                Ok(())
            }
            "SpotLight" => {
                let target = vec3(node.get("target"), Vec3::ZERO);
                let direction = target - transform.position;
                let id = self.unique_name(node, "spot-light");
                self.lights.spot.push(SpotLight {
                    uid: String::new(),
                    id,
                    position: transform.position,
                    direction,
                    color: color(node.get("color"), &format!("{path}.color"))?,
                    intensity: num(node.get("intensity")).unwrap_or(1.0),
                    range: num(node.get("distance")).unwrap_or(0.0),
                    inner_cone_degrees: num(node.get("angle"))
                        .map(|a| (a.to_degrees() * 0.7).clamp(0.0, 90.0))
                        .unwrap_or(20.0),
                    outer_cone_degrees: num(node.get("angle"))
                        .map(|a| a.to_degrees().clamp(0.0, 90.0))
                        .unwrap_or(35.0),
                    ..Default::default()
                });
                Ok(())
            }
            "AmbientLight" => {
                self.lights.ambient.color = color(node.get("color"), &format!("{path}.color"))?;
                self.lights.ambient.intensity = num(node.get("intensity")).unwrap_or(0.25);
                Ok(())
            }
            "HemisphereLight" => {
                self.lights.hemisphere = Some(HemisphereLight {
                    sky_color: color(node.get("color"), &format!("{path}.color"))?,
                    ground_color: color(
                        node.get("groundColor"),
                        &format!("{path}.groundColor"),
                    )?,
                    intensity: num(node.get("intensity")).unwrap_or(0.5),
                    ..Default::default()
                });
                Ok(())
            }
            "PerspectiveCamera" => {
                self.camera = Some(Camera {
                    position: transform.position,
                    look_at: vec3(node.get("lookAt"), Vec3::ZERO),
                    fov_degrees: num(node.get("fov")).unwrap_or(45.0),
                    near: num(node.get("near")).unwrap_or(0.1),
                    far: num(node.get("far")).unwrap_or(100.0),
                    projection: CameraProjection::Perspective,
                    ortho_half_height: 3.0,
                });
                Ok(())
            }
            "OrthographicCamera" => {
                let top = num(node.get("top")).unwrap_or(3.0);
                self.camera = Some(Camera {
                    position: transform.position,
                    look_at: vec3(node.get("lookAt"), Vec3::ZERO),
                    fov_degrees: 45.0,
                    near: num(node.get("near")).unwrap_or(0.1),
                    far: num(node.get("far")).unwrap_or(100.0),
                    projection: CameraProjection::Orthographic,
                    ortho_half_height: top.abs().max(0.001),
                });
                Ok(())
            }
            other => Err(err(
                &format!("{path}.type"),
                format!("node type '{other}' is outside the migration subset (Scene, Group, Object3D, Mesh, InstancedMesh, DirectionalLight, PointLight, SpotLight, AmbientLight, HemisphereLight, PerspectiveCamera, OrthographicCamera)"),
            )),
        }
    }

    fn convert_children(
        &mut self,
        node: &Value,
        path: &str,
        parent: Option<String>,
    ) -> Result<(), ParityError> {
        if let Some(children) = node.get("children").and_then(Value::as_array) {
            for (i, child) in children.iter().enumerate() {
                self.convert_node(child, &format!("{path}.children[{i}]"), parent.clone())?;
            }
        }
        Ok(())
    }
}

/// Convert a Three.js scene description (documented subset)
/// into a RustMotion project plus equivalent RMScript.
pub fn convert_three_scene(input: &Value) -> Result<ConvertedScene, ParityError> {
    let root = input.get("scene").unwrap_or(input);
    let mut converter = Converter {
        nodes: Vec::new(),
        lights: Lights::default(),
        camera: None,
        warnings: Vec::new(),
        counter: 0,
    };
    converter.convert_node(root, "$", None)?;
    // Top-level camera/lights siblings some exporters emit.
    if let Some(camera) = input.get("camera") {
        converter.convert_node(camera, "$.camera", None)?;
    }

    let mut project = Project::from_ron(
        "(format_version: 4, name: \"three-import\", width: 640, height: 360, fps: 30, duration_frames: 90)",
    )
    .map_err(|e| err("$", e.to_string()))?;
    project.name = root
        .get("name")
        .and_then(Value::as_str)
        .filter(|n| !n.trim().is_empty())
        .unwrap_or("three-import")
        .to_string();
    if let Some(background) = root.get("background") {
        project.background = color(Some(background), "$.background")?;
    }
    if let Some(fog) = root.get("fog") {
        let fog_color = color(fog.get("color"), "$.fog.color")?;
        project.look.fog = Some(Fog {
            mode: if fog.get("type").and_then(Value::as_str) == Some("FogExp2") {
                FogMode::Exponential
            } else {
                FogMode::Linear
            },
            color: fog_color,
            near: num(fog.get("near")).unwrap_or(8.0),
            far: num(fog.get("far")).unwrap_or(40.0),
            density: num(fog.get("density")).unwrap_or(0.03),
        });
    }
    project.nodes = converter.nodes;
    project.lights = converter.lights;
    if let Some(camera) = converter.camera {
        project.camera = camera;
    }
    project.look.pbr_enabled = true;
    project.look.tone_mapping = ToneMapping::Aces;
    project
        .validate()
        .map_err(|e| err("$", format!("converted project does not validate: {e}")))?;

    let rmscript = project_to_rmscript(&project);
    Ok(ConvertedScene {
        project,
        rmscript,
        warnings: converter.warnings,
    })
}

/// Emit RMScript that rebuilds the converted scene's nodes
/// (the migration bridge's script form, RM-1234).
pub fn project_to_rmscript(project: &Project) -> String {
    let mut out = String::new();
    out.push_str("// Generated by the Three.js migration bridge (Wave 10).\n");
    out.push_str(&format!(
        "set_project({{ name: {:?}, width: {}, height: {}, fps: {}, duration_frames: {} }});\n",
        project.name, project.width, project.height, project.fps, project.duration_frames
    ));
    out.push_str(&format!(
        "set_camera({{ position: vec3({}, {}, {}), look_at: vec3({}, {}, {}), fov: {} }});\n",
        project.camera.position.x,
        project.camera.position.y,
        project.camera.position.z,
        project.camera.look_at.x,
        project.camera.look_at.y,
        project.camera.look_at.z,
        project.camera.fov_degrees
    ));
    out.push_str("set_look({ pbr: true, tone_mapping: \"aces\" });\n");
    for node in &project.nodes {
        let (kind, geometry, color) = match &node.kind {
            NodeKind::Group => ("group", "cube", None),
            NodeKind::Mesh {
                geometry, material, ..
            } => (
                "mesh",
                match geometry {
                    PrimitiveKind::Cube => "cube",
                    PrimitiveKind::Plane => "plane",
                    PrimitiveKind::Sphere => "sphere",
                },
                Some(material.base_color),
            ),
            NodeKind::InstancedMesh {
                geometry, material, ..
            } => (
                "instanced_mesh",
                match geometry {
                    PrimitiveKind::Cube => "cube",
                    PrimitiveKind::Plane => "plane",
                    PrimitiveKind::Sphere => "sphere",
                },
                Some(material.base_color),
            ),
            _ => continue,
        };
        out.push_str(&format!(
            "add_node({{ name: {:?}, kind: {:?}, geometry: {:?}, position: vec3({}, {}, {}), rotation: vec3({}, {}, {}), scale: vec3({}, {}, {})",
            node.name,
            kind,
            geometry,
            node.transform.position.x,
            node.transform.position.y,
            node.transform.position.z,
            node.transform.rotation_euler_deg.x,
            node.transform.rotation_euler_deg.y,
            node.transform.rotation_euler_deg.z,
            node.transform.scale.x,
            node.transform.scale.y,
            node.transform.scale.z
        ));
        if let Some(parent) = &node.parent {
            out.push_str(&format!(", parent: {parent:?}"));
        }
        if let Some(color) = color {
            out.push_str(&format!(
                ", color: [{}, {}, {}, {}]",
                color.r, color.g, color.b, color.a
            ));
        }
        if let NodeKind::InstancedMesh { instances, .. } = &node.kind {
            out.push_str(", instances: [");
            for instance in instances {
                out.push_str(&format!(
                    "{{ position: vec3({}, {}, {}), scale: vec3({}, {}, {}), color: [{}, {}, {}, {}] }}, ",
                    instance.position.x,
                    instance.position.y,
                    instance.position.z,
                    instance.scale.x,
                    instance.scale.y,
                    instance.scale.z,
                    instance.color.r,
                    instance.color.g,
                    instance.color.b,
                    instance.color.a
                ));
            }
            out.push(']');
        }
        out.push_str(" });\n");
    }
    out
}

// ---------------------------------------------------------------------
// Parity fixtures (RM-1233, RM-1235..1240)
// ---------------------------------------------------------------------

fn fixture_project(name: &str, ron_body: &str) -> (String, Project) {
    let text = format!(
        "(format_version: 4, name: {name:?}, width: 640, height: 360, fps: 30, duration_frames: 60, {ron_body})"
    );
    let project = Project::from_ron(&text)
        .unwrap_or_else(|e| panic!("parity fixture {name} does not parse: {e}"));
    (name.to_string(), project)
}

/// Rendered parity fixtures mapping Three.js concepts to
/// RustMotion equivalents. Each renders in CI with frame stats
/// and hash; intentional differences are documented in
/// docs/RENDERING.md (clip-space z, light units, sorting).
pub fn parity_fixtures() -> Vec<(String, Project)> {
    vec![
        fixture_project(
            "scene-mesh-materials",
            "background: (r: 0.02, g: 0.03, b: 0.05, a: 1.0), \
             camera: (position: (x: 3.2, y: 2.0, z: 4.5), look_at: (x: 0.0, y: 0.4, z: 0.0)), \
             lights: (directional: Some((direction: (x: 0.5, y: 1.0, z: 0.4), intensity: 2.2, cast_shadow: true)), ambient: (intensity: 0.35)), \
             look: (pbr_enabled: true, tone_mapping: Aces, shadow_cascades: 2), \
             nodes: [ \
               (name: \"ground\", kind: Mesh(geometry: Plane, material: (base_color: (r: 0.08, g: 0.10, b: 0.12, a: 1.0), roughness: 0.9)), transform: (position: (x: 0.0, y: -0.6, z: 0.0), scale: (x: 12.0, y: 1.0, z: 12.0))), \
               (name: \"gold\", kind: Mesh(geometry: Sphere, material: (base_color: (r: 0.83, g: 0.55, b: 0.12, a: 1.0), metallic: 1.0, roughness: 0.25)), transform: (position: (x: -1.1, y: 0.2, z: 0.0), scale: (x: 1.4, y: 1.4, z: 1.4))), \
               (name: \"matte\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.15, g: 0.35, b: 0.75, a: 1.0), roughness: 0.85)), transform: (position: (x: 0.9, y: 0.1, z: -0.3), rotation_euler_deg: (x: 0.0, y: 30.0, z: 0.0), scale: (x: 1.2, y: 1.2, z: 1.2))), \
               (name: \"glass\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.4, g: 0.8, b: 0.9, a: 0.35), alpha_mode: Blend, roughness: 0.1)), transform: (position: (x: 0.1, y: 0.9, z: 0.9), scale: (x: 0.9, y: 0.9, z: 0.9))) \
             ]",
        ),
        fixture_project(
            "camera-orthographic",
            "background: (r: 0.05, g: 0.05, b: 0.08, a: 1.0), \
             camera: (position: (x: 4.0, y: 3.0, z: 4.0), look_at: (x: 0.0, y: 0.0, z: 0.0), projection: Orthographic, ortho_half_height: 2.2), \
             lights: (directional: Some((direction: (x: 0.4, y: 1.0, z: 0.2), intensity: 1.8)), ambient: (intensity: 0.4)), \
             look: (pbr_enabled: true), \
             nodes: [ \
               (name: \"a\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.8, g: 0.25, b: 0.2, a: 1.0))), transform: (position: (x: -1.2, y: 0.0, z: 0.0))), \
               (name: \"b\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.2, g: 0.7, b: 0.3, a: 1.0))), transform: (position: (x: 0.0, y: 0.6, z: -1.2))), \
               (name: \"c\", kind: Mesh(geometry: Sphere, material: (base_color: (r: 0.2, g: 0.35, b: 0.85, a: 1.0))), transform: (position: (x: 1.2, y: -0.2, z: 0.4), scale: (x: 1.3, y: 1.3, z: 1.3))) \
             ]",
        ),
        fixture_project(
            "lights-fog",
            "background: (r: 0.03, g: 0.05, b: 0.09, a: 1.0), \
             camera: (position: (x: 0.0, y: 1.6, z: 6.5), look_at: (x: 0.0, y: 0.4, z: -2.0)), \
             lights: (ambient: (intensity: 0.15), hemisphere: Some((sky_color: (r: 0.4, g: 0.55, b: 0.8, a: 1.0), ground_color: (r: 0.2, g: 0.12, b: 0.08, a: 1.0), intensity: 0.5)), \
               point: [(id: \"warm\", position: (x: -2.0, y: 2.0, z: 1.0), color: (r: 1.0, g: 0.6, b: 0.3, a: 1.0), intensity: 18.0)], \
               spot: [(id: \"cool\", position: (x: 2.5, y: 3.5, z: 2.0), direction: (x: -0.4, y: -1.0, z: -0.4), color: (r: 0.5, g: 0.7, b: 1.0, a: 1.0), intensity: 30.0)]), \
             look: (pbr_enabled: true, tone_mapping: Aces, fog: Some((mode: Linear, near: 6.0, far: 18.0, color: (r: 0.03, g: 0.05, b: 0.09, a: 1.0)))), \
             nodes: [ \
               (name: \"near\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.75, g: 0.75, b: 0.78, a: 1.0), roughness: 0.6)), transform: (position: (x: -1.4, y: 0.0, z: 0.0))), \
               (name: \"mid\", kind: Mesh(geometry: Sphere, material: (base_color: (r: 0.75, g: 0.75, b: 0.78, a: 1.0), roughness: 0.6)), transform: (position: (x: 0.2, y: 0.2, z: -3.5), scale: (x: 1.6, y: 1.6, z: 1.6))), \
               (name: \"far\", kind: Mesh(geometry: Cube, material: (base_color: (r: 0.75, g: 0.75, b: 0.78, a: 1.0), roughness: 0.6)), transform: (position: (x: 1.6, y: 0.4, z: -8.0), scale: (x: 2.0, y: 2.0, z: 2.0))) \
             ]",
        ),
        fixture_project(
            "instancing-lod-culling",
            "background: (r: 0.02, g: 0.04, b: 0.03, a: 1.0), \
             camera: (position: (x: 0.0, y: 2.4, z: 7.0), look_at: (x: 0.0, y: 0.2, z: -1.0)), \
             lights: (directional: Some((direction: (x: 0.5, y: 1.0, z: 0.3), intensity: 2.0, cast_shadow: true)), ambient: (intensity: 0.35)), \
             look: (pbr_enabled: true, tone_mapping: Aces, msaa_samples: 4), \
             nodes: [ \
               (name: \"ground\", kind: Mesh(geometry: Plane, material: (base_color: (r: 0.07, g: 0.09, b: 0.08, a: 1.0))), transform: (position: (x: 0.0, y: -0.7, z: 0.0), scale: (x: 16.0, y: 1.0, z: 16.0))), \
               (name: \"pillars\", kind: InstancedMesh(geometry: Cube, material: (base_color: (r: 0.9, g: 0.9, b: 0.92, a: 1.0), roughness: 0.5), instances: [ \
                 (position: (x: -2.4, y: 0.0, z: -1.0), scale: (x: 0.5, y: 1.6, z: 0.5), color: (r: 0.9, g: 0.3, b: 0.25, a: 1.0)), \
                 (position: (x: -1.2, y: 0.0, z: -1.0), scale: (x: 0.5, y: 2.2, z: 0.5), color: (r: 0.95, g: 0.65, b: 0.2, a: 1.0)), \
                 (position: (x: 0.0, y: 0.0, z: -1.0), scale: (x: 0.5, y: 2.8, z: 0.5), color: (r: 0.3, g: 0.8, b: 0.4, a: 1.0)), \
                 (position: (x: 1.2, y: 0.0, z: -1.0), scale: (x: 0.5, y: 2.2, z: 0.5), color: (r: 0.25, g: 0.5, b: 0.95, a: 1.0)), \
                 (position: (x: 2.4, y: 0.0, z: -1.0), scale: (x: 0.5, y: 1.6, z: 0.5), color: (r: 0.65, g: 0.35, b: 0.9, a: 1.0)) \
               ])), \
               (name: \"offscreen\", kind: Mesh(geometry: Cube), transform: (position: (x: 40.0, y: 0.0, z: -40.0))), \
               (name: \"lod-orb\", kind: Mesh(geometry: Sphere, material: (base_color: (r: 0.9, g: 0.75, b: 0.25, a: 1.0), metallic: 0.9, roughness: 0.3), lod: [(max_distance: 6.0, geometry: Sphere), (max_distance: 30.0, geometry: Cube)]), transform: (position: (x: 0.0, y: 1.9, z: 0.6), scale: (x: 0.9, y: 0.9, z: 0.9))) \
             ]",
        ),
    ]
}

/// Three.js-style product scene (RM-1249) as a scene description
/// in the migration subset: studio backdrop, hero product,
/// instanced accents, key/fill/rim lights. The RMScript rebuild
/// lives in examples/scripts/product-scene.rms; CI renders both
/// and compares frame hashes for closeness (not identity —
/// authored separately, same composition).
pub fn product_scene_three_json() -> Value {
    json!({
        "type": "Scene",
        "name": "product-scene",
        "background": 0x0b0e14,
        "children": [
            {"type": "PerspectiveCamera", "name": "camera", "fov": 40, "near": 0.1, "far": 100,
             "position": [3.4, 2.1, 5.2], "lookAt": [0, 0.55, 0]},
            {"type": "DirectionalLight", "name": "key", "color": 0xffffff, "intensity": 2.6,
             "position": [3, 5, 2], "castShadow": true},
            {"type": "PointLight", "name": "fill", "color": 0x88aaff, "intensity": 14,
             "position": [-3.5, 2.0, 2.5]},
            {"type": "AmbientLight", "name": "ambient", "color": 0xffffff, "intensity": 0.3},
            {"type": "Mesh", "name": "floor",
             "geometry": {"type": "PlaneGeometry", "width": 18, "height": 18},
             "material": {"type": "MeshStandardMaterial", "color": 0x1a2029, "roughness": 0.85},
             "position": [0, -0.85, 0], "receiveShadow": true},
            {"type": "Mesh", "name": "pedestal",
             "geometry": {"type": "BoxGeometry", "width": 1.7, "height": 0.5, "depth": 1.7},
             "material": {"type": "MeshStandardMaterial", "color": 0x2a3140, "roughness": 0.55, "metalness": 0.25},
             "position": [0, -0.6, 0], "castShadow": true, "receiveShadow": true},
            {"type": "Mesh", "name": "hero",
             "geometry": {"type": "SphereGeometry", "radius": 0.78},
             "material": {"type": "MeshStandardMaterial", "color": 0xd98a2b, "roughness": 0.32, "metalness": 0.8},
             "position": [0, 0.45, 0], "castShadow": true},
            {"type": "Mesh", "name": "glass-shell",
             "geometry": {"type": "SphereGeometry", "radius": 1.02},
             "material": {"type": "MeshStandardMaterial", "color": 0x9fd4ff, "roughness": 0.08,
                          "transparent": true, "opacity": 0.22},
             "position": [0, 0.45, 0]},
            {"type": "InstancedMesh", "name": "accents",
             "geometry": {"type": "BoxGeometry", "width": 0.16, "height": 0.16, "depth": 0.16},
             "material": {"type": "MeshStandardMaterial", "color": 0xffffff, "roughness": 0.4},
             "instances": [
                {"position": [-1.7, 0.9, -0.8], "color": [0.9, 0.35, 0.25, 1]},
                {"position": [-1.45, 1.45, -0.4], "color": [0.95, 0.7, 0.2, 1]},
                {"position": [1.6, 1.15, -0.7], "color": [0.3, 0.75, 0.95, 1]},
                {"position": [1.85, 0.55, -0.2], "color": [0.55, 0.4, 0.95, 1]},
                {"position": [0.9, 1.8, -1.1], "color": [0.35, 0.9, 0.55, 1]}
             ]}
        ]
    })
}

// ---------------------------------------------------------------------
// Benchmarks + deterministic hashes (RM-1241, RM-1242)
// ---------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct BenchCase {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub wall_ms: f64,
    pub ms_per_frame: f64,
    pub draw_calls: u32,
    pub instances: u32,
    pub frame_hash: String,
    pub hash_stable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BenchReport {
    pub adapter: String,
    pub backend: String,
    pub device_type: String,
    /// Honest label: CI numbers are llvmpipe software rendering.
    pub note: String,
    pub cases: Vec<BenchCase>,
    pub parallel_hash_matches_sequential: bool,
    /// Process RSS (KiB) after the suite, Linux /proc; 0 when
    /// unavailable. CI also wraps with /usr/bin/time -v.
    pub process_rss_kib: u64,
}

fn process_rss_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|text| {
            text.lines()
                .find(|line| line.starts_with("VmRSS:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<u64>().ok())
        })
        .unwrap_or(0)
}

fn bench_project(name: &str, nodes: usize, instanced: bool, advanced: bool) -> Project {
    let mut project = Project::from_ron(&format!(
        "(format_version: 4, name: {name:?}, width: 640, height: 360, fps: 30, duration_frames: 60)"
    ))
    .expect("bench project");
    project.camera = Camera {
        position: Vec3::new(0.0, 2.5, 9.0),
        look_at: Vec3::new(0.0, 0.0, -2.0),
        ..Camera::default()
    };
    project.lights.directional = Some(DirectionalLight {
        direction: Vec3::new(0.5, 1.0, 0.3),
        color: Color::new(1.0, 1.0, 1.0, 1.0),
        intensity: 2.2,
        cast_shadow: advanced,
        shadow_bias: 0.0005,
        shadow_extent: 10.0,
        ..Default::default()
    });
    project.lights.ambient.intensity = 0.35;
    if advanced {
        project.look = LookSettings {
            pbr_enabled: true,
            tone_mapping: ToneMapping::Aces,
            render_profile: RenderProfile::Standard,
            shadow_cascades: 2,
            ..LookSettings::default()
        };
        project.look.bloom.enabled = true;
    }
    let mut ground = SceneNode::new(
        "ground",
        NodeKind::Mesh {
            geometry: PrimitiveKind::Plane,
            material: Material {
                base_color: Color::new(0.08, 0.1, 0.12, 1.0),
                ..Material::default()
            },
            skin: None,
            morph_weights: Vec::new(),
            lod: Vec::new(),
        },
    );
    ground.transform = Transform {
        position: Vec3::new(0.0, -0.8, 0.0),
        rotation_euler_deg: Vec3::ZERO,
        scale: Vec3::new(24.0, 1.0, 24.0),
    };
    project.nodes.push(ground);
    if instanced {
        let instances = (0..nodes)
            .map(|i| {
                let x = (i % 25) as f32 * 0.55 - 6.6;
                let z = (i / 25) as f32 * 0.55 - 4.0;
                InstanceData {
                    position: Vec3::new(x, 0.0, z),
                    rotation_euler_deg: Vec3::new(0.0, (i * 37 % 360) as f32, 0.0),
                    scale: Vec3::new(0.4, 0.9, 0.4),
                    color: Color::new(
                        0.3 + (i % 7) as f32 * 0.1,
                        0.4,
                        0.85 - (i % 5) as f32 * 0.12,
                        1.0,
                    ),
                }
            })
            .collect();
        project.nodes.push(SceneNode::new(
            "instanced-field",
            NodeKind::InstancedMesh {
                geometry: PrimitiveKind::Cube,
                material: Material {
                    base_color: Color::new(0.9, 0.9, 0.92, 1.0),
                    roughness: 0.5,
                    ..Material::default()
                },
                instances,
            },
        ));
    } else {
        for i in 0..nodes {
            let x = (i % 10) as f32 * 1.1 - 5.0;
            let z = (i / 10) as f32 * 1.1 - 3.0;
            let mut node = SceneNode::new(
                &format!("box-{i}"),
                NodeKind::Mesh {
                    geometry: if i % 3 == 0 {
                        PrimitiveKind::Sphere
                    } else {
                        PrimitiveKind::Cube
                    },
                    material: Material {
                        base_color: Color::new(0.35, 0.55, 0.85, 1.0),
                        roughness: 0.55,
                        ..Material::default()
                    },
                    skin: None,
                    morph_weights: Vec::new(),
                    lod: Vec::new(),
                },
            );
            node.transform.position = Vec3::new(x, 0.0, z);
            project.nodes.push(node);
        }
    }
    project
}

/// Renderer benchmark suite (RM-1241): scene sizes, instancing
/// counts, shadow/post on/off; deterministic hash stability
/// across repeated and parallel renders (RM-1242).
pub fn run_bench(force_fallback: bool) -> Result<BenchReport, RenderError> {
    let renderer = Renderer::new(force_fallback)?;
    let info = renderer.adapter_info().clone();
    let cases_spec: Vec<(&str, Project)> = vec![
        ("small-10-legacy", bench_project("small", 10, false, false)),
        (
            "medium-100-advanced",
            bench_project("medium", 100, false, true),
        ),
        (
            "instanced-500-advanced",
            bench_project("instanced", 500, true, true),
        ),
        (
            "instanced-2000-advanced",
            bench_project("instanced-xl", 2000, true, true),
        ),
    ];
    let mut cases = Vec::new();
    for (name, project) in &cases_spec {
        let frames = 5u32;
        // Warm-up (pipeline creation) outside the measurement.
        let _ = renderer.render_frame(project, 0, 640, 360)?;
        let start = Instant::now();
        let mut hash = String::new();
        for frame in 0..frames {
            let rendered = renderer.render_frame(project, frame as u64, 640, 360)?;
            hash = frame_hash(&rendered);
        }
        let wall_ms = start.elapsed().as_secs_f64() * 1000.0;
        // Hash stability: same frame again must match.
        let repeat = renderer.render_frame(project, (frames - 1) as u64, 640, 360)?;
        let hash_stable = frame_hash(&repeat) == hash;
        let diagnostics = renderer.last_diagnostics();
        cases.push(BenchCase {
            name: name.to_string(),
            width: 640,
            height: 360,
            frames,
            wall_ms,
            ms_per_frame: wall_ms / frames as f64,
            draw_calls: diagnostics.total_draw_calls,
            instances: diagnostics.instances_drawn,
            frame_hash: hash,
            hash_stable,
        });
    }
    // Parallel vs sequential hash equality: two renderers on
    // threads rendering the same frame.
    let project = bench_project("parallel-check", 100, true, true);
    let sequential = renderer.render_frame(&project, 3, 640, 360)?;
    let sequential_hash = frame_hash(&sequential);
    let parallel_hash = std::thread::scope(|scope| {
        let handle = scope.spawn(|| -> Result<String, RenderError> {
            let worker = Renderer::new(force_fallback)?;
            let frame = worker.render_frame(&project, 3, 640, 360)?;
            Ok(frame_hash(&frame))
        });
        handle.join().expect("bench worker thread")
    })?;
    Ok(BenchReport {
        adapter: info.name,
        backend: info.backend,
        device_type: info.device_type.clone(),
        note: if info.device_type == "Cpu" {
            "llvmpipe software rendering (CI) — not GPU performance".into()
        } else {
            "hardware adapter".into()
        },
        cases,
        parallel_hash_matches_sequential: parallel_hash == sequential_hash,
        process_rss_kib: process_rss_kib(),
    })
}

/// Render parity fixtures + product scene, returning a report
/// value; stills are written by the caller via `rendered`.
pub fn render_parity_fixtures(
    renderer: &Renderer,
) -> Result<Vec<(String, crate::RenderedFrame, Value)>, RenderError> {
    let mut out = Vec::new();
    for (name, project) in parity_fixtures() {
        let frame = renderer.render_frame(&project, 0, 640, 360)?;
        let diagnostics = renderer.last_diagnostics();
        let report = json!({
            "fixture": name,
            "frame_hash": frame_hash(&frame),
            "draw_calls": diagnostics.total_draw_calls,
            "instances": diagnostics.instances_drawn,
            "culled": diagnostics.culled,
            "notes": diagnostics.notes,
        });
        out.push((name, frame, report));
    }
    // Product scene via migration bridge.
    let converted = convert_three_scene(&product_scene_three_json())
        .map_err(|e| RenderError::Asset(e.to_string()))?;
    let frame = renderer.render_frame(&converted.project, 0, 640, 360)?;
    let diagnostics = renderer.last_diagnostics();
    out.push((
        "product-scene-three".to_string(),
        frame.clone(),
        json!({
            "fixture": "product-scene-three",
            "frame_hash": frame_hash(&frame),
            "draw_calls": diagnostics.total_draw_calls,
            "instances": diagnostics.instances_drawn,
            "warnings": converted.warnings,
        }),
    ));
    Ok(out)
}

/// Fox skinning/animation parity fixture (RM-1236): character
/// node with a clip, rendered through the node path.
pub fn fox_parity_project(asset_path: &str) -> Project {
    let mut project = Project::from_ron(
        "(format_version: 4, name: \"fox-parity\", width: 640, height: 360, fps: 30, duration_frames: 60)",
    )
    .expect("fox project");
    project.camera = Camera {
        position: Vec3::new(2.2, 1.3, 3.2),
        look_at: Vec3::new(0.0, 0.45, 0.0),
        ..Camera::default()
    };
    project.lights.directional = Some(DirectionalLight {
        direction: Vec3::new(0.5, 1.0, 0.3),
        color: Color::new(1.0, 1.0, 1.0, 1.0),
        intensity: 2.0,
        cast_shadow: true,
        shadow_bias: 0.0005,
        shadow_extent: 6.0,
        ..Default::default()
    });
    project.lights.ambient.intensity = 0.4;
    project.look.pbr_enabled = true;
    project.look.tone_mapping = ToneMapping::Aces;
    let mut ground = SceneNode::new(
        "ground",
        NodeKind::Mesh {
            geometry: PrimitiveKind::Plane,
            material: Material {
                base_color: Color::new(0.09, 0.11, 0.1, 1.0),
                ..Material::default()
            },
            skin: None,
            morph_weights: Vec::new(),
            lod: Vec::new(),
        },
    );
    ground.transform.scale = Vec3::new(14.0, 1.0, 14.0);
    project.nodes.push(ground);
    let mut fox = SceneNode::new(
        "fox",
        NodeKind::Character {
            asset: asset_path.to_string(),
            clip: Some("Survey".to_string()),
        },
    );
    // Fox.glb is authored in centimeters.
    fox.transform.scale = Vec3::new(0.01, 0.01, 0.01);
    project.nodes.push(fox);
    project
}

pub fn render_fox_parity(
    renderer: &Renderer,
    project: &Project,
    project_dir: &std::path::Path,
) -> Result<crate::RenderedFrame, RenderError> {
    let assets = LoadedAssets::load(project, project_dir)?;
    renderer.render_frame_with_assets(project, &assets, 15, 640, 360)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_product_scene() {
        let converted = convert_three_scene(&product_scene_three_json()).expect("convert");
        assert!(converted.warnings.is_empty(), "{:?}", converted.warnings);
        let names: Vec<&str> = converted
            .project
            .nodes
            .iter()
            .map(|n| n.name.as_str())
            .collect();
        assert!(
            names.contains(&"hero") && names.contains(&"accents"),
            "{names:?}"
        );
        assert!(converted.project.lights.directional.is_some());
        assert_eq!(converted.project.lights.point.len(), 1);
        assert!(converted.rmscript.contains("instanced_mesh"));
        assert!(converted.rmscript.contains("set_look"));
    }

    #[test]
    fn rejects_outside_subset_with_path() {
        let bad = json!({"type": "Scene", "children": [
            {"type": "Mesh", "name": "x",
             "geometry": {"type": "TorusKnotGeometry"},
             "material": {"type": "MeshStandardMaterial"}}
        ]});
        let error = convert_three_scene(&bad).err().expect("must reject");
        assert_eq!(error.code, "three_unsupported");
        assert!(error.path.contains("geometry"), "{}", error.path);
        let bad_node = json!({"type": "Scene", "children": [{"type": "SkinnedMesh"}]});
        assert!(convert_three_scene(&bad_node).is_err());
    }

    #[test]
    fn fixtures_parse_and_validate() {
        for (name, project) in parity_fixtures() {
            project
                .validate()
                .unwrap_or_else(|e| panic!("fixture {name} invalid: {e}"));
        }
    }

    #[test]
    fn ortho_camera_conversion() {
        let scene = json!({"type": "Scene", "children": [
            {"type": "OrthographicCamera", "position": [4, 3, 4], "lookAt": [0, 0, 0],
             "top": 2.5, "near": 0.1, "far": 50}
        ]});
        let converted = convert_three_scene(&scene).expect("convert");
        assert_eq!(
            converted.project.camera.projection,
            CameraProjection::Orthographic
        );
        assert_eq!(converted.project.camera.ortho_half_height, 2.5);
    }
}
