//! H07 Marketplace remainder + WS19 distribution items:
//! offline index search, listing gate, moderation queue,
//! revocation monotonicity, update-channel planning and
//! privacy-preserving usage analytics. Hosting, payments
//! and moderation staffing are explicitly not claimed:
//! the offline index works without them, and paid
//! listings are refused until a maintainer decision
//! exists. Self-contained: std + serde only.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub plugin_id: String,
    pub version: String,
    pub title: String,
    pub license_spdx: Option<String>,
    pub package_sha256: Option<String>,
    pub signature_key_id: Option<String>,
    pub engine_compatible: Option<bool>,
    pub capabilities: Vec<String>,
    pub price_cents: Option<u64>,
    pub source: ListingSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ListingSource {
    LocalFile,
    OfflineIndex,
    RemoteRegistry,
}

/// Listing gate: stricter than install. Remote packages
/// must be signed; paid listings are blocked by policy
/// (no spending/hosting decision exists); compatibility
/// must be recorded, not assumed.
pub fn listing_problems(l: &Listing) -> Vec<String> {
    let mut p = Vec::new();
    if l.plugin_id.trim().is_empty() || l.version.trim().is_empty() || l.title.trim().is_empty() {
        p.push("listing missing id/version/title".into());
    }
    if l.license_spdx.is_none() {
        p.push(format!("{}: no SPDX license metadata", l.plugin_id));
    }
    match &l.package_sha256 {
        Some(sum) if sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit()) => {}
        _ => p.push(format!("{}: package digest missing/malformed", l.plugin_id)),
    }
    if l.source == ListingSource::RemoteRegistry && l.signature_key_id.is_none() {
        p.push(format!("{}: unsigned remote package refused", l.plugin_id));
    }
    if l.engine_compatible != Some(true) {
        p.push(format!(
            "{}: engine compatibility unrecorded or incompatible",
            l.plugin_id
        ));
    }
    if l.price_cents.is_some() {
        p.push(format!(
            "{}: paid listings blocked pending maintainer decision",
            l.plugin_id
        ));
    }
    p
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Index {
    pub generated_for_engine: String,
    pub listings: Vec<Listing>,
    pub revocation_epoch: u64,
}

pub fn index_problems(index: &Index) -> Vec<String> {
    let mut p = Vec::new();
    let mut seen = BTreeSet::new();
    for listing in &index.listings {
        let key = format!("{}@{}", listing.plugin_id, listing.version);
        if !seen.insert(key.clone()) {
            p.push(format!("duplicate listing {key}"));
        }
        p.extend(listing_problems(listing));
    }
    p
}

/// Deterministic offline search: substring over id/title,
/// sorted by id then version. No network, no ranking
/// signals that would leak usage data.
pub fn search_index<'a>(index: &'a Index, query: &str) -> Vec<&'a Listing> {
    let q = query.to_ascii_lowercase();
    let mut hits: Vec<&Listing> = index
        .listings
        .iter()
        .filter(|l| {
            q.is_empty()
                || l.plugin_id.to_ascii_lowercase().contains(&q)
                || l.title.to_ascii_lowercase().contains(&q)
        })
        .collect();
    hits.sort_by(|a, b| (&a.plugin_id, &a.version).cmp(&(&b.plugin_id, &b.version)));
    hits
}

// ---------- Moderation queue (RM-1933) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ModerationState {
    Pending,
    Approved,
    Rejected,
    Quarantined,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModerationEntry {
    pub plugin_id: String,
    pub state: ModerationState,
    pub submitted_day: u32,
    pub decided_day: Option<u32>,
    pub reason: Option<String>,
    pub reviewer: Option<String>,
}

pub fn moderation_problems(
    entries: &[ModerationEntry],
    today: u32,
    target_days: u32,
) -> Vec<String> {
    let mut p = Vec::new();
    for e in entries {
        if e.state == ModerationState::Pending
            && today.saturating_sub(e.submitted_day) > target_days
        {
            p.push(format!("{}: moderation pending past target", e.plugin_id));
        }
        if e.state != ModerationState::Pending {
            if e.decided_day.is_none() || e.reviewer.is_none() {
                p.push(format!("{}: decided without day/reviewer", e.plugin_id));
            }
            if e.state != ModerationState::Approved && e.reason.is_none() {
                p.push(format!(
                    "{}: rejected/quarantined without a reason",
                    e.plugin_id
                ));
            }
        }
    }
    p
}

// ---------- Revocation (RM-1931) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevocationList {
    pub epoch: u64,
    pub revoked: Vec<String>,
}

/// Revocation epochs are monotonic: a stale mirror cannot
/// un-revoke a compromised plugin.
pub fn revocation_acceptable(current: &RevocationList, incoming: &RevocationList) -> Vec<String> {
    let mut p = Vec::new();
    if incoming.epoch < current.epoch {
        p.push("stale revocation list refused".into());
    }
    if incoming.epoch == current.epoch {
        for id in &current.revoked {
            if !incoming.revoked.contains(id) {
                p.push(format!("revocation of {id} dropped at same epoch"));
            }
        }
    }
    p
}

pub fn is_revoked(list: &RevocationList, plugin_id: &str) -> bool {
    list.revoked.iter().any(|r| r == plugin_id)
}

// ---------- Update channel planning (RM-1930) ----------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateOffer {
    pub plugin_id: String,
    pub from_version: String,
    pub to_version: String,
    pub new_capabilities: Vec<String>,
    pub signed: bool,
    pub rollback_available: bool,
}

/// Updates that widen capabilities are escalation and need
/// re-approval; unsigned or non-rollbackable updates are
/// refused by the planner.
pub fn update_problems(offer: &UpdateOffer, reapproved: bool) -> Vec<String> {
    let mut p = Vec::new();
    if offer.from_version == offer.to_version {
        p.push(format!("{}: update to same version", offer.plugin_id));
    }
    if !offer.new_capabilities.is_empty() && !reapproved {
        p.push(format!(
            "{}: capability escalation {:?} needs re-approval",
            offer.plugin_id, offer.new_capabilities
        ));
    }
    if !offer.signed {
        p.push(format!("{}: unsigned update refused", offer.plugin_id));
    }
    if !offer.rollback_available {
        p.push(format!("{}: update without rollback path", offer.plugin_id));
    }
    p
}

// ---------- Privacy-preserving analytics (RM-1932/1934) ----------

/// Fields that may ever appear in plugin telemetry.
/// Anything content-bearing is refused by construction.
pub const TELEMETRY_ALLOWLIST: [&str; 6] = [
    "plugin_id",
    "plugin_version",
    "engine_version",
    "event_kind",
    "success",
    "duration_bucket",
];

pub fn telemetry_problems(fields: &[String], opt_in: bool) -> Vec<String> {
    let mut p = Vec::new();
    if !opt_in {
        p.push("telemetry without opt-in".into());
    }
    for field in fields {
        if !TELEMETRY_ALLOWLIST.contains(&field.as_str()) {
            p.push(format!("telemetry field {field} not allowlisted"));
        }
    }
    p
}

/// k-anonymous aggregate: counts below `k` are suppressed
/// so a lone user cannot be singled out.
pub fn aggregate_count(count: u64, k: u64) -> Option<u64> {
    if count >= k {
        Some(count)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(source: ListingSource) -> Listing {
        Listing {
            plugin_id: "pub.tool".into(),
            version: "1.0.0".into(),
            title: "Tool".into(),
            license_spdx: Some("MIT".into()),
            package_sha256: Some("a".repeat(64)),
            signature_key_id: None,
            engine_compatible: Some(true),
            capabilities: vec![],
            price_cents: None,
            source,
        }
    }

    #[test]
    fn remote_unsigned_and_paid_refused() {
        assert!(listing_problems(&listing(ListingSource::OfflineIndex)).is_empty());
        assert_eq!(
            listing_problems(&listing(ListingSource::RemoteRegistry)).len(),
            1
        );
        let mut paid = listing(ListingSource::OfflineIndex);
        paid.price_cents = Some(500);
        assert_eq!(listing_problems(&paid).len(), 1);
    }

    #[test]
    fn search_is_deterministic() {
        let index = Index {
            generated_for_engine: "0.2".into(),
            listings: vec![listing(ListingSource::OfflineIndex)],
            revocation_epoch: 1,
        };
        assert_eq!(search_index(&index, "tool").len(), 1);
        assert_eq!(search_index(&index, "nope").len(), 0);
        assert!(index_problems(&index).is_empty());
    }

    #[test]
    fn revocation_is_monotonic() {
        let current = RevocationList {
            epoch: 3,
            revoked: vec!["pub.bad".into()],
        };
        let stale = RevocationList {
            epoch: 2,
            revoked: vec![],
        };
        assert_eq!(revocation_acceptable(&current, &stale).len(), 1);
        let dropped = RevocationList {
            epoch: 3,
            revoked: vec![],
        };
        assert_eq!(revocation_acceptable(&current, &dropped).len(), 1);
        assert!(is_revoked(&current, "pub.bad"));
    }

    #[test]
    fn update_escalation_and_telemetry() {
        let offer = UpdateOffer {
            plugin_id: "pub.tool".into(),
            from_version: "1".into(),
            to_version: "2".into(),
            new_capabilities: vec!["network".into()],
            signed: true,
            rollback_available: true,
        };
        assert_eq!(update_problems(&offer, false).len(), 1);
        assert!(update_problems(&offer, true).is_empty());
        assert_eq!(telemetry_problems(&["scene_content".into()], true).len(), 1);
        assert_eq!(aggregate_count(3, 5), None);
        assert_eq!(aggregate_count(9, 5), Some(9));
    }
}
