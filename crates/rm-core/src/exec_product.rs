//! Product promotion files model (Phase C; RM-1952/
//! RM-1972/RM-1976..RM-1978/RM-1984/RM-1985/RM-1987
//! execution leg, Plan 3 H03/H04/H09 x D26/D47).
//!
//! Pure validation over caller-supplied file contents: what
//! the root promotion set must contain, whether a supplied
//! document carries its required sections, whether relative
//! markdown links resolve against a supplied file list, and
//! whether a distribution channel is honestly ready or
//! blocked (and why). This module writes no files and
//! claims no channel exists — promotion itself is a
//! reviewed change to the repo root, gated by these checks.

use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PromotionFile {
    Readme,
    Security,
    CodeOfConduct,
    IssueTemplateBug,
    IssueTemplateFeature,
    PullRequestTemplate,
    Changelog,
    License,
}

impl PromotionFile {
    pub fn path(self) -> &'static str {
        match self {
            Self::Readme => "README.md",
            Self::Security => "SECURITY.md",
            Self::CodeOfConduct => "CODE_OF_CONDUCT.md",
            Self::IssueTemplateBug => ".github/ISSUE_TEMPLATE/bug_report.md",
            Self::IssueTemplateFeature => ".github/ISSUE_TEMPLATE/feature_request.md",
            Self::PullRequestTemplate => ".github/pull_request_template.md",
            Self::Changelog => "CHANGELOG.md",
            Self::License => "LICENSE",
        }
    }

    pub fn all() -> [Self; 8] {
        [
            Self::Readme,
            Self::Security,
            Self::CodeOfConduct,
            Self::IssueTemplateBug,
            Self::IssueTemplateFeature,
            Self::PullRequestTemplate,
            Self::Changelog,
            Self::License,
        ]
    }

    /// Section headings (case-insensitive substring) a file
    /// must carry to count as promoted, not placeholder.
    pub fn required_sections(self) -> &'static [&'static str] {
        match self {
            Self::Readme => &["install", "usage", "license"],
            Self::Security => &["supported versions", "reporting"],
            Self::CodeOfConduct => &["pledge", "enforcement"],
            Self::IssueTemplateBug => &["reproduce", "expected"],
            Self::IssueTemplateFeature => &["problem", "proposal"],
            Self::PullRequestTemplate => &["summary", "test"],
            Self::Changelog => &["unreleased"],
            Self::License => &[],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileVerdict {
    pub file: PromotionFile,
    pub present: bool,
    pub missing_sections: Vec<String>,
    pub placeholder_markers: Vec<String>,
}

impl FileVerdict {
    pub fn promoted(&self) -> bool {
        self.present && self.missing_sections.is_empty() && self.placeholder_markers.is_empty()
    }
}

const PLACEHOLDER_MARKERS: [&str; 5] = ["todo", "tbd", "lorem ipsum", "placeholder", "coming soon"];

/// Judge one supplied document. `None` = file absent.
pub fn judge_file(file: PromotionFile, content: Option<&str>) -> FileVerdict {
    let Some(content) = content else {
        return FileVerdict {
            file,
            present: false,
            missing_sections: file
                .required_sections()
                .iter()
                .map(|s| s.to_string())
                .collect(),
            placeholder_markers: Vec::new(),
        };
    };
    let lower = content.to_ascii_lowercase();
    let missing_sections = file
        .required_sections()
        .iter()
        .filter(|section| !lower.contains(*section))
        .map(|s| s.to_string())
        .collect();
    let placeholder_markers = PLACEHOLDER_MARKERS
        .iter()
        .filter(|marker| lower.contains(*marker))
        .map(|m| m.to_string())
        .collect();
    FileVerdict {
        file,
        present: !content.trim().is_empty(),
        missing_sections,
        placeholder_markers,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromotionReport {
    pub verdicts: Vec<FileVerdict>,
}

impl PromotionReport {
    pub fn all_promoted(&self) -> bool {
        self.verdicts.iter().all(|v| v.promoted())
    }
    pub fn blockers(&self) -> Vec<String> {
        let mut out = Vec::new();
        for verdict in &self.verdicts {
            if !verdict.present {
                out.push(format!("{} is missing", verdict.file.path()));
            } else {
                for section in &verdict.missing_sections {
                    out.push(format!(
                        "{} lacks required section {section:?}",
                        verdict.file.path()
                    ));
                }
                for marker in &verdict.placeholder_markers {
                    out.push(format!(
                        "{} still contains placeholder marker {marker:?}",
                        verdict.file.path()
                    ));
                }
            }
        }
        out
    }
}

/// Judge the whole promotion set from a path -> content map
/// the host read from disk. Extra files are ignored.
pub fn judge_promotion_set(contents: &[(String, String)]) -> PromotionReport {
    let verdicts = PromotionFile::all()
        .into_iter()
        .map(|file| {
            let content = contents
                .iter()
                .find(|(path, _)| path == file.path())
                .map(|(_, content)| content.as_str());
            judge_file(file, content)
        })
        .collect();
    PromotionReport { verdicts }
}

/// Extract relative markdown link targets (`[text](target)`)
/// — the doc-check leg (RM-1972). External URLs, anchors and
/// mail links are not this check's business.
pub fn relative_link_targets(markdown: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let bytes = markdown.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b']' && bytes[i + 1] == b'(' {
            if let Some(close) = markdown[i + 2..].find(')') {
                let target = markdown[i + 2..i + 2 + close].trim();
                let target = target.split_whitespace().next().unwrap_or("");
                if !target.is_empty()
                    && !target.starts_with("http://")
                    && !target.starts_with("https://")
                    && !target.starts_with('#')
                    && !target.starts_with("mailto:")
                {
                    targets.push(target.to_string());
                }
                i += 2 + close + 1;
                continue;
            }
        }
        i += 1;
    }
    targets
}

/// Relative links (anchor stripped) that do not resolve
/// against the supplied repo file list.
pub fn broken_relative_links(markdown: &str, repo_files: &BTreeSet<String>) -> Vec<String> {
    relative_link_targets(markdown)
        .into_iter()
        .filter(|target| {
            let path = target.split('#').next().unwrap_or(target);
            !path.is_empty() && !repo_files.contains(path)
        })
        .collect()
}

/// RM-id references must be well-formed (`RM-1234`) so the
/// ledger cross-reference check can trust them. Returns the
/// malformed `RM-` tokens found.
pub fn malformed_rm_references(text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for token in text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
        if let Some(rest) = token.strip_prefix("RM-") {
            let well_formed = (rest.len() == 4 || rest.len() == 9)
                && rest
                    .split("..")
                    .all(|part| part.len() == 4 && part.chars().all(|c| c.is_ascii_digit()));
            if !well_formed && !rest.is_empty() {
                bad.push(token.to_string());
            }
        }
    }
    bad
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistributionChannel {
    GitHubRelease,
    ContainerImage,
    PackageManager,
    Installer,
    PortableArchive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelReadiness {
    pub channel: DistributionChannel,
    pub ready: bool,
    /// Named blockers; empty iff ready. A channel with a
    /// blocker is reported blocked, never "mostly ready".
    pub blockers: Vec<String>,
}

/// Honest channel gate: every prerequisite is an explicit
/// input the host verified (signing key present, artifact
/// built in CI, checksum published...), never assumed.
pub fn channel_readiness(
    channel: DistributionChannel,
    prerequisites: &[(&str, bool)],
) -> ChannelReadiness {
    let blockers: Vec<String> = prerequisites
        .iter()
        .filter(|(_, met)| !met)
        .map(|(name, _)| name.to_string())
        .collect();
    ChannelReadiness {
        channel,
        ready: !prerequisites.is_empty() && blockers.is_empty(),
        blockers: if prerequisites.is_empty() {
            vec!["no prerequisites were verified".to_string()]
        } else {
            blockers
        },
    }
}

/// The prerequisite names each channel must verify before
/// anyone claims it exists. Names only — verification is
/// the host/CI's job, recorded through `channel_readiness`.
pub fn channel_prerequisites(channel: DistributionChannel) -> &'static [&'static str] {
    match channel {
        DistributionChannel::GitHubRelease => &[
            "tagged release built in CI",
            "checksums published",
            "release notes from changelog",
        ],
        DistributionChannel::ContainerImage => &[
            "image built in CI",
            "image scanned",
            "registry push credentials configured",
        ],
        DistributionChannel::PackageManager => &[
            "package manifest reviewed",
            "signing key available",
            "update channel tested",
        ],
        DistributionChannel::Installer => &[
            "installer built in CI",
            "code signing configured",
            "uninstall verified",
        ],
        DistributionChannel::PortableArchive => &[
            "archive built in CI",
            "checksums published",
            "no absolute paths in archive",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promoted_file_needs_sections_and_no_placeholders() {
        let good = "# Project\n## Install\n## Usage\n## License\nMIT";
        assert!(judge_file(PromotionFile::Readme, Some(good)).promoted());
        let thin = "# Project\nTODO: write this";
        let verdict = judge_file(PromotionFile::Readme, Some(thin));
        assert!(!verdict.promoted());
        assert_eq!(verdict.missing_sections.len(), 3);
        assert_eq!(verdict.placeholder_markers, vec!["todo".to_string()]);
        assert!(!judge_file(PromotionFile::Security, None).present);
    }

    #[test]
    fn promotion_set_report_names_blockers() {
        let contents = vec![
            ("README.md".to_string(), "Install Usage License".to_string()),
            ("LICENSE".to_string(), "MIT".to_string()),
        ];
        let report = judge_promotion_set(&contents);
        assert!(!report.all_promoted());
        let blockers = report.blockers();
        assert!(blockers.iter().any(|b| b.contains("SECURITY.md")));
        assert!(blockers.iter().any(|b| b.contains("CODE_OF_CONDUCT.md")));
        assert!(!blockers.iter().any(|b| b.contains("README.md")));
    }

    #[test]
    fn promoted_root_files_pass_the_gate() {
        // Phase C promotion: SECURITY.md, CODE_OF_CONDUCT.md
        // and the issue/PR templates now live at the repo
        // root and must keep passing this gate. README is
        // deliberately not judged here: its rewrite is still
        // remaining work, and it honestly says "placeholder
        // tones" about example audio.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for file in [
            PromotionFile::Security,
            PromotionFile::CodeOfConduct,
            PromotionFile::IssueTemplateBug,
            PromotionFile::IssueTemplateFeature,
            PromotionFile::PullRequestTemplate,
            PromotionFile::Changelog,
            PromotionFile::License,
        ] {
            let path = root.join(file.path());
            let content = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{} unreadable: {e}", file.path()));
            let verdict = judge_file(file, Some(&content));
            assert!(
                verdict.promoted(),
                "{} not promoted: missing {:?}, markers {:?}",
                file.path(),
                verdict.missing_sections,
                verdict.placeholder_markers
            );
        }
    }

    #[test]
    fn broken_relative_links_detected() {
        let md = "See [guide](docs/GUIDE.md), [site](https://example.com), \
                  [anchor](#top), [missing](docs/NOPE.md#sec).";
        let files: BTreeSet<String> = ["docs/GUIDE.md".to_string()].into_iter().collect();
        assert_eq!(
            broken_relative_links(md, &files),
            vec!["docs/NOPE.md#sec".to_string()]
        );
        assert_eq!(relative_link_targets(md).len(), 2);
    }

    #[test]
    fn rm_references_validated() {
        assert!(malformed_rm_references("closes RM-1952 and RM-4001..5000").is_empty());
        assert_eq!(
            malformed_rm_references("see RM-12 and RM-abc"),
            vec!["RM-12".to_string(), "RM-abc".to_string()]
        );
    }

    #[test]
    fn channel_gate_fails_closed() {
        let ready = channel_readiness(
            DistributionChannel::PortableArchive,
            &[("archive built in CI", true), ("checksums published", true)],
        );
        assert!(ready.ready);
        let blocked = channel_readiness(
            DistributionChannel::ContainerImage,
            &[("image built in CI", true), ("image scanned", false)],
        );
        assert!(!blocked.ready);
        assert_eq!(blocked.blockers, vec!["image scanned".to_string()]);
        assert!(!channel_readiness(DistributionChannel::Installer, &[]).ready);
        for channel in [
            DistributionChannel::GitHubRelease,
            DistributionChannel::ContainerImage,
            DistributionChannel::PackageManager,
            DistributionChannel::Installer,
            DistributionChannel::PortableArchive,
        ] {
            assert!(!channel_prerequisites(channel).is_empty());
        }
    }
}
