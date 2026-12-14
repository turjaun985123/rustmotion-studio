//! H04 Documentation + H05 Templates/examples, and the
//! WS20 docs remainder: docs inventory/coverage, link and
//! example check models, versioned/offline docs policy,
//! template gallery validation and tutorial step checks.
//! The product slice wrote the prose; this module writes
//! the evaluable checks the prose promised (RM-1970/1971/
//! 1972) so CI can enforce them later. Pure logic: the
//! host supplies file lists and link targets.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DocArea {
    Architecture,
    Rmscript,
    Api,
    Editor,
    Rigging,
    Web,
    Production,
    Security,
    Migration,
    Tutorial,
    Reference,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocPage {
    pub path: String,
    pub area: DocArea,
    pub title: String,
    /// Release the page describes; stale pages are flagged.
    pub describes_version: String,
    pub links: Vec<String>,
    pub code_examples: usize,
    pub examples_verified: usize,
    pub locales: Vec<String>,
}

pub fn page_problems(page: &DocPage, current_version: &str) -> Vec<String> {
    let mut p = Vec::new();
    if page.title.trim().is_empty() || !page.path.ends_with(".md") {
        p.push(format!("{}: missing title or not markdown", page.path));
    }
    if page.describes_version != current_version {
        p.push(format!(
            "{}: describes {} but current release is {current_version}",
            page.path, page.describes_version
        ));
    }
    if page.examples_verified < page.code_examples {
        p.push(format!(
            "{}: {} of {} examples unverified",
            page.path,
            page.code_examples - page.examples_verified,
            page.code_examples
        ));
    }
    p
}

/// Coverage: every required area present, no broken links.
pub fn docs_coverage_problems(pages: &[DocPage], current_version: &str) -> Vec<String> {
    let mut p = Vec::new();
    let paths: BTreeSet<&str> = pages.iter().map(|d| d.path.as_str()).collect();
    for area in [
        DocArea::Architecture,
        DocArea::Rmscript,
        DocArea::Api,
        DocArea::Editor,
        DocArea::Rigging,
        DocArea::Web,
        DocArea::Production,
        DocArea::Security,
        DocArea::Migration,
        DocArea::Tutorial,
    ] {
        if !pages.iter().any(|d| d.area == area) {
            p.push(format!("no documentation for {area:?}"));
        }
    }
    for page in pages {
        p.extend(page_problems(page, current_version));
        for link in &page.links {
            // External links are checked by the host; internal
            // ones must resolve inside the inventory.
            if !link.starts_with("http") && !paths.contains(link.as_str()) {
                p.push(format!("{}: broken internal link {link}", page.path));
            }
        }
    }
    p
}

/// Offline/versioned docs bundle policy (RM-1970): the
/// bundle must be self-contained and version-stamped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocsBundle {
    pub version: String,
    pub pages: usize,
    pub external_assets: Vec<String>,
    pub search_index: bool,
    pub cross_links_checked: bool,
}

pub fn docs_bundle_problems(b: &DocsBundle) -> Vec<String> {
    let mut p = Vec::new();
    if b.version.trim().is_empty() || b.pages == 0 {
        p.push("docs bundle unversioned or empty".into());
    }
    if !b.external_assets.is_empty() {
        p.push(format!(
            "offline bundle references {} external assets",
            b.external_assets.len()
        ));
    }
    if !b.search_index {
        p.push("docs search index missing (RM-1971)".into());
    }
    if !b.cross_links_checked {
        p.push("cross-links unchecked (RM-1972)".into());
    }
    p
}

// ---------- H05: templates & examples ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TemplateKind {
    ProductScene,
    CharacterDialogue,
    Explainer,
    SocialClip,
    Rig,
    Material,
    Camera,
    ProductionPreset,
    BanglaLesson,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    pub id: String,
    pub kind: TemplateKind,
    pub title: String,
    pub variables: Vec<String>,
    pub scene_schema: u32,
    pub license: String,
    pub acceptance_render: Option<String>,
    pub locales: Vec<String>,
}

pub fn template_problems(t: &Template, current_schema: u32) -> Vec<String> {
    let mut p = Vec::new();
    if t.id.trim().is_empty() || t.title.trim().is_empty() {
        p.push("template missing id/title".into());
    }
    if t.scene_schema > current_schema {
        p.push(format!(
            "{}: needs scene schema {} > current {current_schema}",
            t.id, t.scene_schema
        ));
    }
    if t.license.trim().is_empty() {
        p.push(format!("{}: no license metadata", t.id));
    }
    if t.acceptance_render.is_none() {
        p.push(format!("{}: no acceptance render recorded", t.id));
    }
    let mut seen = BTreeSet::new();
    for var in &t.variables {
        if !seen.insert(var) {
            p.push(format!("{}: duplicate variable {var}", t.id));
        }
    }
    p
}

/// Gallery completeness across the roadmap kinds.
pub fn gallery_problems(templates: &[Template], current_schema: u32) -> Vec<String> {
    let mut p = Vec::new();
    for kind in [
        TemplateKind::ProductScene,
        TemplateKind::CharacterDialogue,
        TemplateKind::Explainer,
        TemplateKind::SocialClip,
    ] {
        if !templates.iter().any(|t| t.kind == kind) {
            p.push(format!("gallery missing {kind:?} starter"));
        }
    }
    let mut ids = BTreeSet::new();
    for t in templates {
        if !ids.insert(t.id.clone()) {
            p.push(format!("duplicate template id {}", t.id));
        }
        p.extend(template_problems(t, current_schema));
    }
    p
}

// ---------- Tutorials (H04 D27, RM-1953) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TutorialStep {
    pub instruction: String,
    /// Command or action the reader performs, if any.
    pub action: Option<String>,
    /// What the reader should observe; a step with an
    /// action but no expected result is a hidden step.
    pub expected: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tutorial {
    pub id: String,
    pub locale: String,
    pub steps: Vec<TutorialStep>,
    pub ends_with_render: bool,
}

pub fn tutorial_problems(t: &Tutorial) -> Vec<String> {
    let mut p = Vec::new();
    if t.steps.is_empty() {
        p.push(format!("{}: no steps", t.id));
    }
    for (i, step) in t.steps.iter().enumerate() {
        if step.instruction.trim().is_empty() {
            p.push(format!("{}: step {} has no instruction", t.id, i + 1));
        }
        if step.action.is_some() && step.expected.is_none() {
            p.push(format!(
                "{}: step {} hides its expected result",
                t.id,
                i + 1
            ));
        }
    }
    if !t.ends_with_render {
        p.push(format!("{}: tutorial never reaches a render", t.id));
    }
    p
}

/// EN/BN parity: same step count, both reach a render.
pub fn tutorial_parity_problems(en: &Tutorial, bn: &Tutorial) -> Vec<String> {
    let mut p = Vec::new();
    if en.steps.len() != bn.steps.len() {
        p.push(format!(
            "tutorial step parity: en {} vs bn {}",
            en.steps.len(),
            bn.steps.len()
        ));
    }
    p.extend(tutorial_problems(en));
    p.extend(tutorial_problems(bn));
    p
}

// ---------- Showcase honesty (RM-1957..1960, 1991) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Showcase {
    pub id: String,
    pub claim: String,
    pub scene_source: Option<String>,
    pub render_artifact: Option<String>,
    pub hardware: Option<String>,
    pub fallback_shown: bool,
}

pub fn showcase_problems(s: &Showcase) -> Vec<String> {
    let mut p = Vec::new();
    if s.scene_source.is_none() {
        p.push(format!(
            "{}: showcase without reproducible scene source",
            s.id
        ));
    }
    if s.render_artifact.is_none() {
        p.push(format!(
            "{}: showcase claim without a render artifact",
            s.id
        ));
    }
    if s.claim.to_ascii_lowercase().contains("fast") && s.hardware.is_none() {
        p.push(format!(
            "{}: performance claim without hardware named",
            s.id
        ));
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(area: DocArea, path: &str) -> DocPage {
        DocPage {
            path: path.into(),
            area,
            title: "T".into(),
            describes_version: "0.2.0".into(),
            links: vec![],
            code_examples: 1,
            examples_verified: 1,
            locales: vec!["en".into()],
        }
    }

    #[test]
    fn coverage_flags_missing_area_and_broken_link() {
        let mut pages = vec![page(DocArea::Architecture, "docs/ARCH.md")];
        pages[0].links = vec!["docs/GONE.md".into()];
        let p = docs_coverage_problems(&pages, "0.2.0");
        assert!(p.iter().any(|x| x.contains("broken internal link")));
        assert!(p.iter().any(|x| x.contains("Rmscript")));
    }

    #[test]
    fn stale_and_unverified_examples_flagged() {
        let mut pg = page(DocArea::Api, "docs/API.md");
        pg.describes_version = "0.1.0".into();
        pg.examples_verified = 0;
        assert_eq!(page_problems(&pg, "0.2.0").len(), 2);
    }

    #[test]
    fn gallery_and_tutorial_rules() {
        let t = Template {
            id: "product-scene".into(),
            kind: TemplateKind::ProductScene,
            title: "Product".into(),
            variables: vec!["title".into(), "title".into()],
            scene_schema: 99,
            license: "".into(),
            acceptance_render: None,
            locales: vec!["en".into()],
        };
        assert!(template_problems(&t, 3).len() >= 4);
        let tut = Tutorial {
            id: "first-render".into(),
            locale: "en".into(),
            steps: vec![TutorialStep {
                instruction: "run".into(),
                action: Some("render".into()),
                expected: None,
            }],
            ends_with_render: false,
        };
        assert_eq!(tutorial_problems(&tut).len(), 2);
    }

    #[test]
    fn bundle_and_showcase_rules() {
        let b = DocsBundle {
            version: "0.2.0".into(),
            pages: 10,
            external_assets: vec!["https://cdn.example/x.css".into()],
            search_index: false,
            cross_links_checked: true,
        };
        assert_eq!(docs_bundle_problems(&b).len(), 2);
        let s = Showcase {
            id: "hero".into(),
            claim: "blazing fast".into(),
            scene_source: None,
            render_artifact: None,
            hardware: None,
            fallback_shown: false,
        };
        assert_eq!(showcase_problems(&s).len(), 3);
    }
}
