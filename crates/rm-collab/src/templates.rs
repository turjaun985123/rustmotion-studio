//! Project templates: a directory with `manifest.json` +
//! `project.ron` using `{{variable}}` placeholders, plus any
//! asset files the project references.
//!
//! Instantiation is deliberately boring and strict: substitute
//! variables (defaults from the manifest, overrides from the
//! caller; unknown variables and unknown placeholders are
//! errors, never silently left in the output), refuse a
//! non-empty destination, copy assets, then load and validate
//! the result — including the hashed asset inventory — before
//! reporting success. A failed instantiation removes what it
//! wrote so a broken half-project never masquerades as output.
//!
//! Substitution is textual and happens before RON parsing, so a
//! variable value is RON source: `title` is substituted inside a
//! quoted string in the built-in templates (quotes/backslashes
//! in the value would break the RON and validation will say
//! so), `accent` is a whole `(r: …, g: …, b: …)` color tuple,
//! and `duration_frames` is a bare integer. That is the honest
//! contract; there is no expression language.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rm_core::Project;
use serde::{Deserialize, Serialize};

use crate::{atomic_write, invalid, io, read_json, CollabError, CollabResult};

pub const TEMPLATE_MANIFEST_NAME: &str = "manifest.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateVariable {
    pub name: String,
    pub default: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemplateManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub license: String,
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateInfo {
    #[serde(flatten)]
    pub manifest: TemplateManifest,
    /// Template directory path as discovered.
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TemplateAsset {
    /// Project-relative path.
    pub path: String,
    pub size_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstantiateOutcome {
    pub template_id: String,
    pub dest: String,
    pub project_name: String,
    /// Effective variable values after defaults + overrides.
    pub variables: BTreeMap<String, String>,
    /// Hashed inventory of copied asset files (everything except
    /// `project.ron` and `manifest.json`).
    pub assets: Vec<TemplateAsset>,
}

/// Find `{{name}}` placeholders in `text`, in first-seen order.
pub fn placeholders(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            break;
        };
        let name = after[..end].trim().to_string();
        if !name.is_empty() && !found.contains(&name) {
            found.push(name);
        }
        rest = &after[end + 2..];
    }
    found
}

/// Substitute `{{name}}` placeholders. Every placeholder must
/// have a value; leftover `{{…}}` in the output is an error.
pub fn substitute(text: &str, variables: &BTreeMap<String, String>) -> CollabResult<String> {
    let mut out = text.to_string();
    for name in placeholders(text) {
        let value = variables.get(&name).ok_or_else(|| {
            invalid(format!(
                "template placeholder '{{{{{name}}}}}' has no value (not declared in manifest.json)"
            ))
        })?;
        out = out.replace(&format!("{{{{{name}}}}}"), value);
        // Also accept the spaced spelling {{ name }}.
        out = out.replace(&format!("{{{{ {name} }}}}"), value);
    }
    if out.contains("{{") {
        return Err(invalid(
            "template still contains an unresolved '{{…}}' placeholder after substitution",
        ));
    }
    Ok(out)
}

fn load_manifest(dir: &Path) -> CollabResult<TemplateManifest> {
    let path = dir.join(TEMPLATE_MANIFEST_NAME);
    if !path.is_file() {
        return Err(CollabError::NotFound(format!(
            "no template manifest at {}",
            path.display()
        )));
    }
    read_json(&path)
}

fn check_manifest(dir: &Path, manifest: &TemplateManifest) -> CollabResult<()> {
    for (field, value) in [
        ("id", &manifest.id),
        ("name", &manifest.name),
        ("description", &manifest.description),
        ("license", &manifest.license),
    ] {
        if value.trim().is_empty() {
            return Err(invalid(format!(
                "template manifest {} has an empty '{field}'",
                dir.display()
            )));
        }
    }
    if let Some(dir_name) = dir.file_name().map(|n| n.to_string_lossy().into_owned()) {
        if dir_name != manifest.id {
            return Err(invalid(format!(
                "template id '{}' does not match its directory name '{dir_name}'",
                manifest.id
            )));
        }
    }
    let mut names: Vec<&str> = Vec::new();
    for variable in &manifest.variables {
        if variable.name.trim().is_empty()
            || !variable
                .name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(invalid(format!(
                "template '{}' has an invalid variable name '{}'",
                manifest.id, variable.name
            )));
        }
        if names.contains(&variable.name.as_str()) {
            return Err(invalid(format!(
                "template '{}' declares variable '{}' twice",
                manifest.id, variable.name
            )));
        }
        names.push(&variable.name);
    }
    Ok(())
}

fn effective_variables(
    manifest: &TemplateManifest,
    overrides: &BTreeMap<String, String>,
) -> CollabResult<BTreeMap<String, String>> {
    let mut variables: BTreeMap<String, String> = manifest
        .variables
        .iter()
        .map(|v| (v.name.clone(), v.default.clone()))
        .collect();
    for (name, value) in overrides {
        if !variables.contains_key(name) {
            return Err(invalid(format!(
                "template '{}' has no variable '{name}' (declared: {})",
                manifest.id,
                manifest
                    .variables
                    .iter()
                    .map(|v| v.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )));
        }
        variables.insert(name.clone(), value.clone());
    }
    Ok(variables)
}

/// List templates under `root` (one subdirectory per template,
/// each holding `manifest.json`), sorted by id. A missing root
/// is an error naming the path; subdirectories without a
/// manifest are ignored.
pub fn list_templates(root: &Path) -> CollabResult<Vec<TemplateInfo>> {
    if !root.is_dir() {
        return Err(CollabError::NotFound(format!(
            "templates directory {} does not exist",
            root.display()
        )));
    }
    let entries =
        std::fs::read_dir(root).map_err(|e| io(&format!("cannot read {}", root.display()), e))?;
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.join(TEMPLATE_MANIFEST_NAME).is_file())
        .collect();
    dirs.sort();
    let mut templates = Vec::new();
    for dir in dirs {
        let manifest = load_manifest(&dir)?;
        check_manifest(&dir, &manifest)?;
        templates.push(TemplateInfo {
            manifest,
            path: dir.display().to_string(),
        });
    }
    templates.sort_by(|a, b| a.manifest.id.cmp(&b.manifest.id));
    Ok(templates)
}

/// Resolve a template id under `root` to its directory.
pub fn template_dir(root: &Path, id: &str) -> CollabResult<PathBuf> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(invalid(format!("invalid template id '{id}'")));
    }
    let dir = root.join(id);
    if !dir.join(TEMPLATE_MANIFEST_NAME).is_file() {
        return Err(CollabError::NotFound(format!(
            "no template '{id}' under {}",
            root.display()
        )));
    }
    Ok(dir)
}

/// Validate one template directory: manifest shape, every
/// placeholder declared, every declared variable used, and the
/// default instantiation parses + validates as a project with
/// its referenced assets present in the template directory.
pub fn validate_template(dir: &Path) -> CollabResult<TemplateInfo> {
    let manifest = load_manifest(dir)?;
    check_manifest(dir, &manifest)?;
    let project_path = dir.join(rm_core::PROJECT_FILE_NAME);
    let text = std::fs::read_to_string(&project_path)
        .map_err(|e| io(&format!("cannot read {}", project_path.display()), e))?;
    let used = placeholders(&text);
    for name in &used {
        if !manifest.variables.iter().any(|v| &v.name == name) {
            return Err(invalid(format!(
                "template '{}' uses undeclared placeholder '{{{{{name}}}}}'",
                manifest.id
            )));
        }
    }
    for variable in &manifest.variables {
        if !used.contains(&variable.name) {
            return Err(invalid(format!(
                "template '{}' declares variable '{}' but never uses it",
                manifest.id, variable.name
            )));
        }
    }
    let variables = effective_variables(&manifest, &BTreeMap::new())?;
    let substituted = substitute(&text, &variables)?;
    let project = Project::from_ron(&substituted).map_err(|e| {
        invalid(format!(
            "template '{}' with default variables is not a valid project: {e}",
            manifest.id
        ))
    })?;
    let problems = project.verify_assets(dir);
    if !problems.is_empty() {
        return Err(invalid(format!(
            "template '{}' asset inventory does not verify: {}",
            manifest.id,
            problems.join("; ")
        )));
    }
    for asset in project.referenced_asset_paths() {
        if !dir.join(&asset).is_file() {
            return Err(invalid(format!(
                "template '{}' references missing asset '{asset}'",
                manifest.id
            )));
        }
    }
    Ok(TemplateInfo {
        manifest,
        path: dir.display().to_string(),
    })
}

fn copy_tree(
    source: &Path,
    dest: &Path,
    relative: &Path,
    assets: &mut Vec<TemplateAsset>,
) -> CollabResult<()> {
    let entries = std::fs::read_dir(source)
        .map_err(|e| io(&format!("cannot read {}", source.display()), e))?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .map(|n| n.to_os_string())
            .unwrap_or_default();
        let rel = relative.join(&name);
        if path.is_dir() {
            copy_tree(&path, dest, &rel, assets)?;
        } else if path.is_file() {
            if rel == Path::new(TEMPLATE_MANIFEST_NAME)
                || rel == Path::new(rm_core::PROJECT_FILE_NAME)
            {
                continue;
            }
            let bytes = std::fs::read(&path)
                .map_err(|e| io(&format!("cannot read {}", path.display()), e))?;
            atomic_write(&dest.join(&rel), &bytes)?;
            assets.push(TemplateAsset {
                path: rel.display().to_string(),
                size_bytes: bytes.len() as u64,
                sha256: rm_core::sha256_hex(&bytes),
            });
        }
    }
    Ok(())
}

/// Instantiate the template at `template_dir` into `dest`.
/// Refuses a non-empty destination; validates the result
/// (project parse + asset inventory) and removes everything it
/// wrote on failure.
pub fn instantiate_template(
    template_dir: &Path,
    dest: &Path,
    overrides: &BTreeMap<String, String>,
) -> CollabResult<InstantiateOutcome> {
    let info = validate_template(template_dir)?;
    let manifest = &info.manifest;
    let variables = effective_variables(manifest, overrides)?;

    let dest_existed = dest.exists();
    if dest_existed {
        if !dest.is_dir() {
            return Err(invalid(format!(
                "destination {} exists and is not a directory",
                dest.display()
            )));
        }
        let mut entries = std::fs::read_dir(dest)
            .map_err(|e| io(&format!("cannot read {}", dest.display()), e))?;
        if entries.next().is_some() {
            return Err(CollabError::Conflict(format!(
                "destination {} already exists and is not empty",
                dest.display()
            )));
        }
    }
    std::fs::create_dir_all(dest)
        .map_err(|e| io(&format!("cannot create {}", dest.display()), e))?;

    let result = instantiate_inner(template_dir, dest, manifest, &variables);
    if result.is_err() {
        // Remove what we wrote: the whole directory if we
        // created it, else its contents.
        if dest_existed {
            if let Ok(entries) = std::fs::read_dir(dest) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let _ = std::fs::remove_dir_all(&path);
                    } else {
                        let _ = std::fs::remove_file(&path);
                    }
                }
            }
        } else {
            let _ = std::fs::remove_dir_all(dest);
        }
    }
    result
}

fn instantiate_inner(
    template_dir: &Path,
    dest: &Path,
    manifest: &TemplateManifest,
    variables: &BTreeMap<String, String>,
) -> CollabResult<InstantiateOutcome> {
    let text = std::fs::read_to_string(template_dir.join(rm_core::PROJECT_FILE_NAME))
        .map_err(|e| io("cannot read template project.ron", e))?;
    let substituted = substitute(&text, variables)?;
    // Prove validity before writing anything.
    let project = Project::from_ron(&substituted).map_err(|e| {
        invalid(format!(
            "instantiated template '{}' is not a valid project: {e}",
            manifest.id
        ))
    })?;
    let mut assets = Vec::new();
    copy_tree(template_dir, dest, Path::new(""), &mut assets)?;
    atomic_write(
        &dest.join(rm_core::PROJECT_FILE_NAME),
        substituted.as_bytes(),
    )?;
    // Read back from disk and verify the asset inventory hashes.
    let (loaded, _) = Project::load(dest)
        .map_err(|e| invalid(format!("instantiated project failed read-back: {e}")))?;
    let problems = loaded.verify_assets(dest);
    if !problems.is_empty() {
        return Err(invalid(format!(
            "instantiated project asset inventory does not verify: {}",
            problems.join("; ")
        )));
    }
    for asset in loaded.referenced_asset_paths() {
        if !dest.join(&asset).is_file() {
            return Err(invalid(format!(
                "instantiated project references missing asset '{asset}'"
            )));
        }
    }
    assets.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(InstantiateOutcome {
        template_id: manifest.id.clone(),
        dest: dest.display().to_string(),
        project_name: project.name,
        variables: variables.clone(),
        assets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unix_now;

    fn repo_templates() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates")
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "rm-collab-templates-{tag}-{}-{}",
            std::process::id(),
            unix_now()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn built_in_templates_list_and_validate() {
        let templates = list_templates(&repo_templates()).expect("list templates");
        let ids: Vec<&str> = templates.iter().map(|t| t.manifest.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "bangla-lesson",
                "dialogue-scene",
                "explainer-short",
                "product-scene",
                "social-clip",
                "title-sequence"
            ]
        );
        for template in &templates {
            validate_template(Path::new(&template.path)).expect("template validates");
            for required in ["title", "accent", "duration_frames"] {
                assert!(
                    template
                        .manifest
                        .variables
                        .iter()
                        .any(|v| v.name == required),
                    "template {} lacks variable {required}",
                    template.manifest.id
                );
            }
        }
        // The dialogue template is Bangla-ready.
        let dialogue = std::fs::read_to_string(repo_templates().join("dialogue-scene/project.ron"))
            .expect("dialogue template ron");
        assert!(
            dialogue.contains("বাংলা") || dialogue.contains("আমি"),
            "{dialogue}"
        );
        assert!(dialogue.contains("language: \"bn\""), "{dialogue}");
    }

    #[test]
    fn instantiate_substitutes_and_validates() {
        let root = temp_dir("instantiate");
        let dest = root.join("my-explainer");
        let mut overrides = BTreeMap::new();
        overrides.insert("title".to_string(), "How Rain Works".to_string());
        overrides.insert("duration_frames".to_string(), "90".to_string());
        let outcome =
            instantiate_template(&repo_templates().join("explainer-short"), &dest, &overrides)
                .expect("instantiate");
        assert_eq!(outcome.template_id, "explainer-short");
        assert_eq!(outcome.variables["title"], "How Rain Works");
        let (project, _) = Project::load(&dest).expect("instantiated project loads");
        assert_eq!(project.duration_frames, 90);
        let text = std::fs::read_to_string(dest.join("project.ron")).expect("ron");
        assert!(text.contains("How Rain Works"), "{text}");
        assert!(!text.contains("{{"), "{text}");
        // Non-empty destination refused; unknown variable refused.
        assert!(instantiate_template(
            &repo_templates().join("explainer-short"),
            &dest,
            &BTreeMap::new()
        )
        .is_err());
        let mut bad = BTreeMap::new();
        bad.insert("nope".to_string(), "x".to_string());
        assert!(instantiate_template(
            &repo_templates().join("explainer-short"),
            &root.join("other"),
            &bad
        )
        .is_err());
        assert!(!root.join("other").exists(), "failed instantiate cleans up");
        let _ = std::fs::remove_dir_all(&root);
    }
}
