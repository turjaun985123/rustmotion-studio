//! 2D compositing over rendered 3D frames: overlay layers,
//! subtitle burn-in, and scene-boundary transitions.
//!
//! Text shaping is real complex-text shaping (harfrust via
//! cosmic-text, swash rasterization) with bundled OFL fonts —
//! Noto Sans and Noto Sans Bengali are embedded in this crate, so
//! Bangla conjuncts (স্কুল, ক্ষমা, বিশ্বাস) shape identically in CI
//! and on the production PC, with no system-font dependence. A
//! project may override with its own font file
//! (`subtitle_style.font_file`).
//!
//! The same `apply` path runs for preview frames and final export
//! frames, so what the author previews is what ships. Everything
//! is a pure function of frame number; text blocks are cached as
//! sprites keyed by content+style, so per-frame cost is a blit.
#![forbid(unsafe_code)]

pub mod subtitles;

// Final product wave: blend modes + GPU/CPU parity (RM-0537).
pub mod blend;

// Phase B wiring: mega write-all modules (docs/mega/*-cells.md).
pub mod pack_localization;
pub mod pack_subtitle_qa;

use std::collections::HashMap;
use std::path::Path;

use cosmic_text::{
    Align, Attrs, Buffer, Color as CosmicColor, Fallback, Family, FontSystem, Metrics, Shaping,
    SwashCache, Weight, Wrap,
};
use rm_core::{
    CrossTransitionKind, LayerKind, Project, SlideDirection, SrgbColor, SubtitlePosition,
    SubtitleStyle, TextAlign, Transition, TransitionKind, Vec2,
};
use subtitles::Cue;
use unicode_script::Script;

const NOTO_SANS_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSans-Regular.ttf");
const NOTO_SANS_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSans-Bold.ttf");
const NOTO_BENGALI_REGULAR: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Regular.ttf");
const NOTO_BENGALI_BOLD: &[u8] = include_bytes!("../assets/fonts/NotoSansBengali-Bold.ttf");

/// Bundled font family names (see assets/fonts/LICENSE-noto.txt).
pub const LATIN_FAMILY: &str = "Noto Sans";
pub const BENGALI_FAMILY: &str = "Noto Sans Bengali";

#[derive(Debug, thiserror::Error)]
pub enum CompositorError {
    #[error("cannot load layer image {path}: {message}")]
    Image { path: String, message: String },
    #[error("cannot load custom font {path}: {message}")]
    Font { path: String, message: String },
    #[error("{0}")]
    Validation(String),
}

/// An RGBA8 sprite with tight rows.
#[derive(Debug, Clone)]
pub struct Sprite {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Sprite {
    fn transparent(width: u32, height: u32) -> Sprite {
        Sprite {
            width,
            height,
            rgba: vec![0; (width * height * 4) as usize],
        }
    }
    #[cfg(test)]
    fn opaque_pixel_count(&self) -> usize {
        self.rgba.chunks_exact(4).filter(|p| p[3] > 0).count()
    }
}

/// Alpha-blend one sRGB color over a frame pixel.
/// `opacity` multiplies the color's own alpha.
pub fn blend_pixel(dst: &mut [u8], color: SrgbColor, opacity: f32) {
    let alpha = (color.a as f32 / 255.0 * opacity.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    for (channel, value) in [color.r, color.g, color.b].into_iter().enumerate() {
        dst[channel] = (value as f32 * alpha + dst[channel] as f32 * (1.0 - alpha)).round() as u8;
    }
    dst[3] = 255;
}

#[allow(clippy::too_many_arguments)]
fn fill_rect(
    frame: &mut [u8],
    width: u32,
    height: u32,
    x: i32,
    y: i32,
    rect_w: i32,
    rect_h: i32,
    color: SrgbColor,
    opacity: f32,
) {
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + rect_w).min(width as i32);
    let y1 = (y + rect_h).min(height as i32);
    for py in y0..y1 {
        for px in x0..x1 {
            let index = ((py as u32 * width + px as u32) * 4) as usize;
            blend_pixel(&mut frame[index..index + 4], color, opacity);
        }
    }
}

fn blit_sprite(
    frame: &mut [u8],
    width: u32,
    height: u32,
    sprite: &Sprite,
    x: i32,
    y: i32,
    opacity: f32,
) {
    for sy in 0..sprite.height as i32 {
        let dy = y + sy;
        if dy < 0 || dy >= height as i32 {
            continue;
        }
        for sx in 0..sprite.width as i32 {
            let dx = x + sx;
            if dx < 0 || dx >= width as i32 {
                continue;
            }
            let src = ((sy as u32 * sprite.width + sx as u32) * 4) as usize;
            let alpha = sprite.rgba[src + 3];
            if alpha == 0 {
                continue;
            }
            let dst = ((dy as u32 * width + dx as u32) * 4) as usize;
            blend_pixel(
                &mut frame[dst..dst + 4],
                SrgbColor::new(
                    sprite.rgba[src],
                    sprite.rgba[src + 1],
                    sprite.rgba[src + 2],
                    alpha,
                ),
                opacity,
            );
        }
    }
}

/// Nearest-neighbor scaled blit (image layers, zoom transition
/// sampling uses the same idea per pixel).
#[allow(clippy::too_many_arguments)]
fn blit_image_scaled(
    frame: &mut [u8],
    width: u32,
    height: u32,
    image: &Sprite,
    x: i32,
    y: i32,
    dest_w: u32,
    dest_h: u32,
    opacity: f32,
) {
    if dest_w == 0 || dest_h == 0 || image.width == 0 || image.height == 0 {
        return;
    }
    for dy in 0..dest_h as i32 {
        let fy = y + dy;
        if fy < 0 || fy >= height as i32 {
            continue;
        }
        let sy = (dy as u32 * image.height / dest_h).min(image.height - 1);
        for dx in 0..dest_w as i32 {
            let fx = x + dx;
            if fx < 0 || fx >= width as i32 {
                continue;
            }
            let sx = (dx as u32 * image.width / dest_w).min(image.width - 1);
            let src = ((sy * image.width + sx) * 4) as usize;
            let alpha = image.rgba[src + 3];
            if alpha == 0 {
                continue;
            }
            let dst = ((fy as u32 * width + fx as u32) * 4) as usize;
            blend_pixel(
                &mut frame[dst..dst + 4],
                SrgbColor::new(
                    image.rgba[src],
                    image.rgba[src + 1],
                    image.rgba[src + 2],
                    alpha,
                ),
                opacity,
            );
        }
    }
}

/// Font fallback restricted to the bundled faces, so shaping never
/// depends on fonts installed on the render machine.
struct BundledFallback;

impl Fallback for BundledFallback {
    fn common_fallback(&self) -> &[&'static str] {
        &[LATIN_FAMILY, BENGALI_FAMILY]
    }
    fn forbidden_fallback(&self) -> &[&'static str] {
        &[]
    }
    fn script_fallback(&self, script: Script, _locale: &str) -> &[&'static str] {
        match script {
            Script::Bengali => &[BENGALI_FAMILY, LATIN_FAMILY],
            _ => &[LATIN_FAMILY, BENGALI_FAMILY],
        }
    }
}

fn family_for(text: &str) -> &'static str {
    if text.chars().any(|c| ('\u{0980}'..='\u{09FF}').contains(&c)) {
        BENGALI_FAMILY
    } else {
        LATIN_FAMILY
    }
}

fn cosmic_align(align: TextAlign) -> Align {
    match align {
        TextAlign::Left => Align::Left,
        TextAlign::Center => Align::Center,
        TextAlign::Right => Align::Right,
    }
}

/// Text shaping + rasterization with bundled fonts.
pub struct TextEngine {
    fonts: FontSystem,
    cache: SwashCache,
}

impl TextEngine {
    pub fn new(custom_font: Option<Vec<u8>>) -> TextEngine {
        let mut db = cosmic_text::fontdb::Database::new();
        for bytes in [
            NOTO_SANS_REGULAR,
            NOTO_SANS_BOLD,
            NOTO_BENGALI_REGULAR,
            NOTO_BENGALI_BOLD,
        ] {
            db.load_font_data(bytes.to_vec());
        }
        if let Some(bytes) = custom_font {
            db.load_font_data(bytes);
        }
        db.set_sans_serif_family(LATIN_FAMILY);
        db.set_serif_family(LATIN_FAMILY);
        db.set_monospace_family(LATIN_FAMILY);
        TextEngine {
            fonts: FontSystem::new_with_locale_and_db_and_fallback(
                "en-US".to_string(),
                db,
                BundledFallback,
            ),
            cache: SwashCache::new(),
        }
    }

    fn attrs<'a>(&self, text: &str, color: SrgbColor, bold: bool) -> Attrs<'a> {
        Attrs::new()
            .family(Family::Name(family_for(text)))
            .weight(if bold { Weight::BOLD } else { Weight::NORMAL })
            .color(CosmicColor::rgba(color.r, color.g, color.b, color.a))
    }

    fn make_buffer(
        &mut self,
        spans: &[(String, SrgbColor)],
        font_size: f32,
        bold: bool,
        align: TextAlign,
        max_width: f32,
    ) -> Buffer {
        let mut buffer = Buffer::new(&mut self.fonts, Metrics::new(font_size, font_size * 1.4));
        buffer.set_size(Some(max_width.max(1.0)), None);
        buffer.set_wrap(Wrap::WordOrGlyph);
        let default_attrs = self.attrs("", SrgbColor::WHITE, bold);
        let span_attrs: Vec<(&str, Attrs)> = spans
            .iter()
            .map(|(text, color)| (text.as_str(), self.attrs(text, *color, bold)))
            .collect();
        buffer.set_rich_text(
            span_attrs,
            &default_attrs,
            Shaping::Advanced,
            Some(cosmic_align(align)),
        );
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer
    }

    /// Shaped glyph ids for a string (advanced shaping). Exposed
    /// for tests and diagnostics: conjuncts must not map 1:1 to
    /// codepoints and must not contain .notdef (0).
    pub fn shaped_glyph_ids(&mut self, text: &str, font_size: f32, bold: bool) -> Vec<u16> {
        let spans = vec![(text.to_string(), SrgbColor::WHITE)];
        let buffer = self.make_buffer(&spans, font_size, bold, TextAlign::Left, 4000.0);
        buffer
            .layout_runs()
            .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.glyph_id))
            .collect()
    }

    /// Render a styled text block into a transparent sprite.
    /// `background` is (color, padding px); outline/shadow are
    /// drawn behind the main pass.
    #[allow(clippy::too_many_arguments)]
    pub fn render_text_sprite(
        &mut self,
        spans: &[(String, SrgbColor)],
        font_size: f32,
        bold: bool,
        align: TextAlign,
        max_width: f32,
        outline: Option<(SrgbColor, f32)>,
        shadow: Option<(SrgbColor, Vec2)>,
        background: Option<(SrgbColor, f32)>,
    ) -> Sprite {
        let buffer = self.make_buffer(spans, font_size, bold, align, max_width);
        let mut text_w = 0.0f32;
        let mut text_h = 0.0f32;
        for run in buffer.layout_runs() {
            text_w = text_w.max(run.line_w);
            text_h = text_h.max(run.line_top + run.line_height);
        }
        // cosmic-text aligns lines inside the buffer width
        // (max_width); the sprite is only as wide as the widest
        // line, so drawing must shift back by the alignment offset
        // or centered/right text clips off the sprite's right edge.
        let align_shift = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((max_width - text_w) / 2.0).max(0.0),
            TextAlign::Right => (max_width - text_w).max(0.0),
        };
        let outline_w = outline.map(|(_, w)| w).unwrap_or(0.0);
        let bg_pad = background.map(|(_, p)| p).unwrap_or(0.0);
        let shadow_pad = shadow
            .map(|(_, offset)| offset.x.abs().max(offset.y.abs()))
            .unwrap_or(0.0);
        let pad = (outline_w + shadow_pad + bg_pad + 2.0).ceil() as i32;
        let sprite_w = (text_w.ceil() as i32 + pad * 2).max(1) as u32;
        let sprite_h = (text_h.ceil() as i32 + pad * 2).max(1) as u32;
        let mut sprite = Sprite::transparent(sprite_w, sprite_h);

        if let Some((color, _)) = background {
            if color.a > 0 {
                fill_rect(
                    &mut sprite.rgba,
                    sprite_w,
                    sprite_h,
                    (pad as f32 - bg_pad).floor() as i32,
                    (pad as f32 - bg_pad).floor() as i32,
                    (text_w + bg_pad * 2.0).ceil() as i32,
                    (text_h + bg_pad * 2.0).ceil() as i32,
                    color,
                    1.0,
                );
            }
        }

        // Draw passes: shadow, outline ring, main. Each pass
        // recolors every span; glyph alpha comes from swash.
        let mut passes: Vec<(i32, i32, Option<SrgbColor>)> = Vec::new();
        if let Some((color, offset)) = shadow {
            if offset.x != 0.0 || offset.y != 0.0 {
                passes.push((
                    offset.x.round() as i32,
                    offset.y.round() as i32,
                    Some(color),
                ));
            }
        }
        if let Some((color, width)) = outline {
            if width > 0.0 {
                let steps = 8;
                for step in 0..steps {
                    let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
                    passes.push((
                        (angle.cos() * width).round() as i32,
                        (angle.sin() * width).round() as i32,
                        Some(color),
                    ));
                }
            }
        }
        passes.push((0, 0, None));

        for (dx, dy, recolor) in passes {
            let pass_spans: Vec<(String, SrgbColor)> = spans
                .iter()
                .map(|(text, color)| (text.clone(), recolor.unwrap_or(*color)))
                .collect();
            let mut pass_buffer = self.make_buffer(&pass_spans, font_size, bold, align, max_width);
            let origin_x = pad + dx - align_shift.round() as i32;
            let origin_y = pad + dy;
            let sprite_ref = &mut sprite;
            pass_buffer.draw(
                &mut self.fonts,
                &mut self.cache,
                CosmicColor::rgb(255, 255, 255),
                |x, y, w, h, color| {
                    let (r, g, b, a) = color.as_rgba_tuple();
                    if a == 0 {
                        return;
                    }
                    fill_rect(
                        &mut sprite_ref.rgba,
                        sprite_ref.width,
                        sprite_ref.height,
                        origin_x + x,
                        origin_y + y,
                        w as i32,
                        h as i32,
                        SrgbColor::new(r, g, b, a),
                        1.0,
                    );
                },
            );
        }
        sprite
    }
}

/// Missing-glyph caption check (RM-1720/1738): shape every cue
/// with the exact bundled font stack used for burn-in and report
/// cues containing .notdef glyphs. Bangla conjuncts
/// (স্কুলে/বিশ্বাস/ক্ষমা) must produce no issues.
pub fn caption_glyph_issues(cues: &[Cue]) -> Vec<String> {
    let mut engine = TextEngine::new(None);
    let mut issues = Vec::new();
    for (index, cue) in cues.iter().enumerate() {
        let ids = engine.shaped_glyph_ids(&cue.text, 32.0, true);
        if ids.contains(&0) {
            issues.push(format!(
                "cue {index} contains characters with no glyph in the bundled font stack: {:?}",
                cue.text
            ));
        }
    }
    issues
}

/// Build karaoke spans: the active word in `highlight`, the rest in
/// `normal`. Falls back to a single span when word timings do not
/// match the cue text.
pub fn karaoke_spans(
    cue: &Cue,
    seconds: f64,
    normal: SrgbColor,
    highlight: SrgbColor,
) -> Vec<(String, SrgbColor)> {
    let Some(active) = cue.active_word(seconds) else {
        return vec![(cue.text.clone(), normal)];
    };
    // Locate each word in the text sequentially.
    let mut cursor = 0usize;
    let mut ranges = Vec::new();
    for word in &cue.words {
        match cue.text[cursor..].find(&word.text) {
            Some(offset) => {
                let start = cursor + offset;
                ranges.push((start, start + word.text.len()));
                cursor = start + word.text.len();
            }
            None => return vec![(cue.text.clone(), normal)],
        }
    }
    let (start, end) = ranges[active];
    let mut spans = Vec::new();
    if start > 0 {
        spans.push((cue.text[..start].to_string(), normal));
    }
    spans.push((cue.text[start..end].to_string(), highlight));
    if end < cue.text.len() {
        spans.push((cue.text[end..].to_string(), normal));
    }
    spans
}

/// Stateful compositor for one project: loaded image layers,
/// subtitle cues, lazily-created text engine, sprite cache.
pub struct Compositor {
    text: Option<TextEngine>,
    custom_font: Option<Vec<u8>>,
    images: HashMap<String, Sprite>,
    cues: Vec<Cue>,
    sprite_cache: HashMap<String, Sprite>,
}

impl Compositor {
    /// True when a project has anything to composite. Phase 1/2
    /// projects return false and their pixels stay untouched.
    pub fn has_overlays(project: &Project) -> bool {
        !project.layers.is_empty()
            || !project.transitions.is_empty()
            || !project.dialogue.is_empty()
            || !project.subtitle_cues.is_empty()
            || project.scenes.iter().any(|scene| {
                !scene.layers.is_empty()
                    || !scene.transitions.is_empty()
                    || !scene.dialogue.is_empty()
                    || !scene.subtitle_cues.is_empty()
            })
    }

    pub fn new(project: &Project, project_dir: &Path) -> Result<Compositor, CompositorError> {
        let mut images = HashMap::new();
        for layer in &project.layers {
            if let LayerKind::Image { asset } = &layer.kind {
                let path = rm_core::resolve_asset_path(project_dir, asset)
                    .map_err(|e| CompositorError::Validation(e.to_string()))?;
                let image = image::open(&path).map_err(|e| CompositorError::Image {
                    path: path.display().to_string(),
                    message: e.to_string(),
                })?;
                let rgba = image.to_rgba8();
                images.insert(
                    layer.id.clone(),
                    Sprite {
                        width: rgba.width(),
                        height: rgba.height(),
                        rgba: rgba.into_raw(),
                    },
                );
            }
        }
        let custom_font = match project
            .subtitle_style
            .as_ref()
            .and_then(|style| style.font_file.as_ref())
        {
            Some(font_file) => {
                let path = rm_core::resolve_asset_path(project_dir, font_file)
                    .map_err(|e| CompositorError::Validation(e.to_string()))?;
                Some(std::fs::read(&path).map_err(|e| CompositorError::Font {
                    path: path.display().to_string(),
                    message: e.to_string(),
                })?)
            }
            None => None,
        };
        Ok(Compositor {
            text: None,
            custom_font,
            images,
            cues: subtitles::cues_from_project(project),
            sprite_cache: HashMap::new(),
        })
    }

    fn text_engine(&mut self) -> &mut TextEngine {
        let font = self.custom_font.clone();
        self.text.get_or_insert_with(|| TextEngine::new(font))
    }

    fn cached_sprite<F>(&mut self, key: String, build: F) -> Sprite
    where
        F: FnOnce(&mut Compositor) -> Sprite,
    {
        if let Some(sprite) = self.sprite_cache.get(&key) {
            return sprite.clone();
        }
        let sprite = build(self);
        self.sprite_cache.insert(key, sprite.clone());
        sprite
    }

    /// Composite layers, subtitles, and transitions for one exact
    /// frame over an sRGB RGBA frame buffer.
    pub fn apply(
        &mut self,
        frame: &mut [u8],
        width: u32,
        height: u32,
        project: &Project,
        frame_no: u64,
    ) {
        debug_assert_eq!(frame.len(), (width * height * 4) as usize);
        let scale = height as f32 / project.height.max(1) as f32;
        for layer in &project.layers {
            if !layer.is_active(frame_no) {
                continue;
            }
            let opacity = layer.opacity_at(frame_no);
            if opacity <= 0.0 {
                continue;
            }
            let offset = layer.offset_at(frame_no, project.fps);
            let pos_x = (layer.position.x + offset.x) * width as f32;
            let pos_y = (layer.position.y + offset.y) * height as f32;
            let size_scale = layer.scale_at(frame_no, project.fps);
            match &layer.kind {
                LayerKind::Rect { color } => {
                    let size = layer.size.unwrap_or(Vec2::new(0.1, 0.1));
                    fill_rect(
                        frame,
                        width,
                        height,
                        pos_x.round() as i32,
                        pos_y.round() as i32,
                        (size.x * width as f32 * size_scale).round() as i32,
                        (size.y * height as f32 * size_scale).round() as i32,
                        *color,
                        opacity,
                    );
                }
                LayerKind::Image { .. } => {
                    if let Some(image) = self.images.get(&layer.id).cloned() {
                        let size = layer.size.unwrap_or(Vec2::new(0.2, 0.2));
                        blit_image_scaled(
                            frame,
                            width,
                            height,
                            &image,
                            pos_x.round() as i32,
                            pos_y.round() as i32,
                            (size.x * width as f32 * size_scale).round().max(1.0) as u32,
                            (size.y * height as f32 * size_scale).round().max(1.0) as u32,
                            opacity,
                        );
                    }
                }
                LayerKind::Text {
                    text,
                    font_size_px,
                    color,
                    bold,
                    align,
                } => {
                    let font_size = font_size_px * scale * size_scale;
                    let max_width = layer
                        .size
                        .map(|s| s.x * width as f32)
                        .unwrap_or(width as f32 * 0.92);
                    let key = format!(
                        "text|{text}|{font_size:.1}|{bold}|{align:?}|{max_width:.0}|{color:?}"
                    );
                    let (text, color, bold, align) = (text.clone(), *color, *bold, *align);
                    let sprite = self.cached_sprite(key, |this| {
                        this.text_engine().render_text_sprite(
                            &[(text, color)],
                            font_size,
                            bold,
                            align,
                            max_width,
                            Some((SrgbColor::new(0, 0, 0, 200), 1.5 * scale)),
                            Some((
                                SrgbColor::new(0, 0, 0, 160),
                                Vec2::new(2.0 * scale, 2.0 * scale),
                            )),
                            None,
                        )
                    });
                    let x = match align {
                        TextAlign::Left => pos_x,
                        TextAlign::Center => pos_x - sprite.width as f32 / 2.0,
                        TextAlign::Right => pos_x - sprite.width as f32,
                    };
                    blit_sprite(
                        frame,
                        width,
                        height,
                        &sprite,
                        x.round() as i32,
                        pos_y.round() as i32,
                        opacity,
                    );
                }
                LayerKind::LowerThird {
                    title,
                    subtitle,
                    accent,
                    background,
                    text_color,
                    font_size_px,
                } => {
                    let size = layer.size.unwrap_or(Vec2::new(0.62, 0.16));
                    let panel_w = (size.x * width as f32 * size_scale).round().max(1.0) as u32;
                    let panel_h = (size.y * height as f32 * size_scale).round().max(1.0) as u32;
                    let key = format!(
                        "lower|{title}|{subtitle:?}|{panel_w}x{panel_h}|{font_size_px:.1}|{accent:?}|{background:?}|{text_color:?}"
                    );
                    let (title, subtitle, accent, background, text_color, font_size_px) = (
                        title.clone(),
                        subtitle.clone(),
                        *accent,
                        *background,
                        *text_color,
                        *font_size_px,
                    );
                    let sprite = self.cached_sprite(key, |this| {
                        this.render_lower_third(
                            &title,
                            subtitle.as_deref(),
                            accent,
                            background,
                            text_color,
                            font_size_px * scale,
                            panel_w,
                            panel_h,
                            scale,
                        )
                    });
                    blit_sprite(
                        frame,
                        width,
                        height,
                        &sprite,
                        pos_x.round() as i32,
                        pos_y.round() as i32,
                        opacity,
                    );
                }
            }
        }

        self.apply_subtitles(frame, width, height, project, frame_no, scale);

        for transition in &project.transitions {
            apply_transition(frame, width, height, transition, frame_no);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_lower_third(
        &mut self,
        title: &str,
        subtitle: Option<&str>,
        accent: SrgbColor,
        background: SrgbColor,
        text_color: SrgbColor,
        font_size: f32,
        panel_w: u32,
        panel_h: u32,
        scale: f32,
    ) -> Sprite {
        let mut sprite = Sprite::transparent(panel_w, panel_h);
        fill_rect(
            &mut sprite.rgba,
            panel_w,
            panel_h,
            0,
            0,
            panel_w as i32,
            panel_h as i32,
            background,
            1.0,
        );
        let accent_w = (6.0 * scale).round().max(2.0) as i32;
        fill_rect(
            &mut sprite.rgba,
            panel_w,
            panel_h,
            0,
            0,
            accent_w,
            panel_h as i32,
            accent,
            1.0,
        );
        let text_x = accent_w + (14.0 * scale).round() as i32;
        let max_text_w = (panel_w as i32 - text_x - 10).max(10) as f32;
        let title_sprite = self.text_engine().render_text_sprite(
            &[(title.to_string(), text_color)],
            font_size,
            true,
            TextAlign::Left,
            max_text_w,
            None,
            None,
            None,
        );
        let mut y = (panel_h as i32 - title_sprite.height as i32) / 2;
        if subtitle.is_some() {
            y = (2.0 * scale).round() as i32;
        }
        blit_sprite(
            &mut sprite.rgba,
            panel_w,
            panel_h,
            &title_sprite,
            text_x,
            y,
            1.0,
        );
        if let Some(subtitle) = subtitle {
            let sub_sprite = self.text_engine().render_text_sprite(
                &[(subtitle.to_string(), text_color)],
                font_size * 0.72,
                false,
                TextAlign::Left,
                max_text_w,
                None,
                None,
                None,
            );
            blit_sprite(
                &mut sprite.rgba,
                panel_w,
                panel_h,
                &sub_sprite,
                text_x,
                y + title_sprite.height as i32 - (8.0 * scale).round() as i32,
                1.0,
            );
        }
        sprite
    }

    fn apply_subtitles(
        &mut self,
        frame: &mut [u8],
        width: u32,
        height: u32,
        project: &Project,
        frame_no: u64,
        scale: f32,
    ) {
        if self.cues.is_empty() {
            return;
        }
        let seconds = frame_no as f64 / project.fps.max(1) as f64;
        let Some((cue_index, cue)) = self
            .cues
            .iter()
            .enumerate()
            .find(|(_, cue)| cue.is_active_at(seconds))
            .map(|(index, cue)| (index, cue.clone()))
        else {
            return;
        };
        let style: SubtitleStyle = project.subtitle_style.clone().unwrap_or_default();
        let active_word = cue.active_word(seconds);
        let key = format!(
            "sub|{cue_index}|{active_word:?}|{:.1}|{scale:.3}|{style:?}",
            style.font_size_px
        );
        let sprite = self.cached_sprite(key, |this| {
            let spans = karaoke_spans(&cue, seconds, style.color, style.highlight_color);
            this.text_engine().render_text_sprite(
                &spans,
                style.font_size_px * scale,
                style.bold,
                style.align,
                width as f32 * style.max_width_fraction,
                Some((style.outline_color, style.outline_width_px * scale)),
                Some((
                    style.shadow_color,
                    Vec2::new(
                        style.shadow_offset_px.x * scale,
                        style.shadow_offset_px.y * scale,
                    ),
                )),
                Some((style.background, style.padding_px * scale)),
            )
        });
        let margin = style.margin_px * scale;
        let x = match style.align {
            TextAlign::Left => margin,
            TextAlign::Center => (width as f32 - sprite.width as f32) / 2.0,
            TextAlign::Right => width as f32 - margin - sprite.width as f32,
        };
        let y = match style.position {
            SubtitlePosition::Bottom => height as f32 - margin - sprite.height as f32,
            SubtitlePosition::Top => margin,
        };
        blit_sprite(
            frame,
            width,
            height,
            &sprite,
            x.round() as i32,
            y.round() as i32,
            1.0,
        );
    }
}

/// Deterministic per-pixel hash in [0, 1) for dissolve.
fn pixel_hash(x: u32, y: u32) -> f32 {
    let mut z = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Blend an incoming scene frame over the outgoing scene frame for
/// a cross-scene transition. `progress` 0 = outgoing only, 1 =
/// incoming only. Pure function of the two frames + progress.
pub fn blend_cross_scene(
    frame: &mut [u8],
    incoming: &[u8],
    width: u32,
    height: u32,
    kind: CrossTransitionKind,
    progress: f32,
    direction: SlideDirection,
) {
    let progress = progress.clamp(0.0, 1.0);
    if progress <= 0.0 || frame.len() != incoming.len() {
        return;
    }
    if progress >= 1.0 {
        frame.copy_from_slice(incoming);
        return;
    }
    match kind {
        CrossTransitionKind::Fade => {
            for (dst, src) in frame.chunks_exact_mut(4).zip(incoming.chunks_exact(4)) {
                for channel in 0..4 {
                    dst[channel] = (dst[channel] as f32 * (1.0 - progress)
                        + src[channel] as f32 * progress)
                        .round() as u8;
                }
            }
        }
        CrossTransitionKind::Dissolve => {
            for y in 0..height {
                for x in 0..width {
                    if pixel_hash(x, y) < progress {
                        let index = ((y * width + x) * 4) as usize;
                        frame[index..index + 4].copy_from_slice(&incoming[index..index + 4]);
                    }
                }
            }
        }
        CrossTransitionKind::Wipe => {
            for y in 0..height {
                for x in 0..width {
                    let fraction = match direction {
                        SlideDirection::Left => x as f32 / width.max(1) as f32,
                        SlideDirection::Right => 1.0 - x as f32 / width.max(1) as f32,
                        SlideDirection::Top => y as f32 / height.max(1) as f32,
                        SlideDirection::Bottom => 1.0 - y as f32 / height.max(1) as f32,
                    };
                    if fraction < progress {
                        let index = ((y * width + x) * 4) as usize;
                        frame[index..index + 4].copy_from_slice(&incoming[index..index + 4]);
                    }
                }
            }
        }
        CrossTransitionKind::Slide => {
            // Incoming slides in from the direction edge, pushing
            // the outgoing frame out the opposite side.
            let outgoing = frame.to_vec();
            let shift_x = (progress * width as f32).round() as i32;
            let shift_y = (progress * height as f32).round() as i32;
            for y in 0..height as i32 {
                for x in 0..width as i32 {
                    let dst = ((y as u32 * width + x as u32) * 4) as usize;
                    let (src, sx, sy) = match direction {
                        SlideDirection::Left => {
                            if x < shift_x {
                                (incoming, x + (width as i32 - shift_x), y)
                            } else {
                                (outgoing.as_slice(), x - shift_x, y)
                            }
                        }
                        SlideDirection::Right => {
                            if x >= width as i32 - shift_x {
                                (incoming, x - (width as i32 - shift_x), y)
                            } else {
                                (outgoing.as_slice(), x + shift_x, y)
                            }
                        }
                        SlideDirection::Top => {
                            if y < shift_y {
                                (incoming, x, y + (height as i32 - shift_y))
                            } else {
                                (outgoing.as_slice(), x, y - shift_y)
                            }
                        }
                        SlideDirection::Bottom => {
                            if y >= height as i32 - shift_y {
                                (incoming, x, y - (height as i32 - shift_y))
                            } else {
                                (outgoing.as_slice(), x, y + shift_y)
                            }
                        }
                    };
                    let src_index = ((sy as u32 * width + sx as u32) * 4) as usize;
                    frame[dst..dst + 4].copy_from_slice(&src[src_index..src_index + 4]);
                }
            }
        }
        CrossTransitionKind::Zoom => {
            // Incoming grows from 70% to full frame over the
            // outgoing scene.
            let outgoing = frame.to_vec();
            let zoom = 0.7 + 0.3 * progress;
            let cx = width as f32 / 2.0;
            let cy = height as f32 / 2.0;
            for y in 0..height {
                for x in 0..width {
                    let dst = ((y * width + x) * 4) as usize;
                    let sx = cx + (x as f32 - cx) / zoom;
                    let sy = cy + (y as f32 - cy) / zoom;
                    let inside = sx >= 0.0
                        && sy >= 0.0
                        && sx < width as f32
                        && sy < height as f32
                        && (x as f32 - cx).abs() <= cx * zoom
                        && (y as f32 - cy).abs() <= cy * zoom;
                    if inside {
                        let src_index = ((sy as u32 * width + sx as u32) * 4) as usize;
                        // Crossfade the zooming layer in as well so
                        // the start of the transition is not a pop.
                        for channel in 0..4 {
                            frame[dst + channel] = (outgoing[dst + channel] as f32
                                * (1.0 - progress)
                                + incoming[src_index + channel] as f32 * progress)
                                .round() as u8;
                        }
                    }
                }
            }
        }
    }
}

/// Render one global frame of any project (single- or multi-scene)
/// including overlays/subtitles and cross-scene transition blends.
/// This is the one frame path CLI, editor bridge, session, and MCP
/// all share, so preview == export at every frame. Compositors are
/// cached per scene index in `compositors`.
#[allow(clippy::too_many_arguments)]
pub fn render_global_frame(
    renderer: &rm_render::Renderer,
    assets: &rm_render::LoadedAssets,
    compositors: &mut HashMap<usize, Compositor>,
    project: &Project,
    project_dir: &Path,
    frame: u64,
    width: u32,
    height: u32,
) -> Result<rm_render::RenderedFrame, String> {
    #[allow(clippy::too_many_arguments)]
    fn render_scene(
        renderer: &rm_render::Renderer,
        assets: &rm_render::LoadedAssets,
        compositors: &mut HashMap<usize, Compositor>,
        scene_project: &Project,
        scene_index: usize,
        project_dir: &Path,
        local_frame: u64,
        width: u32,
        height: u32,
    ) -> Result<rm_render::RenderedFrame, String> {
        let mut rendered = renderer
            .render_frame_with_assets(scene_project, assets, local_frame, width, height)
            .map_err(|e| e.to_string())?;
        if Compositor::has_overlays(scene_project) {
            if let std::collections::hash_map::Entry::Vacant(entry) = compositors.entry(scene_index)
            {
                let compositor =
                    Compositor::new(scene_project, project_dir).map_err(|e| e.to_string())?;
                entry.insert(compositor);
            }
            if let Some(compositor) = compositors.get_mut(&scene_index) {
                compositor.apply(
                    &mut rendered.rgba,
                    width,
                    height,
                    scene_project,
                    local_frame,
                );
            }
        }
        Ok(rendered)
    }

    if !project.is_multi_scene() {
        return render_scene(
            renderer,
            assets,
            compositors,
            project,
            0,
            project_dir,
            frame,
            width,
            height,
        );
    }
    let location = project.locate_frame(frame);
    let scene_project = project.materialize_scene(location.scene_index);
    let mut rendered = render_scene(
        renderer,
        assets,
        compositors,
        &scene_project,
        location.scene_index,
        project_dir,
        location.local_frame,
        width,
        height,
    )?;
    if let Some(transition) = location.transition {
        let next_project = project.materialize_scene(transition.next_scene);
        let incoming = render_scene(
            renderer,
            assets,
            compositors,
            &next_project,
            transition.next_scene,
            project_dir,
            transition.next_local_frame,
            width,
            height,
        )?;
        blend_cross_scene(
            &mut rendered.rgba,
            &incoming.rgba,
            width,
            height,
            transition.kind,
            transition.progress,
            transition.direction,
        );
    }
    Ok(rendered)
}

/// Apply one scene-boundary transition to a frame. Reveal progress
/// comes from rm-core (`Transition::reveal_at`): 0 = covered by the
/// transition color, 1 = scene fully visible.
pub fn apply_transition(
    frame: &mut [u8],
    width: u32,
    height: u32,
    transition: &Transition,
    frame_no: u64,
) {
    let reveal = transition.reveal_at(frame_no);
    if reveal >= 1.0 {
        return;
    }
    let covered = 1.0 - reveal;
    let color = transition.color;
    match transition.kind {
        TransitionKind::FadeIn | TransitionKind::FadeOut => {
            for pixel in frame.chunks_exact_mut(4) {
                blend_pixel(pixel, color, covered);
            }
        }
        TransitionKind::DissolveIn | TransitionKind::DissolveOut => {
            for y in 0..height {
                for x in 0..width {
                    if pixel_hash(x, y) < covered {
                        let index = ((y * width + x) * 4) as usize;
                        frame[index] = color.r;
                        frame[index + 1] = color.g;
                        frame[index + 2] = color.b;
                        frame[index + 3] = 255;
                    }
                }
            }
        }
        TransitionKind::WipeIn | TransitionKind::WipeOut => {
            for y in 0..height {
                for x in 0..width {
                    let fraction = match transition.direction {
                        SlideDirection::Left => x as f32 / width.max(1) as f32,
                        SlideDirection::Right => 1.0 - x as f32 / width.max(1) as f32,
                        SlideDirection::Top => y as f32 / height.max(1) as f32,
                        SlideDirection::Bottom => 1.0 - y as f32 / height.max(1) as f32,
                    };
                    // Covered region grows from the opposite edge
                    // as reveal shrinks.
                    if fraction > reveal {
                        let index = ((y * width + x) * 4) as usize;
                        frame[index] = color.r;
                        frame[index + 1] = color.g;
                        frame[index + 2] = color.b;
                        frame[index + 3] = 255;
                    }
                }
            }
        }
        TransitionKind::SlideIn | TransitionKind::SlideOut => {
            let source = frame.to_vec();
            let (dx, dy) = match transition.direction {
                SlideDirection::Left => ((covered * width as f32).round() as i32, 0),
                SlideDirection::Right => (-(covered * width as f32).round() as i32, 0),
                SlideDirection::Top => (0, (covered * height as f32).round() as i32),
                SlideDirection::Bottom => (0, -(covered * height as f32).round() as i32),
            };
            for y in 0..height as i32 {
                for x in 0..width as i32 {
                    let sx = x - dx;
                    let sy = y - dy;
                    let dst = ((y as u32 * width + x as u32) * 4) as usize;
                    if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
                        frame[dst] = color.r;
                        frame[dst + 1] = color.g;
                        frame[dst + 2] = color.b;
                        frame[dst + 3] = 255;
                    } else {
                        let src = ((sy as u32 * width + sx as u32) * 4) as usize;
                        frame[dst..dst + 4].copy_from_slice(&source[src..src + 4]);
                    }
                }
            }
        }
        TransitionKind::ZoomIn | TransitionKind::ZoomOut => {
            let source = frame.to_vec();
            // ZoomIn: scene grows 0.7 -> 1.0 as it reveals.
            // ZoomOut: scene grows 1.0 -> 1.3 as it covers.
            let zoom = if transition.kind.is_in() {
                0.7 + 0.3 * reveal
            } else {
                1.0 + 0.3 * covered
            };
            let cx = width as f32 / 2.0;
            let cy = height as f32 / 2.0;
            for y in 0..height {
                for x in 0..width {
                    let sx = cx + (x as f32 - cx) / zoom;
                    let sy = cy + (y as f32 - cy) / zoom;
                    let dst = ((y * width + x) * 4) as usize;
                    if sx < 0.0 || sy < 0.0 || sx >= width as f32 || sy >= height as f32 {
                        frame[dst] = color.r;
                        frame[dst + 1] = color.g;
                        frame[dst + 2] = color.b;
                        frame[dst + 3] = 255;
                    } else {
                        let src = ((sy as u32 * width + sx as u32) * 4) as usize;
                        frame[dst..dst + 4].copy_from_slice(&source[src..src + 4]);
                    }
                }
            }
            if transition.kind.is_in() {
                // Fade the uncovered margin in with the zoom.
                for pixel in frame.chunks_exact_mut(4) {
                    blend_pixel(pixel, color, covered * 0.5);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_frame(width: u32, height: u32, rgba: [u8; 4]) -> Vec<u8> {
        rgba.repeat((width * height) as usize)
    }

    #[test]
    fn blend_math() {
        let mut pixel = [0u8, 0, 0, 255];
        blend_pixel(&mut pixel, SrgbColor::WHITE, 0.5);
        assert_eq!(pixel, [128, 128, 128, 255]);
        blend_pixel(&mut pixel, SrgbColor::new(255, 0, 0, 0), 1.0);
        assert_eq!(pixel, [128, 128, 128, 255], "transparent color is a no-op");
    }

    #[test]
    fn layer_ordering_later_wins() {
        let project = Project::from_ron(
            r#"(
                format_version: 3, name: "t", width: 64, height: 64,
                fps: 30, duration_frames: 30,
                layers: [
                    (id: "a", duration_frames: 30,
                     position: (x: 0.0, y: 0.0), size: Some((x: 1.0, y: 1.0)),
                     kind: Rect(color: (r: 255, g: 0, b: 0))),
                    (id: "b", duration_frames: 30,
                     position: (x: 0.5, y: 0.0), size: Some((x: 0.5, y: 1.0)),
                     kind: Rect(color: (r: 0, g: 0, b: 255))),
                ],
            )"#,
        )
        .expect("project");
        let mut compositor = Compositor::new(&project, Path::new(".")).expect("compositor");
        let mut frame = solid_frame(64, 64, [0, 0, 0, 255]);
        compositor.apply(&mut frame, 64, 64, &project, 0);
        assert_eq!(&frame[0..4], &[255, 0, 0, 255], "left half red");
        let right = (32 * 4) as usize;
        assert_eq!(
            &frame[right..right + 4],
            &[0, 0, 255, 255],
            "right half blue"
        );
    }

    #[test]
    fn transition_endpoints() {
        let fade_in = Transition {
            uid: String::new(),
            kind: TransitionKind::FadeIn,
            start_frame: 0,
            duration_frames: 20,
            color: SrgbColor::BLACK,
            direction: SlideDirection::Left,
        };
        let mut frame = solid_frame(16, 16, [200, 100, 50, 255]);
        apply_transition(&mut frame, 16, 16, &fade_in, 0);
        assert_eq!(&frame[0..4], &[0, 0, 0, 255], "fully covered at start");
        let mut frame = solid_frame(16, 16, [200, 100, 50, 255]);
        apply_transition(&mut frame, 16, 16, &fade_in, 20);
        assert_eq!(&frame[0..4], &[200, 100, 50, 255], "fully revealed at end");
        let mut frame = solid_frame(16, 16, [200, 100, 50, 255]);
        apply_transition(&mut frame, 16, 16, &fade_in, 10);
        assert!(frame[0] > 0 && frame[0] < 200, "mid-fade blends");

        for kind in [
            TransitionKind::DissolveIn,
            TransitionKind::WipeIn,
            TransitionKind::SlideIn,
            TransitionKind::ZoomIn,
        ] {
            let transition = Transition {
                kind,
                ..fade_in.clone()
            };
            let mut frame = solid_frame(32, 32, [200, 100, 50, 255]);
            apply_transition(&mut frame, 32, 32, &transition, 20);
            assert!(
                frame.chunks_exact(4).all(|p| p == [200, 100, 50, 255]),
                "{kind:?} fully revealed at end"
            );
            let mut frame = solid_frame(32, 32, [200, 100, 50, 255]);
            apply_transition(&mut frame, 32, 32, &transition, 10);
            assert!(
                frame.chunks_exact(4).any(|p| p != [200, 100, 50, 255]),
                "{kind:?} changes pixels mid-transition"
            );
        }
    }

    #[test]
    fn bangla_conjuncts_shape_not_tofu() {
        let mut engine = TextEngine::new(None);
        // স্কুল = স + ্ + ক + ু + ল (5 codepoints). Real shaping
        // forms the স্ক conjunct: fewer glyphs than codepoints, no
        // .notdef (0), and glyph ids that are not the naive cmap
        // mapping of each codepoint.
        let word = "স্কুল";
        let shaped = engine.shaped_glyph_ids(word, 32.0, true);
        assert!(!shaped.is_empty(), "shaped glyphs exist");
        assert!(
            !shaped.contains(&0),
            "no .notdef tofu in {word}: {shaped:?}"
        );
        assert!(
            shaped.len() < word.chars().count(),
            "conjunct shaping reduces glyph count: {} glyphs for {} codepoints",
            shaped.len(),
            word.chars().count()
        );
        let font = swash::FontRef::from_index(NOTO_BENGALI_BOLD, 0).expect("bundled font");
        let cmap_ids: Vec<u16> = word.chars().map(|c| font.charmap().map(c)).collect();
        assert_ne!(shaped, cmap_ids, "shaped ids differ from 1:1 cmap mapping");

        for word in ["ক্ষমা", "বিশ্বাস", "বন্ধু", "শিয়ালের গল্প"]
        {
            let shaped = engine.shaped_glyph_ids(word, 32.0, true);
            assert!(
                !shaped.contains(&0),
                "no .notdef tofu in {word}: {shaped:?}"
            );
        }
        // English shapes through the Latin face, also no tofu.
        let shaped = engine.shaped_glyph_ids("The forest is beautiful", 32.0, false);
        assert!(!shaped.contains(&0));
    }

    #[test]
    fn subtitle_sprite_renders_bangla_pixels() {
        let mut engine = TextEngine::new(None);
        let style = SubtitleStyle {
            bold: true,
            ..SubtitleStyle::default()
        };
        let sprite = engine.render_text_sprite(
            &[("আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".to_string(), style.color)],
            style.font_size_px,
            style.bold,
            style.align,
            640.0 * style.max_width_fraction,
            Some((style.outline_color, style.outline_width_px)),
            Some((style.shadow_color, style.shadow_offset_px)),
            Some((style.background, style.padding_px)),
        );
        assert!(sprite.width > 100, "subtitle has width: {}", sprite.width);
        assert!(sprite.height > 20, "subtitle has height: {}", sprite.height);
        assert!(
            sprite.opaque_pixel_count() > 1000,
            "subtitle draws real pixels (background + glyphs)"
        );
        // White-ish glyph pixels exist over the dark background box.
        let bright = sprite
            .rgba
            .chunks_exact(4)
            .filter(|p| p[0] > 200 && p[1] > 200 && p[2] > 200)
            .count();
        assert!(bright > 100, "glyph pixels present: {bright}");
    }

    #[test]
    fn centered_text_is_not_clipped_in_sprite() {
        // Regression: cosmic-text centers inside the buffer width;
        // the sprite must shift drawing back or the right side of
        // centered subtitles/title clips off.
        let mut engine = TextEngine::new(None);
        let sprite = engine.render_text_sprite(
            &[("আমি স্কুলে যাচ্ছি, বিশ্বাস করো!".to_string(), SrgbColor::WHITE)],
            27.0,
            true,
            TextAlign::Center,
            640.0 * 0.92,
            Some((SrgbColor::BLACK, 2.0)),
            None,
            Some((SrgbColor::new(0, 0, 0, 140), 10.0)),
        );
        let mut min_x = sprite.width;
        let mut max_x = 0u32;
        for y in 0..sprite.height {
            for x in 0..sprite.width {
                let i = ((y * sprite.width + x) * 4) as usize;
                if sprite.rgba[i] > 200 && sprite.rgba[i + 1] > 200 {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                }
            }
        }
        assert!(max_x > min_x, "glyph pixels found");
        let left_margin = min_x as i32;
        let right_margin = sprite.width as i32 - 1 - max_x as i32;
        assert!(
            (left_margin - right_margin).abs() <= 6,
            "centered glyphs roughly symmetric: left {left_margin}, right {right_margin}, sprite {}",
            sprite.width
        );
    }

    #[test]
    fn karaoke_spans_highlight_active_word() {
        let cue = Cue {
            start_seconds: 1.0,
            end_seconds: 4.0,
            text: "আমি স্কুলে যাচ্ছি".into(),
            language: "bn".into(),
            words: vec![
                subtitles::WordCue {
                    text: "আমি".into(),
                    start_seconds: 1.0,
                    end_seconds: 2.0,
                },
                subtitles::WordCue {
                    text: "স্কুলে".into(),
                    start_seconds: 2.0,
                    end_seconds: 3.0,
                },
                subtitles::WordCue {
                    text: "যাচ্ছি".into(),
                    start_seconds: 3.0,
                    end_seconds: 4.0,
                },
            ],
        };
        let spans = karaoke_spans(
            &cue,
            2.5,
            SrgbColor::WHITE,
            SrgbColor::new(255, 210, 64, 255),
        );
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[1].0, "স্কুলে");
        assert_eq!(spans[1].1, SrgbColor::new(255, 210, 64, 255));
        let joined: String = spans.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(joined, cue.text);
        // Outside word timings: single normal span.
        let spans = karaoke_spans(&cue, 0.5, SrgbColor::WHITE, SrgbColor::BLACK);
        assert_eq!(spans.len(), 1);
    }

    #[test]
    fn cross_scene_blends_endpoints_and_midpoints() {
        let outgoing = [0u8, 0, 0, 255].repeat(16);
        let incoming = [200u8, 100, 50, 255].repeat(16);
        for kind in [
            CrossTransitionKind::Fade,
            CrossTransitionKind::Dissolve,
            CrossTransitionKind::Slide,
            CrossTransitionKind::Wipe,
            CrossTransitionKind::Zoom,
        ] {
            let mut frame = outgoing.clone();
            blend_cross_scene(&mut frame, &incoming, 4, 4, kind, 0.0, SlideDirection::Left);
            assert_eq!(frame, outgoing, "{kind:?} at 0");
            blend_cross_scene(&mut frame, &incoming, 4, 4, kind, 1.0, SlideDirection::Left);
            assert_eq!(frame, incoming, "{kind:?} at 1");
        }
        // Fade midpoint is the channel average.
        let mut frame = outgoing.clone();
        blend_cross_scene(
            &mut frame,
            &incoming,
            4,
            4,
            CrossTransitionKind::Fade,
            0.5,
            SlideDirection::Left,
        );
        assert_eq!(&frame[0..4], &[100, 50, 25, 255]);
        // Wipe at 0.5 reveals the left half (direction Left).
        let mut frame = outgoing.clone();
        blend_cross_scene(
            &mut frame,
            &incoming,
            4,
            4,
            CrossTransitionKind::Wipe,
            0.5,
            SlideDirection::Left,
        );
        assert_eq!(frame[0], 200);
        assert_eq!(frame[3 * 4], 0);
        // Dissolve is deterministic and partial at 0.5.
        let mut a = outgoing.clone();
        let mut b = outgoing.clone();
        blend_cross_scene(
            &mut a,
            &incoming,
            4,
            4,
            CrossTransitionKind::Dissolve,
            0.5,
            SlideDirection::Left,
        );
        blend_cross_scene(
            &mut b,
            &incoming,
            4,
            4,
            CrossTransitionKind::Dissolve,
            0.5,
            SlideDirection::Left,
        );
        assert_eq!(a, b);
        let revealed = a.chunks_exact(4).filter(|px| px[0] == 200).count();
        assert!(revealed > 0 && revealed < 16, "revealed {revealed}");
    }
}
