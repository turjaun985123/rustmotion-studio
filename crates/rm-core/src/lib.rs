//! Versioned project/scene model for RustMotion Studio.
//!
//! A project is a human-readable RON document (`project.ron`) that an
//! AI coding agent can author directly. This crate owns the schema,
//! loading, and validation; it has no rendering or GUI dependency, so
//! the same model drives the CLI today and the editor later.
#![forbid(unsafe_code)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rm_animation::{Easing, Keyframe, LoopMode, Track};
use serde::{Deserialize, Serialize};

/// The only project format version this build reads.
pub const CURRENT_FORMAT_VERSION: u32 = 1;

/// File name expected inside a project directory.
pub const PROJECT_FILE_NAME: &str = "project.ron";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const ONE: Vec3 = Vec3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    };

    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }

    pub fn from_array(a: [f32; 3]) -> Self {
        Self::new(a[0], a[1], a[2])
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Vec3::ZERO
    }
}

/// Linear-space RGBA color. The renderer stores into an sRGB target,
/// so values here are linear; see docs/ARCHITECTURE.md.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    #[serde(default = "one")]
    pub a: f32,
}

fn one() -> f32 {
    1.0
}

impl Color {
    pub fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    fn is_valid(self) -> bool {
        [self.r, self.g, self.b, self.a]
            .iter()
            .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
    }
}

impl Default for Color {
    fn default() -> Self {
        Color::new(0.8, 0.8, 0.8, 1.0)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub position: Vec3,
    pub look_at: Vec3,
    /// Vertical field of view in degrees.
    #[serde(default = "default_fov")]
    pub fov_degrees: f32,
    #[serde(default = "default_near")]
    pub near: f32,
    #[serde(default = "default_far")]
    pub far: f32,
}

fn default_fov() -> f32 {
    45.0
}
fn default_near() -> f32 {
    0.1
}
fn default_far() -> f32 {
    100.0
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(3.0, 2.0, 5.0),
            look_at: Vec3::ZERO,
            fov_degrees: default_fov(),
            near: default_near(),
            far: default_far(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DirectionalLight {
    /// Direction *toward* the light from the scene.
    pub direction: Vec3,
    #[serde(default)]
    pub color: Color,
    #[serde(default = "one")]
    pub intensity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmbientLight {
    #[serde(default)]
    pub color: Color,
    #[serde(default = "default_ambient_intensity")]
    pub intensity: f32,
}

fn default_ambient_intensity() -> f32 {
    0.25
}

impl Default for AmbientLight {
    fn default() -> Self {
        Self {
            color: Color::default(),
            intensity: default_ambient_intensity(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Lights {
    #[serde(default)]
    pub directional: Option<DirectionalLight>,
    #[serde(default)]
    pub ambient: AmbientLight,
}

/// Primitive geometry kinds in the data model. Cube, plane, and
/// sphere all render in Phase 1; imported models arrive in Phase 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrimitiveKind {
    Cube,
    Plane,
    Sphere,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    #[serde(default)]
    pub position: Vec3,
    /// Euler angles in degrees, applied X then Y then Z.
    #[serde(default)]
    pub rotation_euler_deg: Vec3,
    #[serde(default = "default_scale")]
    pub scale: Vec3,
}

fn default_scale() -> Vec3 {
    Vec3::ONE
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation_euler_deg: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Material {
    #[serde(default)]
    pub base_color: Color,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SceneObject {
    pub id: String,
    pub kind: PrimitiveKind,
    #[serde(default)]
    pub transform: Transform,
    #[serde(default)]
    pub material: Material,
}

/// Object property an animation track drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimatedProperty {
    Position,
    RotationEulerDeg,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec3Keyframe {
    /// Time in seconds.
    pub time: f64,
    pub value: Vec3,
    #[serde(default)]
    pub easing: Easing,
}

/// A keyframed track bound to one object's property.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimationTrack {
    /// Id of the target object.
    pub target: String,
    pub property: AnimatedProperty,
    #[serde(default)]
    pub loop_mode: LoopMode,
    pub keys: Vec<Vec3Keyframe>,
}

impl AnimationTrack {
    /// Convert to the evaluator's track type.
    pub fn to_track(&self) -> Track<[f32; 3]> {
        Track::new(
            self.keys
                .iter()
                .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
                .collect(),
            self.loop_mode,
        )
    }
}

fn default_background() -> Color {
    Color::new(0.015, 0.025, 0.06, 1.0)
}

/// A complete RustMotion project (format version 1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub format_version: u32,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_frames: u64,
    #[serde(default = "default_background")]
    pub background: Color,
    #[serde(default)]
    pub camera: Camera,
    #[serde(default)]
    pub lights: Lights,
    #[serde(default)]
    pub objects: Vec<SceneObject>,
    #[serde(default)]
    pub tracks: Vec<AnimationTrack>,
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("cannot read project file {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse project file {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: ron::error::SpannedError,
    },
    #[error("invalid project: {0}")]
    Validation(String),
}

impl Project {
    /// Parse and validate a project from RON text.
    pub fn from_ron(text: &str) -> Result<Project, ProjectError> {
        let project: Project = ron::from_str(text).map_err(|source| ProjectError::Parse {
            path: PathBuf::from("<memory>"),
            source,
        })?;
        project.validate()?;
        Ok(project)
    }

    /// Load from a project directory (containing `project.ron`) or
    /// directly from a `.ron` file path.
    pub fn load(path: &Path) -> Result<(Project, PathBuf), ProjectError> {
        let file = if path.is_dir() {
            path.join(PROJECT_FILE_NAME)
        } else {
            path.to_path_buf()
        };
        let text = std::fs::read_to_string(&file).map_err(|source| ProjectError::Io {
            path: file.clone(),
            source,
        })?;
        let project: Project = ron::from_str(&text).map_err(|source| ProjectError::Parse {
            path: file.clone(),
            source,
        })?;
        project.validate()?;
        Ok((project, file))
    }

    /// Serialize to pretty RON (used by `rustmotion new`).
    pub fn to_ron(&self) -> Result<String, ProjectError> {
        ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::new())
            .map_err(|e| ProjectError::Validation(format!("cannot serialize project to RON: {e}")))
    }

    pub fn validate(&self) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));

        if self.format_version != CURRENT_FORMAT_VERSION {
            return bad(format!(
                "unsupported format_version {} (this build reads version {})",
                self.format_version, CURRENT_FORMAT_VERSION
            ));
        }
        if self.name.trim().is_empty() {
            return bad("project name must not be empty".into());
        }
        if !(16..=7680).contains(&self.width) || !(16..=4320).contains(&self.height) {
            return bad(format!(
                "resolution {}x{} out of range (width 16..=7680, height 16..=4320)",
                self.width, self.height
            ));
        }
        if !(1..=240).contains(&self.fps) {
            return bad(format!("fps {} out of range (1..=240)", self.fps));
        }
        if self.duration_frames == 0 {
            return bad("duration_frames must be at least 1".into());
        }
        if !self.background.is_valid() {
            return bad("background color components must be finite and in [0, 1]".into());
        }

        let cam = &self.camera;
        if !cam.position.is_finite() || !cam.look_at.is_finite() {
            return bad("camera position/look_at must be finite".into());
        }
        if cam.position == cam.look_at {
            return bad("camera position and look_at must differ".into());
        }
        if !(1.0..179.0).contains(&cam.fov_degrees) {
            return bad(format!(
                "camera fov_degrees {} out of range (1..179)",
                cam.fov_degrees
            ));
        }
        if cam.near <= 0.0 || cam.far <= cam.near || !cam.far.is_finite() {
            return bad(format!(
                "camera near/far invalid (near {}, far {}); need 0 < near < far",
                cam.near, cam.far
            ));
        }

        if let Some(light) = &self.lights.directional {
            let d = light.direction;
            if !d.is_finite() || (d.x == 0.0 && d.y == 0.0 && d.z == 0.0) {
                return bad("directional light direction must be finite and non-zero".into());
            }
            if !light.color.is_valid() || !light.intensity.is_finite() || light.intensity < 0.0 {
                return bad("directional light color/intensity invalid".into());
            }
        }
        let ambient = &self.lights.ambient;
        if !ambient.color.is_valid() || !ambient.intensity.is_finite() || ambient.intensity < 0.0 {
            return bad("ambient light color/intensity invalid".into());
        }

        let mut ids = HashSet::new();
        for object in &self.objects {
            if object.id.trim().is_empty() {
                return bad("object id must not be empty".into());
            }
            if !ids.insert(object.id.as_str()) {
                return bad(format!("duplicate object id '{}'", object.id));
            }
            let t = &object.transform;
            if !t.position.is_finite() || !t.rotation_euler_deg.is_finite() || !t.scale.is_finite()
            {
                return bad(format!("object '{}' transform must be finite", object.id));
            }
            if t.scale.x == 0.0 || t.scale.y == 0.0 || t.scale.z == 0.0 {
                return bad(format!(
                    "object '{}' scale components must be non-zero",
                    object.id
                ));
            }
            if !object.material.base_color.is_valid() {
                return bad(format!(
                    "object '{}' base_color components must be in [0, 1]",
                    object.id
                ));
            }
        }

        for track in &self.tracks {
            if !ids.contains(track.target.as_str()) {
                return bad(format!(
                    "animation track targets unknown object '{}'",
                    track.target
                ));
            }
            for key in &track.keys {
                if !key.value.is_finite() {
                    return bad(format!(
                        "animation track for '{}' has a non-finite key value",
                        track.target
                    ));
                }
            }
            track.to_track().validate().map_err(|e| {
                ProjectError::Validation(format!(
                    "animation track for '{}' ({:?}): {e}",
                    track.target, track.property
                ))
            })?;
        }

        Ok(())
    }

    /// Object transform at an exact frame, with animation tracks applied.
    pub fn evaluated_transform(&self, object: &SceneObject, frame: u64) -> Transform {
        let mut transform = object.transform;
        for track in self.tracks.iter().filter(|t| t.target == object.id) {
            let value = Vec3::from_array(track.to_track().sample_frame(frame, self.fps));
            match track.property {
                AnimatedProperty::Position => transform.position = value,
                AnimatedProperty::RotationEulerDeg => transform.rotation_euler_deg = value,
                AnimatedProperty::Scale => transform.scale = value,
            }
        }
        transform
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL: &str = r#"(
        format_version: 1,
        name: "test",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 60,
        objects: [
            (id: "cube", kind: Cube),
        ],
        tracks: [
            (
                target: "cube",
                property: RotationEulerDeg,
                keys: [
                    (time: 0.0, value: (x: 0.0, y: 0.0, z: 0.0)),
                    (time: 2.0, value: (x: 0.0, y: 360.0, z: 0.0)),
                ],
            ),
        ],
    )"#;

    #[test]
    fn parses_and_evaluates_minimal_project() {
        let project = Project::from_ron(MINIMAL).expect("valid project");
        assert_eq!(project.objects.len(), 1);
        let mid = project.evaluated_transform(&project.objects[0], 30);
        assert_eq!(mid.rotation_euler_deg.y, 180.0);
        let start = project.evaluated_transform(&project.objects[0], 0);
        assert_eq!(start.rotation_euler_deg.y, 0.0);
    }

    #[test]
    fn ron_round_trip() {
        let project = Project::from_ron(MINIMAL).expect("valid project");
        let text = project.to_ron().expect("serialize");
        let again = Project::from_ron(&text).expect("re-parse");
        assert_eq!(project, again);
    }

    #[test]
    fn rejects_bad_version_fps_and_resolution() {
        for (from, to) in [
            ("format_version: 1", "format_version: 99"),
            ("fps: 30", "fps: 0"),
            ("width: 640", "width: 4"),
            ("duration_frames: 60", "duration_frames: 0"),
        ] {
            let text = MINIMAL.replace(from, to);
            assert!(
                Project::from_ron(&text).is_err(),
                "should reject {from} -> {to}"
            );
        }
    }

    #[test]
    fn rejects_duplicate_ids_and_unknown_track_target() {
        let dup = MINIMAL.replace(
            "objects: [\n            (id: \"cube\", kind: Cube),\n        ]",
            "objects: [(id: \"cube\", kind: Cube), (id: \"cube\", kind: Sphere)]",
        );
        assert!(Project::from_ron(&dup).is_err(), "duplicate id: {dup}");

        let unknown = MINIMAL.replace("target: \"cube\"", "target: \"ghost\"");
        assert!(Project::from_ron(&unknown).is_err());
    }
}
