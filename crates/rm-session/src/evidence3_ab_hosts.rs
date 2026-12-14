//! Phase G writer 1 (A+B remaining): host bindings, tutorial
//! execution and acceptance demos for the 40 A/B workstreams.
//!
//! A host binding resolves a workstream's primary command against
//! the real `COMMAND_REGISTRY` and its RMScript builtins against
//! `rm_script::all_builtin_names()` — the same live bindings the
//! Phase E/F validators used. The tutorial then executes the
//! `evidence3_ab_models` envelope end to end for that workstream:
//! bind host, instantiate template, capability-checked write,
//! export/import round-trip, golden-hash verification. That
//! execution is the D22/D31/D48 model proof; it is an in-process
//! native host model, not a live editor/GPU session, and the
//! evidence doc says so explicitly.

use crate::evidence3_ab_catalog::{rm_id3, Evidence3Entry};
use crate::evidence3_ab_models::{fnv1a64, Envelope};
use crate::COMMAND_REGISTRY;

/// A workstream resolved against the live host registries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostBinding {
    pub workstream: String,
    pub host_command: String,
    pub category: String,
    pub capability: String,
    pub mutating: bool,
    pub journaled: bool,
    pub builtins: Vec<String>,
}

/// Resolve a workstream's host command and builtins against the
/// live registries (D31 native host surface model). Unknown
/// commands/builtins are errors, never silently skipped.
pub fn bind_host(entry: &Evidence3Entry) -> Result<HostBinding, String> {
    let info = COMMAND_REGISTRY
        .iter()
        .find(|info| info.name == entry.host_command)
        .ok_or_else(|| {
            format!(
                "{}: host command {} not in COMMAND_REGISTRY",
                entry.workstream, entry.host_command
            )
        })?;
    for command in entry.commands {
        if !COMMAND_REGISTRY.iter().any(|info| info.name == *command) {
            return Err(format!(
                "{}: command {command} not in COMMAND_REGISTRY",
                entry.workstream
            ));
        }
    }
    let known = rm_script::all_builtin_names();
    let mut builtins = Vec::new();
    for builtin in entry.builtins {
        if !known.contains(builtin) {
            return Err(format!(
                "{}: builtin {builtin} not in all_builtin_names()",
                entry.workstream
            ));
        }
        builtins.push((*builtin).to_string());
    }
    Ok(HostBinding {
        workstream: entry.workstream.to_string(),
        host_command: info.name.to_string(),
        category: info.category.to_string(),
        capability: format!("{:?}", info.capability),
        mutating: info.mutating,
        journaled: info.journaled,
        builtins,
    })
}

/// One tutorial step: what a new user does, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialStep {
    pub title: String,
    pub action: String,
}

/// The runnable tutorial for a workstream (D27 was claimed in
/// Phase E; Phase G executes it as the D22/D48 proof).
pub fn tutorial_steps(entry: &Evidence3Entry) -> Vec<TutorialStep> {
    vec![
        TutorialStep {
            title: format!("Inspect the {} host", entry.workstream),
            action: format!("resolve {} in COMMAND_REGISTRY", entry.host_command),
        },
        TutorialStep {
            title: "Instantiate the starter template".to_string(),
            action: format!("template {}-starter", entry.workstream.to_lowercase()),
        },
        TutorialStep {
            title: "Make one capability-checked edit".to_string(),
            action: "set tutorial=done under the write capability".to_string(),
        },
        TutorialStep {
            title: "Export, re-import and verify the golden hash".to_string(),
            action: "export_text -> import_text -> golden_hash".to_string(),
        },
    ]
}

/// Outcome of executing a workstream tutorial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TutorialReport {
    pub workstream: String,
    pub steps_completed: usize,
    pub host_command: String,
    pub seed_hash: u64,
    pub final_hash: u64,
    pub ops: u64,
}

/// Execute a workstream tutorial end to end (D22 integration
/// model): live host binding plus the envelope models. The seed
/// golden hash must match the catalog (D23) or this errors.
pub fn run_tutorial(entry: &Evidence3Entry) -> Result<TutorialReport, String> {
    let binding = bind_host(entry)?;
    let seed = Envelope::seed(entry.workstream, entry.title, entry.host_command);
    if seed.golden_hash() != entry.golden_hash {
        return Err(format!(
            "{}: seed golden hash {:016x} != catalog {:016x}",
            entry.workstream,
            seed.golden_hash(),
            entry.golden_hash
        ));
    }
    let template = format!("{}-starter", entry.workstream.to_lowercase());
    let mut env = Envelope::instantiate_template(
        entry.workstream,
        entry.title,
        entry.host_command,
        &template,
    )
    .map_err(|e| format!("{}: template failed: {e:?}", entry.workstream))?;
    env.set("tutorial", "done", "tutorial")
        .map_err(|e| format!("{}: tutorial edit failed: {e:?}", entry.workstream))?;
    let (text, loss) = env.export_text();
    if !loss.is_empty() {
        return Err(format!(
            "{}: tutorial export lost keys {loss:?}",
            entry.workstream
        ));
    }
    let back = Envelope::import_text(&text)
        .map_err(|e| format!("{}: tutorial import failed: {e:?}", entry.workstream))?;
    if back.golden_hash() != env.golden_hash() {
        return Err(format!(
            "{}: tutorial round-trip hash drift",
            entry.workstream
        ));
    }
    Ok(TutorialReport {
        workstream: entry.workstream.to_string(),
        steps_completed: tutorial_steps(entry).len(),
        host_command: binding.host_command,
        seed_hash: seed.golden_hash(),
        final_hash: env.golden_hash(),
        ops: env.ops(),
    })
}

/// Acceptance demo (D48): tutorial plus undo, backup/restore and
/// journal recovery, all verified against hashes. Returns a
/// one-line human-readable verdict.
pub fn acceptance_demo(entry: &Evidence3Entry) -> Result<String, String> {
    let report = run_tutorial(entry)?;
    let mut env = Envelope::seed(entry.workstream, entry.title, entry.host_command);
    env.set("demo", "first", "demo")
        .map_err(|e| format!("{}: demo edit failed: {e:?}", entry.workstream))?;
    let journal = env.journal().to_vec();
    let recovered = Envelope::recover(entry.workstream, entry.title, entry.host_command, &journal)
        .map_err(|e| format!("{}: demo recovery failed: {e:?}", entry.workstream))?;
    if recovered.golden_hash() != env.golden_hash() {
        return Err(format!("{}: demo recovery hash drift", entry.workstream));
    }
    let restored = Envelope::restore(&env.backup())
        .map_err(|e| format!("{}: demo restore failed: {e:?}", entry.workstream))?;
    if restored.golden_hash() != env.golden_hash() {
        return Err(format!("{}: demo restore hash drift", entry.workstream));
    }
    if !env.undo() || env.golden_hash() != entry.golden_hash {
        return Err(format!(
            "{}: demo undo did not return to seed",
            entry.workstream
        ));
    }
    Ok(format!(
        "{} {} demo ok: host={} steps={} seed={:016x} final={:016x}",
        entry.workstream,
        entry.title,
        report.host_command,
        report.steps_completed,
        report.seed_hash,
        report.final_hash
    ))
}

/// Proof artifact manifest (D49): deterministic text naming the
/// workstream, host, golden hash, tutorial result and every
/// Phase G claimed cell. Its hash is the artifact identity.
pub fn proof_manifest(entry: &Evidence3Entry) -> Result<String, String> {
    let report = run_tutorial(entry)?;
    let mut out = String::new();
    out.push_str("rm-evidence3-proof/1\n");
    out.push_str(&format!("workstream={}\n", entry.workstream));
    out.push_str(&format!("title={}\n", entry.title));
    out.push_str(&format!("host={}\n", report.host_command));
    out.push_str(&format!("seed_hash={:016x}\n", report.seed_hash));
    out.push_str(&format!("tutorial_hash={:016x}\n", report.final_hash));
    out.push_str(&format!("tutorial_steps={}\n", report.steps_completed));
    for dim in entry.claimed_new_dims {
        out.push_str(&format!("cell=RM-{} D{dim:02}\n", rm_id3(entry.base, *dim)));
    }
    for dim in entry.missing_dims {
        out.push_str(&format!("missing=D{dim:02}\n"));
    }
    Ok(out)
}

/// Hash identity of a proof manifest (D49).
pub fn proof_manifest_hash(entry: &Evidence3Entry) -> Result<u64, String> {
    Ok(fnv1a64(proof_manifest(entry)?.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evidence3_ab_catalog::EVIDENCE3_AB;

    #[test]
    fn every_workstream_binds_to_a_live_host() {
        assert_eq!(EVIDENCE3_AB.len(), 40);
        for entry in EVIDENCE3_AB {
            let binding = bind_host(entry).expect("host binding");
            assert_eq!(binding.workstream, entry.workstream);
            assert_eq!(binding.host_command, entry.host_command);
            assert!(!binding.category.is_empty());
        }
    }

    #[test]
    fn every_tutorial_executes_and_matches_golden() {
        for entry in EVIDENCE3_AB {
            let report = run_tutorial(entry).expect("tutorial");
            assert_eq!(report.steps_completed, 4, "{}", entry.workstream);
            assert_eq!(report.seed_hash, entry.golden_hash, "{}", entry.workstream);
            assert_ne!(report.final_hash, report.seed_hash);
            assert_eq!(tutorial_steps(entry).len(), 4);
        }
    }

    #[test]
    fn every_acceptance_demo_and_proof_manifest() {
        for entry in EVIDENCE3_AB {
            let verdict = acceptance_demo(entry).expect("demo");
            assert!(verdict.contains(entry.workstream), "{verdict}");
            let manifest = proof_manifest(entry).expect("manifest");
            assert!(manifest.contains("rm-evidence3-proof/1"));
            assert_eq!(
                proof_manifest_hash(entry).expect("hash"),
                fnv1a64(manifest.as_bytes())
            );
            for dim in entry.claimed_new_dims {
                assert!(
                    manifest.contains(&format!("RM-{}", rm_id3(entry.base, *dim))),
                    "{} D{dim:02} absent from proof manifest",
                    entry.workstream
                );
            }
        }
    }

    #[test]
    fn unknown_host_is_rejected() {
        let mut bad = *EVIDENCE3_AB.first().expect("first entry");
        bad.host_command = "no_such_host_command";
        assert!(bind_host(&bad).is_err());
        assert!(run_tutorial(&bad).is_err());
    }
}
