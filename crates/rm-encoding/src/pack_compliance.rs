//! Plan 3 domain G18 — compliance and licensing (RM-8851..8900).
//!
//! Pure logic: license registry model, usage-rights checks
//! (commercial use, territory, expiry against an injected day),
//! attribution/credits generation, privacy redaction checklist,
//! and a distribution gate that rolls an audit up into blockers.
//! This is bookkeeping, not legal advice; unknown licenses block
//! distribution instead of being waved through. No I/O. Not wired
//! into `lib.rs` yet — Phase B.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------- licenses

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LicenseKind {
    Cc0,
    CcBy,
    CcBySa,
    CcByNc,
    Mit,
    Apache2,
    Gpl,
    Proprietary,
    /// Rights not established. Always blocks distribution.
    Unknown,
}

impl LicenseKind {
    pub fn name(&self) -> &'static str {
        match self {
            LicenseKind::Cc0 => "CC0-1.0",
            LicenseKind::CcBy => "CC-BY-4.0",
            LicenseKind::CcBySa => "CC-BY-SA-4.0",
            LicenseKind::CcByNc => "CC-BY-NC-4.0",
            LicenseKind::Mit => "MIT",
            LicenseKind::Apache2 => "Apache-2.0",
            LicenseKind::Gpl => "GPL",
            LicenseKind::Proprietary => "Proprietary",
            LicenseKind::Unknown => "Unknown",
        }
    }
    pub fn requires_attribution(&self) -> bool {
        matches!(
            self,
            LicenseKind::CcBy
                | LicenseKind::CcBySa
                | LicenseKind::CcByNc
                | LicenseKind::Mit
                | LicenseKind::Apache2
                | LicenseKind::Gpl
        )
    }
    pub fn allows_commercial(&self) -> bool {
        !matches!(self, LicenseKind::CcByNc | LicenseKind::Unknown)
    }
    pub fn is_copyleft(&self) -> bool {
        matches!(self, LicenseKind::CcBySa | LicenseKind::Gpl)
    }
    pub fn from_spdx(s: &str) -> LicenseKind {
        match s.trim() {
            "CC0-1.0" => LicenseKind::Cc0,
            "CC-BY-4.0" => LicenseKind::CcBy,
            "CC-BY-SA-4.0" => LicenseKind::CcBySa,
            "CC-BY-NC-4.0" => LicenseKind::CcByNc,
            "MIT" => LicenseKind::Mit,
            "Apache-2.0" => LicenseKind::Apache2,
            "GPL-2.0" | "GPL-3.0" | "GPL" => LicenseKind::Gpl,
            "Proprietary" => LicenseKind::Proprietary,
            _ => LicenseKind::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LicensedAsset {
    pub asset_id: String,
    pub title: String,
    pub author: String,
    pub license: LicenseKind,
    pub source_url: Option<String>,
    /// ISO territory codes where use is allowed; empty = worldwide.
    pub territories: Vec<String>,
    /// Expiry as an injected day number; None = no expiry.
    pub expires_day: Option<u64>,
    pub attribution_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UsageContext {
    pub commercial: bool,
    pub territory: String,
    pub today_day: u64,
    /// The production itself will be distributed under a copyleft
    /// license (satisfies share-alike obligations as modelled).
    pub output_copyleft: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RightsVerdict {
    pub allowed: bool,
    pub problems: Vec<String>,
    pub obligations: Vec<String>,
}

/// Usage-rights check for one asset in one context (D09/D14).
pub fn check_rights(asset: &LicensedAsset, ctx: &UsageContext) -> RightsVerdict {
    let mut problems = Vec::new();
    let mut obligations = Vec::new();
    if asset.license == LicenseKind::Unknown {
        problems.push(format!("{}: license unknown", asset.asset_id));
    }
    if ctx.commercial && !asset.license.allows_commercial() {
        problems.push(format!(
            "{}: {} does not allow commercial use",
            asset.asset_id,
            asset.license.name()
        ));
    }
    if !asset.territories.is_empty()
        && !asset
            .territories
            .iter()
            .any(|t| t.eq_ignore_ascii_case(&ctx.territory))
    {
        problems.push(format!(
            "{}: not licensed for territory {}",
            asset.asset_id, ctx.territory
        ));
    }
    if let Some(expiry) = asset.expires_day {
        if ctx.today_day > expiry {
            problems.push(format!(
                "{}: license expired on day {}",
                asset.asset_id, expiry
            ));
        } else if expiry - ctx.today_day <= 30 {
            obligations.push(format!(
                "{}: license expires within 30 days (day {})",
                asset.asset_id, expiry
            ));
        }
    }
    if asset.license.requires_attribution() {
        obligations.push(format!(
            "{}: attribution required for {}",
            asset.asset_id, asset.author
        ));
        if asset.attribution_text.is_none() && asset.author.trim().is_empty() {
            problems.push(format!(
                "{}: attribution required but no author/text recorded",
                asset.asset_id
            ));
        }
    }
    if asset.license.is_copyleft() && !ctx.output_copyleft {
        obligations.push(format!(
            "{}: share-alike/copyleft terms apply to derivatives",
            asset.asset_id
        ));
    }
    RightsVerdict {
        allowed: problems.is_empty(),
        problems,
        obligations,
    }
}

// ---------------------------------------------------------------- credits

/// One credits line. Custom attribution text wins over the
/// generated form; CC0 needs no line but may be thanked.
pub fn credit_line(asset: &LicensedAsset) -> Option<String> {
    if let Some(text) = &asset.attribution_text {
        if !text.trim().is_empty() {
            return Some(text.clone());
        }
    }
    if !asset.license.requires_attribution() {
        return None;
    }
    Some(match &asset.source_url {
        Some(url) => format!(
            "\"{}\" by {} ({}) — {}",
            asset.title,
            asset.author,
            asset.license.name(),
            url
        ),
        None => format!(
            "\"{}\" by {} ({})",
            asset.title,
            asset.author,
            asset.license.name()
        ),
    })
}

/// Deterministic credits block: sorted by author then title,
/// duplicates removed (D11/D15).
pub fn credits_block(assets: &[LicensedAsset]) -> Vec<String> {
    let mut rows: Vec<(String, String, String)> = assets
        .iter()
        .filter_map(|a| {
            credit_line(a).map(|line| (a.author.to_lowercase(), a.title.to_lowercase(), line))
        })
        .collect();
    rows.sort();
    rows.dedup_by(|a, b| a.2 == b.2);
    rows.into_iter().map(|(_, _, line)| line).collect()
}

/// License summary counts for a manifest/audit report.
pub fn license_summary(assets: &[LicensedAsset]) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for a in assets {
        *out.entry(a.license.name().to_string()).or_insert(0) += 1;
    }
    out
}

// ---------------------------------------------------------------- privacy

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrivacyItem {
    FacesOfMinors,
    LicensePlates,
    PrivateLocations,
    PersonalDataInMetadata,
    VoiceRecordings,
    ChatOrEmailScreenshots,
}

impl PrivacyItem {
    pub fn label(&self) -> &'static str {
        match self {
            PrivacyItem::FacesOfMinors => "faces of minors",
            PrivacyItem::LicensePlates => "license plates",
            PrivacyItem::PrivateLocations => "private locations",
            PrivacyItem::PersonalDataInMetadata => "personal data in metadata",
            PrivacyItem::VoiceRecordings => "voice recordings",
            PrivacyItem::ChatOrEmailScreenshots => "chat/email screenshots",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrivacyCheck {
    pub item: PrivacyItem,
    pub present: bool,
    /// Consent on file, or redaction applied.
    pub cleared: bool,
}

/// Unresolved privacy items block distribution (D44).
pub fn privacy_blockers(checks: &[PrivacyCheck]) -> Vec<String> {
    checks
        .iter()
        .filter(|c| c.present && !c.cleared)
        .map(|c| format!("privacy: {} present and not cleared", c.item.label()))
        .collect()
}

/// Metadata fields that must be stripped before publishing unless
/// the author explicitly keeps them.
pub fn metadata_redaction_fields() -> Vec<&'static str> {
    vec![
        "gps_coordinates",
        "device_serial",
        "author_email",
        "local_file_paths",
        "creation_software_account",
    ]
}

// ---------------------------------------------------------------- audit gate

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComplianceAudit {
    pub allowed: bool,
    pub blockers: Vec<String>,
    pub obligations: Vec<String>,
    pub credits: Vec<String>,
    pub summary: BTreeMap<String, usize>,
}

/// Roll rights + privacy into one distribution decision (D38/D47).
pub fn compliance_audit(
    assets: &[LicensedAsset],
    ctx: &UsageContext,
    privacy: &[PrivacyCheck],
) -> ComplianceAudit {
    let mut blockers = Vec::new();
    let mut obligations = Vec::new();
    // Stable order regardless of input order.
    let mut sorted: Vec<&LicensedAsset> = assets.iter().collect();
    sorted.sort_by(|a, b| a.asset_id.cmp(&b.asset_id));
    for asset in sorted {
        let verdict = check_rights(asset, ctx);
        blockers.extend(verdict.problems);
        obligations.extend(verdict.obligations);
    }
    blockers.extend(privacy_blockers(privacy));
    blockers.sort();
    blockers.dedup();
    obligations.sort();
    obligations.dedup();
    ComplianceAudit {
        allowed: blockers.is_empty(),
        blockers,
        obligations,
        credits: credits_block(assets),
        summary: license_summary(assets),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: &str, license: LicenseKind) -> LicensedAsset {
        LicensedAsset {
            asset_id: id.into(),
            title: format!("Title {id}"),
            author: "A. Rahman".into(),
            license,
            source_url: None,
            territories: vec![],
            expires_day: None,
            attribution_text: None,
        }
    }
    fn ctx() -> UsageContext {
        UsageContext {
            commercial: true,
            territory: "BD".into(),
            today_day: 100,
            output_copyleft: false,
        }
    }

    #[test]
    fn license_kinds_and_spdx() {
        assert_eq!(LicenseKind::from_spdx("CC-BY-4.0"), LicenseKind::CcBy);
        assert_eq!(LicenseKind::from_spdx("???"), LicenseKind::Unknown);
        assert!(LicenseKind::CcBy.requires_attribution());
        assert!(!LicenseKind::Cc0.requires_attribution());
        assert!(!LicenseKind::CcByNc.allows_commercial());
        assert!(LicenseKind::CcBySa.is_copyleft());
    }

    #[test]
    fn rights_checks_commercial_territory_expiry() {
        assert!(check_rights(&asset("a1", LicenseKind::Cc0), &ctx()).allowed);
        let nc = check_rights(&asset("a2", LicenseKind::CcByNc), &ctx());
        assert!(!nc.allowed);
        let mut regional = asset("a3", LicenseKind::CcBy);
        regional.territories = vec!["IN".into()];
        assert!(!check_rights(&regional, &ctx()).allowed);
        regional.territories = vec!["bd".into()];
        assert!(check_rights(&regional, &ctx()).allowed);
        let mut expiring = asset("a4", LicenseKind::Proprietary);
        expiring.expires_day = Some(90);
        assert!(!check_rights(&expiring, &ctx()).allowed);
        expiring.expires_day = Some(120);
        let soon = check_rights(&expiring, &ctx());
        assert!(soon.allowed);
        assert!(soon
            .obligations
            .iter()
            .any(|o| o.contains("expires within")));
        assert!(!check_rights(&asset("a5", LicenseKind::Unknown), &ctx()).allowed);
    }

    #[test]
    fn attribution_obligations_and_missing_author() {
        let v = check_rights(&asset("a1", LicenseKind::CcBy), &ctx());
        assert!(v.allowed);
        assert!(v.obligations.iter().any(|o| o.contains("attribution")));
        let mut anon = asset("a2", LicenseKind::CcBy);
        anon.author = " ".into();
        assert!(!check_rights(&anon, &ctx()).allowed);
        let sa = check_rights(&asset("a3", LicenseKind::CcBySa), &ctx());
        assert!(sa.obligations.iter().any(|o| o.contains("share-alike")));
        let copyleft_ctx = UsageContext {
            output_copyleft: true,
            ..ctx()
        };
        let sa2 = check_rights(&asset("a3", LicenseKind::CcBySa), &copyleft_ctx);
        assert!(!sa2.obligations.iter().any(|o| o.contains("share-alike")));
    }

    #[test]
    fn credits_block_sorted_and_deduped() {
        let mut b = asset("b", LicenseKind::CcBy);
        b.author = "Zed".into();
        b.title = "Zoo".into();
        let mut a = asset("a", LicenseKind::CcBy);
        a.author = "Amy".into();
        a.title = "Apple".into();
        a.source_url = Some("https://example.invalid/apple".into());
        let cc0 = asset("c", LicenseKind::Cc0);
        let credits = credits_block(&[b.clone(), a, cc0, b]);
        assert_eq!(credits.len(), 2);
        assert!(credits[0].contains("Apple"));
        assert!(credits[0].contains("https://example.invalid/apple"));
        assert!(credits[1].contains("Zoo"));
        let mut custom = asset("d", LicenseKind::Cc0);
        custom.attribution_text = Some("Thanks to the fox".into());
        assert_eq!(credit_line(&custom).as_deref(), Some("Thanks to the fox"));
    }

    #[test]
    fn audit_rolls_up_blockers_and_summary() {
        let assets = vec![
            asset("a2", LicenseKind::CcByNc),
            asset("a1", LicenseKind::CcBy),
        ];
        let privacy = vec![
            PrivacyCheck {
                item: PrivacyItem::FacesOfMinors,
                present: true,
                cleared: false,
            },
            PrivacyCheck {
                item: PrivacyItem::LicensePlates,
                present: true,
                cleared: true,
            },
            PrivacyCheck {
                item: PrivacyItem::VoiceRecordings,
                present: false,
                cleared: false,
            },
        ];
        let audit = compliance_audit(&assets, &ctx(), &privacy);
        assert!(!audit.allowed);
        assert_eq!(audit.blockers.len(), 2);
        assert_eq!(audit.summary.get("CC-BY-4.0"), Some(&1));
        assert_eq!(audit.credits.len(), 2);
        assert!(metadata_redaction_fields().contains(&"gps_coordinates"));
        let clean = compliance_audit(&[asset("a1", LicenseKind::Cc0)], &ctx(), &[]);
        assert!(clean.allowed);
    }
}
