//! Dimension-surfaces pack: D26 documentation, D27 tutorial /
//! example, and D28 template / preset descriptor models, plus
//! the builtin tutorial/template catalog.
//!
//! Phase A write-all: not yet wired into `lib.rs`. Self-contained
//! (std + serde + serde_json), no I/O.
//!
//! Contracts:
//! - D26: reference + task guide + limitations + examples, at
//!   versioned paths. A docs descriptor without a limitations
//!   section is rejected — honest limits are part of the proof.
//! - D27: a tutorial is an ordered, runnable step list with
//!   prerequisites, an expected outcome a new user can check,
//!   and a time budget. Steps that run commands name them, so
//!   Phase B can execute the tutorial as a test instead of
//!   trusting prose.
//! - D28: a template is a parameterized starting point: typed
//!   variables with defaults and validation, instantiated
//!   deterministically. Variable values are checked here
//!   (type, range, enum membership) before any file is written.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DOCS_SCHEMA_VERSION: u32 = 1;
pub const MAX_TUTORIAL_STEPS: usize = 40;
pub const MAX_TEMPLATE_VARIABLES: usize = 32;

fn is_snake_case(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !name.starts_with('_')
        && !name.ends_with('_')
}

/// D26 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocsDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    /// Reference page path (repo-relative, .md).
    pub reference_path: String,
    /// Task-guide page path (repo-relative, .md).
    pub guide_path: String,
    /// Limitations section heading/anchor; mandatory.
    pub limitations_anchor: String,
    /// Example identifiers the docs embed (must be runnable
    /// examples, checked by Phase B docs tests).
    pub example_ids: Vec<String>,
    /// Docs version the pages describe, e.g. `0.2`.
    pub describes_version: String,
}

impl DocsDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != DOCS_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        for (name, path) in [
            ("reference_path", &self.reference_path),
            ("guide_path", &self.guide_path),
        ] {
            if !path.ends_with(".md") || path.starts_with('/') || path.contains("..") {
                problems.push(format!("{name} {path:?} is not a repo-relative .md path"));
            }
            if !path.contains(&self.workstream) {
                problems.push(format!("{name} {path:?} does not name the workstream"));
            }
        }
        if self.reference_path == self.guide_path {
            problems.push("reference and guide must be distinct pages".into());
        }
        if self.limitations_anchor.trim().is_empty() {
            problems.push("limitations section is mandatory (honest limits)".into());
        }
        if self.example_ids.is_empty() {
            problems.push("docs must embed at least one runnable example".into());
        }
        if self.describes_version.trim().is_empty() {
            problems.push("describes_version is required for versioned docs".into());
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }
}

pub fn default_docs(workstream_slug: &str) -> DocsDescriptor {
    DocsDescriptor {
        schema_version: DOCS_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        reference_path: format!("docs/reference/{workstream_slug}.md"),
        guide_path: format!("docs/guides/{workstream_slug}.md"),
        limitations_anchor: "#limitations".into(),
        example_ids: vec![format!("{workstream_slug}_first_steps")],
        describes_version: "0.2".into(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TutorialStep {
    pub title: String,
    pub instruction: String,
    /// Session/CLI command the step runs, when it runs one;
    /// Phase B executes these as the tutorial test.
    pub command: Option<String>,
    /// What the user should observe after the step.
    pub expected: String,
}

/// D27 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TutorialDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    pub title: String,
    pub prerequisites: Vec<String>,
    pub steps: Vec<TutorialStep>,
    /// Final checkable outcome ("you now have ...").
    pub outcome: String,
    pub estimated_minutes: u32,
    /// Language of the tutorial text (`en`, `bn`, ...). The
    /// studio ships Bangla alongside English where it can.
    pub language: String,
}

impl TutorialDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != DOCS_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) {
            problems.push(format!("workstream {:?} is not a slug", self.workstream));
        }
        if self.title.trim().len() < 8 {
            problems.push("tutorial title too short".into());
        }
        if self.steps.len() < 3 {
            problems.push("tutorial needs at least 3 steps to be end-to-end".into());
        }
        if self.steps.len() > MAX_TUTORIAL_STEPS {
            problems.push(format!("more than {MAX_TUTORIAL_STEPS} steps"));
        }
        for (index, step) in self.steps.iter().enumerate() {
            if step.instruction.trim().is_empty() || step.expected.trim().is_empty() {
                problems.push(format!(
                    "step {} needs an instruction and an expected observation",
                    index + 1
                ));
            }
            if let Some(command) = &step.command {
                if !is_snake_case(command) {
                    problems.push(format!(
                        "step {} command {command:?} is not snake_case",
                        index + 1
                    ));
                }
            }
        }
        if !self.steps.iter().any(|s| s.command.is_some()) {
            problems.push("tutorial must run at least one real command".into());
        }
        if self.outcome.trim().len() < 16 {
            problems.push("outcome must state the checkable end state".into());
        }
        if self.estimated_minutes == 0 || self.estimated_minutes > 240 {
            problems.push("estimated_minutes must be within 1..=240".into());
        }
        if self.language.len() != 2 || !self.language.chars().all(|c| c.is_ascii_lowercase()) {
            problems.push(format!(
                "language {:?} is not a 2-letter code",
                self.language
            ));
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }
}

/// Honest minimum D27 tutorial: inspect -> apply -> verify,
/// using the default command pair.
pub fn default_tutorial(workstream_slug: &str, title: &str) -> TutorialDescriptor {
    TutorialDescriptor {
        schema_version: DOCS_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        title: format!("First steps with {title}"),
        prerequisites: vec![
            "RustMotion Studio installed".into(),
            "a project open".into(),
        ],
        steps: vec![
            TutorialStep {
                title: "Inspect the current state".into(),
                instruction: format!("Run {workstream_slug}_inspect and read the summary."),
                command: Some(format!("{workstream_slug}_inspect")),
                expected: "A summary with item counts and any warnings.".into(),
            },
            TutorialStep {
                title: "Apply one small change".into(),
                instruction: format!(
                    "Run {workstream_slug}_apply with dry_run first, then for real."
                ),
                command: Some(format!("{workstream_slug}_apply")),
                expected: "The diff names exactly the change you made.".into(),
            },
            TutorialStep {
                title: "Verify and undo".into(),
                instruction: "Inspect again, then undo and inspect a third time.".into(),
                command: Some(format!("{workstream_slug}_inspect")),
                expected: "State returns to the first summary after undo.".into(),
            },
        ],
        outcome: format!("You can inspect, change, and undo {title} state safely."),
        estimated_minutes: 10,
        language: "en".into(),
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum VariableKind {
    Text { max_len: usize },
    Integer { min: i64, max: i64 },
    Number { min: f64, max: f64 },
    Bool,
    Enum { choices: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateVariable {
    pub name: String,
    pub kind: VariableKind,
    pub default: Value,
    pub description: String,
}

impl TemplateVariable {
    /// Check one supplied (or default) value against the kind.
    pub fn check_value(&self, value: &Value) -> Result<(), String> {
        match &self.kind {
            VariableKind::Text { max_len } => match value.as_str() {
                Some(text) if text.chars().count() <= *max_len => Ok(()),
                Some(_) => Err(format!("{} exceeds {max_len} characters", self.name)),
                None => Err(format!("{} must be text", self.name)),
            },
            VariableKind::Integer { min, max } => match value.as_i64() {
                Some(n) if n >= *min && n <= *max => Ok(()),
                Some(n) => Err(format!("{} = {n} outside {min}..={max}", self.name)),
                None => Err(format!("{} must be an integer", self.name)),
            },
            VariableKind::Number { min, max } => match value.as_f64() {
                Some(n) if n.is_finite() && n >= *min && n <= *max => Ok(()),
                Some(n) => Err(format!("{} = {n} outside {min}..={max}", self.name)),
                None => Err(format!("{} must be a number", self.name)),
            },
            VariableKind::Bool => {
                if value.is_boolean() {
                    Ok(())
                } else {
                    Err(format!("{} must be a boolean", self.name))
                }
            }
            VariableKind::Enum { choices } => match value.as_str() {
                Some(choice) if choices.iter().any(|c| c == choice) => Ok(()),
                _ => Err(format!(
                    "{} must be one of {}",
                    self.name,
                    choices.join(", ")
                )),
            },
        }
    }
}

/// D28 descriptor for one workstream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplateDescriptor {
    pub schema_version: u32,
    pub workstream: String,
    /// Template id, e.g. `materials_pbr_starter`.
    pub template_id: String,
    pub title: String,
    pub variables: Vec<TemplateVariable>,
    /// Files instantiation writes (repo/workspace-relative).
    pub files: Vec<String>,
}

impl TemplateDescriptor {
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.schema_version != DOCS_SCHEMA_VERSION {
            problems.push(format!(
                "schema_version {} unsupported",
                self.schema_version
            ));
        }
        if !is_snake_case(&self.workstream) || !is_snake_case(&self.template_id) {
            problems.push("workstream and template_id must be slugs".into());
        }
        if self.variables.len() > MAX_TEMPLATE_VARIABLES {
            problems.push(format!("more than {MAX_TEMPLATE_VARIABLES} variables"));
        }
        let mut seen: Vec<&str> = Vec::new();
        for variable in &self.variables {
            if !is_snake_case(&variable.name) {
                problems.push(format!("variable {:?} is not snake_case", variable.name));
            }
            if seen.contains(&variable.name.as_str()) {
                problems.push(format!("duplicate variable {}", variable.name));
            }
            seen.push(&variable.name);
            if let Err(problem) = variable.check_value(&variable.default) {
                problems.push(format!("default invalid: {problem}"));
            }
            if variable.description.trim().is_empty() {
                problems.push(format!("variable {} has no description", variable.name));
            }
        }
        if self.files.is_empty() {
            problems.push("template must declare the files it writes".into());
        }
        for file in &self.files {
            if file.starts_with('/') || file.contains("..") {
                problems.push(format!("file {file:?} escapes the workspace"));
            }
        }
        problems
    }

    pub fn is_valid(&self) -> bool {
        self.validate().is_empty()
    }

    /// Resolve instantiation values: supplied values checked,
    /// missing ones take defaults, unknown names rejected.
    /// Returns the full variable map or every problem found.
    pub fn resolve_values(
        &self,
        supplied: &[(String, Value)],
    ) -> Result<Vec<(String, Value)>, Vec<String>> {
        let mut problems = Vec::new();
        for (name, _) in supplied {
            if !self.variables.iter().any(|v| &v.name == name) {
                problems.push(format!("unknown template variable {name}"));
            }
        }
        let mut resolved = Vec::new();
        for variable in &self.variables {
            let value = supplied
                .iter()
                .find(|(name, _)| name == &variable.name)
                .map(|(_, value)| value.clone())
                .unwrap_or_else(|| variable.default.clone());
            if let Err(problem) = variable.check_value(&value) {
                problems.push(problem);
            }
            resolved.push((variable.name.clone(), value));
        }
        if problems.is_empty() {
            Ok(resolved)
        } else {
            Err(problems)
        }
    }
}

/// Honest minimum D28 template: title + accent + duration,
/// mirroring the proven explainer-short template variables.
pub fn default_template(workstream_slug: &str, title: &str) -> TemplateDescriptor {
    TemplateDescriptor {
        schema_version: DOCS_SCHEMA_VERSION,
        workstream: workstream_slug.to_string(),
        template_id: format!("{workstream_slug}_starter"),
        title: format!("{title} starter"),
        variables: vec![
            TemplateVariable {
                name: "title".into(),
                kind: VariableKind::Text { max_len: 120 },
                default: Value::String(format!("My {title} scene")),
                description: "Scene title shown in the project".into(),
            },
            TemplateVariable {
                name: "duration_frames".into(),
                kind: VariableKind::Integer {
                    min: 30,
                    max: 36000,
                },
                default: Value::from(1800),
                description: "Timeline length in frames".into(),
            },
            TemplateVariable {
                name: "aspect".into(),
                kind: VariableKind::Enum {
                    choices: vec!["16:9".into(), "9:16".into(), "1:1".into()],
                },
                default: Value::String("16:9".into()),
                description: "Output aspect ratio".into(),
            },
        ],
        files: vec!["project.ron".into(), "template.json".into()],
    }
}

/// Builtin catalog entries that already have real counterparts
/// in the repo (product slice templates/tutorials), recorded so
/// Phase B maps descriptors to existing assets instead of
/// duplicating them. `(id, kind, repo path)`.
pub const EXISTING_CATALOG_ASSETS: [(&str, &str, &str); 6] = [
    ("product_scene", "template", "templates/product-scene/"),
    ("social_clip", "template", "templates/social-clip/"),
    ("bangla_lesson", "template", "templates/bangla-lesson/"),
    (
        "first_render_en",
        "tutorial",
        "docs/mega/product-tutorial-first-render.md",
    ),
    (
        "first_render_bn",
        "tutorial",
        "docs/mega/product-tutorial-first-render-bn.md",
    ),
    (
        "templates_gallery",
        "catalog",
        "docs/mega/product-templates-gallery.md",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn defaults_are_valid() {
        assert_eq!(
            default_docs("materials_pbr").validate(),
            Vec::<String>::new()
        );
        assert_eq!(
            default_tutorial("materials_pbr", "Materials and PBR").validate(),
            Vec::<String>::new()
        );
        assert_eq!(
            default_template("materials_pbr", "Materials and PBR").validate(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn docs_require_limitations_and_examples() {
        let mut docs = default_docs("lighting");
        docs.limitations_anchor = String::new();
        docs.example_ids.clear();
        docs.reference_path = "/etc/lighting.md".into();
        assert_eq!(docs.validate().len(), 3);
    }

    #[test]
    fn tutorial_must_run_a_command_and_state_outcome() {
        let mut tutorial = default_tutorial("cameras", "Cameras");
        for step in &mut tutorial.steps {
            step.command = None;
        }
        tutorial.outcome = "done".into();
        let problems = tutorial.validate();
        assert!(problems.iter().any(|p| p.contains("real command")));
        assert!(problems.iter().any(|p| p.contains("outcome")));
    }

    #[test]
    fn template_values_resolve_with_defaults_and_checks() {
        let template = default_template("shadows", "Shadows");
        let resolved = template
            .resolve_values(&[("aspect".into(), json!("9:16"))])
            .unwrap();
        assert_eq!(resolved.len(), 3);
        assert_eq!(resolved[2].1, json!("9:16"));
        assert_eq!(resolved[1].1, json!(1800));
        let problems = template
            .resolve_values(&[
                ("duration_frames".into(), json!(5)),
                ("bogus".into(), json!(true)),
            ])
            .unwrap_err();
        assert_eq!(problems.len(), 2);
    }

    #[test]
    fn invalid_default_is_caught_at_descriptor_level() {
        let mut template = default_template("culling_lod", "Culling and LOD");
        template.variables[1].default = json!(-1);
        assert!(template
            .validate()
            .iter()
            .any(|p| p.contains("default invalid")));
    }
}
