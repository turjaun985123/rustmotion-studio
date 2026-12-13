//! Trust pack (Plan 3 domain H, H03 release engineering /
//! H13 compatibility / deprecation): semver, channel
//! support windows, deprecation lifecycle, compatibility
//! matrix generation, release checklist with waiver
//! discipline, and rollback-plan validation. Pure logic;
//! publishing, signing and CI wiring are fix-phase work.
//!
//! Complement, not duplicate: security slice modelled
//! release *gates* and compat rows (H03 x D47, H13 x
//! D20/D45), product slice wrote release/deprecation
//! *policy docs* (RM-9126/9146/9147, RM-9626/9646). This
//! module is the evaluable machinery behind that policy.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub prerelease: Option<String>,
}

impl SemVer {
    pub fn parse(text: &str) -> Result<SemVer, String> {
        let (core, prerelease) = match text.split_once('-') {
            Some((core, pre)) => {
                if pre.is_empty()
                    || !pre
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
                {
                    return Err(format!("invalid prerelease in '{text}'"));
                }
                (core, Some(pre.to_string()))
            }
            None => (text, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(format!("version '{text}' is not MAJOR.MINOR.PATCH"));
        }
        let mut numbers = [0u32; 3];
        for (slot, part) in numbers.iter_mut().zip(parts.iter()) {
            if part.is_empty()
                || !part.chars().all(|c| c.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return Err(format!("invalid version component '{part}' in '{text}'"));
            }
            *slot = part
                .parse()
                .map_err(|_| format!("version component out of range in '{text}'"))?;
        }
        Ok(SemVer {
            major: numbers[0],
            minor: numbers[1],
            patch: numbers[2],
            prerelease,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        self.prerelease.is_some()
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then(match (&self.prerelease, &other.prerelease) {
                (None, None) => Ordering::Equal,
                // A release outranks its own prereleases.
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.prerelease {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Channel {
    Stable,
    Beta,
    Nightly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChannelPolicy {
    pub security_fixes: bool,
    /// Days after release the channel build stays supported.
    pub support_days: u32,
    pub recommended_for_production: bool,
}

pub fn channel_policy(channel: Channel) -> ChannelPolicy {
    match channel {
        Channel::Stable => ChannelPolicy {
            security_fixes: true,
            support_days: 365,
            recommended_for_production: true,
        },
        Channel::Beta => ChannelPolicy {
            security_fixes: true,
            support_days: 90,
            recommended_for_production: false,
        },
        Channel::Nightly => ChannelPolicy {
            security_fixes: false,
            support_days: 14,
            recommended_for_production: false,
        },
    }
}

/// Is a build still inside its channel support window?
/// Stable additionally stays supported while it is the
/// current or previous stable major line.
pub fn is_supported(
    version: &SemVer,
    channel: Channel,
    released_day: i64,
    now_day: i64,
    latest_stable: &SemVer,
) -> bool {
    if channel == Channel::Stable
        && !version.is_prerelease()
        && version.major + 1 >= latest_stable.major
        && version.major <= latest_stable.major
    {
        return true;
    }
    let age = now_day - released_day;
    age >= 0 && age <= i64::from(channel_policy(channel).support_days)
}

/// Minimum deprecation window before removal, in days.
pub const MIN_DEPRECATION_WINDOW_DAYS: i64 = 90;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deprecation {
    pub feature: String,
    pub announced_in: SemVer,
    pub remove_in: SemVer,
    pub announced_day: i64,
    pub removal_day: i64,
    pub migration_guide: bool,
    pub replacement: Option<String>,
}

impl Deprecation {
    /// Policy: removal only in a later major version, at
    /// least the minimum window after announcement, with a
    /// migration guide. Breaking users silently is the one
    /// unforgivable release sin.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.feature.trim().is_empty() {
            problems.push("deprecation names no feature".to_string());
        }
        if self.remove_in.major <= self.announced_in.major {
            problems.push(format!(
                "{}: removal in {} is not a later major than announcement {}",
                self.feature, self.remove_in, self.announced_in
            ));
        }
        if self.removal_day - self.announced_day < MIN_DEPRECATION_WINDOW_DAYS {
            problems.push(format!(
                "{}: deprecation window under {MIN_DEPRECATION_WINDOW_DAYS} days",
                self.feature
            ));
        }
        if !self.migration_guide {
            problems.push(format!("{}: no migration guide", self.feature));
        }
        problems
    }

    pub fn stage(&self, current: &SemVer, now_day: i64) -> &'static str {
        if current >= &self.remove_in && now_day >= self.removal_day {
            "removable"
        } else if current >= &self.announced_in {
            "deprecated"
        } else {
            "announced"
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompatVerdict {
    Compatible,
    CompatibleDeprecated,
    Incompatible,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatEntry {
    /// e.g. "scene-format", "rmscript", "plugin-api",
    /// "web-runtime", "mcp-tools".
    pub surface: String,
    pub version: SemVer,
    pub verdict: CompatVerdict,
}

/// Generated compatibility matrix: every surface x version
/// cell exists, defaulting to `Unknown` — an unmeasured
/// cell must never read as compatible.
pub fn compat_matrix(
    entries: &[CompatEntry],
    surfaces: &[&str],
    versions: &[SemVer],
) -> BTreeMap<(String, String), CompatVerdict> {
    let mut matrix = BTreeMap::new();
    for surface in surfaces {
        for version in versions {
            matrix.insert(
                (surface.to_string(), version.to_string()),
                CompatVerdict::Unknown,
            );
        }
    }
    for entry in entries {
        matrix.insert(
            (entry.surface.clone(), entry.version.to_string()),
            entry.verdict,
        );
    }
    matrix
}

/// Surfaces that break between two versions, for release
/// notes and migration guides.
pub fn breaking_surfaces(entries: &[CompatEntry], from: &SemVer, to: &SemVer) -> Vec<String> {
    let mut breaking = Vec::new();
    for entry in entries {
        if &entry.version > from
            && &entry.version <= to
            && entry.verdict == CompatVerdict::Incompatible
            && !breaking.contains(&entry.surface)
        {
            breaking.push(entry.surface.clone());
        }
    }
    breaking.sort();
    breaking
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistWaiver {
    pub reason: String,
    pub approver: String,
    pub expires_day: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub id: String,
    pub required: bool,
    pub owner: String,
    pub evidence: Option<String>,
    pub waiver: Option<ChecklistWaiver>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistVerdict {
    pub ready: bool,
    pub blockers: Vec<String>,
    pub waived: Vec<String>,
}

/// Release checklist evaluation. A waiver must be
/// unexpired, reasoned, and approved by someone other than
/// the item owner — no self-waiving your own homework.
pub fn evaluate_checklist(items: &[ChecklistItem], now_day: i64) -> ChecklistVerdict {
    let mut blockers = Vec::new();
    let mut waived = Vec::new();
    for item in items {
        if !item.required {
            continue;
        }
        if item
            .evidence
            .as_deref()
            .is_some_and(|e| !e.trim().is_empty())
        {
            continue;
        }
        match &item.waiver {
            Some(waiver)
                if waiver.expires_day >= now_day
                    && !waiver.reason.trim().is_empty()
                    && !waiver.approver.trim().is_empty()
                    && waiver.approver != item.owner =>
            {
                waived.push(item.id.clone());
            }
            Some(waiver) if waiver.approver == item.owner => {
                blockers.push(format!("{}: owner cannot waive their own item", item.id));
            }
            Some(_) => {
                blockers.push(format!("{}: waiver expired or incomplete", item.id));
            }
            None => {
                blockers.push(format!("{}: no evidence recorded", item.id));
            }
        }
    }
    ChecklistVerdict {
        ready: blockers.is_empty(),
        blockers,
        waived,
    }
}

/// How fresh a rollback drill must be to count.
pub const MAX_ROLLBACK_DRILL_AGE_DAYS: i64 = 180;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RollbackPlan {
    pub from_version: SemVer,
    pub to_version: SemVer,
    pub steps: Vec<String>,
    /// False = data migration cannot be undone; rollback
    /// then needs a backup-restore step, named explicitly.
    pub migration_reversible: bool,
    pub backup_restore_step: bool,
    pub last_drill_day: Option<i64>,
}

impl RollbackPlan {
    pub fn problems(&self, now_day: i64) -> Vec<String> {
        let mut problems = Vec::new();
        if self.to_version >= self.from_version {
            problems.push(format!(
                "rollback target {} is not older than {}",
                self.to_version, self.from_version
            ));
        }
        if self.steps.is_empty() || self.steps.iter().any(|s| s.trim().is_empty()) {
            problems.push("rollback plan has no usable steps".to_string());
        }
        if !self.migration_reversible && !self.backup_restore_step {
            problems.push("irreversible migration without a backup-restore step".to_string());
        }
        match self.last_drill_day {
            None => problems.push("rollback has never been drilled".to_string()),
            Some(day) if now_day - day > MAX_ROLLBACK_DRILL_AGE_DAYS => {
                problems.push("rollback drill is stale".to_string())
            }
            _ => {}
        }
        problems
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> SemVer {
        SemVer::parse(text).unwrap()
    }

    #[test]
    fn semver_parse_and_order() {
        assert!(v("1.0.0") > v("1.0.0-beta.1"));
        assert!(v("2.0.0") > v("1.9.9"));
        assert_eq!(v("0.2.0").to_string(), "0.2.0");
        assert!(SemVer::parse("1.0").is_err());
        assert!(SemVer::parse("01.0.0").is_err());
        assert!(SemVer::parse("1.0.0-").is_err());
        assert!(SemVer::parse("v1.0.0").is_err());
    }

    #[test]
    fn channel_support_windows() {
        let latest = v("2.1.0");
        assert!(is_supported(&v("1.4.0"), Channel::Stable, 0, 9999, &latest));
        assert!(!is_supported(
            &v("0.9.0"),
            Channel::Stable,
            0,
            9999,
            &latest
        ));
        assert!(is_supported(
            &v("2.2.0-beta.1"),
            Channel::Beta,
            100,
            150,
            &latest
        ));
        assert!(!is_supported(
            &v("2.2.0-beta.1"),
            Channel::Beta,
            100,
            500,
            &latest
        ));
        assert!(!channel_policy(Channel::Nightly).recommended_for_production);
    }

    #[test]
    fn deprecation_policy() {
        let good = Deprecation {
            feature: "legacy-export".into(),
            announced_in: v("1.2.0"),
            remove_in: v("2.0.0"),
            announced_day: 0,
            removal_day: 200,
            migration_guide: true,
            replacement: Some("finish-export".into()),
        };
        assert!(good.problems().is_empty());
        assert_eq!(good.stage(&v("1.5.0"), 100), "deprecated");
        assert_eq!(good.stage(&v("2.0.0"), 200), "removable");
        let mut bad = good.clone();
        bad.remove_in = v("1.3.0");
        bad.removal_day = 30;
        bad.migration_guide = false;
        assert_eq!(bad.problems().len(), 3);
    }

    #[test]
    fn compat_matrix_defaults_unknown() {
        let entries = vec![CompatEntry {
            surface: "scene-format".into(),
            version: v("1.0.0"),
            verdict: CompatVerdict::Compatible,
        }];
        let matrix = compat_matrix(
            &entries,
            &["scene-format", "plugin-api"],
            &[v("1.0.0"), v("2.0.0")],
        );
        assert_eq!(matrix.len(), 4);
        assert_eq!(
            matrix[&("scene-format".to_string(), "1.0.0".to_string())],
            CompatVerdict::Compatible
        );
        assert_eq!(
            matrix[&("plugin-api".to_string(), "2.0.0".to_string())],
            CompatVerdict::Unknown
        );
        let breaking = vec![CompatEntry {
            surface: "rmscript".into(),
            version: v("2.0.0"),
            verdict: CompatVerdict::Incompatible,
        }];
        assert_eq!(
            breaking_surfaces(&breaking, &v("1.0.0"), &v("2.0.0")),
            vec!["rmscript".to_string()]
        );
    }

    #[test]
    fn checklist_waiver_discipline() {
        let items = vec![
            ChecklistItem {
                id: "ci-green".into(),
                required: true,
                owner: "release".into(),
                evidence: Some("run 123".into()),
                waiver: None,
            },
            ChecklistItem {
                id: "docs".into(),
                required: true,
                owner: "docs".into(),
                evidence: None,
                waiver: Some(ChecklistWaiver {
                    reason: "guide lands tomorrow".into(),
                    approver: "maintainer".into(),
                    expires_day: 110,
                }),
            },
            ChecklistItem {
                id: "self-waived".into(),
                required: true,
                owner: "solo".into(),
                evidence: None,
                waiver: Some(ChecklistWaiver {
                    reason: "trust me".into(),
                    approver: "solo".into(),
                    expires_day: 110,
                }),
            },
        ];
        let verdict = evaluate_checklist(&items, 100);
        assert!(!verdict.ready);
        assert_eq!(verdict.waived, vec!["docs".to_string()]);
        assert_eq!(verdict.blockers.len(), 1);
        assert!(!evaluate_checklist(&items[..2], 111).ready); // waiver expired
        assert!(evaluate_checklist(&items[..2], 100).ready);
    }

    #[test]
    fn rollback_plan_validation() {
        let plan = RollbackPlan {
            from_version: v("2.0.0"),
            to_version: v("1.9.0"),
            steps: vec!["stop workers".into(), "restore 1.9.0".into()],
            migration_reversible: false,
            backup_restore_step: true,
            last_drill_day: Some(90),
        };
        assert!(plan.problems(100).is_empty());
        let mut bad = plan.clone();
        bad.backup_restore_step = false;
        bad.last_drill_day = None;
        assert_eq!(bad.problems(100).len(), 2);
    }
}
