//! Dimension-surfaces pack: D08 import/export, D29 CLI surface,
//! and D30 web runtime surface descriptor models.
//!
//! Phase A write-all: not yet wired into `lib.rs`. Self-contained
//! (std + serde), no I/O.
//!
//! Grounding:
//! - D08: the studio already speaks glTF/GLB, OBJ, USDA, SVG,
//!   Lottie subsets, project RON, PNG sequences, MP4 and web
//!   bundles, with typed-unsupported rows instead of silent
//!   drops (Wave 18 asset matrix). This model makes loss
//!   reporting mandatory: every format row states fidelity,
//!   named losses, and round-trip verdict; `Lossless` with a
//!   non-empty loss list is a contradiction and rejected.
//! - D29: `rm-cli` is a clap subcommand tree (new/validate/
//!   render/preview/export/script/rig/anim/...). A CLI surface
//!   descriptor must be kebab-case, offer `--json`
//!   machine-readable output, document exit codes, and offer
//!   `--dry-run` when it mutates.
//! - D30: the web runtime is tiered (WebGPU, WebGL2 fallback,
//!   no-GPU message) with capability probing; prior CI browser
//!   proof was WebGL2/SwiftShader, so a descriptor claiming
//!   WebGPU pixels as proven is rejected — tiers are declared,
//!   proof is Phase B / real-device work.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

pub const IO_SCHEMA_VERSION: u32 = 1;

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.starts_with('_')
        && !name.ends_with('_')
}

fn is_kebab_case(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

/// Interchange fidelity for one format row (D08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fidelity {
    Lossless,
    /// Supported subset; losses must be named.
    Subset,
    /// Recognized but deliberately not supported; the reason
    /// must be named so users get a typed error, not a crash.
    TypedUnsupported,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Import,
    Export,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundTrip {
    /// import -> export -> import is identity on the model.
    Identity,
    /// Stable after one pass (first pass normalizes).
    StableAfterNormalize,
    /// One-way; re-import is not claimed.
    OneWay,
    NotApplicable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatRow {
    /// Lowercase format id, e.g. `gltf`, `project_ron`, `mp4`.
    pub format: String,
    pub direction: Direction,
    pub fidelity: Fidelity,
    /// Named losses / unsupported features. Mandatory for
    /// `Subset` and `TypedUnsupported`, forbidden for
    /// `Lossless`.
    pub losses: Vec<String>,
    pub round_trip: RoundTrip,
}

/// D08 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportExportDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    pub formats: Vec<FormatRow>,
    /// How losses reach the user: must name a report surface
    /// (command result field, CLI --json field, editor panel).
    pub loss_report_surface: String,
}

impl ImportExportDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != IO_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        if self.formats.is_empty() {
            problems.push("no format rows: D08 requires supported formats".into());
        }
        if self.loss_report_surface.trim().len() < 8 {
            problems.push("loss_report_surface must name where losses are reported".into());
        }
        let mut seen: Vec<(&str, Direction)> = Vec::new();
        for row in &self.formats {
            if !is_snake_case(&row.format) {
                problems.push(format!("format {:?} is not a lowercase id", row.format));
            }
            if seen.contains(&(row.format.as_str(), row.direction)) {
                problems.push(format!("duplicate format row {}", row.format));
            }
            seen.push((row.format.as_str(), row.direction));
            match row.fidelity {
                Fidelity::Lossless => {
                    if !row.losses.is_empty() {
                        problems.push(format!(
                            "format {} claims lossless but lists losses",
                            row.format
                        ));
                    }
                    if row.direction == Direction::Both && row.round_trip != RoundTrip::Identity {
                        problems.push(format!(
                            "lossless both-direction format {} must round-trip identically",
                            row.format
                        ));
                    }
                }
                Fidelity::Subset | Fidelity::TypedUnsupported => {
                    if row.losses.is_empty() {
                        problems.push(format!(
                            "format {} must name its losses/unsupported reason",
                            row.format
                        ));
                    }
                }
            }
            if row.fidelity == Fidelity::TypedUnsupported
                && row.round_trip != RoundTrip::NotApplicable
            {
                problems.push(format!(
                    "typed-unsupported format {} cannot claim a round trip",
                    row.format
                ));
            }
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    /// Worst fidelity across rows, for honest summary badges.
    pub fn has_lossy_row(&self) -> bool {
        self.formats
            .iter()
            .any(|r| r.fidelity != Fidelity::Lossless)
    }
}

/// Format rows every workstream owes at minimum: the native
/// project format (lossless, identity) plus JSON interchange
/// of its descriptor/state (subset, named losses). Domain
/// packs add glTF/USD/media rows on top in Phase B.
pub fn default_import_export(workstream_slug: &str) -> ImportExportDescriptor {
    ImportExportDescriptor {
        schema_version: IO_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        formats: vec![
            FormatRow {
                format: "project_ron".into(),
                direction: Direction::Both,
                fidelity: Fidelity::Lossless,
                losses: Vec::new(),
                round_trip: RoundTrip::Identity,
            },
            FormatRow {
                format: "json".into(),
                direction: Direction::Both,
                fidelity: Fidelity::Subset,
                losses: vec![
                    "comments and formatting are not preserved".into(),
                    "binary asset payloads travel by reference, not inline".into(),
                ],
                round_trip: RoundTrip::StableAfterNormalize,
            },
        ],
        loss_report_surface: format!("{workstream_slug}_inspect result field `warnings`"),
    }
}

/// D29 descriptor: one `rm-cli` subcommand surface.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CliSurfaceDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    /// Kebab-case subcommand path, e.g. `materials-pbr inspect`.
    pub subcommand: String,
    pub summary: String,
    pub mutating: bool,
    /// `--json` machine-readable output (mandatory, D29 proof).
    pub json_output: bool,
    /// `--dry-run` plan-without-writing (mandatory if mutating).
    pub dry_run: bool,
    /// Documented exit codes; must include 0 and a failure code.
    pub exit_codes: Vec<(i32, String)>,
    /// Session command this CLI surface shares semantics with,
    /// when one exists (CLI/MCP/editor parity).
    pub session_command: Option<String>,
}

impl CliSurfaceDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != IO_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        let parts: Vec<&str> = self.subcommand.split(' ').collect();
        if parts.is_empty() || parts.len() > 3 || !parts.iter().all(|p| is_kebab_case(p)) {
            problems.push(format!(
                "subcommand {:?} is not a kebab-case path",
                self.subcommand
            ));
        }
        if self.summary.trim().len() < 12 {
            problems.push("summary too short to document the command".into());
        }
        if !self.json_output {
            problems.push("CLI surface must offer --json machine-readable output".into());
        }
        if self.mutating && !self.dry_run {
            problems.push("mutating CLI surface must offer --dry-run".into());
        }
        if !self.exit_codes.iter().any(|(code, _)| *code == 0) {
            problems.push("exit_codes must document success (0)".into());
        }
        if !self.exit_codes.iter().any(|(code, _)| *code != 0) {
            problems.push("exit_codes must document at least one failure code".into());
        }
        let mut codes: Vec<i32> = Vec::new();
        for (code, meaning) in &self.exit_codes {
            if codes.contains(code) {
                problems.push(format!("duplicate exit code {code}"));
            }
            codes.push(*code);
            if meaning.trim().is_empty() {
                problems.push(format!("exit code {code} has no meaning"));
            }
        }
        if let Some(command) = &self.session_command {
            if !is_snake_case(command) {
                problems.push(format!("session_command {command:?} is not snake_case"));
            }
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    /// Example invocation rendered for docs (D26/D29 link).
    pub fn example_invocation(&self) -> String {
        if self.mutating {
            format!("rustmotion {} --dry-run --json", self.subcommand)
        } else {
            format!("rustmotion {} --json", self.subcommand)
        }
    }
}

/// Honest minimum D29 pair: `<slug-kebab> inspect|apply`.
pub fn default_cli_pair(
    workstream_slug: &str,
    title: &str,
) -> (CliSurfaceDescriptor, CliSurfaceDescriptor) {
    let kebab = workstream_slug.replace('_', "-");
    let exit_codes = vec![
        (0, "success".to_string()),
        (2, "validation or usage error".to_string()),
        (3, "capability or workspace-confinement denial".to_string()),
    ];
    let inspect = CliSurfaceDescriptor {
        schema_version: IO_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        subcommand: format!("{kebab} inspect"),
        summary: format!("Inspect {title} state; prints the session summary as JSON"),
        mutating: false,
        json_output: true,
        dry_run: false,
        exit_codes: exit_codes.clone(),
        session_command: Some(format!("{workstream_slug}_inspect")),
    };
    let apply = CliSurfaceDescriptor {
        schema_version: IO_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        subcommand: format!("{kebab} apply"),
        summary: format!("Apply a validated {title} change from a JSON change record"),
        mutating: true,
        json_output: true,
        dry_run: true,
        exit_codes,
        session_command: Some(format!("{workstream_slug}_apply")),
    };
    (inspect, apply)
}

/// Web feature tier a workstream surface needs (D30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebTier {
    /// Works with no GPU (DOM/canvas 2D, text, forms).
    NoGpu,
    WebGl2,
    WebGpu,
}

impl WebTier {
    pub const fn as_str(&self) -> &'static str {
        match self {
            WebTier::NoGpu => "no_gpu",
            WebTier::WebGl2 => "webgl2",
            WebTier::WebGpu => "webgpu",
        }
    }
}

/// D30 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebSurfaceDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    /// Best tier the surface can use.
    pub preferred_tier: WebTier,
    /// Lowest tier that still works (<= preferred).
    pub minimum_tier: WebTier,
    /// What the user sees below the minimum tier; mandatory so
    /// unsupported browsers get words, not a blank canvas.
    pub fallback_message: String,
    /// Capability probe name run before choosing a tier.
    pub capability_probe: String,
    /// Honest proof state. WebGPU pixel proof does not exist
    /// yet (CI proof was WebGL2/SwiftShader); claiming it is
    /// rejected by `validate`.
    pub proof_claim: String,
}

pub const HONEST_WEB_PROOF: &str = "model-only: tier declared, browser proof pending Phase B";

impl WebSurfaceDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != IO_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        if self.minimum_tier > self.preferred_tier {
            problems.push("minimum_tier exceeds preferred_tier".into());
        }
        if self.fallback_message.trim().len() < 16 {
            problems.push("fallback_message must explain the degraded experience".into());
        }
        if !is_snake_case(&self.capability_probe) {
            problems.push(format!(
                "capability_probe {:?} is not a snake_case probe name",
                self.capability_probe
            ));
        }
        let claim = self.proof_claim.to_lowercase();
        if claim.contains("webgpu") && (claim.contains("proven") || claim.contains("verified")) {
            problems.push("WebGPU pixel proof does not exist yet; do not claim it verified".into());
        }
        if self.proof_claim.trim().is_empty() {
            problems.push("proof_claim must state the honest proof state".into());
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    /// Tier chosen for a probed browser capability set.
    pub fn select_tier(&self, webgpu_available: bool, webgl2_available: bool) -> Option<WebTier> {
        let available = if webgpu_available {
            WebTier::WebGpu
        } else if webgl2_available {
            WebTier::WebGl2
        } else {
            WebTier::NoGpu
        };
        if available < self.minimum_tier {
            None // caller shows fallback_message
        } else if available >= self.preferred_tier {
            Some(self.preferred_tier)
        } else {
            Some(available)
        }
    }
}

/// Honest minimum D30 surface: usable at WebGL2, prefers
/// WebGPU, words below that. Pure-data workstreams may lower
/// the minimum to NoGpu in Phase B with evidence.
pub fn default_web_surface(workstream_slug: &str, title: &str) -> WebSurfaceDescriptor {
    WebSurfaceDescriptor {
        schema_version: IO_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        preferred_tier: WebTier::WebGpu,
        minimum_tier: WebTier::WebGl2,
        fallback_message: format!(
            "{title} needs WebGL2 or WebGPU in this browser; \
             open the project in the desktop editor instead."
        ),
        capability_probe: "web_capabilities".into(),
        proof_claim: HONEST_WEB_PROOF.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_valid() {
        assert_eq!(
            default_import_export("materials_pbr").validate(),
            Vec::<String>::new()
        );
        let (inspect, apply) = default_cli_pair("materials_pbr", "Materials and PBR");
        assert_eq!(inspect.validate(), Vec::<String>::new());
        assert_eq!(apply.validate(), Vec::<String>::new());
        assert_eq!(
            apply.example_invocation(),
            "rustmotion materials-pbr apply --dry-run --json"
        );
        assert_eq!(
            default_web_surface("materials_pbr", "Materials and PBR").validate(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn lossless_with_losses_is_a_contradiction() {
        let mut descriptor = default_import_export("scene_graph");
        descriptor.formats[0].losses.push("node order".into());
        assert!(descriptor
            .validate()
            .iter()
            .any(|p| p.contains("claims lossless")));
        descriptor.formats[0].losses.clear();
        descriptor.formats[1].losses.clear();
        assert!(descriptor
            .validate()
            .iter()
            .any(|p| p.contains("must name its losses")));
    }

    #[test]
    fn cli_contract_requires_json_dry_run_and_exit_codes() {
        let (_, mut apply) = default_cli_pair("lighting", "Lighting");
        apply.json_output = false;
        apply.dry_run = false;
        apply.exit_codes.retain(|(code, _)| *code == 0);
        let problems = apply.validate();
        assert_eq!(problems.len(), 3);
        apply.subcommand = "Lighting Apply".into();
        assert!(apply.validate().iter().any(|p| p.contains("kebab")));
    }

    #[test]
    fn web_tier_selection_and_fallback() {
        let web = default_web_surface("cameras", "Cameras");
        assert_eq!(web.select_tier(true, true), Some(WebTier::WebGpu));
        assert_eq!(web.select_tier(false, true), Some(WebTier::WebGl2));
        assert_eq!(web.select_tier(false, false), None);
    }

    #[test]
    fn webgpu_proof_overclaim_is_rejected() {
        let mut web = default_web_surface("shadows", "Shadows");
        web.proof_claim = "WebGPU rendering verified in CI".into();
        assert!(web.validate().iter().any(|p| p.contains("do not claim")));
        web.minimum_tier = WebTier::WebGpu;
        web.preferred_tier = WebTier::WebGl2;
        assert!(web.validate().iter().any(|p| p.contains("minimum_tier")));
    }
}
