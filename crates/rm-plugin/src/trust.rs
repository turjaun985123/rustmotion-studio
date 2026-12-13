//! Signing, checksum, revocation, and trust policy
//! (RM-1907, RM-1918, RM-1931; Plan 3 H02/H07 overlap).
//!
//! Checksums are computed here (SHA-256). Signatures are
//! *modelled* here — algorithm, key id, value, trusted-key
//! policy, revocation — while the cryptographic check itself
//! is injected via [`SignatureVerifier`]. That keeps this
//! crate dependency-light and honest: a report says
//! `signature: not_checked` when no verifier is wired,
//! never a fake pass. Marketplace hosting is out of scope;
//! an index file plus this verification works fully offline.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::version::SemVer;
use crate::{PluginError, PluginResult};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn is_sha256_hex(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// One file in a package, with its expected digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDigest {
    /// Package-relative path, `/`-separated.
    pub path: String,
    pub sha256: String,
    pub size: u64,
}

/// Canonical package digest: SHA-256 over sorted
/// `path\0sha256\0size\n` lines. Sorting makes the digest
/// independent of filesystem walk order (determinism, D11).
pub fn package_digest(files: &[FileDigest]) -> String {
    let mut sorted: Vec<&FileDigest> = files.iter().collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut hasher = Sha256::new();
    for file in sorted {
        hasher.update(file.path.as_bytes());
        hasher.update([0u8]);
        hasher.update(file.sha256.as_bytes());
        hasher.update([0u8]);
        hasher.update(file.size.to_string().as_bytes());
        hasher.update([b'\n']);
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Verify actual file bytes against declared digests.
/// Returns one problem string per mismatch/missing/extra —
/// extra files are reported because a package that grew
/// files after signing is not the signed package.
pub fn verify_files(
    declared: &[FileDigest],
    actual: &[(String, Vec<u8>)],
) -> Vec<String> {
    let mut problems = Vec::new();
    for want in declared {
        match actual.iter().find(|(path, _)| path == &want.path) {
            None => problems.push(format!("missing file '{}'", want.path)),
            Some((_, bytes)) => {
                if bytes.len() as u64 != want.size {
                    problems.push(format!(
                        "size mismatch for '{}': declared {}, actual {}",
                        want.path,
                        want.size,
                        bytes.len()
                    ));
                } else if sha256_hex(bytes) != want.sha256 {
                    problems.push(format!("checksum mismatch for '{}'", want.path));
                }
            }
        }
    }
    for (path, _) in actual {
        if !declared.iter().any(|d| &d.path == path) {
            problems.push(format!("undeclared file '{path}' in package"));
        }
    }
    problems
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureAlgorithm {
    Ed25519,
    Minisign,
    Sigstore,
}

impl SignatureAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            SignatureAlgorithm::Ed25519 => "ed25519",
            SignatureAlgorithm::Minisign => "minisign",
            SignatureAlgorithm::Sigstore => "sigstore",
        }
    }
}

/// A detached signature over the package digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    pub algorithm: SignatureAlgorithm,
    pub key_id: String,
    /// Base64 (standard, padded) signature bytes.
    pub value: String,
    /// Package digest this signature covers; must equal the
    /// computed digest or verification fails before crypto.
    pub signed_digest: String,
}

impl Signature {
    pub fn validate_shape(&self) -> PluginResult<()> {
        if self.key_id.trim().is_empty() {
            return Err(PluginError::Trust("signature has an empty key_id".into()));
        }
        if !is_sha256_hex(&self.signed_digest) {
            return Err(PluginError::Trust(
                "signature signed_digest is not a SHA-256 hex digest".into(),
            ));
        }
        if !is_base64(&self.value) || self.value.len() < 16 {
            return Err(PluginError::Trust(
                "signature value is not plausible base64".into(),
            ));
        }
        Ok(())
    }
}

fn is_base64(text: &str) -> bool {
    !text.is_empty()
        && text.len() % 4 == 0
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
}

/// Injected cryptographic verification. Hosts wire a real
/// ed25519/minisign/sigstore implementation; tests wire a
/// fake. Returning `Err` means "could not check", which the
/// report surfaces as not_checked, distinct from invalid.
pub trait SignatureVerifier {
    fn verify(&self, signature: &Signature, digest: &str) -> Result<bool, String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignatureStatus {
    Valid,
    Invalid,
    /// No signature present.
    Unsigned,
    /// Signature present but no verifier wired / check failed
    /// to run. Never treated as valid.
    NotChecked,
    /// Signed by a key the policy does not trust.
    UntrustedKey,
}

/// Revocation entry (RM-1931): a plugin id, optionally one
/// version or one signing key, with a reason users see.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Revocation {
    pub plugin_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<SemVer>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevocationList {
    /// Monotonic list version; hosts refuse older lists so a
    /// stale mirror cannot un-revoke a plugin.
    pub list_version: u64,
    #[serde(default)]
    pub entries: Vec<Revocation>,
}

impl RevocationList {
    pub fn check(&self, plugin_id: &str, version: &SemVer, key_id: &str) -> Option<&Revocation> {
        self.entries.iter().find(|entry| {
            entry.plugin_id == plugin_id
                && entry.version.as_ref().map(|v| v == version).unwrap_or(true)
                && (entry.key_id.is_empty() || entry.key_id == key_id)
        })
    }

    /// Merge a newer list; older/equal lists are refused.
    pub fn accept_newer(&mut self, incoming: RevocationList) -> PluginResult<()> {
        if incoming.list_version <= self.list_version {
            return Err(PluginError::Trust(format!(
                "revocation list v{} is not newer than v{}",
                incoming.list_version, self.list_version
            )));
        }
        *self = incoming;
        Ok(())
    }
}

/// What this install requires before a package may install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustPolicy {
    pub require_signature: bool,
    /// Empty = any key accepted (still recorded). Non-empty =
    /// allowlist; other keys report UntrustedKey.
    #[serde(default)]
    pub trusted_key_ids: Vec<String>,
    #[serde(default)]
    pub allow_unsigned_local: bool,
}

impl Default for TrustPolicy {
    fn default() -> Self {
        TrustPolicy {
            require_signature: true,
            trusted_key_ids: Vec::new(),
            allow_unsigned_local: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustReport {
    pub package_digest: String,
    pub file_problems: Vec<String>,
    pub signature_status: SignatureStatus,
    pub revoked: Option<String>,
    /// Final gate: install may proceed.
    pub accepted: bool,
    pub reasons: Vec<String>,
}

/// Full offline verification of one package. `source_is_local`
/// distinguishes a developer's local directory (unsigned may
/// be allowed with a warning) from registry/marketplace
/// bytes (signature required by default policy).
#[allow(clippy::too_many_arguments)]
pub fn verify_package(
    plugin_id: &str,
    version: &SemVer,
    declared_files: &[FileDigest],
    actual_files: &[(String, Vec<u8>)],
    signature: Option<&Signature>,
    policy: &TrustPolicy,
    revocations: &RevocationList,
    verifier: Option<&dyn SignatureVerifier>,
    source_is_local: bool,
) -> TrustReport {
    let digest = package_digest(declared_files);
    let file_problems = verify_files(declared_files, actual_files);
    let mut reasons = Vec::new();
    if !file_problems.is_empty() {
        reasons.push(format!("{} file problem(s)", file_problems.len()));
    }
    let key_id = signature.map(|s| s.key_id.as_str()).unwrap_or("");
    let revoked = revocations
        .check(plugin_id, version, key_id)
        .map(|r| r.reason.clone());
    if let Some(reason) = &revoked {
        reasons.push(format!("revoked: {reason}"));
    }
    let signature_status = match signature {
        None => {
            if policy.require_signature && !(source_is_local && policy.allow_unsigned_local) {
                reasons.push("unsigned package from a non-local source".to_string());
            } else if source_is_local {
                reasons.push("unsigned local package (allowed by policy, recorded)".to_string());
            }
            SignatureStatus::Unsigned
        }
        Some(sig) => {
            if let Err(e) = sig.validate_shape() {
                reasons.push(e.to_string());
                SignatureStatus::Invalid
            } else if sig.signed_digest != digest {
                reasons.push("signature covers a different package digest".to_string());
                SignatureStatus::Invalid
            } else if !policy.trusted_key_ids.is_empty()
                && !policy.trusted_key_ids.iter().any(|k| k == &sig.key_id)
            {
                reasons.push(format!("signing key '{}' is not trusted", sig.key_id));
                SignatureStatus::UntrustedKey
            } else {
                match verifier {
                    None => {
                        reasons.push(
                            "signature present but no verifier wired; not checked".to_string(),
                        );
                        SignatureStatus::NotChecked
                    }
                    Some(v) => match v.verify(sig, &digest) {
                        Ok(true) => SignatureStatus::Valid,
                        Ok(false) => {
                            reasons.push("signature verification failed".to_string());
                            SignatureStatus::Invalid
                        }
                        Err(e) => {
                            reasons.push(format!("signature check could not run: {e}"));
                            SignatureStatus::NotChecked
                        }
                    },
                }
            }
        }
    };
    let signature_blocks = match signature_status {
        SignatureStatus::Valid => false,
        SignatureStatus::Unsigned => {
            policy.require_signature && !(source_is_local && policy.allow_unsigned_local)
        }
        // Invalid/untrusted always block. NotChecked blocks
        // when policy requires a signature: "couldn't check"
        // must not silently become "trusted".
        SignatureStatus::Invalid | SignatureStatus::UntrustedKey => true,
        SignatureStatus::NotChecked => policy.require_signature,
    };
    let accepted = file_problems.is_empty() && revoked.is_none() && !signature_blocks;
    TrustReport {
        package_digest: digest,
        file_problems,
        signature_status,
        revoked,
        accepted,
        reasons,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeVerifier(bool);
    impl SignatureVerifier for FakeVerifier {
        fn verify(&self, _sig: &Signature, _digest: &str) -> Result<bool, String> {
            Ok(self.0)
        }
    }

    fn package() -> (Vec<FileDigest>, Vec<(String, Vec<u8>)>) {
        let actual = vec![
            ("plugin.json".to_string(), b"{}".to_vec()),
            ("lint.wasm".to_string(), b"wasm-bytes".to_vec()),
        ];
        let declared = actual
            .iter()
            .map(|(path, bytes)| FileDigest {
                path: path.clone(),
                sha256: sha256_hex(bytes),
                size: bytes.len() as u64,
            })
            .collect();
        (declared, actual)
    }

    fn signed(digest: &str) -> Signature {
        Signature {
            algorithm: SignatureAlgorithm::Ed25519,
            key_id: "acme-2026".into(),
            value: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into(),
            signed_digest: digest.to_string(),
        }
    }

    #[test]
    fn digest_is_order_independent_and_tamper_evident() {
        let (declared, mut actual) = package();
        let mut reversed = declared.clone();
        reversed.reverse();
        assert_eq!(package_digest(&declared), package_digest(&reversed));
        assert!(verify_files(&declared, &actual).is_empty());
        actual[1].1.push(0);
        assert_eq!(verify_files(&declared, &actual).len(), 1);
        actual.push(("evil.sh".into(), b"x".to_vec()));
        assert!(verify_files(&declared, &actual)
            .iter()
            .any(|p| p.contains("undeclared")));
    }

    #[test]
    fn signed_trusted_package_accepts() {
        let (declared, actual) = package();
        let sig = signed(&package_digest(&declared));
        let report = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            Some(&sig),
            &TrustPolicy::default(),
            &RevocationList::default(),
            Some(&FakeVerifier(true)),
            false,
        );
        assert!(report.accepted, "{:?}", report.reasons);
        assert_eq!(report.signature_status, SignatureStatus::Valid);
    }

    #[test]
    fn unsigned_remote_and_unchecked_signature_block() {
        let (declared, actual) = package();
        let unsigned = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            None,
            &TrustPolicy::default(),
            &RevocationList::default(),
            None,
            false,
        );
        assert!(!unsigned.accepted);
        // Same package from a local directory: allowed, recorded.
        let local = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            None,
            &TrustPolicy::default(),
            &RevocationList::default(),
            None,
            true,
        );
        assert!(local.accepted);
        // Signature present, nobody checked it: blocked.
        let sig = signed(&package_digest(&declared));
        let unchecked = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            Some(&sig),
            &TrustPolicy::default(),
            &RevocationList::default(),
            None,
            false,
        );
        assert_eq!(unchecked.signature_status, SignatureStatus::NotChecked);
        assert!(!unchecked.accepted);
    }

    #[test]
    fn revocation_and_untrusted_key_block() {
        let (declared, actual) = package();
        let sig = signed(&package_digest(&declared));
        let revocations = RevocationList {
            list_version: 7,
            entries: vec![Revocation {
                plugin_id: "acme.lint".into(),
                version: Some(SemVer::new(1, 0, 0)),
                key_id: String::new(),
                reason: "compromised release".into(),
            }],
        };
        let report = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            Some(&sig),
            &TrustPolicy::default(),
            &revocations,
            Some(&FakeVerifier(true)),
            false,
        );
        assert!(!report.accepted);
        assert_eq!(report.revoked.as_deref(), Some("compromised release"));
        // Other version not revoked.
        assert!(revocations
            .check("acme.lint", &SemVer::new(1, 0, 1), "acme-2026")
            .is_none());

        let policy = TrustPolicy {
            trusted_key_ids: vec!["someone-else".into()],
            ..Default::default()
        };
        let report = verify_package(
            "acme.lint",
            &SemVer::new(1, 0, 0),
            &declared,
            &actual,
            Some(&sig),
            &policy,
            &RevocationList::default(),
            Some(&FakeVerifier(true)),
            false,
        );
        assert_eq!(report.signature_status, SignatureStatus::UntrustedKey);
        assert!(!report.accepted);
    }

    #[test]
    fn stale_revocation_list_is_refused() {
        let mut list = RevocationList {
            list_version: 3,
            entries: Vec::new(),
        };
        assert!(list
            .accept_newer(RevocationList {
                list_version: 3,
                entries: Vec::new()
            })
            .is_err());
        assert!(list
            .accept_newer(RevocationList {
                list_version: 4,
                entries: Vec::new()
            })
            .is_ok());
    }
}
