//! Versioned project/scene model for RustMotion Studio.
//!
//! A project is a human-readable RON document (`project.ron`) that an
//! AI coding agent can author directly. This crate owns the schema,
//! loading, and validation; it has no rendering or GUI dependency, so
//! the same model drives the CLI today and the editor later.
#![forbid(unsafe_code)]

pub mod governance;

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rm_animation::{Easing, Keyframe, LoopMode, Track};
use serde::{Deserialize, Serialize};

/// Newest project format version this build writes/reads.
/// Version 2 adds characters, action clips, and camera tracks;
/// version 3 adds audio clips, dialogue, subtitles, overlay layers,
/// and transitions. Older projects still load and render unchanged.
pub const CURRENT_FORMAT_VERSION: u32 = 3;

/// Oldest project format version this build reads.
pub const MIN_FORMAT_VERSION: u32 = 1;

/// File name expected inside a project directory.
pub const PROJECT_FILE_NAME: &str = "project.ron";

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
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

    pub fn scale(self, factor: f32) -> Vec3 {
        Vec3::new(self.x * factor, self.y * factor, self.z * factor)
    }

    pub fn lerp(self, other: Vec3, t: f32) -> Vec3 {
        self + (other - self).scale(t)
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;

    fn add(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl std::ops::Sub for Vec3 {
    type Output = Vec3;

    fn sub(self, other: Vec3) -> Vec3 {
        Vec3::new(self.x - other.x, self.y - other.y, self.z - other.z)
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

/// One scalar keyframe (used for camera fov tracks).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScalarKeyframe {
    /// Time in seconds.
    pub time: f64,
    pub value: f32,
    #[serde(default)]
    pub easing: Easing,
}

/// An imported character (glTF/GLB asset) placed in the scene.
/// Format version 2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Character {
    pub id: String,
    /// Asset path relative to the project directory, e.g.
    /// `assets/Fox.glb`. Absolute paths and `..` traversal are
    /// rejected so projects stay portable.
    pub asset: String,
    #[serde(default)]
    pub transform: Transform,
    /// When true, animation root translation is applied as-is.
    /// When false (default), horizontal (XZ) root motion is stripped
    /// so the character animates in place at its placement; vertical
    /// bob is kept either way.
    #[serde(default)]
    pub root_motion: bool,
}

fn default_action_loop() -> LoopMode {
    LoopMode::Loop
}

/// One character action on the timeline: a named animation clip from
/// the character's asset, placed at an exact frame. Format v2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionClip {
    /// Id of the character this action drives.
    pub character: String,
    /// Animation clip name inside the character's GLB asset.
    pub clip: String,
    pub start_frame: u64,
    pub duration_frames: u64,
    /// Playback speed multiplier (1.0 = authored speed).
    #[serde(default = "one")]
    pub speed: f32,
    /// Crossfade length in frames at the start of this action,
    /// blending from the previous action's pose (or the rest pose
    /// for the first action). Overlapping the previous action is
    /// allowed only when the blend covers the overlap.
    #[serde(default)]
    pub blend_in_frames: u64,
    #[serde(default = "default_action_loop")]
    pub loop_mode: LoopMode,
}

impl ActionClip {
    /// First frame after this action ends.
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
}

/// Deterministic seeded camera shake. The offset is a pure function
/// of frame + seed (value noise), so chunked rendering matches.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraShake {
    /// Peak offset in world units.
    pub amplitude: f32,
    /// Noise cells per second.
    pub frequency_hz: f32,
    #[serde(default)]
    pub seed: u64,
}

/// How the camera moves. Presets are data, evaluated by exact frame.
/// Angles are degrees; orbit angle 0 places the camera on +Z from
/// the center, increasing angle moves it toward +X.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CameraMotion {
    /// Keyframed position / look-at / fov tracks. Empty key lists
    /// keep the project's static camera values.
    Keyframed {
        #[serde(default)]
        position_keys: Vec<Vec3Keyframe>,
        #[serde(default)]
        look_at_keys: Vec<Vec3Keyframe>,
        #[serde(default)]
        fov_keys: Vec<ScalarKeyframe>,
    },
    /// Orbit around a center (or a named target), optionally
    /// pushing in / pulling back via radius and height change.
    Orbit {
        center: Vec3,
        /// Object/character id to orbit and look at; overrides center.
        #[serde(default)]
        look_target: Option<String>,
        radius_start: f32,
        #[serde(default)]
        radius_end: Option<f32>,
        /// Camera height above the center.
        height_start: f32,
        #[serde(default)]
        height_end: Option<f32>,
        angle_start_deg: f32,
        angle_end_deg: f32,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Move from one position to another looking at a fixed point
    /// or target: push-in when `to` is closer, pull-back when
    /// farther, establishing shot when both are wide.
    Dolly {
        from: Vec3,
        to: Vec3,
        look_at: Vec3,
        #[serde(default)]
        look_target: Option<String>,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Follow a target object/character at a fixed offset.
    /// `smoothing` is responsiveness per second: 0 = rigid lock;
    /// higher = tighter. Smoothing is integrated frame-by-frame
    /// from frame 0, so any frame evaluates identically regardless
    /// of render order (cost is O(frame), documented).
    Follow {
        target: String,
        offset: Vec3,
        #[serde(default)]
        smoothing: f32,
        #[serde(default)]
        look_offset: Vec3,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
    /// Tracking shot: camera travels from `from` to `to` while
    /// looking at a moving target.
    Tracking {
        from: Vec3,
        to: Vec3,
        target: String,
        #[serde(default)]
        look_offset: Vec3,
        #[serde(default)]
        fov_degrees: Option<f32>,
    },
}

/// The camera track: one motion over a frame range, plus shake.
/// Progress is clamped outside the range, so frames before
/// `start_frame` hold the opening framing and frames after the end
/// hold the closing framing. Format v2+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraTrack {
    #[serde(default)]
    pub start_frame: u64,
    /// Defaults to the project duration.
    #[serde(default)]
    pub duration_frames: Option<u64>,
    pub motion: CameraMotion,
    #[serde(default)]
    pub shake: Option<CameraShake>,
}

/// sRGB color for 2D overlay work (subtitles, layers, transitions).
/// Unlike [`Color`] (linear, for the 3D renderer), overlay drawing
/// happens on the final sRGB frame, so values are display bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SrgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    #[serde(default = "alpha_opaque")]
    pub a: u8,
}

fn alpha_opaque() -> u8 {
    255
}

impl SrgbColor {
    pub const WHITE: SrgbColor = SrgbColor {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };
    pub const BLACK: SrgbColor = SrgbColor {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

impl Default for SrgbColor {
    fn default() -> Self {
        SrgbColor::WHITE
    }
}

/// 2D point/size in normalized frame coordinates (0..=1 across the
/// frame), so overlay layout is resolution-independent.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// One audio clip on the timeline. Format v3+.
///
/// The clip's source audio is trimmed, gained, faded, optionally
/// looped, resampled to 48 kHz stereo, and mixed deterministically
/// (see rm-audio). `duration_frames` defaults to the remaining
/// source length after trimming.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioClip {
    pub id: String,
    /// Audio file (WAV/MP3/OGG/FLAC) relative to the project dir.
    pub file: String,
    #[serde(default)]
    pub start_frame: u64,
    /// Seconds skipped at the start of the source file.
    #[serde(default)]
    pub trim_start_seconds: f64,
    #[serde(default)]
    pub duration_frames: Option<u64>,
    /// Gain in decibels (0 = unity, -6 ≈ half amplitude).
    #[serde(default)]
    pub gain_db: f32,
    #[serde(default)]
    pub fade_in_frames: u64,
    #[serde(default)]
    pub fade_out_frames: u64,
    /// Loop the (trimmed) source to fill `duration_frames`.
    #[serde(default, rename = "loop")]
    pub loop_clip: bool,
}

/// Word-level timing inside a dialogue line / subtitle cue, in
/// absolute project frames. Drives karaoke highlighting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WordTiming {
    pub text: String,
    pub start_frame: u64,
    pub end_frame: u64,
}

/// One dialogue line: who speaks, what, when, with optional audio
/// and subtitle text. Format v3+. The subtitle shown is
/// `subtitle_text` when present, else `text`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DialogueLine {
    /// Character id, when the line belongs to a scene character.
    #[serde(default)]
    pub character: Option<String>,
    pub text: String,
    #[serde(default)]
    pub subtitle_text: Option<String>,
    /// Voice audio file relative to the project dir, mixed at
    /// `start_frame`. Placeholder/generated audio must be labeled
    /// as such by the project author; the engine never fakes voice.
    #[serde(default)]
    pub audio: Option<String>,
    /// Gain for the dialogue audio in decibels.
    #[serde(default)]
    pub gain_db: f32,
    pub start_frame: u64,
    pub duration_frames: u64,
    /// BCP-47-ish language tag, e.g. "bn" or "en".
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub emotion: Option<String>,
    #[serde(default)]
    pub words: Vec<WordTiming>,
}

fn default_language() -> String {
    "en".to_string()
}

impl DialogueLine {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    pub fn subtitle(&self) -> &str {
        self.subtitle_text.as_deref().unwrap_or(&self.text)
    }
}

/// An explicit subtitle cue not tied to a dialogue line. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub start_frame: u64,
    pub end_frame: u64,
    pub text: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub words: Vec<WordTiming>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SubtitlePosition {
    #[default]
    Bottom,
    Top,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

/// Subtitle burn-in style. Font sizes/margins are pixels at the
/// project's authored resolution and scale with render height.
/// Fonts are bundled (Noto Sans + Noto Sans Bengali, OFL) so CI and
/// local renders shape Bangla identically; `font_file` may point at
/// a project-relative custom font instead. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubtitleStyle {
    #[serde(default = "default_subtitle_font_size")]
    pub font_size_px: f32,
    #[serde(default)]
    pub color: SrgbColor,
    #[serde(default)]
    pub bold: bool,
    #[serde(default = "default_outline_color")]
    pub outline_color: SrgbColor,
    /// Outline width in pixels (0 disables).
    #[serde(default = "default_outline_width")]
    pub outline_width_px: f32,
    #[serde(default = "default_shadow_color")]
    pub shadow_color: SrgbColor,
    /// Shadow offset in pixels (x, y); (0, 0) disables.
    #[serde(default = "default_shadow_offset")]
    pub shadow_offset_px: Vec2,
    /// Background box color; alpha 0 disables the box.
    #[serde(default = "default_subtitle_background")]
    pub background: SrgbColor,
    #[serde(default = "default_subtitle_padding")]
    pub padding_px: f32,
    #[serde(default)]
    pub position: SubtitlePosition,
    #[serde(default = "default_subtitle_margin")]
    pub margin_px: f32,
    #[serde(default)]
    pub align: TextAlign,
    /// Widest the text block may grow, as a frame-width fraction.
    #[serde(default = "default_max_width_fraction")]
    pub max_width_fraction: f32,
    /// Karaoke highlight color for the currently spoken word.
    #[serde(default = "default_highlight_color")]
    pub highlight_color: SrgbColor,
    /// Optional custom font file, project-relative.
    #[serde(default)]
    pub font_file: Option<String>,
}

fn default_subtitle_font_size() -> f32 {
    28.0
}
fn default_outline_color() -> SrgbColor {
    SrgbColor::BLACK
}
fn default_outline_width() -> f32 {
    2.0
}
fn default_shadow_color() -> SrgbColor {
    SrgbColor::new(0, 0, 0, 160)
}
fn default_shadow_offset() -> Vec2 {
    Vec2::new(2.0, 2.0)
}
fn default_subtitle_background() -> SrgbColor {
    SrgbColor::new(0, 0, 0, 140)
}
fn default_subtitle_padding() -> f32 {
    10.0
}
fn default_subtitle_margin() -> f32 {
    24.0
}
fn default_max_width_fraction() -> f32 {
    0.92
}
fn default_highlight_color() -> SrgbColor {
    SrgbColor::new(255, 210, 64, 255)
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self {
            font_size_px: default_subtitle_font_size(),
            color: SrgbColor::WHITE,
            bold: false,
            outline_color: default_outline_color(),
            outline_width_px: default_outline_width(),
            shadow_color: default_shadow_color(),
            shadow_offset_px: default_shadow_offset(),
            background: default_subtitle_background(),
            padding_px: default_subtitle_padding(),
            position: SubtitlePosition::Bottom,
            margin_px: default_subtitle_margin(),
            align: TextAlign::Center,
            max_width_fraction: default_max_width_fraction(),
            highlight_color: default_highlight_color(),
            font_file: None,
        }
    }
}

/// What an overlay layer draws. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayerKind {
    /// Text block (title, caption). Shaped with the bundled fonts;
    /// Bangla text selects the Bengali face automatically.
    Text {
        text: String,
        #[serde(default = "default_title_font_size")]
        font_size_px: f32,
        #[serde(default)]
        color: SrgbColor,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        align: TextAlign,
    },
    /// Filled rectangle (accent bars, panels). Uses layer size.
    Rect {
        #[serde(default)]
        color: SrgbColor,
    },
    /// PNG/JPEG image layer. Uses layer size (aspect not preserved
    /// unless the author sizes it so).
    Image { asset: String },
    /// Lower-third: accent bar + title + optional subtitle on a
    /// translucent panel. Uses layer size for the panel.
    LowerThird {
        title: String,
        #[serde(default)]
        subtitle: Option<String>,
        #[serde(default = "default_highlight_color")]
        accent: SrgbColor,
        #[serde(default = "default_subtitle_background")]
        background: SrgbColor,
        #[serde(default)]
        text_color: SrgbColor,
        #[serde(default = "default_lower_third_font_size")]
        font_size_px: f32,
    },
}

fn default_title_font_size() -> f32 {
    44.0
}
fn default_lower_third_font_size() -> f32 {
    26.0
}

/// One 2D overlay layer over the rendered 3D frame. Position/size
/// are normalized frame coordinates; `offset_keys` animate an
/// additional normalized offset (x, y in the Vec3 key, z ignored)
/// and `scale_keys` a size multiplier, both reusing rm-animation
/// tracks sampled by exact frame. Format v3+.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub id: String,
    #[serde(default)]
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default)]
    pub position: Vec2,
    #[serde(default)]
    pub size: Option<Vec2>,
    #[serde(default = "one")]
    pub opacity: f32,
    #[serde(default)]
    pub fade_in_frames: u64,
    #[serde(default)]
    pub fade_out_frames: u64,
    #[serde(default)]
    pub offset_keys: Vec<Vec3Keyframe>,
    #[serde(default)]
    pub scale_keys: Vec<ScalarKeyframe>,
    pub kind: LayerKind,
}

impl Layer {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    pub fn is_active(&self, frame: u64) -> bool {
        frame >= self.start_frame && frame < self.end_frame()
    }
    /// Opacity at a frame including fades (0 outside the layer).
    pub fn opacity_at(&self, frame: u64) -> f32 {
        if !self.is_active(frame) {
            return 0.0;
        }
        let mut factor = 1.0f32;
        if self.fade_in_frames > 0 && frame < self.start_frame + self.fade_in_frames {
            factor *= (frame - self.start_frame) as f32 / self.fade_in_frames as f32;
        }
        if self.fade_out_frames > 0 && frame >= self.end_frame() - self.fade_out_frames {
            factor *= (self.end_frame() - frame) as f32 / self.fade_out_frames as f32;
        }
        (self.opacity * factor).clamp(0.0, 1.0)
    }
    /// Animated normalized offset at a frame.
    pub fn offset_at(&self, frame: u64, fps: u32) -> Vec2 {
        if self.offset_keys.is_empty() {
            return Vec2::default();
        }
        let value = Vec3::from_array(vec3_track(&self.offset_keys).sample_frame(frame, fps));
        Vec2::new(value.x, value.y)
    }
    /// Animated size multiplier at a frame.
    pub fn scale_at(&self, frame: u64, fps: u32) -> f32 {
        if self.scale_keys.is_empty() {
            return 1.0;
        }
        let track = Track::new(
            self.scale_keys
                .iter()
                .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                .collect(),
            LoopMode::Once,
        );
        track.sample_frame(frame, fps)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SlideDirection {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

/// Scene-boundary transition effects, applied over the composited
/// frame. `*In` effects reveal the scene from `color`; `*Out`
/// effects cover it. Multi-scene projects are a later phase; these
/// operate at a single scene's boundaries today. Format v3+.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransitionKind {
    FadeIn,
    FadeOut,
    DissolveIn,
    DissolveOut,
    SlideIn,
    SlideOut,
    WipeIn,
    WipeOut,
    ZoomIn,
    ZoomOut,
}

impl TransitionKind {
    pub fn is_in(self) -> bool {
        matches!(
            self,
            TransitionKind::FadeIn
                | TransitionKind::DissolveIn
                | TransitionKind::SlideIn
                | TransitionKind::WipeIn
                | TransitionKind::ZoomIn
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    pub kind: TransitionKind,
    pub start_frame: u64,
    pub duration_frames: u64,
    #[serde(default = "default_outline_color")]
    pub color: SrgbColor,
    /// Edge for slide/wipe effects.
    #[serde(default)]
    pub direction: SlideDirection,
}

impl Transition {
    pub fn end_frame(&self) -> u64 {
        self.start_frame + self.duration_frames
    }
    /// Reveal progress in [0, 1]: 0 = fully covered by `color`,
    /// 1 = scene fully visible. Before an `*In` transition the
    /// scene is covered; after an `*Out` transition it stays
    /// covered. Pure function of frame.
    pub fn reveal_at(&self, frame: u64) -> f32 {
        let raw = if frame <= self.start_frame {
            0.0
        } else if frame >= self.end_frame() {
            1.0
        } else {
            (frame - self.start_frame) as f32 / self.duration_frames.max(1) as f32
        };
        let eased = Easing::Smoothstep.apply(raw);
        if self.kind.is_in() {
            eased
        } else {
            1.0 - eased
        }
    }
}

fn default_background() -> Color {
    Color::new(0.015, 0.025, 0.06, 1.0)
}

/// A complete RustMotion project (format versions 1 to 3).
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
    /// Imported characters (format v2+; empty in v1 projects).
    #[serde(default)]
    pub characters: Vec<Character>,
    /// Character action timeline (format v2+).
    #[serde(default)]
    pub actions: Vec<ActionClip>,
    /// Camera motion track (format v2+; None = static camera).
    #[serde(default)]
    pub camera_track: Option<CameraTrack>,
    /// Audio timeline clips (format v3+).
    #[serde(default)]
    pub audio_clips: Vec<AudioClip>,
    /// Dialogue lines with optional voice audio + subtitles (v3+).
    #[serde(default)]
    pub dialogue: Vec<DialogueLine>,
    /// Explicit subtitle cues (format v3+).
    #[serde(default)]
    pub subtitle_cues: Vec<SubtitleCue>,
    /// Subtitle burn-in style (format v3+; None = default style
    /// when cues exist).
    #[serde(default)]
    pub subtitle_style: Option<SubtitleStyle>,
    /// 2D overlay layers, drawn in list order (format v3+).
    #[serde(default)]
    pub layers: Vec<Layer>,
    /// Scene-boundary transitions (format v3+).
    #[serde(default)]
    pub transitions: Vec<Transition>,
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
        source: Box<ron::error::SpannedError>,
    },
    #[error("invalid project: {0}")]
    Validation(String),
}

impl Project {
    /// Parse and validate a project from RON text.
    pub fn from_ron(text: &str) -> Result<Project, ProjectError> {
        let project: Project = ron::from_str(text).map_err(|source| ProjectError::Parse {
            path: PathBuf::from("<memory>"),
            source: Box::new(source),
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
            source: Box::new(source),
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

        if !(MIN_FORMAT_VERSION..=CURRENT_FORMAT_VERSION).contains(&self.format_version) {
            return bad(format!(
                "unsupported format_version {} (this build reads versions {}..={})",
                self.format_version, MIN_FORMAT_VERSION, CURRENT_FORMAT_VERSION
            ));
        }
        if self.format_version < 2
            && (!self.characters.is_empty()
                || !self.actions.is_empty()
                || self.camera_track.is_some())
        {
            return bad("characters, actions, and camera_track require format_version 2".into());
        }
        if self.format_version < 3
            && (!self.audio_clips.is_empty()
                || !self.dialogue.is_empty()
                || !self.subtitle_cues.is_empty()
                || self.subtitle_style.is_some()
                || !self.layers.is_empty()
                || !self.transitions.is_empty())
        {
            return bad(
                "audio_clips, dialogue, subtitle_cues, subtitle_style, layers, and transitions require format_version 3"
                    .into(),
            );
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

        // Characters share the id namespace with objects so camera
        // targets are unambiguous.
        let mut character_ids = HashSet::new();
        for character in &self.characters {
            if character.id.trim().is_empty() {
                return bad("character id must not be empty".into());
            }
            if ids.contains(character.id.as_str()) || !character_ids.insert(character.id.as_str()) {
                return bad(format!("duplicate id '{}'", character.id));
            }
            validate_asset_path(&character.asset).map_err(ProjectError::Validation)?;
            let t = &character.transform;
            if !t.position.is_finite() || !t.rotation_euler_deg.is_finite() || !t.scale.is_finite()
            {
                return bad(format!(
                    "character '{}' transform must be finite",
                    character.id
                ));
            }
            if t.scale.x == 0.0 || t.scale.y == 0.0 || t.scale.z == 0.0 {
                return bad(format!(
                    "character '{}' scale components must be non-zero",
                    character.id
                ));
            }
        }

        for action in &self.actions {
            if !character_ids.contains(action.character.as_str()) {
                return bad(format!(
                    "action targets unknown character '{}'",
                    action.character
                ));
            }
            if action.clip.trim().is_empty() {
                return bad(format!(
                    "action for character '{}' has an empty clip name",
                    action.character
                ));
            }
            if action.duration_frames == 0 {
                return bad(format!(
                    "action '{}' for character '{}' has duration_frames 0",
                    action.clip, action.character
                ));
            }
            if action.start_frame >= self.duration_frames {
                return bad(format!(
                    "action '{}' for character '{}' starts at frame {} but the project is {} frames",
                    action.clip, action.character, action.start_frame, self.duration_frames
                ));
            }
            if !action.speed.is_finite() || action.speed <= 0.0 {
                return bad(format!(
                    "action '{}' for character '{}' speed must be finite and > 0",
                    action.clip, action.character
                ));
            }
            if action.blend_in_frames > action.duration_frames {
                return bad(format!(
                    "action '{}' for character '{}' blend_in_frames {} exceeds its duration {}",
                    action.clip, action.character, action.blend_in_frames, action.duration_frames
                ));
            }
        }
        // Overlap rule: an action may overlap the previous action of
        // the same character only when its crossfade covers the
        // overlap; otherwise two clips would fight over the pose.
        for character in &self.characters {
            let mut mine: Vec<&ActionClip> = self
                .actions
                .iter()
                .filter(|a| a.character == character.id)
                .collect();
            mine.sort_by_key(|a| a.start_frame);
            for pair in mine.windows(2) {
                let (prev, next) = (pair[0], pair[1]);
                if next.start_frame < prev.end_frame() {
                    let overlap = prev.end_frame() - next.start_frame;
                    if next.blend_in_frames < overlap {
                        return bad(format!(
                            "actions '{}' and '{}' for character '{}' overlap by {overlap} frames but blend_in_frames is {}; set blend_in_frames >= {overlap} or move the action",
                            prev.clip, next.clip, character.id, next.blend_in_frames
                        ));
                    }
                }
            }
        }

        if let Some(track) = &self.camera_track {
            self.validate_camera_track(track, &ids, &character_ids)?;
        }
        self.validate_v3(&character_ids)?;
        Ok(())
    }

    fn validate_v3(&self, character_ids: &HashSet<&str>) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        let check_words =
            |words: &[WordTiming], start: u64, end: u64, owner: &str| -> Result<(), ProjectError> {
                let mut prev_end = start;
                for word in words {
                    if word.text.trim().is_empty() {
                        return bad(format!("{owner} has a word timing with empty text"));
                    }
                    if word.end_frame <= word.start_frame {
                        return bad(format!(
                            "{owner} word '{}' ends at {} but starts at {}",
                            word.text, word.end_frame, word.start_frame
                        ));
                    }
                    if word.start_frame < start || word.end_frame > end {
                        return bad(format!(
                            "{owner} word '{}' timing {}..{} lies outside the cue {start}..{end}",
                            word.text, word.start_frame, word.end_frame
                        ));
                    }
                    if word.start_frame < prev_end && word.start_frame != start {
                        return bad(format!(
                            "{owner} word timings must be sorted and non-overlapping ('{}')",
                            word.text
                        ));
                    }
                    prev_end = word.end_frame;
                }
                Ok(())
            };

        let mut audio_ids = HashSet::new();
        for clip in &self.audio_clips {
            if clip.id.trim().is_empty() || !audio_ids.insert(clip.id.as_str()) {
                return bad(format!("duplicate or empty audio clip id '{}'", clip.id));
            }
            validate_asset_path(&clip.file).map_err(ProjectError::Validation)?;
            if clip.start_frame >= self.duration_frames {
                return bad(format!(
                    "audio clip '{}' starts at frame {} but the project is {} frames",
                    clip.id, clip.start_frame, self.duration_frames
                ));
            }
            if !clip.trim_start_seconds.is_finite() || clip.trim_start_seconds < 0.0 {
                return bad(format!(
                    "audio clip '{}' trim_start_seconds must be finite and >= 0",
                    clip.id
                ));
            }
            if clip.duration_frames == Some(0) {
                return bad(format!("audio clip '{}' duration_frames is 0", clip.id));
            }
            if !clip.gain_db.is_finite() || !(-60.0..=24.0).contains(&clip.gain_db) {
                return bad(format!(
                    "audio clip '{}' gain_db {} out of range (-60..=24)",
                    clip.id, clip.gain_db
                ));
            }
            if let Some(duration) = clip.duration_frames {
                if clip.fade_in_frames + clip.fade_out_frames > duration {
                    return bad(format!(
                        "audio clip '{}' fades exceed its duration",
                        clip.id
                    ));
                }
            }
        }

        for (index, line) in self.dialogue.iter().enumerate() {
            let owner = format!("dialogue line {index}");
            if let Some(character) = &line.character {
                if !character_ids.contains(character.as_str()) {
                    return bad(format!(
                        "{owner} references unknown character '{character}'"
                    ));
                }
            }
            if line.text.trim().is_empty() {
                return bad(format!("{owner} text must not be empty"));
            }
            if line.duration_frames == 0 || line.start_frame >= self.duration_frames {
                return bad(format!(
                    "{owner} timing {}..{} is outside the {}-frame project",
                    line.start_frame,
                    line.end_frame(),
                    self.duration_frames
                ));
            }
            if let Some(audio) = &line.audio {
                validate_asset_path(audio).map_err(ProjectError::Validation)?;
            }
            if !line.gain_db.is_finite() || !(-60.0..=24.0).contains(&line.gain_db) {
                return bad(format!("{owner} gain_db out of range (-60..=24)"));
            }
            check_words(&line.words, line.start_frame, line.end_frame(), &owner)?;
        }

        for (index, cue) in self.subtitle_cues.iter().enumerate() {
            let owner = format!("subtitle cue {index}");
            if cue.text.trim().is_empty() {
                return bad(format!("{owner} text must not be empty"));
            }
            if cue.end_frame <= cue.start_frame || cue.start_frame >= self.duration_frames {
                return bad(format!(
                    "{owner} timing {}..{} is invalid for a {}-frame project",
                    cue.start_frame, cue.end_frame, self.duration_frames
                ));
            }
            check_words(&cue.words, cue.start_frame, cue.end_frame, &owner)?;
        }

        if let Some(style) = &self.subtitle_style {
            if !style.font_size_px.is_finite() || !(6.0..=400.0).contains(&style.font_size_px) {
                return bad("subtitle_style font_size_px out of range (6..=400)".into());
            }
            if !style.outline_width_px.is_finite() || style.outline_width_px < 0.0 {
                return bad("subtitle_style outline_width_px must be >= 0".into());
            }
            if !style.padding_px.is_finite() || style.padding_px < 0.0 {
                return bad("subtitle_style padding_px must be >= 0".into());
            }
            if !style.margin_px.is_finite() || style.margin_px < 0.0 {
                return bad("subtitle_style margin_px must be >= 0".into());
            }
            if !style.max_width_fraction.is_finite()
                || !(0.1..=1.0).contains(&style.max_width_fraction)
            {
                return bad("subtitle_style max_width_fraction out of range (0.1..=1.0)".into());
            }
            if !style.shadow_offset_px.is_finite() {
                return bad("subtitle_style shadow_offset_px must be finite".into());
            }
            if let Some(font_file) = &style.font_file {
                validate_asset_path(font_file).map_err(ProjectError::Validation)?;
            }
        }

        let mut layer_ids = HashSet::new();
        for layer in &self.layers {
            if layer.id.trim().is_empty() || !layer_ids.insert(layer.id.as_str()) {
                return bad(format!("duplicate or empty layer id '{}'", layer.id));
            }
            if layer.duration_frames == 0 || layer.start_frame >= self.duration_frames {
                return bad(format!(
                    "layer '{}' timing {}..{} is outside the {}-frame project",
                    layer.id,
                    layer.start_frame,
                    layer.end_frame(),
                    self.duration_frames
                ));
            }
            if !layer.position.is_finite() || layer.size.map(|s| !s.is_finite()).unwrap_or(false) {
                return bad(format!("layer '{}' position/size must be finite", layer.id));
            }
            if let Some(size) = layer.size {
                if size.x <= 0.0 || size.y <= 0.0 {
                    return bad(format!("layer '{}' size must be positive", layer.id));
                }
            }
            if !layer.opacity.is_finite() || !(0.0..=1.0).contains(&layer.opacity) {
                return bad(format!("layer '{}' opacity out of range (0..=1)", layer.id));
            }
            if layer.fade_in_frames + layer.fade_out_frames > layer.duration_frames {
                return bad(format!("layer '{}' fades exceed its duration", layer.id));
            }
            if !layer.offset_keys.is_empty() {
                vec3_track(&layer.offset_keys).validate().map_err(|e| {
                    ProjectError::Validation(format!("layer '{}' offset_keys: {e}", layer.id))
                })?;
            }
            if !layer.scale_keys.is_empty() {
                let track = Track::new(
                    layer
                        .scale_keys
                        .iter()
                        .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                        .collect(),
                    LoopMode::Once,
                );
                track.validate().map_err(|e| {
                    ProjectError::Validation(format!("layer '{}' scale_keys: {e}", layer.id))
                })?;
                if layer.scale_keys.iter().any(|k| k.value <= 0.0) {
                    return bad(format!("layer '{}' scale keys must be > 0", layer.id));
                }
            }
            match &layer.kind {
                LayerKind::Text {
                    text, font_size_px, ..
                } => {
                    if text.trim().is_empty() {
                        return bad(format!("text layer '{}' text must not be empty", layer.id));
                    }
                    if !font_size_px.is_finite() || !(6.0..=600.0).contains(font_size_px) {
                        return bad(format!(
                            "text layer '{}' font_size_px out of range (6..=600)",
                            layer.id
                        ));
                    }
                }
                LayerKind::Rect { .. } => {
                    if layer.size.is_none() {
                        return bad(format!("rect layer '{}' requires size", layer.id));
                    }
                }
                LayerKind::Image { asset } => {
                    validate_asset_path(asset).map_err(ProjectError::Validation)?;
                    if layer.size.is_none() {
                        return bad(format!("image layer '{}' requires size", layer.id));
                    }
                }
                LayerKind::LowerThird {
                    title,
                    font_size_px,
                    ..
                } => {
                    if title.trim().is_empty() {
                        return bad(format!(
                            "lower-third layer '{}' title must not be empty",
                            layer.id
                        ));
                    }
                    if !font_size_px.is_finite() || !(6.0..=400.0).contains(font_size_px) {
                        return bad(format!(
                            "lower-third layer '{}' font_size_px out of range (6..=400)",
                            layer.id
                        ));
                    }
                }
            }
        }

        let mut transitions: Vec<&Transition> = self.transitions.iter().collect();
        transitions.sort_by_key(|t| t.start_frame);
        for transition in &transitions {
            if transition.duration_frames == 0 || transition.start_frame >= self.duration_frames {
                return bad(format!(
                    "transition {:?} timing {}..{} is outside the {}-frame project",
                    transition.kind,
                    transition.start_frame,
                    transition.end_frame(),
                    self.duration_frames
                ));
            }
        }
        for pair in transitions.windows(2) {
            if pair[1].start_frame < pair[0].end_frame() {
                return bad("transitions must not overlap".into());
            }
        }
        Ok(())
    }

    fn validate_camera_track(
        &self,
        track: &CameraTrack,
        object_ids: &HashSet<&str>,
        character_ids: &HashSet<&str>,
    ) -> Result<(), ProjectError> {
        let bad = |msg: String| Err(ProjectError::Validation(msg));
        if track.duration_frames == Some(0) {
            return bad("camera_track duration_frames must be at least 1".into());
        }
        let known_target = |id: &str| object_ids.contains(id) || character_ids.contains(id);
        let check_fov = |fov: Option<f32>| -> Result<(), ProjectError> {
            if let Some(fov) = fov {
                if !(1.0..179.0).contains(&fov) {
                    return bad(format!("camera fov_degrees {fov} out of range (1..179)"));
                }
            }
            Ok(())
        };
        match &track.motion {
            CameraMotion::Keyframed {
                position_keys,
                look_at_keys,
                fov_keys,
            } => {
                for (name, keys) in [
                    ("position_keys", position_keys),
                    ("look_at_keys", look_at_keys),
                ] {
                    if keys.is_empty() {
                        continue;
                    }
                    let track = Track::new(
                        keys.iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    track
                        .validate()
                        .map_err(|e| ProjectError::Validation(format!("camera {name}: {e}")))?;
                    if keys.iter().any(|k| !k.value.is_finite()) {
                        return bad(format!("camera {name} has a non-finite key value"));
                    }
                }
                if !fov_keys.is_empty() {
                    let track = Track::new(
                        fov_keys
                            .iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    track
                        .validate()
                        .map_err(|e| ProjectError::Validation(format!("camera fov_keys: {e}")))?;
                    for key in fov_keys {
                        check_fov(Some(key.value))?;
                    }
                }
            }
            CameraMotion::Orbit {
                center,
                look_target,
                radius_start,
                radius_end,
                height_start,
                height_end,
                angle_start_deg,
                angle_end_deg,
                fov_degrees,
            } => {
                if !center.is_finite() || !angle_start_deg.is_finite() || !angle_end_deg.is_finite()
                {
                    return bad("orbit center/angles must be finite".into());
                }
                for radius in [Some(*radius_start), *radius_end].into_iter().flatten() {
                    if !radius.is_finite() || radius <= 0.0 {
                        return bad("orbit radius must be finite and > 0".into());
                    }
                }
                for height in [Some(*height_start), *height_end].into_iter().flatten() {
                    if !height.is_finite() {
                        return bad("orbit height must be finite".into());
                    }
                }
                if let Some(target) = look_target {
                    if !known_target(target) {
                        return bad(format!(
                            "orbit look_target '{target}' is not an object or character"
                        ));
                    }
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Dolly {
                from,
                to,
                look_at,
                look_target,
                fov_degrees,
            } => {
                if !from.is_finite() || !to.is_finite() || !look_at.is_finite() {
                    return bad("dolly from/to/look_at must be finite".into());
                }
                if let Some(target) = look_target {
                    if !known_target(target) {
                        return bad(format!(
                            "dolly look_target '{target}' is not an object or character"
                        ));
                    }
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Follow {
                target,
                offset,
                smoothing,
                look_offset,
                fov_degrees,
            } => {
                if !known_target(target) {
                    return bad(format!(
                        "follow target '{target}' is not an object or character"
                    ));
                }
                if !offset.is_finite() || !look_offset.is_finite() {
                    return bad("follow offset/look_offset must be finite".into());
                }
                if !smoothing.is_finite() || !(0.0..=20.0).contains(smoothing) {
                    return bad(format!(
                        "follow smoothing {smoothing} out of range (0..=20 per second)"
                    ));
                }
                check_fov(*fov_degrees)?;
            }
            CameraMotion::Tracking {
                from,
                to,
                target,
                look_offset,
                fov_degrees,
            } => {
                if !known_target(target) {
                    return bad(format!(
                        "tracking target '{target}' is not an object or character"
                    ));
                }
                if !from.is_finite() || !to.is_finite() || !look_offset.is_finite() {
                    return bad("tracking from/to/look_offset must be finite".into());
                }
                check_fov(*fov_degrees)?;
            }
        }
        if let Some(shake) = &track.shake {
            if !shake.amplitude.is_finite() || shake.amplitude < 0.0 {
                return bad("camera shake amplitude must be finite and >= 0".into());
            }
            if !shake.frequency_hz.is_finite() || shake.frequency_hz <= 0.0 {
                return bad("camera shake frequency_hz must be finite and > 0".into());
            }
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

    /// World position of a camera target (object with tracks applied,
    /// or character placement) at an exact frame. Character root
    /// motion is not included: targets track placement, documented
    /// in docs/CAMERA_SYSTEM.md.
    pub fn target_position(&self, id: &str, frame: u64) -> Option<Vec3> {
        if let Some(object) = self.objects.iter().find(|o| o.id == id) {
            return Some(self.evaluated_transform(object, frame).position);
        }
        self.characters
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.transform.position)
    }

    /// Camera at an exact frame: static camera with the camera
    /// track (motion preset + shake) applied. Pure function of the
    /// frame number; safe for chunked rendering in any order.
    pub fn evaluated_camera(&self, frame: u64) -> Camera {
        let mut camera = self.camera.clone();
        let Some(track) = &self.camera_track else {
            return camera;
        };
        let duration = track.duration_frames.unwrap_or(self.duration_frames);
        let progress = if frame <= track.start_frame {
            0.0
        } else {
            ((frame - track.start_frame) as f32 / duration.saturating_sub(1).max(1) as f32)
                .clamp(0.0, 1.0)
        };
        // Presets ease in/out; keyframed tracks carry their own easing.
        let eased = Easing::Smoothstep.apply(progress);

        match &track.motion {
            CameraMotion::Keyframed {
                position_keys,
                look_at_keys,
                fov_keys,
            } => {
                if !position_keys.is_empty() {
                    camera.position =
                        Vec3::from_array(vec3_track(position_keys).sample_frame(frame, self.fps));
                }
                if !look_at_keys.is_empty() {
                    camera.look_at =
                        Vec3::from_array(vec3_track(look_at_keys).sample_frame(frame, self.fps));
                }
                if !fov_keys.is_empty() {
                    let track = Track::new(
                        fov_keys
                            .iter()
                            .map(|k| Keyframe::with_easing(k.time, k.value, k.easing))
                            .collect(),
                        LoopMode::Once,
                    );
                    camera.fov_degrees = track.sample_frame(frame, self.fps);
                }
            }
            CameraMotion::Orbit {
                center,
                look_target,
                radius_start,
                radius_end,
                height_start,
                height_end,
                angle_start_deg,
                angle_end_deg,
                fov_degrees,
            } => {
                let focus = look_target
                    .as_deref()
                    .and_then(|id| self.target_position(id, frame))
                    .unwrap_or(*center);
                let radius =
                    radius_start + (radius_end.unwrap_or(*radius_start) - radius_start) * eased;
                let height =
                    height_start + (height_end.unwrap_or(*height_start) - height_start) * eased;
                let angle =
                    (angle_start_deg + (angle_end_deg - angle_start_deg) * eased).to_radians();
                camera.position = Vec3::new(
                    focus.x + angle.sin() * radius,
                    focus.y + height,
                    focus.z + angle.cos() * radius,
                );
                camera.look_at = focus;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Dolly {
                from,
                to,
                look_at,
                look_target,
                fov_degrees,
            } => {
                camera.position = from.lerp(*to, eased);
                camera.look_at = look_target
                    .as_deref()
                    .and_then(|id| self.target_position(id, frame))
                    .unwrap_or(*look_at);
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Follow {
                target,
                offset,
                smoothing,
                look_offset,
                fov_degrees,
            } => {
                let target_pos = self.target_position(target, frame).unwrap_or(Vec3::ZERO);
                camera.position = if *smoothing <= 0.0 {
                    target_pos + *offset
                } else {
                    // Frame-exact smoothing: integrate from frame 0
                    // every evaluation. Deterministic in any render
                    // order; cost O(frame) per frame.
                    let alpha = 1.0 - (-smoothing / self.fps as f32).exp();
                    let mut pos = self.target_position(target, 0).unwrap_or(Vec3::ZERO) + *offset;
                    for f in 1..=frame {
                        let desired =
                            self.target_position(target, f).unwrap_or(Vec3::ZERO) + *offset;
                        pos = pos.lerp(desired, alpha);
                    }
                    pos
                };
                camera.look_at = target_pos + *look_offset;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
            CameraMotion::Tracking {
                from,
                to,
                target,
                look_offset,
                fov_degrees,
            } => {
                camera.position = from.lerp(*to, eased);
                camera.look_at =
                    self.target_position(target, frame).unwrap_or(Vec3::ZERO) + *look_offset;
                if let Some(fov) = fov_degrees {
                    camera.fov_degrees = *fov;
                }
            }
        }

        if let Some(shake) = &track.shake {
            let t = frame as f64 / self.fps as f64;
            let offset = shake_offset(shake, t);
            camera.position = camera.position + offset;
            camera.look_at = camera.look_at + offset.scale(0.5);
        }
        camera
    }
}

fn vec3_track(keys: &[Vec3Keyframe]) -> Track<[f32; 3]> {
    Track::new(
        keys.iter()
            .map(|k| Keyframe::with_easing(k.time, k.value.to_array(), k.easing))
            .collect(),
        LoopMode::Once,
    )
}

/// Deterministic value-noise shake offset in [-amplitude, amplitude]
/// per axis. Hash-based; no RNG state, so frame order cannot matter.
fn shake_offset(shake: &CameraShake, time_seconds: f64) -> Vec3 {
    let cell = time_seconds * shake.frequency_hz as f64;
    let axis = |salt: u64| {
        let i = cell.floor();
        let frac = (cell - i) as f32;
        let smooth = frac * frac * (3.0 - 2.0 * frac);
        let a = hash_unit(shake.seed ^ salt, i as i64);
        let b = hash_unit(shake.seed ^ salt, i as i64 + 1);
        (a + (b - a) * smooth) * shake.amplitude
    };
    Vec3::new(axis(0xA53A_9D01), axis(0x5C3B_7E29), axis(0x1F2D_4B67))
}

/// SplitMix64-style hash to a value in [-1, 1].
fn hash_unit(seed: u64, cell: i64) -> f32 {
    let mut z = seed.wrapping_add((cell as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
}

/// Asset paths must be project-relative and stay inside the project:
/// no absolute paths, no `..`, no empty path. This keeps projects
/// portable and prevents a project file from reading arbitrary
/// files on the render machine.
pub fn validate_asset_path(asset: &str) -> Result<(), String> {
    if asset.trim().is_empty() {
        return Err("asset path must not be empty".into());
    }
    let path = Path::new(asset);
    if path.is_absolute() {
        return Err(format!(
            "asset '{asset}' must be relative to the project directory"
        ));
    }
    for component in path.components() {
        use std::path::Component;
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => {
                return Err(format!(
                    "asset '{asset}' must stay inside the project directory (no '..')"
                ))
            }
        }
    }
    Ok(())
}

/// Resolve a validated asset path against the project directory.
pub fn resolve_asset_path(project_dir: &Path, asset: &str) -> Result<PathBuf, ProjectError> {
    validate_asset_path(asset).map_err(ProjectError::Validation)?;
    Ok(project_dir.join(asset))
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

    const V2: &str = r#"(
        format_version: 2,
        name: "walk",
        width: 640,
        height: 360,
        fps: 30,
        duration_frames: 90,
        objects: [(id: "ground", kind: Plane)],
        characters: [
            (id: "fox", asset: "assets/Fox.glb",
             transform: (position: (x: 0.0, y: 0.0, z: 0.0),
                         scale: (x: 0.01, y: 0.01, z: 0.01))),
        ],
        actions: [
            (character: "fox", clip: "Survey", start_frame: 0,
             duration_frames: 30, loop_mode: Once),
            (character: "fox", clip: "Walk", start_frame: 20,
             duration_frames: 70, blend_in_frames: 10),
        ],
        camera_track: Some((
            start_frame: 0,
            duration_frames: Some(90),
            motion: Orbit(
                center: (x: 0.0, y: 0.4, z: 0.0),
                radius_start: 4.0,
                radius_end: Some(3.0),
                height_start: 1.2,
                angle_start_deg: -35.0,
                angle_end_deg: 35.0,
            ),
        )),
    )"#;

    #[test]
    fn v1_project_still_loads_and_v2_features_parse() {
        // MINIMAL is format v1: backward compatibility.
        let v1 = Project::from_ron(MINIMAL).expect("v1 loads");
        assert_eq!(v1.format_version, 1);
        assert!(v1.characters.is_empty());
        assert!(v1.camera_track.is_none());
        // Static camera is unchanged without a track.
        assert_eq!(v1.evaluated_camera(10), v1.camera);

        let v2 = Project::from_ron(V2).expect("v2 loads");
        assert_eq!(v2.characters.len(), 1);
        assert_eq!(v2.actions.len(), 2);
        assert_eq!(v2.actions[1].speed, 1.0);
        assert_eq!(v2.actions[1].loop_mode, LoopMode::Loop);
        let text = v2.to_ron().expect("serialize v2");
        assert_eq!(Project::from_ron(&text).expect("re-parse v2"), v2);
    }

    #[test]
    fn v2_features_rejected_in_v1_and_bad_timeline_rejected() {
        let v1_with_character = V2.replace("format_version: 2", "format_version: 1");
        assert!(Project::from_ron(&v1_with_character).is_err());

        // Overlap without enough blend.
        let overlap = V2.replace("blend_in_frames: 10", "blend_in_frames: 5");
        assert!(Project::from_ron(&overlap).is_err());
        // Unknown character.
        let ghost = V2.replace(
            "character: \"fox\", clip: \"Walk\"",
            "character: \"ghost\", clip: \"Walk\"",
        );
        assert!(Project::from_ron(&ghost).is_err());
        // Asset path traversal / absolute.
        let traversal = V2.replace("assets/Fox.glb", "../Fox.glb");
        assert!(Project::from_ron(&traversal).is_err());
        let absolute = V2.replace("assets/Fox.glb", "/tmp/Fox.glb");
        assert!(Project::from_ron(&absolute).is_err());
        // Duplicate id across objects and characters.
        let dup = V2.replace("id: \"fox\", asset", "id: \"ground\", asset");
        assert!(Project::from_ron(&dup).is_err());
    }

    #[test]
    fn orbit_camera_moves_and_pushes_in_deterministically() {
        let project = Project::from_ron(V2).expect("v2");
        let first = project.evaluated_camera(0);
        let last = project.evaluated_camera(89);
        // Radius shrinks 4 -> 3, angle sweeps -35 -> 35 degrees.
        let dist = |c: &Camera| (c.position - c.look_at).length();
        assert!((dist(&first) - (16.0f32 + 1.44).sqrt()).abs() < 1e-4);
        assert!(dist(&last) < dist(&first));
        assert!(first.position.x < 0.0 && last.position.x > 0.0);
        assert_eq!(first.look_at, Vec3::new(0.0, 0.4, 0.0));
        // Same frame, same camera, regardless of evaluation order.
        let _ = project.evaluated_camera(89);
        assert_eq!(project.evaluated_camera(0), first);
        // Beyond the track, framing holds.
        assert_eq!(project.evaluated_camera(500), last);
    }

    #[test]
    fn follow_smoothing_is_frame_exact() {
        let text = r#"(
            format_version: 2, name: "follow", width: 640, height: 360,
            fps: 30, duration_frames: 90,
            objects: [(id: "hero", kind: Cube)],
            tracks: [(
                target: "hero", property: Position, loop_mode: Once,
                keys: [
                    (time: 0.0, value: (x: 0.0, y: 0.0, z: 0.0)),
                    (time: 3.0, value: (x: 9.0, y: 0.0, z: 0.0)),
                ],
            )],
            camera_track: Some((
                motion: Follow(
                    target: "hero",
                    offset: (x: 0.0, y: 1.0, z: 5.0),
                    smoothing: 2.0,
                    look_offset: (x: 0.0, y: 0.5, z: 0.0),
                ),
            )),
        )"#;
        let project = Project::from_ron(text).expect("follow project");
        let cam50_direct = project.evaluated_camera(50);
        // Evaluating other frames first must not change frame 50.
        for f in 0..50 {
            let _ = project.evaluated_camera(f);
        }
        assert_eq!(project.evaluated_camera(50), cam50_direct);
        // Smoothed camera lags the rigid position but is catching up.
        let hero = project.target_position("hero", 50).expect("hero");
        assert!(cam50_direct.position.x < hero.x);
        assert!(cam50_direct.position.x > 0.0);
        assert_eq!(cam50_direct.look_at.y, 0.5);
    }

    #[test]
    fn shake_is_seeded_bounded_and_deterministic() {
        let shake = CameraShake {
            amplitude: 0.05,
            frequency_hz: 8.0,
            seed: 42,
        };
        for frame in 0..90 {
            let t = frame as f64 / 30.0;
            let offset = shake_offset(&shake, t);
            assert!(offset.x.abs() <= 0.05 && offset.y.abs() <= 0.05 && offset.z.abs() <= 0.05);
            assert_eq!(shake_offset(&shake, t), offset);
        }
        let other_seed = CameraShake { seed: 43, ..shake };
        assert_ne!(shake_offset(&other_seed, 0.5), shake_offset(&shake, 0.5));
    }
    const V3: &str = r#"(
        format_version: 3, name: "dialogue", width: 640, height: 360,
        fps: 30, duration_frames: 360,
        characters: [(id: "fox", asset: "assets/Fox.glb")],
        audio_clips: [(
            id: "music", file: "audio/music.wav", start_frame: 0,
            duration_frames: Some(360), gain_db: -18.0,
            fade_in_frames: 30, fade_out_frames: 30,
        )],
        dialogue: [(
            character: Some("fox"), text: "আমি স্কুলে যাচ্ছি",
            audio: Some("audio/line1.wav"), gain_db: -6.0,
            start_frame: 30, duration_frames: 90, language: "bn",
            words: [
                (text: "আমি", start_frame: 30, end_frame: 60),
                (text: "স্কুলে", start_frame: 60, end_frame: 90),
                (text: "যাচ্ছি", start_frame: 90, end_frame: 120),
            ],
        )],
        subtitle_style: Some((font_size_px: 28.0, bold: true)),
        layers: [(
            id: "title", start_frame: 0, duration_frames: 90,
            position: (x: 0.5, y: 0.12), fade_out_frames: 15,
            kind: Text(text: "শিয়ালের গল্প", font_size_px: 44.0, bold: true),
        )],
        transitions: [
            (kind: FadeIn, start_frame: 0, duration_frames: 20),
            (kind: FadeOut, start_frame: 340, duration_frames: 20),
        ],
    )"#;

    #[test]
    fn v3_project_parses_and_round_trips() {
        let project = Project::from_ron(V3).expect("v3 loads");
        assert_eq!(project.audio_clips.len(), 1);
        assert_eq!(project.dialogue[0].subtitle(), "আমি স্কুলে যাচ্ছি");
        assert_eq!(project.dialogue[0].words.len(), 3);
        assert_eq!(project.layers[0].opacity_at(0), 1.0);
        assert_eq!(project.layers[0].opacity_at(89), 1.0 / 15.0);
        assert_eq!(project.layers[0].opacity_at(200), 0.0);
        assert_eq!(project.transitions[0].reveal_at(0), 0.0);
        assert_eq!(project.transitions[0].reveal_at(20), 1.0);
        assert_eq!(project.transitions[1].reveal_at(340), 1.0);
        assert_eq!(project.transitions[1].reveal_at(360), 0.0);
        let text = project.to_ron().expect("serialize v3");
        assert_eq!(Project::from_ron(&text).expect("re-parse v3"), project);
        // v1/v2 still load (backward compatibility).
        assert!(Project::from_ron(MINIMAL).is_ok());
        assert!(Project::from_ron(V2).is_ok());
    }

    #[test]
    fn v3_validation_rejects_bad_references_and_timing() {
        let v2 = V3.replace("format_version: 3", "format_version: 2");
        assert!(Project::from_ron(&v2).is_err(), "v3 fields in v2 project");
        let ghost = V3.replace("character: Some(\"fox\")", "character: Some(\"ghost\")");
        assert!(
            Project::from_ron(&ghost).is_err(),
            "unknown dialogue character"
        );
        let traversal = V3.replace("audio/music.wav", "../music.wav");
        assert!(
            Project::from_ron(&traversal).is_err(),
            "audio path traversal"
        );
        let bad_word = V3.replace("end_frame: 120", "end_frame: 200");
        assert!(Project::from_ron(&bad_word).is_err(), "word outside cue");
        let overlap = V3.replace("start_frame: 340", "start_frame: 10");
        assert!(
            Project::from_ron(&overlap).is_err(),
            "overlapping transitions"
        );
        let bad_gain = V3.replace("gain_db: -18.0", "gain_db: 99.0");
        assert!(Project::from_ron(&bad_gain).is_err(), "gain out of range");
    }
}
