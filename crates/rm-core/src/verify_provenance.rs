//! SBOM, build provenance, attestation and release-evidence
//! manifests (Phase A write-all).
//!
//! Roadmap: RM-1870 (dependency scanning + SBOM), RM-1871
//! (sign releases/installers/update manifests), RM-1872
//! (build provenance + reproducible-release checks), RM-1899
//! (auditable release evidence bundle). Plan 3: H02 x
//! D15/D47/D49, H03 x D47.
//!
//! Honest boundary: this module models and *verifies the shape
//! and internal consistency* of manifests and compares hashes
//! for reproducibility. It does not hold signing keys and does
//! not perform cryptographic signature verification — that
//! needs the release key infrastructure, listed as blocked in
//! docs/mega/security-cells.md. A signature entry here is a
//! claim to be verified by that infrastructure, never proof by
//! itself.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// One SBOM component (RM-1870). License is an SPDX id or
/// `NOASSERTION` — never silently empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SbomComponent {
    pub name: String,
    pub version: String,
    pub license: String,
    pub sha256: Option<String>,
    /// Direct dependency of the product vs transitive.
    pub direct: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sbom {
    pub schema_version: u32,
    pub product: String,
    pub product_version: String,
    pub components: Vec<SbomComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SbomProblem {
    DuplicateComponent(String),
    MissingLicense(String),
    BadHash(String),
    EmptyVersion(String),
}

impl Sbom {
    /// Canonical order (name, version) so two SBOMs of the same
    /// build compare equal byte-for-byte (RM-1872).
    pub fn canonicalize(&mut self) {
        self.components
            .sort_by(|a, b| (&a.name, &a.version).cmp(&(&b.name, &b.version)));
        self.components
            .dedup_by(|a, b| a.name == b.name && a.version == b.version);
    }

    pub fn validate(&self) -> Vec<SbomProblem> {
        let mut problems = Vec::new();
        let mut seen: Vec<(&str, &str)> = Vec::new();
        for component in &self.components {
            let key = (component.name.as_str(), component.version.as_str());
            if seen.contains(&key) {
                problems.push(SbomProblem::DuplicateComponent(component.name.clone()));
            }
            seen.push(key);
            if component.license.trim().is_empty() {
                problems.push(SbomProblem::MissingLicense(component.name.clone()));
            }
            if component.version.trim().is_empty() {
                problems.push(SbomProblem::EmptyVersion(component.name.clone()));
            }
            if let Some(hash) = &component.sha256 {
                if !is_sha256_hex(hash) {
                    problems.push(SbomProblem::BadHash(component.name.clone()));
                }
            }
        }
        problems
    }

    /// Components whose license needs a human/legal look before
    /// distribution (copyleft, unknown). Policy list is small
    /// and explicit; this flags, it does not decide.
    pub fn license_review(&self) -> Vec<&SbomComponent> {
        self.components
            .iter()
            .filter(|component| {
                let license = component.license.to_ascii_uppercase();
                license.contains("GPL")
                    || license.contains("AGPL")
                    || license == "NOASSERTION"
                    || license.contains("UNKNOWN")
            })
            .collect()
    }
}

/// Build provenance (RM-1872): what was built, from what, by
/// which toolchain. `source_dirty` must be false for a release
/// claim.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    pub schema_version: u32,
    pub artifact: String,
    pub artifact_sha256: String,
    pub source_commit: String,
    pub source_dirty: bool,
    pub toolchain: String,
    pub builder: String,
    pub built_at: i64,
}

/// A signature claim over an artifact hash (RM-1871). Verified
/// externally; here we only check the claim is well-formed and
/// bound to the artifact it names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignatureClaim {
    pub signer: String,
    pub algorithm: String,
    pub artifact_sha256: String,
    /// Base64/hex signature bytes, opaque to this module.
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttestationProblem {
    BadArtifactHash,
    DirtySource,
    EmptyField(&'static str),
    SignatureForOtherArtifact,
    UnsupportedAlgorithm(String),
}

pub fn validate_provenance(
    provenance: &Provenance,
    signatures: &[SignatureClaim],
) -> Vec<AttestationProblem> {
    let mut problems = Vec::new();
    if !is_sha256_hex(&provenance.artifact_sha256) {
        problems.push(AttestationProblem::BadArtifactHash);
    }
    if provenance.source_dirty {
        problems.push(AttestationProblem::DirtySource);
    }
    for (field, value) in [
        ("artifact", &provenance.artifact),
        ("source_commit", &provenance.source_commit),
        ("toolchain", &provenance.toolchain),
        ("builder", &provenance.builder),
    ] {
        if value.trim().is_empty() {
            problems.push(AttestationProblem::EmptyField(field));
        }
    }
    for claim in signatures {
        if claim.artifact_sha256 != provenance.artifact_sha256 {
            problems.push(AttestationProblem::SignatureForOtherArtifact);
        }
        if !matches!(
            claim.algorithm.as_str(),
            "ed25519" | "ecdsa-p256" | "rsa-pss-sha256"
        ) {
            problems.push(AttestationProblem::UnsupportedAlgorithm(
                claim.algorithm.clone(),
            ));
        }
        if claim.signer.trim().is_empty() || claim.signature.trim().is_empty() {
            problems.push(AttestationProblem::EmptyField("signature"));
        }
    }
    problems
}

/// Reproducible-release check (RM-1872): two builds of the same
/// source must produce the same artifact hash; differing
/// toolchains/commits make the comparison meaningless, which is
/// reported rather than hidden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReproVerdict {
    Reproducible,
    HashMismatch,
    Incomparable(&'static str),
}

pub fn check_reproducible(a: &Provenance, b: &Provenance) -> ReproVerdict {
    if a.source_commit != b.source_commit {
        return ReproVerdict::Incomparable("different source commits");
    }
    if a.toolchain != b.toolchain {
        return ReproVerdict::Incomparable("different toolchains");
    }
    if a.artifact != b.artifact {
        return ReproVerdict::Incomparable("different artifacts");
    }
    if a.artifact_sha256 == b.artifact_sha256 {
        ReproVerdict::Reproducible
    } else {
        ReproVerdict::HashMismatch
    }
}

/// Release evidence bundle manifest (RM-1899): the index of
/// everything a release claim rests on, each item hashed.
/// Missing required kinds block the bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Sbom,
    Provenance,
    Signature,
    TestReport,
    DeterminismMatrix,
    SecurityReport,
    Changelog,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub kind: EvidenceKind,
    pub name: String,
    pub sha256: String,
}

pub const REQUIRED_EVIDENCE: &[EvidenceKind] = &[
    EvidenceKind::Sbom,
    EvidenceKind::Provenance,
    EvidenceKind::Signature,
    EvidenceKind::TestReport,
    EvidenceKind::SecurityReport,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceProblem {
    Missing(EvidenceKind),
    BadHash(String),
    DuplicateName(String),
}

pub fn validate_evidence_bundle(items: &[EvidenceItem]) -> Vec<EvidenceProblem> {
    let mut problems = Vec::new();
    for required in REQUIRED_EVIDENCE {
        if !items.iter().any(|item| item.kind == *required) {
            problems.push(EvidenceProblem::Missing(*required));
        }
    }
    let mut seen: Vec<&str> = Vec::new();
    for item in items {
        if seen.contains(&item.name.as_str()) {
            problems.push(EvidenceProblem::DuplicateName(item.name.clone()));
        }
        seen.push(item.name.as_str());
        if !is_sha256_hex(&item.sha256) {
            problems.push(EvidenceProblem::BadHash(item.name.clone()));
        }
    }
    problems
}

/// Update manifest entry (RM-1871): an update is only offered
/// when it is newer, hash-bound and signature-claimed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateEntry {
    pub version: String,
    pub artifact_sha256: String,
    pub signature: Option<SignatureClaim>,
}

/// Compare dotted numeric versions; `None` if either is not
/// dotted-numeric (pre-release suffixes are the caller's job).
pub fn version_cmp(a: &str, b: &str) -> Option<std::cmp::Ordering> {
    let parse = |text: &str| -> Option<Vec<u64>> {
        text.split('.').map(|part| part.parse().ok()).collect()
    };
    let (a, b) = (parse(a)?, parse(b)?);
    for index in 0..a.len().max(b.len()) {
        let ord = a
            .get(index)
            .copied()
            .unwrap_or(0)
            .cmp(&b.get(index).copied().unwrap_or(0));
        if ord != std::cmp::Ordering::Equal {
            return Some(ord);
        }
    }
    Some(std::cmp::Ordering::Equal)
}

pub fn update_offerable(current: &str, update: &UpdateEntry) -> bool {
    update.signature.is_some()
        && is_sha256_hex(&update.artifact_sha256)
        && version_cmp(&update.version, current)
            .is_some_and(|ord| ord == std::cmp::Ordering::Greater)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn component(name: &str, license: &str) -> SbomComponent {
        SbomComponent {
            name: name.into(),
            version: "1.0.0".into(),
            license: license.into(),
            sha256: Some(sha256_hex(name.as_bytes())),
            direct: true,
        }
    }

    #[test]
    fn sbom_canonicalizes_and_flags_licenses() {
        let mut sbom = Sbom {
            schema_version: 1,
            product: "rustmotion".into(),
            product_version: "0.2.0".into(),
            components: vec![
                component("zeta", "MIT"),
                component("alpha", "GPL-2.0-only"),
                component("zeta", "MIT"),
            ],
        };
        sbom.canonicalize();
        assert_eq!(sbom.components.len(), 2);
        assert_eq!(sbom.components[0].name, "alpha");
        assert!(sbom.validate().is_empty());
        assert_eq!(sbom.license_review().len(), 1);
    }

    fn provenance() -> Provenance {
        Provenance {
            schema_version: 1,
            artifact: "rustmotion-linux.tar.gz".into(),
            artifact_sha256: sha256_hex(b"artifact"),
            source_commit: "4fb8d17".into(),
            source_dirty: false,
            toolchain: "rustc 1.87".into(),
            builder: "github-actions".into(),
            built_at: 0,
        }
    }

    #[test]
    fn provenance_and_signature_binding() {
        let prov = provenance();
        let claim = SignatureClaim {
            signer: "release".into(),
            algorithm: "ed25519".into(),
            artifact_sha256: prov.artifact_sha256.clone(),
            signature: "c2ln".into(),
        };
        assert!(validate_provenance(&prov, std::slice::from_ref(&claim)).is_empty());
        let mut wrong = claim;
        wrong.artifact_sha256 = sha256_hex(b"other");
        assert!(validate_provenance(&prov, &[wrong])
            .contains(&AttestationProblem::SignatureForOtherArtifact));
        let mut dirty = prov.clone();
        dirty.source_dirty = true;
        assert!(validate_provenance(&dirty, &[]).contains(&AttestationProblem::DirtySource));
    }

    #[test]
    fn reproducibility_verdicts() {
        let a = provenance();
        let mut b = a.clone();
        b.built_at = 999;
        assert_eq!(check_reproducible(&a, &b), ReproVerdict::Reproducible);
        b.artifact_sha256 = sha256_hex(b"different");
        assert_eq!(check_reproducible(&a, &b), ReproVerdict::HashMismatch);
        b.toolchain = "rustc 1.88".into();
        assert!(matches!(
            check_reproducible(&a, &b),
            ReproVerdict::Incomparable(_)
        ));
    }

    #[test]
    fn evidence_bundle_requires_all_kinds() {
        let item = |kind, name: &str| EvidenceItem {
            kind,
            name: name.into(),
            sha256: sha256_hex(name.as_bytes()),
        };
        let full = vec![
            item(EvidenceKind::Sbom, "sbom.json"),
            item(EvidenceKind::Provenance, "provenance.json"),
            item(EvidenceKind::Signature, "sig"),
            item(EvidenceKind::TestReport, "tests.json"),
            item(EvidenceKind::SecurityReport, "security.md"),
        ];
        assert!(validate_evidence_bundle(&full).is_empty());
        assert!(validate_evidence_bundle(&full[..2])
            .contains(&EvidenceProblem::Missing(EvidenceKind::Signature)));
    }

    #[test]
    fn updates_need_newer_signed_hash_bound_entries() {
        let update = UpdateEntry {
            version: "0.3.0".into(),
            artifact_sha256: sha256_hex(b"new"),
            signature: Some(SignatureClaim {
                signer: "release".into(),
                algorithm: "ed25519".into(),
                artifact_sha256: sha256_hex(b"new"),
                signature: "c2ln".into(),
            }),
        };
        assert!(update_offerable("0.2.0", &update));
        assert!(!update_offerable("0.3.0", &update));
        let mut unsigned = update;
        unsigned.signature = None;
        assert!(!update_offerable("0.2.0", &unsigned));
    }
}
