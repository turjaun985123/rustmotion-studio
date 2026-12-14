//! Shader hot-reload in development mode (RM-0196).
//!
//! The legacy scene shader (the `SHADER` module in `lib.rs`,
//! entry points `vs_main`/`fs_main`) can be replaced at
//! runtime from a string or a file while hot-reload is
//! enabled. It is enabled by default in debug builds
//! (`debug_assertions`) and can be forced with
//! `RUSTMOTION_SHADER_HOT_RELOAD=1|0` or
//! `Renderer::set_shader_hot_reload_enabled`. In production
//! (disabled) the shader is immutable: reload attempts are a
//! typed `ProductionImmutable` error, never a silent no-op.
//!
//! A failed compile (WGSL errors from compilation info, or
//! pipeline validation errors caught in a wgpu error scope —
//! e.g. missing entry points or a bind-group layout
//! mismatch) keeps the previous pipelines untouched, so the
//! renderer keeps rendering the last good shader.
//!
//! Scope limit, stated plainly: this reloads the legacy
//! scene pipelines. The advanced PBR/post pipelines in
//! `advanced.rs` keep their embedded shaders; hot-reloading
//! those is not claimed here.

use std::path::Path;

/// Typed shader hot-reload failures.
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderReloadError {
    /// Hot-reload is disabled (production): shaders are
    /// immutable.
    ProductionImmutable,
    /// The new WGSL failed to compile or the rebuilt
    /// pipelines failed validation. The previous shader is
    /// still active.
    Compile { messages: Vec<String> },
    /// Reading the shader file failed.
    Io { path: String, message: String },
}

impl std::fmt::Display for ShaderReloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShaderReloadError::ProductionImmutable => write!(
                f,
                "shader hot-reload is disabled (production builds keep shaders immutable)"
            ),
            ShaderReloadError::Compile { messages } => {
                write!(
                    f,
                    "shader reload failed, previous shader kept: {}",
                    messages.join("; ")
                )
            }
            ShaderReloadError::Io { path, message } => {
                write!(f, "cannot read shader file {path}: {message}")
            }
        }
    }
}
impl std::error::Error for ShaderReloadError {}

/// Default hot-reload enablement: debug builds on, release
/// off, `RUSTMOTION_SHADER_HOT_RELOAD` overrides both ways.
pub(crate) fn hot_reload_default() -> bool {
    match std::env::var("RUSTMOTION_SHADER_HOT_RELOAD") {
        Ok(value) => matches!(value.trim(), "1" | "true" | "TRUE" | "yes"),
        Err(_) => cfg!(debug_assertions),
    }
}

impl crate::Renderer {
    pub fn shader_hot_reload_enabled(&self) -> bool {
        self.hot_reload_enabled.get()
    }

    /// Explicitly enable/disable hot-reload (dev tooling and
    /// tests). Disabling restores production immutability.
    pub fn set_shader_hot_reload_enabled(&self, enabled: bool) {
        self.hot_reload_enabled.set(enabled);
    }

    /// The WGSL source currently driving the legacy scene
    /// pipelines (embedded default or last successful reload).
    pub fn current_shader_source(&self) -> String {
        self.shader_source.borrow().clone()
    }

    /// Replace the legacy scene shader from WGSL source.
    /// Entry points must remain `vs_main`/`fs_main` with the
    /// existing bind-group layout (uniforms + base texture +
    /// sampler). On any failure the previous pipelines stay
    /// active.
    pub fn reload_shader(&self, wgsl: &str) -> Result<(), ShaderReloadError> {
        if !self.hot_reload_enabled.get() {
            return Err(ShaderReloadError::ProductionImmutable);
        }
        let scope = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let shader = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("rustmotion hot-reloaded shader"),
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
        let info = pollster::block_on(shader.get_compilation_info());
        let errors: Vec<String> = info
            .messages
            .iter()
            .filter(|message| message.message_type == wgpu::CompilationMessageType::Error)
            .map(|message| message.message.clone())
            .collect();
        if !errors.is_empty() {
            // Drain the scope so the validation error does not
            // leak into the caller's error handling.
            let _ = pollster::block_on(scope.pop());
            return Err(ShaderReloadError::Compile { messages: errors });
        }
        let pipelines = crate::build_legacy_pipelines(&self.device, &self.pipeline_layout, &shader);
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderReloadError::Compile {
                messages: vec![error.to_string()],
            });
        }
        let [pipeline, double_sided, blend, blend_double_sided, premul, premul_double_sided] =
            pipelines;
        self.pipeline.replace(pipeline);
        self.pipeline_double_sided.replace(double_sided);
        self.pipeline_blend.replace(blend);
        self.pipeline_blend_double_sided.replace(blend_double_sided);
        self.pipeline_premul.replace(premul);
        self.pipeline_premul_double_sided
            .replace(premul_double_sided);
        *self.shader_source.borrow_mut() = wgsl.to_string();
        Ok(())
    }

    /// Replace the legacy scene shader from a WGSL file on
    /// disk (the dev-mode edit-save-reload loop).
    pub fn reload_shader_from_file(&self, path: &Path) -> Result<(), ShaderReloadError> {
        if !self.hot_reload_enabled.get() {
            return Err(ShaderReloadError::ProductionImmutable);
        }
        let source = std::fs::read_to_string(path).map_err(|error| ShaderReloadError::Io {
            path: path.display().to_string(),
            message: error.to_string(),
        })?;
        self.reload_shader(&source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shot_compare::tests::simple_scene;
    use crate::{frame_hash, Renderer};

    fn renderer_or_skip() -> Option<Renderer> {
        match Renderer::new(true) {
            Ok(renderer) => Some(renderer),
            Err(error) => {
                eprintln!("skipping shader hot-reload GPU test: {error}");
                None
            }
        }
    }

    #[test]
    fn reload_success_failure_and_production_refusal() {
        let Some(renderer) = renderer_or_skip() else {
            return;
        };
        let project = simple_scene();
        renderer.set_shader_hot_reload_enabled(true);
        let baseline = renderer
            .render_frame(&project, 0, 96, 96)
            .expect("baseline");
        let baseline_hash = frame_hash(&baseline);
        let original = renderer.current_shader_source();
        assert!(original.contains("fn fs_main"));

        // Successful reload: red-tint the legacy fragment
        // output; pixels must change.
        let tinted = original.replace(
            "return vec4<f32>(albedo.rgb * lighting, albedo.a);",
            "return vec4<f32>(albedo.rgb * lighting * vec3<f32>(1.0, 0.2, 0.2), albedo.a);",
        );
        assert_ne!(tinted, original, "tint replacement must apply");
        renderer
            .reload_shader(&tinted)
            .expect("reload tinted shader");
        assert_eq!(renderer.current_shader_source(), tinted);
        let tinted_frame = renderer.render_frame(&project, 0, 96, 96).expect("tinted");
        assert_ne!(frame_hash(&tinted_frame), baseline_hash);

        // Failed compile keeps the previous (tinted) pipeline.
        let error = renderer
            .reload_shader("this is not wgsl @@@")
            .expect_err("invalid WGSL must fail");
        assert!(
            matches!(error, ShaderReloadError::Compile { .. }),
            "{error}"
        );
        assert_eq!(renderer.current_shader_source(), tinted);
        let after_failure = renderer
            .render_frame(&project, 0, 96, 96)
            .expect("after failure");
        assert_eq!(frame_hash(&after_failure), frame_hash(&tinted_frame));

        // Valid WGSL with wrong entry points also fails
        // validation and keeps the old pipeline.
        let wrong_entry =
            "@vertex fn other() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }";
        let error = renderer
            .reload_shader(wrong_entry)
            .expect_err("missing fs_main must fail");
        assert!(
            matches!(error, ShaderReloadError::Compile { .. }),
            "{error}"
        );
        let after_wrong = renderer
            .render_frame(&project, 0, 96, 96)
            .expect("after wrong entry");
        assert_eq!(frame_hash(&after_wrong), frame_hash(&tinted_frame));

        // Production immutability: typed refusal, no change.
        renderer.set_shader_hot_reload_enabled(false);
        assert_eq!(
            renderer.reload_shader(&original),
            Err(ShaderReloadError::ProductionImmutable)
        );
        assert_eq!(renderer.current_shader_source(), tinted);

        // File reload path (dev loop), then restore original.
        renderer.set_shader_hot_reload_enabled(true);
        let path = std::env::temp_dir().join(format!(
            "rustmotion-hot-reload-test-{}.wgsl",
            std::process::id()
        ));
        std::fs::write(&path, &original).expect("write shader file");
        renderer
            .reload_shader_from_file(&path)
            .expect("reload from file");
        let restored = renderer
            .render_frame(&project, 0, 96, 96)
            .expect("restored");
        assert_eq!(frame_hash(&restored), baseline_hash);
        let _ = std::fs::remove_file(&path);
        assert!(matches!(
            renderer.reload_shader_from_file(Path::new("/nonexistent/shader.wgsl")),
            Err(ShaderReloadError::Io { .. })
        ));
    }
}
