//! Domain G proof dimensions for remaining cells: D12
//! performance budget, D22 integration, D23 golden, D24
//! fuzz/property, D25 CI gate, D48 acceptance, D49 proof
//! artifact.
//!
//! Honesty law (RM-1850): synthetic samples are never
//! labelled measured. `budget_judge` judges numbers;
//! `judge_measured` additionally refuses synthetic
//! provenance, so a model run cannot count as hardware
//! performance. Golden/proof manifests are hash-judged
//! here; recording them in CI and signing are integrator
//! work, and acceptance execution stays Blocked.

use std::collections::BTreeMap;

use sha2::{Digest, Sha256};

use crate::write_g_catalog::WorkstreamProfile;
use crate::write_g_harden::{make_id, validate_id};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProofError {
    Invalid(String),
    SyntheticProvenance,
    Mismatch { expected: String, actual: String },
}

impl ProofError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "proof.invalid",
            Self::SyntheticProvenance => "proof.synthetic_provenance",
            Self::Mismatch { .. } => "proof.mismatch",
        }
    }
}

pub type ProofResult<T> = Result<T, ProofError>;

fn invalid(message: impl Into<String>) -> ProofError {
    ProofError::Invalid(message.into())
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// ------------------------------------------------------ D12 budget judge

/// Nearest-rank percentile of a non-empty sample set.
pub fn percentile(samples: &[u64], pct: u32) -> ProofResult<u64> {
    if samples.is_empty() || pct > 100 {
        return Err(invalid("percentile needs samples and pct <= 100"));
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let rank = (u64::from(pct) * (sorted.len() as u64 - 1)) / 100;
    Ok(sorted[rank as usize])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetVerdict {
    pub budget_ms: u64,
    pub p50_ms: u64,
    pub p95_ms: u64,
    pub max_ms: u64,
    pub pass: bool,
}

/// Judge samples against this workstream's budget. The
/// verdict is about the numbers only; provenance is judged
/// separately by `judge_measured`.
pub fn budget_judge(p: &WorkstreamProfile, samples_ms: &[u64]) -> ProofResult<BudgetVerdict> {
    let p95 = percentile(samples_ms, 95)?;
    Ok(BudgetVerdict {
        budget_ms: p.budget_ms,
        p50_ms: percentile(samples_ms, 50)?,
        p95_ms: p95,
        max_ms: *samples_ms.iter().max().unwrap_or(&0),
        pass: p95 <= p.budget_ms,
    })
}

/// Where performance samples came from. Only `Measured`
/// with a named machine may support a performance claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Provenance {
    Synthetic,
    Model,
    Measured { machine: String },
}

pub fn judge_measured(
    p: &WorkstreamProfile,
    samples_ms: &[u64],
    provenance: &Provenance,
) -> ProofResult<BudgetVerdict> {
    match provenance {
        Provenance::Measured { machine } if !machine.trim().is_empty() => {
            budget_judge(p, samples_ms)
        }
        _ => Err(ProofError::SyntheticProvenance),
    }
}

// --------------------------------------------------- D22 integration

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntegrationScenario {
    pub name: String,
    pub steps: Vec<String>,
}

pub fn integration_scenario(p: &WorkstreamProfile) -> IntegrationScenario {
    IntegrationScenario {
        name: format!("{}-integration", p.code.to_lowercase()),
        steps: vec![
            format!("produce {} record", p.entity),
            "serialize record".to_string(),
            "parse record".to_string(),
            format!("judge against {}", p.proof),
        ],
    }
}

/// Produce -> serialize -> parse -> judge over a real
/// record built from the profile. Returns the record hash.
pub fn run_integration_model(p: &WorkstreamProfile) -> ProofResult<String> {
    let mut record = BTreeMap::new();
    record.insert("workstream".to_string(), p.code.to_string());
    record.insert("entity".to_string(), p.entity.to_string());
    record.insert("command".to_string(), p.command.to_string());
    record.insert("proof".to_string(), p.proof.to_string());
    let text = serde_json::to_string(&record).map_err(|e| invalid(e.to_string()))?;
    let parsed: BTreeMap<String, String> =
        serde_json::from_str(&text).map_err(|e| invalid(e.to_string()))?;
    if parsed != record {
        return Err(ProofError::Mismatch {
            expected: text.clone(),
            actual: format!("{parsed:?}"),
        });
    }
    Ok(sha256_hex(text.as_bytes()))
}

// -------------------------------------------------------- D23 golden

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoldenManifest {
    pub fixture: &'static str,
    pub sha256: String,
    /// Table/model goldens are labelled, never passed off
    /// as image/frame goldens.
    pub kind: &'static str,
}

pub fn golden_manifest(p: &WorkstreamProfile, payload: &[u8]) -> GoldenManifest {
    GoldenManifest {
        fixture: p.golden,
        sha256: sha256_hex(payload),
        kind: "table-model",
    }
}

pub fn judge_golden(
    expected: &GoldenManifest,
    actual: &GoldenManifest,
) -> ProofResult<()> {
    if expected.fixture != actual.fixture || expected.sha256 != actual.sha256 {
        return Err(ProofError::Mismatch {
            expected: format!("{}:{}", expected.fixture, expected.sha256),
            actual: format!("{}:{}", actual.fixture, actual.sha256),
        });
    }
    Ok(())
}

// ----------------------------------------------- D24 fuzz / property

/// Deterministic LCG step (Knuth constants); no randomness
/// source, same seed -> same sweep on every machine.
pub fn lcg_next(state: u64) -> u64 {
    state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407)
}

/// Seeded property sweep: generated ids validate, mutated
/// ids are rejected, cell ids stay in range. Returns the
/// number of rounds executed.
pub fn property_sweep(p: &WorkstreamProfile, seed: u64, rounds: u32) -> ProofResult<u32> {
    if rounds == 0 {
        return Err(invalid("property sweep needs at least one round"));
    }
    let mut state = seed ^ u64::from(p.base);
    for _ in 0..rounds {
        state = lcg_next(state);
        let seq = state % 1_000_000;
        let id = make_id(p, seq);
        validate_id(p, &id).map_err(invalid)?;
        // Flip the checksum digit: must be rejected.
        let mut mutated = id.clone();
        let last = mutated.pop().unwrap_or('0');
        let flipped = if last == '9' { '0' } else { '9' };
        mutated.push(flipped);
        if validate_id(p, &mutated).is_ok() {
            return Err(invalid(format!("mutated id accepted: {mutated}")));
        }
    }
    Ok(rounds)
}

/// Malformed inputs every workstream validator must reject.
pub fn malformed_inputs(p: &WorkstreamProfile) -> Vec<String> {
    vec![
        String::new(),
        format!("{}-not-a-number", p.id_prefix),
        format!("{}99999999999999999999-0", p.id_prefix),
        "../etc/passwd".to_string(),
        format!("{}-1", p.id_prefix),
    ]
}

// -------------------------------------------------------- D25 CI gate

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    pub name: String,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateVerdict {
    pub pass: bool,
    pub blockers: Vec<String>,
}

/// Required checks for this workstream's CI gate.
pub fn required_checks(p: &WorkstreamProfile) -> Vec<String> {
    vec![
        "fmt".to_string(),
        "clippy".to_string(),
        "test".to_string(),
        p.gate.to_string(),
    ]
}

/// A gate passes only when every required check is present
/// and passing; missing checks block, never default-pass.
pub fn ci_gate(p: &WorkstreamProfile, checks: &[CheckResult]) -> GateVerdict {
    let mut blockers = Vec::new();
    for required in required_checks(p) {
        match checks.iter().find(|c| c.name == required) {
            Some(check) if check.passed => {}
            Some(_) => blockers.push(format!("{required} failed")),
            None => blockers.push(format!("{required} missing")),
        }
    }
    GateVerdict {
        pass: blockers.is_empty(),
        blockers,
    }
}

// ---------------------------------------------------- D48 acceptance

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptanceStep {
    pub name: String,
    pub precondition: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptanceScript {
    pub name: &'static str,
    pub steps: Vec<AcceptanceStep>,
    /// Execution + human verdict are still owed (Blocked).
    pub blocked_reason: &'static str,
}

pub fn acceptance_script(p: &WorkstreamProfile) -> AcceptanceScript {
    AcceptanceScript {
        name: p.acceptance,
        steps: vec![
            AcceptanceStep {
                name: format!("prepare {}", p.entity),
                precondition: "clean workspace".to_string(),
            },
            AcceptanceStep {
                name: format!("run {}", p.command),
                precondition: format!("{} panel open", p.panel),
            },
            AcceptanceStep {
                name: format!("verify {}", p.proof),
                precondition: "command succeeded".to_string(),
            },
            AcceptanceStep {
                name: format!("approve {}", p.approval),
                precondition: "proof verified".to_string(),
            },
            AcceptanceStep {
                name: format!("archive {}", p.backup),
                precondition: "approval recorded".to_string(),
            },
        ],
        blocked_reason: "end-to-end execution and human verdict owed",
    }
}

pub fn validate_acceptance_script(
    p: &WorkstreamProfile,
    script: &AcceptanceScript,
) -> ProofResult<()> {
    if script.name != p.acceptance {
        return Err(invalid(format!(
            "acceptance script {} is not {}",
            script.name, p.acceptance
        )));
    }
    if script.steps.len() < 4
        || script
            .steps
            .iter()
            .any(|s| s.name.trim().is_empty() || s.precondition.trim().is_empty())
    {
        return Err(invalid("acceptance steps incomplete"));
    }
    let mut names: Vec<&str> = script.steps.iter().map(|s| s.name.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    if names.len() != script.steps.len() {
        return Err(invalid("acceptance step names must be unique"));
    }
    Ok(())
}

// --------------------------------------------------- D49 proof bundle

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofBundle {
    pub workstream: &'static str,
    pub artifact: &'static str,
    pub commit: String,
    pub sha256: String,
    /// Signing is integrator/release work; never implied.
    pub signed: bool,
}

pub fn proof_bundle(p: &WorkstreamProfile, payload: &[u8], commit: &str) -> ProofBundle {
    let mut material = Vec::new();
    material.extend_from_slice(p.code.as_bytes());
    material.extend_from_slice(b"|");
    material.extend_from_slice(commit.as_bytes());
    material.extend_from_slice(b"|");
    material.extend_from_slice(payload);
    ProofBundle {
        workstream: p.code,
        artifact: p.proof,
        commit: commit.to_string(),
        sha256: sha256_hex(&material),
        signed: false,
    }
}

pub fn verify_proof_bundle(
    p: &WorkstreamProfile,
    bundle: &ProofBundle,
    payload: &[u8],
) -> ProofResult<()> {
    let expected = proof_bundle(p, payload, &bundle.commit);
    if bundle.workstream != p.code || bundle.sha256 != expected.sha256 {
        return Err(ProofError::Mismatch {
            expected: expected.sha256,
            actual: bundle.sha256.clone(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::write_g_catalog::{remaining_dims, PROFILES};

    fn has(p: &WorkstreamProfile, dim: u8) -> bool {
        remaining_dims(p).contains(&dim)
    }

    #[test]
    fn budget_percentiles_and_provenance_law() {
        assert_eq!(percentile(&[10, 20, 30, 40], 50).unwrap(), 20);
        assert_eq!(percentile(&[10, 20, 30, 40], 95).unwrap(), 30);
        assert!(percentile(&[], 50).is_err());
        for p in PROFILES {
            if has(p, 12) {
                let within = vec![p.budget_ms / 2; 20];
                assert!(budget_judge(p, &within).unwrap().pass);
                let over = vec![p.budget_ms.saturating_mul(2); 20];
                assert!(!budget_judge(p, &over).unwrap().pass);
                // Synthetic/model samples cannot support a
                // measured-performance claim (RM-1850).
                assert_eq!(
                    judge_measured(p, &within, &Provenance::Synthetic)
                        .unwrap_err()
                        .code(),
                    "proof.synthetic_provenance"
                );
                assert!(judge_measured(
                    p,
                    &within,
                    &Provenance::Measured {
                        machine: "test-rig".to_string()
                    }
                )
                .is_ok());
            }
        }
    }

    #[test]
    fn integration_golden_and_proof_roundtrip() {
        for p in PROFILES {
            if has(p, 22) {
                assert_eq!(integration_scenario(p).steps.len(), 4);
                let hash = run_integration_model(p).unwrap();
                assert_eq!(hash.len(), 64);
                assert_eq!(hash, run_integration_model(p).unwrap());
            }
            if has(p, 23) {
                let golden = golden_manifest(p, b"payload");
                assert_eq!(golden.kind, "table-model");
                judge_golden(&golden, &golden_manifest(p, b"payload")).unwrap();
                assert!(judge_golden(&golden, &golden_manifest(p, b"other")).is_err());
            }
            if has(p, 49) {
                let bundle = proof_bundle(p, b"evidence", "abc123");
                assert!(!bundle.signed);
                verify_proof_bundle(p, &bundle, b"evidence").unwrap();
                assert!(verify_proof_bundle(p, &bundle, b"tampered").is_err());
            }
        }
    }

    #[test]
    fn property_sweep_and_malformed_rejection() {
        for p in PROFILES {
            if has(p, 24) {
                assert_eq!(property_sweep(p, 42, 64).unwrap(), 64);
                assert!(property_sweep(p, 42, 0).is_err());
                for bad in malformed_inputs(p) {
                    assert!(validate_id(p, &bad).is_err(), "{} accepted {bad:?}", p.code);
                }
            }
        }
    }

    #[test]
    fn ci_gate_and_acceptance_script() {
        for p in PROFILES {
            if has(p, 25) {
                let green: Vec<CheckResult> = required_checks(p)
                    .into_iter()
                    .map(|name| CheckResult { name, passed: true })
                    .collect();
                assert!(ci_gate(p, &green).pass);
                assert!(!ci_gate(p, &green[..green.len() - 1]).pass);
                let mut red = green.clone();
                red[0].passed = false;
                let verdict = ci_gate(p, &red);
                assert!(!verdict.pass && verdict.blockers.len() == 1);
            }
            if has(p, 48) {
                let script = acceptance_script(p);
                validate_acceptance_script(p, &script).unwrap();
                assert!(!script.blocked_reason.is_empty());
            }
        }
    }
}
