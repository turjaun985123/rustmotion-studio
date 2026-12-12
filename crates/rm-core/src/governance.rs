//! Resource governance for rendering and export (Phase 6).
//!
//! Frame rendering itself is sequential by design: one frame is in
//! flight at a time and is streamed to disk as PNG, so a long video
//! never accumulates in RAM. The governed knobs are therefore:
//!
//! * `workers` — bounds parallel work that does exist: FFmpeg
//!   encoder threads, and the recommended maximum number of
//!   distributed chunk jobs to run concurrently (recorded in logs
//!   and manifests; the workflow matrix itself is the scheduler).
//! * `memory_budget_mb` — a hard, checked budget. The estimated
//!   per-frame working set (RGBA + depth + padded readback, times
//!   the buffers the renderer/compositor hold) must fit inside it
//!   or the run is rejected before rendering starts — never a
//!   silent clamp, never a panic.
//! * `profile` — `standard` or `low-resource`. Low-resource targets
//!   the ~6-8 GiB RAM class of machine: 2 workers, a 1536 MiB
//!   budget, and a 1280x720 resolution cap (exceeding it is an
//!   error with guidance, not a silent downscale).
//!
//! Precedence: CLI flags > environment (`RUSTMOTION_PROFILE`,
//! `RUSTMOTION_WORKERS`, `RUSTMOTION_MEMORY_BUDGET_MB`) > config
//! file (`rustmotion.toml`, simple `key = value` lines) > defaults.

use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ResourceProfile {
    Standard,
    LowResource,
}

impl ResourceProfile {
    pub fn parse(text: &str) -> Result<Self, GovernanceError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "standard" => Ok(Self::Standard),
            "low-resource" | "low_resource" | "low" => Ok(Self::LowResource),
            other => Err(GovernanceError::Invalid(format!(
                "unknown resource profile '{other}'; expected 'standard' or 'low-resource'"
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::LowResource => "low-resource",
        }
    }

    fn default_workers(self) -> usize {
        match self {
            Self::Standard => 4,
            Self::LowResource => 2,
        }
    }

    fn default_memory_budget_mb(self) -> u64 {
        match self {
            Self::Standard => 4096,
            Self::LowResource => 1536,
        }
    }

    /// Resolution cap for the profile, if any.
    pub fn max_resolution(self) -> Option<(u32, u32)> {
        match self {
            Self::Standard => None,
            Self::LowResource => Some((1280, 720)),
        }
    }
}

#[derive(Debug, Error, PartialEq)]
pub enum GovernanceError {
    #[error("{0}")]
    Invalid(String),
}

/// Partial settings from one source (flags, env, or config file).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ResourceSettings {
    pub profile: Option<ResourceProfile>,
    pub workers: Option<usize>,
    pub memory_budget_mb: Option<u64>,
}

impl ResourceSettings {
    /// Read settings from environment variables. Invalid values are
    /// errors, never ignored.
    pub fn from_env() -> Result<Self, GovernanceError> {
        Self::from_env_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_env_lookup(
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, GovernanceError> {
        let mut settings = ResourceSettings::default();
        if let Some(value) = lookup("RUSTMOTION_PROFILE") {
            settings.profile = Some(ResourceProfile::parse(&value)?);
        }
        if let Some(value) = lookup("RUSTMOTION_WORKERS") {
            settings.workers = Some(parse_usize("RUSTMOTION_WORKERS", &value)?);
        }
        if let Some(value) = lookup("RUSTMOTION_MEMORY_BUDGET_MB") {
            settings.memory_budget_mb = Some(parse_u64("RUSTMOTION_MEMORY_BUDGET_MB", &value)?);
        }
        Ok(settings)
    }

    /// Parse the simple `key = value` config file format
    /// (`profile`, `workers`, `memory_budget_mb`; `#` comments).
    /// Unknown keys are errors so typos cannot silently do nothing.
    pub fn from_config_text(text: &str) -> Result<Self, GovernanceError> {
        let mut settings = ResourceSettings::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(|| {
                GovernanceError::Invalid(format!(
                    "config line {} is not key = value: '{line}'",
                    index + 1
                ))
            })?;
            let key = key.trim();
            let value = value.trim().trim_matches('"');
            match key {
                "profile" => settings.profile = Some(ResourceProfile::parse(value)?),
                "workers" => settings.workers = Some(parse_usize("workers", value)?),
                "memory_budget_mb" => {
                    settings.memory_budget_mb = Some(parse_u64("memory_budget_mb", value)?)
                }
                other => {
                    return Err(GovernanceError::Invalid(format!(
                    "unknown config key '{other}'; expected profile, workers, or memory_budget_mb"
                )))
                }
            }
        }
        Ok(settings)
    }

    fn overlay(&mut self, higher: &ResourceSettings) {
        if higher.profile.is_some() {
            self.profile = higher.profile;
        }
        if higher.workers.is_some() {
            self.workers = higher.workers;
        }
        if higher.memory_budget_mb.is_some() {
            self.memory_budget_mb = higher.memory_budget_mb;
        }
    }
}

fn parse_usize(name: &str, value: &str) -> Result<usize, GovernanceError> {
    value.trim().parse().map_err(|_| {
        GovernanceError::Invalid(format!("{name} must be a positive integer, got '{value}'"))
    })
}

fn parse_u64(name: &str, value: &str) -> Result<u64, GovernanceError> {
    value.trim().parse().map_err(|_| {
        GovernanceError::Invalid(format!("{name} must be a positive integer, got '{value}'"))
    })
}

/// Effective, validated limits for one run. Printed in every
/// render/export log and recorded in render manifests.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ResourceLimits {
    pub profile: ResourceProfile,
    pub workers: usize,
    pub memory_budget_mb: u64,
    /// Frame rendering is sequential (one frame in flight, streamed
    /// to disk); stated explicitly so nobody reads `workers` as
    /// frame parallelism that does not exist.
    pub frame_concurrency: usize,
}

impl ResourceLimits {
    /// Resolve flags > env > config > defaults and validate.
    pub fn resolve(
        flags: &ResourceSettings,
        env: &ResourceSettings,
        config: &ResourceSettings,
    ) -> Result<Self, GovernanceError> {
        let mut merged = ResourceSettings::default();
        merged.overlay(config);
        merged.overlay(env);
        merged.overlay(flags);
        let profile = merged.profile.unwrap_or(ResourceProfile::Standard);
        let limits = ResourceLimits {
            profile,
            workers: merged.workers.unwrap_or_else(|| profile.default_workers()),
            memory_budget_mb: merged
                .memory_budget_mb
                .unwrap_or_else(|| profile.default_memory_budget_mb()),
            frame_concurrency: 1,
        };
        limits.validate()?;
        Ok(limits)
    }

    pub fn validate(&self) -> Result<(), GovernanceError> {
        if self.workers == 0 || self.workers > 64 {
            return Err(GovernanceError::Invalid(format!(
                "workers must be between 1 and 64, got {}",
                self.workers
            )));
        }
        if !(128..=65536).contains(&self.memory_budget_mb) {
            return Err(GovernanceError::Invalid(format!(
                "memory budget must be between 128 and 65536 MiB, got {}",
                self.memory_budget_mb
            )));
        }
        Ok(())
    }

    /// Estimated bytes held per frame in flight: RGBA color, depth,
    /// padded readback staging, compositor overlay, and PNG encode
    /// buffers — 24 bytes/pixel is a deliberate over-estimate.
    pub fn estimated_frame_bytes(width: u32, height: u32) -> u64 {
        u64::from(width) * u64::from(height) * 24
    }

    /// Reject a render whose resolution breaks the profile cap or
    /// whose estimated frame working set exceeds the budget.
    /// Assets (models/textures/audio) also use memory, so the frame
    /// estimate may use at most half the budget.
    pub fn check_resolution(&self, width: u32, height: u32) -> Result<(), GovernanceError> {
        if width == 0 || height == 0 {
            return Err(GovernanceError::Invalid(
                "width/height must be positive".to_string(),
            ));
        }
        if let Some((max_w, max_h)) = self.profile.max_resolution() {
            if width > max_w || height > max_h {
                return Err(GovernanceError::Invalid(format!(
                    "resolution {width}x{height} exceeds the {} profile cap {max_w}x{max_h}; \
                     render at or below the cap, or use --profile standard",
                    self.profile.as_str()
                )));
            }
        }
        let frame_mb = Self::estimated_frame_bytes(width, height) / (1024 * 1024);
        if frame_mb * 2 > self.memory_budget_mb {
            return Err(GovernanceError::Invalid(format!(
                "estimated frame working set {frame_mb} MiB at {width}x{height} exceeds half \
                 the {} MiB memory budget; lower the resolution or raise \
                 --memory-budget-mb",
                self.memory_budget_mb
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(
        profile: Option<ResourceProfile>,
        workers: Option<usize>,
        memory: Option<u64>,
    ) -> ResourceSettings {
        ResourceSettings {
            profile,
            workers,
            memory_budget_mb: memory,
        }
    }

    #[test]
    fn defaults_are_standard_profile() {
        let limits = ResourceLimits::resolve(
            &ResourceSettings::default(),
            &ResourceSettings::default(),
            &ResourceSettings::default(),
        )
        .unwrap();
        assert_eq!(limits.profile, ResourceProfile::Standard);
        assert_eq!(limits.workers, 4);
        assert_eq!(limits.memory_budget_mb, 4096);
        assert_eq!(limits.frame_concurrency, 1);
    }

    #[test]
    fn precedence_flags_over_env_over_config() {
        let config = settings(Some(ResourceProfile::LowResource), Some(1), Some(512));
        let env = settings(None, Some(3), None);
        let flags = settings(None, None, Some(2048));
        let limits = ResourceLimits::resolve(&flags, &env, &config).unwrap();
        assert_eq!(limits.profile, ResourceProfile::LowResource);
        assert_eq!(limits.workers, 3);
        assert_eq!(limits.memory_budget_mb, 2048);
    }

    #[test]
    fn low_resource_defaults_are_capped() {
        let flags = settings(Some(ResourceProfile::LowResource), None, None);
        let limits = ResourceLimits::resolve(
            &flags,
            &ResourceSettings::default(),
            &ResourceSettings::default(),
        )
        .unwrap();
        assert_eq!(limits.workers, 2);
        assert_eq!(limits.memory_budget_mb, 1536);
        assert!(limits.check_resolution(1280, 720).is_ok());
        assert!(limits.check_resolution(1920, 1080).is_err());
    }

    #[test]
    fn invalid_values_are_rejected_not_clamped() {
        for bad in [
            settings(None, Some(0), None),
            settings(None, Some(65), None),
            settings(None, None, Some(64)),
            settings(None, None, Some(1_000_000)),
        ] {
            assert!(ResourceLimits::resolve(
                &bad,
                &ResourceSettings::default(),
                &ResourceSettings::default()
            )
            .is_err());
        }
        assert!(ResourceProfile::parse("turbo").is_err());
    }

    #[test]
    fn memory_budget_rejects_huge_frames() {
        let flags = settings(None, None, Some(128));
        let limits = ResourceLimits::resolve(
            &flags,
            &ResourceSettings::default(),
            &ResourceSettings::default(),
        )
        .unwrap();
        assert!(limits.check_resolution(3840, 2160).is_err());
        assert!(limits.check_resolution(640, 360).is_ok());
    }

    #[test]
    fn env_and_config_parsing() {
        let env = ResourceSettings::from_env_lookup(|key| match key {
            "RUSTMOTION_PROFILE" => Some("low-resource".to_string()),
            "RUSTMOTION_WORKERS" => Some("2".to_string()),
            _ => None,
        })
        .unwrap();
        assert_eq!(env.profile, Some(ResourceProfile::LowResource));
        assert_eq!(env.workers, Some(2));
        assert!(ResourceSettings::from_env_lookup(|_| Some("banana".to_string())).is_err());

        let config = ResourceSettings::from_config_text(
            "# comment\nprofile = \"low-resource\"\nworkers = 2\nmemory_budget_mb = 1024\n",
        )
        .unwrap();
        assert_eq!(config.memory_budget_mb, Some(1024));
        assert!(ResourceSettings::from_config_text("turbo = true").is_err());
        assert!(ResourceSettings::from_config_text("workers two").is_err());
    }
}
