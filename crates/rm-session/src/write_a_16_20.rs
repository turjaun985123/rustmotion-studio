//! WRITE-ONLY phase, domain A: A16-A20 implementation +
//! per-cell tests for the cells Phase H left unwritten (missing
//! list in `docs/mega/h-a-cells.md` on `mega/h-a`, plus D50).
//! WRITTEN, NOT VERIFIED: unwired new file, no CI has run, the
//! ledger must not count these cells yet. Each test drives the
//! shared dimension engine in `write_a_common` with this
//! workstream's real `agent_*` fixture and profile, and pins
//! workstream-specific values. Cell map: `docs/mega/w-a-cells.md`.

#![allow(dead_code)]

#[cfg(test)]
use std::collections::BTreeMap;

use crate::write_a_common::*;

// A16 Autonomous QA and regression triage
pub const A16_PROFILE: Profile = Profile {
    workstream: "A16",
    title: "Autonomous QA and regression triage",
    artifact: "qa-triage",
    unit: "observation",
    cli_verb: "triage-qa",
    web_fallback: "gate summary viewer",
    web_degraded: &["metric charts", "owner routing"],
    dcc_target: "qa-report-json",
    dcc_losses: &["owner hints dropped", "relative deltas rounded"],
    telemetry_events: &["qa_triaged", "regression_found", "gate_passed"],
    cache_namespace: "write-a/a16",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "gate verdict only",
    quality_metric: "qa-gate-score",
    quality_final_threshold_milli: 900,
    cost_unit: "qa-credit",
    approval_action: "override QA gate",
    plugin_hooks: &["on_triage", "on_gate"],
    asset_derivatives: &["triage-report", "gate-summary"],
    privacy_fields: &["metric_detail", "scene_name"],
    deprecated_subject: "manual-regression-list",
    deprecation_hint: "use triage observations",
    template_name: "qa-triage-preset",
    template_params: &["build", "tolerance"],
    owner: "agentic-studio/a16-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze observation mutations and snapshot the qa-triage",
        "re-run the A16 validator on the last good fixture",
        "escalate with subject digest, verdict and failing observation id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "qa-gate-tests",
    ],
    api_surface: &["agent_qa_triage", "agent_qa_gate", "agent_qa_report"],
    label_en: "QA triage",
    label_bn: "QA বাছাই",
};

pub fn a16_subject() -> Subject {
    use crate::agent_critique::{qa_gate, triage_observations, QaObservation};
    let obs = |metric: &str, baseline: f64, current: f64| QaObservation {
        metric: metric.into(),
        baseline,
        current,
        detail: format!("{metric} check"),
    };
    let observations = vec![
        obs("sharpness", 0.62, 0.60),
        obs("contrast", 0.44, 0.43),
        obs("fps", 30.0, 29.0),
        obs("subtitle_contrast", 0.82, 0.80),
        obs("render_ms", 120.0, 126.0),
    ];
    let verdicts = triage_observations(&observations, 0.10);
    let gate = qa_gate(&verdicts);
    let items = observations
        .iter()
        .enumerate()
        .map(|(i, o)| work_item(&o.metric, (o.current * 10.0) as u64 + 1, 1, 512, i == 0))
        .collect();
    Subject {
        workstream: "A16".into(),
        artifact: "qa-triage".into(),
        verdict: format!(
            "regressions={} gate_passes={} total={}",
            gate.regressions, gate.gate_passes, gate.total
        ),
        items,
    }
}

// A17 Agent-driven asset research and licensing
pub const A17_PROFILE: Profile = Profile {
    workstream: "A17",
    title: "Agent-driven asset research and licensing",
    artifact: "asset-licence-verdict",
    unit: "asset",
    cli_verb: "judge-asset",
    web_fallback: "licence verdict viewer, research queued",
    web_degraded: &["source preview", "attribution editor"],
    dcc_target: "asset-manifest-json",
    dcc_losses: &["author attribution flattened", "checksum shortened"],
    telemetry_events: &["asset_judged", "licence_blocked", "asset_approved"],
    cache_namespace: "write-a/a17",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "licence verdict only, no research",
    quality_metric: "licence-clear-rate",
    quality_final_threshold_milli: 900,
    cost_unit: "research-credit",
    approval_action: "approve asset for release",
    plugin_hooks: &["on_asset", "on_licence"],
    asset_derivatives: &["attribution-file", "asset-index"],
    privacy_fields: &["source_url", "author_name"],
    deprecated_subject: "unknown-licence-asset",
    deprecation_hint: "use SPDX-identified licence",
    template_name: "asset-research-preset",
    template_params: &["query", "policy"],
    owner: "agentic-studio/a17-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze asset mutations and snapshot the asset-licence-verdict",
        "re-run the A17 validator on the last good fixture",
        "escalate with subject digest, verdict and failing asset id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "licence-table-tests",
    ],
    api_surface: &[
        "agent_asset_research",
        "agent_asset_judge",
        "agent_asset_attribute",
    ],
    label_en: "Asset licensing",
    label_bn: "সম্পদ লাইসেন্স",
};

pub fn a17_subject() -> Subject {
    use crate::agent_eval::{judge_asset, AssetCandidate, DistributionPolicy};
    let asset = |id: &str, license: &str, author: Option<&str>| AssetCandidate {
        asset_id: id.into(),
        title: id.into(),
        license_spdx: license.into(),
        source_url: format!("https://example.invalid/{id}"),
        author: author.map(|s| s.to_string()),
        checksum_sha256: Some("a".repeat(64)),
    };
    let assets = [
        asset("fox-texture", "CC0-1.0", None),
        asset("forest-hdri", "CC-BY-4.0", Some("A. Photographer")),
        asset("rig-reference", "MIT", Some("Rig Author")),
        asset("mystery-model", "LicenseRef-Unknown", None),
    ];
    let verdicts: Vec<_> = assets
        .iter()
        .map(|a| judge_asset(a, DistributionPolicy::PublicRelease))
        .collect();
    let items = assets
        .iter()
        .zip(&verdicts)
        .map(|(a, v)| {
            work_item(
                &a.asset_id,
                if v.allowed { 3 } else { 1 },
                2,
                2048,
                a.asset_id == "fox-texture",
            )
        })
        .collect();
    Subject {
        workstream: "A17".into(),
        artifact: "asset-licence-verdict".into(),
        verdict: format!(
            "allowed={}/{} attribution={}",
            verdicts.iter().filter(|v| v.allowed).count(),
            verdicts.len(),
            verdicts.iter().filter(|v| v.attribution_required).count()
        ),
        items,
    }
}

// A18 Agent-driven production scheduling
pub const A18_PROFILE: Profile = Profile {
    workstream: "A18",
    title: "Agent-driven production scheduling",
    artifact: "production-schedule",
    unit: "task",
    cli_verb: "schedule-production",
    web_fallback: "read-only schedule viewer",
    web_degraded: &["budget slider", "wave Gantt"],
    dcc_target: "schedule-csv",
    dcc_losses: &["dependencies become notes", "skill assignment dropped"],
    telemetry_events: &["schedule_created", "budget_exceeded", "schedule_capped"],
    cache_namespace: "write-a/a18",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "critical path only",
    quality_metric: "schedule-adherence",
    quality_final_threshold_milli: 850,
    cost_unit: "schedule-credit",
    approval_action: "approve over-budget schedule",
    plugin_hooks: &["on_schedule", "on_budget"],
    asset_derivatives: &["schedule-graph", "budget-report"],
    privacy_fields: &["goal", "task_title"],
    deprecated_subject: "unbudgeted-schedule",
    deprecation_hint: "schedule within a cost cap",
    template_name: "production-schedule-preset",
    template_params: &["goal", "budget_units"],
    owner: "agentic-studio/a18-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze task mutations and snapshot the production-schedule",
        "re-run the A18 validator on the last good fixture",
        "escalate with subject digest, verdict and failing task id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "schedule-cap-tests",
    ],
    api_surface: &[
        "agent_schedule_create",
        "agent_schedule_budget",
        "agent_schedule_cap",
    ],
    label_en: "Production scheduling",
    label_bn: "প্রযোজনা সময়সূচি",
};

pub fn a18_subject() -> Subject {
    use crate::agent_planning::{budget_report, decompose_film, schedule_within_budget};
    let plan = decompose_film("fox short", &["den", "river", "market"], false);
    let budget = budget_report(&plan, 40);
    let schedule = schedule_within_budget(&plan, 12).expect("A18 schedule");
    let items = plan
        .tasks
        .iter()
        .map(|t| {
            work_item(
                &t.id,
                t.estimated_minutes as u64,
                t.estimated_cost_units as u64,
                1024,
                t.id == "research",
            )
        })
        .collect();
    Subject {
        workstream: "A18".into(),
        artifact: "production-schedule".into(),
        verdict: format!(
            "within_budget={} kept={} deferred={} spent={}",
            budget.within_budget,
            schedule.kept.len(),
            schedule.dropped_over_budget.len(),
            schedule.spent_cost_units
        ),
        items,
    }
}

// A19 Agent handoff and documentation
pub const A19_PROFILE: Profile = Profile {
    workstream: "A19",
    title: "Agent handoff and documentation",
    artifact: "handoff-document",
    unit: "handoff-section",
    cli_verb: "write-handoff",
    web_fallback: "handoff viewer, edits queued",
    web_degraded: &["completeness rubric", "artifact links"],
    dcc_target: "handoff-markdown",
    dcc_losses: &["verification detail flattened", "blockers become notes"],
    telemetry_events: &["handoff_written", "handoff_scored", "handoff_resumed"],
    cache_namespace: "write-a/a19",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "goal and next steps only",
    quality_metric: "handoff-completeness",
    quality_final_threshold_milli: 850,
    cost_unit: "handoff-credit",
    approval_action: "publish agent handoff",
    plugin_hooks: &["on_handoff", "on_resume"],
    asset_derivatives: &["handoff-doc", "resume-checklist"],
    privacy_fields: &["goal", "blocker_text"],
    deprecated_subject: "chat-only-handoff",
    deprecation_hint: "write structured handoff state",
    template_name: "handoff-template",
    template_params: &["goal", "owner"],
    owner: "agentic-studio/a19-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze handoff-section mutations and snapshot the handoff-document",
        "re-run the A19 validator on the last good fixture",
        "escalate with subject digest, verdict and failing handoff-section id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "handoff-rubric-tests",
    ],
    api_surface: &[
        "agent_handoff_write",
        "agent_handoff_score",
        "agent_handoff_resume",
    ],
    label_en: "Agent handoff",
    label_bn: "এজেন্ট হস্তান্তর",
};

pub fn a19_subject() -> Subject {
    use crate::agent_eval::{render_handoff, score_handoff, HandoffState};
    let state = HandoffState {
        goal: "fox short, no audio".into(),
        done: vec!["research".into(), "scene-1 layout".into()],
        in_progress: vec!["scene-1 animation".into()],
        next_steps: vec!["preview critique".into(), "render export".into()],
        decisions: vec!["simple subtitles".into()],
        blockers: vec![],
        artifacts: vec!["plan.json".into()],
        verification: vec!["qa gate green".into()],
    };
    let score = score_handoff(&state);
    let rendered = render_handoff(&state);
    let sections = [
        ("goal", 1usize),
        ("done", state.done.len()),
        ("next-steps", state.next_steps.len()),
        ("decisions", state.decisions.len()),
        ("artifacts", state.artifacts.len()),
        ("verification", state.verification.len()),
    ];
    let items = sections
        .iter()
        .enumerate()
        .map(|(i, (name, count))| work_item(name, *count as u64 + 1, 1, 640, i == 0))
        .collect();
    Subject {
        workstream: "A19".into(),
        artifact: "handoff-document".into(),
        verdict: format!(
            "resumable={} score_milli={} rendered_bytes={} missing={}",
            score.resumable,
            (score.score * 1000.0) as u64,
            rendered.len(),
            score.missing.len()
        ),
        items,
    }
}

// A20 Agent marketplace and skill packaging
pub const A20_PROFILE: Profile = Profile {
    workstream: "A20",
    title: "Agent marketplace and skill packaging",
    artifact: "skill-package",
    unit: "package-field",
    cli_verb: "package-skill",
    web_fallback: "manifest viewer, publish queued",
    web_degraded: &["signature check", "registry search"],
    dcc_target: "skill-package-json",
    dcc_losses: &["signature dropped", "capability flattened"],
    telemetry_events: &["package_validated", "package_published", "package_rejected"],
    cache_namespace: "write-a/a20",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "manifest validation only",
    quality_metric: "package-health",
    quality_final_threshold_milli: 900,
    cost_unit: "packaging-credit",
    approval_action: "publish skill package",
    plugin_hooks: &["on_package", "on_publish"],
    asset_derivatives: &["package-manifest", "registry-index"],
    privacy_fields: &["entrypoint_path", "author_name"],
    deprecated_subject: "unsigned-skill-package",
    deprecation_hint: "sign the package manifest",
    template_name: "skill-package-template",
    template_params: &["skill_id", "version"],
    owner: "agentic-studio/a20-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze package-field mutations and snapshot the skill-package",
        "re-run the A20 validator on the last good fixture",
        "escalate with subject digest, verdict and failing package-field id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "package-validation-tests",
    ],
    api_surface: &[
        "agent_package_validate",
        "agent_package_publish",
        "agent_package_list",
    ],
    label_en: "Skill packaging",
    label_bn: "দক্ষতা প্যাকেজ",
};

pub fn a20_subject() -> Subject {
    use crate::agent_routing::{
        validate_package, SkillCapability, SkillPackageManifest, SkillVersion,
        AGENT_SKILL_SCHEMA_VERSION,
    };
    let manifest = SkillPackageManifest {
        schema_version: AGENT_SKILL_SCHEMA_VERSION,
        id: "rig-animator".into(),
        version: SkillVersion {
            major: 1,
            minor: 2,
            patch: 0,
        },
        license_spdx: "MIT".into(),
        checksum_sha256: "b".repeat(64),
        signature: Some("sig-rig-animator-1".into()),
        entrypoint: "skills/rig-animator.md".into(),
        required_capability: SkillCapability::Write,
    };
    let valid = validate_package(&manifest).is_ok();
    let parsed = SkillVersion::parse("1.2.0").expect("A20 version parses");
    let fields = [
        "manifest",
        "entrypoint",
        "license",
        "checksum",
        "signature",
        "capability",
    ];
    let items = fields
        .iter()
        .enumerate()
        .map(|(i, name)| work_item(name, (i + 2) as u64, 1, 512, i == 0))
        .collect();
    Subject {
        workstream: "A20".into(),
        artifact: "skill-package".into(),
        verdict: format!(
            "valid={valid} version_satisfies={} id={}",
            parsed.satisfies(SkillVersion {
                major: 1,
                minor: 0,
                patch: 0
            }),
            manifest.id
        ),
        items,
    }
}

#[cfg(test)]
#[allow(unused_variables)]
mod tests {
    use super::*;

    /// A16 D13 memory budget — RM-2763 (written, not verified).
    #[test]
    fn a16_d13_rm2763() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let plan = memory_plan(&subject, profile.memory_cap_bytes);
        assert_eq!(
            plan.kept_ids.len() + plan.evicted_ids.len(),
            subject.items.len()
        );
        assert!(plan.used_bytes <= plan.cap_bytes || plan.pinned_overflow);
        assert!(
            plan.kept_ids
                .contains(&subject.items.iter().find(|i| i.pinned).unwrap().id),
            "pinned observation is never evicted"
        );
        let tight = memory_plan(&subject, 1);
        assert!(
            tight.pinned_overflow,
            "pinned overflow is reported, not hidden"
        );
        assert_eq!(
            tight.evicted_ids.len(),
            subject.items.iter().filter(|i| !i.pinned).count()
        );
    }

    /// A16 D18 undo/recovery — RM-2768 (written, not verified).
    #[test]
    fn a16_d18_rm2768() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-observation", subject.subject_digest() ^ 0xABCD);
        assert_eq!(journal.undo(), Some(subject.subject_digest()));
        assert_eq!(journal.redo(), Some(subject.subject_digest() ^ 0xABCD));
        let exported = journal.export();
        assert_eq!(
            UndoJournal::restore(&exported).unwrap(),
            journal,
            "crash restore is exact"
        );
        assert!(
            UndoJournal::restore(&format!("{exported}x")).is_err(),
            "corrupt journal refused"
        );
    }

    /// A16 D19 collaboration/diff — RM-2769 (written, not verified).
    #[test]
    fn a16_d19_rm2769() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let base = digest_map(&subject);
        let mut left = base.clone();
        left.insert(subject.items[0].id.clone(), 4242);
        let mut right = base.clone();
        right.insert("collaborator-observation".to_string(), 777);
        let diff = semantic_diff(&base, &left);
        assert_eq!(diff.modified, vec![subject.items[0].id.clone()]);
        let merged = merge_states(&base, &left, &right);
        assert!(
            merged.conflicts.is_empty(),
            "disjoint edits merge: {:?}",
            merged.conflicts
        );
        assert_eq!(merged.merged.get("collaborator-observation"), Some(&777));
        let mut clash = base.clone();
        clash.insert(subject.items[0].id.clone(), 9999);
        let conflicted = merge_states(&base, &left, &clash);
        assert_eq!(
            conflicted.conflicts,
            vec![subject.items[0].id.clone()],
            "same-observation edits conflict instead of last-writer-wins"
        );
    }

    /// A16 D20 versioning/migration — RM-2770 (written, not verified).
    #[test]
    fn a16_d20_rm2770() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let v1 = subject_record(&subject, 1);
        let v2 = migrate_record(&v1, 2).expect("v1 migrates to v2");
        assert_eq!(v2.schema_version, 2);
        assert!(v2.migration_note.contains("v1->v2"));
        assert_eq!(v2.item_ids.len(), subject.items.len());
        assert_eq!(v2.subject_digest, subject.subject_digest());
        assert!(
            migrate_record(&subject_record(&subject, 3), 3).is_err(),
            "future schema refused"
        );
        assert!(migrate_record(&v2, 1).is_err(), "lossy downgrade refused");
    }

    /// A16 D28 template/preset — RM-2778 (written, not verified).
    #[test]
    fn a16_d28_rm2778() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let params: BTreeMap<String, String> = profile
            .template_params
            .iter()
            .map(|k| (k.to_string(), "fox".to_string()))
            .collect();
        let instance = instantiate_template(profile, &params).expect("template instantiates");
        assert_eq!(instance.template, profile.template_name);
        assert!(instance.instance_id.starts_with(profile.template_name));
        let again = instantiate_template(profile, &params).unwrap();
        assert_eq!(
            instance.instance_id, again.instance_id,
            "instance id is deterministic"
        );
        assert!(
            instantiate_template(profile, &BTreeMap::new()).is_err(),
            "missing params refused"
        );
        let mut extra = params.clone();
        extra.insert("bogus".to_string(), "x".to_string());
        assert!(
            instantiate_template(profile, &extra).is_err(),
            "unknown params refused"
        );
    }

    /// A16 D29 CLI surface — RM-2779 (written, not verified).
    #[test]
    fn a16_d29_rm2779() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let plan = parse_cli(
            profile,
            &[
                profile.cli_verb,
                "--format",
                "json",
                "--dry-run",
                "--target",
                &subject.items[0].id,
            ],
        )
        .expect("cli parses");
        assert!(plan.format_json && plan.dry_run);
        assert_eq!(plan.target.as_deref(), Some(subject.items[0].id.as_str()));
        let json = cli_plan_json(&subject, &plan);
        assert!(
            json.contains(profile.cli_verb) && json.contains("\"dry_run\":true"),
            "{json}"
        );
        assert!(parse_cli(profile, &[profile.cli_verb, "--bogus"])
            .unwrap_err()
            .starts_with("cli.unknown_flag"));
        assert!(parse_cli(profile, &[])
            .unwrap_err()
            .starts_with("cli.missing_verb"));
        assert!(parse_cli(profile, &[profile.cli_verb, "--target"]).is_err());
    }

    /// A16 D30 web runtime surface — RM-2780 (written, not verified).
    #[test]
    fn a16_d30_rm2780() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let gpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gpu.tier, WebTier::WebGpu);
        assert!(gpu.degraded.is_empty());
        let gl2 = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gl2.tier, WebTier::WebGl2);
        assert_eq!(
            gl2.degraded.len(),
            profile.web_degraded.len(),
            "degradation is named"
        );
        let offline = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: false,
                storage_bytes: 0,
            },
        );
        assert_eq!(offline.tier, WebTier::OfflineQueued);
        assert_eq!(
            offline.queued_items,
            subject.items.len(),
            "offline observation work queues, never drops"
        );
        assert_eq!(offline.fallback, profile.web_fallback);
        let cpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: false,
                online: true,
                storage_bytes: 0,
            },
        );
        assert_eq!(cpu.tier, WebTier::CpuFallback);
    }

    /// A16 D32 distributed worker surface — RM-2782 (written, not verified).
    #[test]
    fn a16_d32_rm2782() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every observation is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no observation is duplicated across workers"
        );
        let lease = match lease_chunk(None, &chunks[0].chunk_id, "worker-1", 100, 10) {
            LeaseOutcome::Granted(l) => l,
            other => panic!("lease granted: {other:?}"),
        };
        assert!(
            matches!(
                lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 105, 10),
                LeaseOutcome::HeldByOther { .. }
            ),
            "live lease blocks other workers"
        );
        match lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 111, 10) {
            LeaseOutcome::Granted(retry) => assert_eq!(retry.attempts, 2),
            other => panic!("expired lease is retryable: {other:?}"),
        }
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(
            !verify_chunk_artifact(&chunks[0], chunks[0].expected_digest ^ 1),
            "unverified artifacts never count as done"
        );
    }

    /// A16 D33 cache/streaming — RM-2783 (written, not verified).
    #[test]
    fn a16_d33_rm2783() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let mut cache = BoundedCache::new(profile);
        for (i, item) in subject.items.iter().enumerate() {
            let key = format!("{}/{}", profile.cache_namespace, item.id);
            assert!(cache.put(&key, item.bytes, i as u64), "item fits cache cap");
        }
        assert!(
            cache.used_bytes <= cache.cap_bytes,
            "cache stays byte-bounded"
        );
        let first_key = format!("{}/{}", profile.cache_namespace, subject.items[0].id);
        assert!(cache.get(&first_key, 1000));
        assert!(!cache.get("nope", 1000));
        assert!(
            !cache.put("oversize", profile.cache_cap_bytes + 1, 1001),
            "oversize never cached"
        );
        let removed = cache.invalidate_prefix(&format!("{}/", profile.cache_namespace));
        assert_eq!(removed, subject.items.len());
        assert_eq!(cache.used_bytes, 0);
        let windows = stream_windows(&subject, (subject.total_bytes() / 2).max(1));
        assert_eq!(
            windows.iter().map(|w| w.len()).sum::<usize>(),
            subject.items.len(),
            "streaming windows cover every observation"
        );
    }

    /// A16 D34 low-resource fallback — RM-2784 (written, not verified).
    #[test]
    fn a16_d34_rm2784() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let needed = subject.total_bytes();
        let small = low_resource_plan(profile, &subject, needed / 4);
        assert!(small.scale_milli < 1000, "small device scales down");
        assert_eq!(
            small.quality_loss, profile.low_resource_loss,
            "quality loss is named"
        );
        assert!(small.resident_bytes < needed);
        let full = low_resource_plan(profile, &subject, needed);
        assert_eq!(full.scale_milli, 1000);
        assert_eq!(full.quality_loss, "none");
        assert!(full.within_budget);
    }

    /// A16 D35 quality tiers — RM-2785 (written, not verified).
    #[test]
    fn a16_d35_rm2785() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let final_tier = tier_settings(profile, QualityTier::Final);
        assert_eq!(final_tier.metric, profile.quality_metric);
        assert_eq!(
            final_tier.min_metric_milli,
            profile.quality_final_threshold_milli
        );
        assert!(tier_settings(profile, QualityTier::Preview).samples < final_tier.samples);
        assert!(tier_settings(profile, QualityTier::Archival).samples > final_tier.samples);
        assert!(tier_promotion_allowed(
            profile,
            QualityTier::Final,
            profile.quality_final_threshold_milli
        ));
        assert!(
            !tier_promotion_allowed(
                profile,
                QualityTier::Final,
                profile.quality_final_threshold_milli - 1
            ),
            "below-threshold observation work never promotes to final"
        );
    }

    /// A16 D36 opt-in telemetry — RM-2786 (written, not verified).
    #[test]
    fn a16_d36_rm2786() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let mut spool = TelemetrySpool::new();
        let mut fields = BTreeMap::new();
        fields.insert("duration_ms".to_string(), "42".to_string());
        fields.insert("prompt_text".to_string(), "fox secret brief".to_string());
        assert!(
            !spool.record(profile, profile.telemetry_events[0], &fields),
            "telemetry is off by default"
        );
        assert_eq!(spool.dropped_not_opted_in, 1);
        assert!(spool.drain().is_err(), "opted-out spool never drains");
        spool.opted_in = true;
        assert!(spool.record(profile, profile.telemetry_events[0], &fields));
        assert_eq!(spool.stripped_fields, 1, "content fields are stripped");
        assert!(!spool.events[0].fields.contains_key("prompt_text"));
        assert_eq!(
            spool.events[0]
                .fields
                .get("duration_ms")
                .map(|s| s.as_str()),
            Some("42")
        );
        assert!(!spool.record(profile, "not_allowlisted_event", &fields));
        assert_eq!(spool.drain().unwrap().len(), 1);
    }

    /// A16 D37 cost controls — RM-2787 (written, not verified).
    #[test]
    fn a16_d37_rm2787() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "observation work carries a cost estimate");
        let capped = cost_plan(&subject, total / 2, 0);
        assert_eq!(
            capped.kept_ids.len() + capped.deferred_ids.len(),
            subject.items.len()
        );
        assert!(!capped.within_cap);
        assert!(capped.needs_approval, "over-threshold spend needs approval");
        let funded = cost_plan(&subject, total, total + 1);
        assert!(funded.within_cap && !funded.needs_approval);
        assert_eq!(funded.deferred_ids.len(), 0);
        assert_eq!(profile.cost_unit, "qa-credit");
    }

    /// A16 D40 concurrency — RM-2790 (written, not verified).
    #[test]
    fn a16_d40_rm2790() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let mut guard = VersionGuard::new("agent-director", 100);
        assert_eq!(
            guard.compare_and_swap(1, "agent-rigger", 101),
            CasOutcome::Applied { new_version: 2 }
        );
        assert_eq!(
            guard.compare_and_swap(1, "agent-critic", 102),
            CasOutcome::StaleRejected { live_version: 2 },
            "stale observation writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A16 D41 plugin boundary — RM-2791 (written, not verified).
    #[test]
    fn a16_d41_rm2791() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let hooks = vec![
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[1].to_string(),
                required: Capability::Publish,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: "outside_boundary".to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR + 1,
            },
        ];
        let plan = hook_plan(profile, &hooks, Capability::Write);
        assert_eq!(plan.runnable, vec![profile.plugin_hooks[0].to_string()]);
        assert_eq!(
            plan.blocked.len(),
            3,
            "ungranted/outside/incompatible hooks never run"
        );
    }

    /// A16 D42 interoperability/DCC — RM-2792 (written, not verified).
    #[test]
    fn a16_d42_rm2792() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let envelope = dcc_export(profile, &subject);
        assert_eq!(envelope.target, profile.dcc_target);
        assert_eq!(
            envelope.losses.len(),
            profile.dcc_losses.len(),
            "exchange losses are reported"
        );
        assert!(
            dcc_import_check(profile, &envelope, false).is_err(),
            "unacknowledged losses block import"
        );
        let ids = dcc_import_check(profile, &envelope, true).expect("acknowledged import");
        assert_eq!(
            ids.len(),
            subject.items.len(),
            "every observation id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A16 D43 asset pipeline — RM-2793 (written, not verified).
    #[test]
    fn a16_d43_rm2793() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let records: Vec<AssetRecord> = subject.items[..3]
            .iter()
            .enumerate()
            .map(|(i, item)| AssetRecord {
                asset_id: item.id.clone(),
                path: format!("assets/{}.bin", item.id),
                content_hash: item.digest,
                license_spdx: if i == 2 {
                    None
                } else {
                    Some("MIT".to_string())
                },
            })
            .collect();
        let mut present = BTreeMap::new();
        present.insert(records[0].path.clone(), records[0].content_hash);
        present.insert("moved/asset.bin".to_string(), records[1].content_hash);
        let plan = asset_plan(profile, &records, &present);
        assert_eq!(
            plan.relinked,
            vec![(records[1].asset_id.clone(), "moved/asset.bin".to_string())],
            "moved observation assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A16 D45 API compatibility — RM-2795 (written, not verified).
    #[test]
    fn a16_d45_rm2795() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let old = profile_api_surface(profile);
        assert_eq!(api_compat(&old, &old).required_bump, "patch");
        let mut added = old.clone();
        added.push(ApiSurfaceEntry {
            name: "agent_new_surface".to_string(),
            required_args: vec![],
        });
        let minor = api_compat(&old, &added);
        assert_eq!(minor.required_bump, "minor");
        assert!(minor.breaking.is_empty());
        let removed: Vec<_> = old[1..].to_vec();
        let major = api_compat(&old, &removed);
        assert_eq!(major.required_bump, "major");
        assert!(
            major.breaking[0].contains(profile.api_surface[0]),
            "breaking change names the removed observation surface"
        );
    }

    /// A16 D46 deprecation — RM-2796 (written, not verified).
    #[test]
    fn a16_d46_rm2796() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        assert_eq!(
            deprecation_state(profile, (0, 9), false),
            DeprecationState::Active
        );
        match deprecation_state(profile, (1, 5), false) {
            DeprecationState::Warning { hint } => assert_eq!(hint, profile.deprecation_hint),
            other => panic!("warning window: {other:?}"),
        }
        assert!(
            matches!(
                deprecation_state(profile, (1, 5), true),
                DeprecationState::RemovalBlocked { .. }
            ),
            "removing {} before the window closes is blocked",
            profile.deprecated_subject
        );
        assert_eq!(
            deprecation_state(profile, (2, 0), false),
            DeprecationState::Removed
        );
    }

    /// A16 D47 release gate — RM-2797 (written, not verified).
    #[test]
    fn a16_d47_rm2797() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous qa-triage snapshot"),
        );
        assert!(gate.passes, "complete fresh evidence passes: {gate:?}");
        let mut incomplete = evidence.clone();
        let dropped = incomplete.pop().unwrap();
        let blocked = release_gate(profile, &incomplete, Some("rollback"));
        assert!(
            !blocked.passes && blocked.missing.contains(&dropped.item),
            "missing evidence is named"
        );
        let mut stale = evidence.clone();
        stale[0].age_days = RELEASE_EVIDENCE_MAX_AGE_DAYS + 1;
        assert!(
            !release_gate(profile, &stale, Some("rollback")).passes,
            "stale evidence blocks"
        );
        let no_rollback = release_gate(profile, &evidence, None);
        assert!(
            no_rollback.missing.contains(&"rollback-plan".to_string()),
            "rollback plan is mandatory"
        );
    }

    /// A16 D50 ownership/runbook — RM-2800 (written, not verified).
    #[test]
    fn a16_d50_rm2800() {
        let subject = a16_subject();
        let profile = &A16_PROFILE;
        assert_eq!(subject.items[0].id, "sharpness", "A16 fixture first item");
        assert!(
            subject.verdict.contains("regressions="),
            "A16 verdict: {}",
            subject.verdict
        );
        let book = runbook(profile);
        assert!(
            runbook_gaps(&book).is_empty(),
            "runbook complete: {:?}",
            runbook_gaps(&book)
        );
        assert_eq!(book.owner, profile.owner);
        assert_eq!(book.steps.len(), profile.runbook_steps.len());
        assert!(
            escalation_decision(profile, IncidentSeverity::Critical, 0)
                .contains(profile.escalation),
            "critical observation incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A17 D13 memory budget — RM-2813 (written, not verified).
    #[test]
    fn a17_d13_rm2813() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let plan = memory_plan(&subject, profile.memory_cap_bytes);
        assert_eq!(
            plan.kept_ids.len() + plan.evicted_ids.len(),
            subject.items.len()
        );
        assert!(plan.used_bytes <= plan.cap_bytes || plan.pinned_overflow);
        assert!(
            plan.kept_ids
                .contains(&subject.items.iter().find(|i| i.pinned).unwrap().id),
            "pinned asset is never evicted"
        );
        let tight = memory_plan(&subject, 1);
        assert!(
            tight.pinned_overflow,
            "pinned overflow is reported, not hidden"
        );
        assert_eq!(
            tight.evicted_ids.len(),
            subject.items.iter().filter(|i| !i.pinned).count()
        );
    }

    /// A17 D18 undo/recovery — RM-2818 (written, not verified).
    #[test]
    fn a17_d18_rm2818() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-asset", subject.subject_digest() ^ 0xABCD);
        assert_eq!(journal.undo(), Some(subject.subject_digest()));
        assert_eq!(journal.redo(), Some(subject.subject_digest() ^ 0xABCD));
        let exported = journal.export();
        assert_eq!(
            UndoJournal::restore(&exported).unwrap(),
            journal,
            "crash restore is exact"
        );
        assert!(
            UndoJournal::restore(&format!("{exported}x")).is_err(),
            "corrupt journal refused"
        );
    }

    /// A17 D19 collaboration/diff — RM-2819 (written, not verified).
    #[test]
    fn a17_d19_rm2819() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let base = digest_map(&subject);
        let mut left = base.clone();
        left.insert(subject.items[0].id.clone(), 4242);
        let mut right = base.clone();
        right.insert("collaborator-asset".to_string(), 777);
        let diff = semantic_diff(&base, &left);
        assert_eq!(diff.modified, vec![subject.items[0].id.clone()]);
        let merged = merge_states(&base, &left, &right);
        assert!(
            merged.conflicts.is_empty(),
            "disjoint edits merge: {:?}",
            merged.conflicts
        );
        assert_eq!(merged.merged.get("collaborator-asset"), Some(&777));
        let mut clash = base.clone();
        clash.insert(subject.items[0].id.clone(), 9999);
        let conflicted = merge_states(&base, &left, &clash);
        assert_eq!(
            conflicted.conflicts,
            vec![subject.items[0].id.clone()],
            "same-asset edits conflict instead of last-writer-wins"
        );
    }

    /// A17 D20 versioning/migration — RM-2820 (written, not verified).
    #[test]
    fn a17_d20_rm2820() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let v1 = subject_record(&subject, 1);
        let v2 = migrate_record(&v1, 2).expect("v1 migrates to v2");
        assert_eq!(v2.schema_version, 2);
        assert!(v2.migration_note.contains("v1->v2"));
        assert_eq!(v2.item_ids.len(), subject.items.len());
        assert_eq!(v2.subject_digest, subject.subject_digest());
        assert!(
            migrate_record(&subject_record(&subject, 3), 3).is_err(),
            "future schema refused"
        );
        assert!(migrate_record(&v2, 1).is_err(), "lossy downgrade refused");
    }

    /// A17 D28 template/preset — RM-2828 (written, not verified).
    #[test]
    fn a17_d28_rm2828() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let params: BTreeMap<String, String> = profile
            .template_params
            .iter()
            .map(|k| (k.to_string(), "fox".to_string()))
            .collect();
        let instance = instantiate_template(profile, &params).expect("template instantiates");
        assert_eq!(instance.template, profile.template_name);
        assert!(instance.instance_id.starts_with(profile.template_name));
        let again = instantiate_template(profile, &params).unwrap();
        assert_eq!(
            instance.instance_id, again.instance_id,
            "instance id is deterministic"
        );
        assert!(
            instantiate_template(profile, &BTreeMap::new()).is_err(),
            "missing params refused"
        );
        let mut extra = params.clone();
        extra.insert("bogus".to_string(), "x".to_string());
        assert!(
            instantiate_template(profile, &extra).is_err(),
            "unknown params refused"
        );
    }

    /// A17 D29 CLI surface — RM-2829 (written, not verified).
    #[test]
    fn a17_d29_rm2829() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let plan = parse_cli(
            profile,
            &[
                profile.cli_verb,
                "--format",
                "json",
                "--dry-run",
                "--target",
                &subject.items[0].id,
            ],
        )
        .expect("cli parses");
        assert!(plan.format_json && plan.dry_run);
        assert_eq!(plan.target.as_deref(), Some(subject.items[0].id.as_str()));
        let json = cli_plan_json(&subject, &plan);
        assert!(
            json.contains(profile.cli_verb) && json.contains("\"dry_run\":true"),
            "{json}"
        );
        assert!(parse_cli(profile, &[profile.cli_verb, "--bogus"])
            .unwrap_err()
            .starts_with("cli.unknown_flag"));
        assert!(parse_cli(profile, &[])
            .unwrap_err()
            .starts_with("cli.missing_verb"));
        assert!(parse_cli(profile, &[profile.cli_verb, "--target"]).is_err());
    }

    /// A17 D30 web runtime surface — RM-2830 (written, not verified).
    #[test]
    fn a17_d30_rm2830() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let gpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gpu.tier, WebTier::WebGpu);
        assert!(gpu.degraded.is_empty());
        let gl2 = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gl2.tier, WebTier::WebGl2);
        assert_eq!(
            gl2.degraded.len(),
            profile.web_degraded.len(),
            "degradation is named"
        );
        let offline = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: false,
                storage_bytes: 0,
            },
        );
        assert_eq!(offline.tier, WebTier::OfflineQueued);
        assert_eq!(
            offline.queued_items,
            subject.items.len(),
            "offline asset work queues, never drops"
        );
        assert_eq!(offline.fallback, profile.web_fallback);
        let cpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: false,
                online: true,
                storage_bytes: 0,
            },
        );
        assert_eq!(cpu.tier, WebTier::CpuFallback);
    }

    /// A17 D32 distributed worker surface — RM-2832 (written, not verified).
    #[test]
    fn a17_d32_rm2832() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every asset is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no asset is duplicated across workers"
        );
        let lease = match lease_chunk(None, &chunks[0].chunk_id, "worker-1", 100, 10) {
            LeaseOutcome::Granted(l) => l,
            other => panic!("lease granted: {other:?}"),
        };
        assert!(
            matches!(
                lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 105, 10),
                LeaseOutcome::HeldByOther { .. }
            ),
            "live lease blocks other workers"
        );
        match lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 111, 10) {
            LeaseOutcome::Granted(retry) => assert_eq!(retry.attempts, 2),
            other => panic!("expired lease is retryable: {other:?}"),
        }
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(
            !verify_chunk_artifact(&chunks[0], chunks[0].expected_digest ^ 1),
            "unverified artifacts never count as done"
        );
    }

    /// A17 D33 cache/streaming — RM-2833 (written, not verified).
    #[test]
    fn a17_d33_rm2833() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let mut cache = BoundedCache::new(profile);
        for (i, item) in subject.items.iter().enumerate() {
            let key = format!("{}/{}", profile.cache_namespace, item.id);
            assert!(cache.put(&key, item.bytes, i as u64), "item fits cache cap");
        }
        assert!(
            cache.used_bytes <= cache.cap_bytes,
            "cache stays byte-bounded"
        );
        let first_key = format!("{}/{}", profile.cache_namespace, subject.items[0].id);
        assert!(cache.get(&first_key, 1000));
        assert!(!cache.get("nope", 1000));
        assert!(
            !cache.put("oversize", profile.cache_cap_bytes + 1, 1001),
            "oversize never cached"
        );
        let removed = cache.invalidate_prefix(&format!("{}/", profile.cache_namespace));
        assert_eq!(removed, subject.items.len());
        assert_eq!(cache.used_bytes, 0);
        let windows = stream_windows(&subject, (subject.total_bytes() / 2).max(1));
        assert_eq!(
            windows.iter().map(|w| w.len()).sum::<usize>(),
            subject.items.len(),
            "streaming windows cover every asset"
        );
    }

    /// A17 D34 low-resource fallback — RM-2834 (written, not verified).
    #[test]
    fn a17_d34_rm2834() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let needed = subject.total_bytes();
        let small = low_resource_plan(profile, &subject, needed / 4);
        assert!(small.scale_milli < 1000, "small device scales down");
        assert_eq!(
            small.quality_loss, profile.low_resource_loss,
            "quality loss is named"
        );
        assert!(small.resident_bytes < needed);
        let full = low_resource_plan(profile, &subject, needed);
        assert_eq!(full.scale_milli, 1000);
        assert_eq!(full.quality_loss, "none");
        assert!(full.within_budget);
    }

    /// A17 D36 opt-in telemetry — RM-2836 (written, not verified).
    #[test]
    fn a17_d36_rm2836() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let mut spool = TelemetrySpool::new();
        let mut fields = BTreeMap::new();
        fields.insert("duration_ms".to_string(), "42".to_string());
        fields.insert("prompt_text".to_string(), "fox secret brief".to_string());
        assert!(
            !spool.record(profile, profile.telemetry_events[0], &fields),
            "telemetry is off by default"
        );
        assert_eq!(spool.dropped_not_opted_in, 1);
        assert!(spool.drain().is_err(), "opted-out spool never drains");
        spool.opted_in = true;
        assert!(spool.record(profile, profile.telemetry_events[0], &fields));
        assert_eq!(spool.stripped_fields, 1, "content fields are stripped");
        assert!(!spool.events[0].fields.contains_key("prompt_text"));
        assert_eq!(
            spool.events[0]
                .fields
                .get("duration_ms")
                .map(|s| s.as_str()),
            Some("42")
        );
        assert!(!spool.record(profile, "not_allowlisted_event", &fields));
        assert_eq!(spool.drain().unwrap().len(), 1);
    }

    /// A17 D37 cost controls — RM-2837 (written, not verified).
    #[test]
    fn a17_d37_rm2837() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "asset work carries a cost estimate");
        let capped = cost_plan(&subject, total / 2, 0);
        assert_eq!(
            capped.kept_ids.len() + capped.deferred_ids.len(),
            subject.items.len()
        );
        assert!(!capped.within_cap);
        assert!(capped.needs_approval, "over-threshold spend needs approval");
        let funded = cost_plan(&subject, total, total + 1);
        assert!(funded.within_cap && !funded.needs_approval);
        assert_eq!(funded.deferred_ids.len(), 0);
        assert_eq!(profile.cost_unit, "research-credit");
    }

    /// A17 D38 approval gates — RM-2838 (written, not verified).
    #[test]
    fn a17_d38_rm2838() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        match approval_gate(profile, GateRisk::Publish, 10, 100) {
            GateDecision::RequireApproval { action, .. } => {
                assert_eq!(action, profile.approval_action)
            }
            other => panic!("publish gates: {other:?}"),
        }
        assert_eq!(
            approval_gate(profile, GateRisk::ReadOnly, 10, 100),
            GateDecision::Allow
        );
        assert!(
            matches!(
                approval_gate(profile, GateRisk::Expensive, 500, 100),
                GateDecision::RequireApproval { .. }
            ),
            "expensive asset work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A17 D40 concurrency — RM-2840 (written, not verified).
    #[test]
    fn a17_d40_rm2840() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let mut guard = VersionGuard::new("agent-director", 100);
        assert_eq!(
            guard.compare_and_swap(1, "agent-rigger", 101),
            CasOutcome::Applied { new_version: 2 }
        );
        assert_eq!(
            guard.compare_and_swap(1, "agent-critic", 102),
            CasOutcome::StaleRejected { live_version: 2 },
            "stale asset writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A17 D41 plugin boundary — RM-2841 (written, not verified).
    #[test]
    fn a17_d41_rm2841() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let hooks = vec![
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[1].to_string(),
                required: Capability::Publish,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: "outside_boundary".to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR + 1,
            },
        ];
        let plan = hook_plan(profile, &hooks, Capability::Write);
        assert_eq!(plan.runnable, vec![profile.plugin_hooks[0].to_string()]);
        assert_eq!(
            plan.blocked.len(),
            3,
            "ungranted/outside/incompatible hooks never run"
        );
    }

    /// A17 D45 API compatibility — RM-2845 (written, not verified).
    #[test]
    fn a17_d45_rm2845() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let old = profile_api_surface(profile);
        assert_eq!(api_compat(&old, &old).required_bump, "patch");
        let mut added = old.clone();
        added.push(ApiSurfaceEntry {
            name: "agent_new_surface".to_string(),
            required_args: vec![],
        });
        let minor = api_compat(&old, &added);
        assert_eq!(minor.required_bump, "minor");
        assert!(minor.breaking.is_empty());
        let removed: Vec<_> = old[1..].to_vec();
        let major = api_compat(&old, &removed);
        assert_eq!(major.required_bump, "major");
        assert!(
            major.breaking[0].contains(profile.api_surface[0]),
            "breaking change names the removed asset surface"
        );
    }

    /// A17 D46 deprecation — RM-2846 (written, not verified).
    #[test]
    fn a17_d46_rm2846() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        assert_eq!(
            deprecation_state(profile, (0, 9), false),
            DeprecationState::Active
        );
        match deprecation_state(profile, (1, 5), false) {
            DeprecationState::Warning { hint } => assert_eq!(hint, profile.deprecation_hint),
            other => panic!("warning window: {other:?}"),
        }
        assert!(
            matches!(
                deprecation_state(profile, (1, 5), true),
                DeprecationState::RemovalBlocked { .. }
            ),
            "removing {} before the window closes is blocked",
            profile.deprecated_subject
        );
        assert_eq!(
            deprecation_state(profile, (2, 0), false),
            DeprecationState::Removed
        );
    }

    /// A17 D47 release gate — RM-2847 (written, not verified).
    #[test]
    fn a17_d47_rm2847() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous asset-licence-verdict snapshot"),
        );
        assert!(gate.passes, "complete fresh evidence passes: {gate:?}");
        let mut incomplete = evidence.clone();
        let dropped = incomplete.pop().unwrap();
        let blocked = release_gate(profile, &incomplete, Some("rollback"));
        assert!(
            !blocked.passes && blocked.missing.contains(&dropped.item),
            "missing evidence is named"
        );
        let mut stale = evidence.clone();
        stale[0].age_days = RELEASE_EVIDENCE_MAX_AGE_DAYS + 1;
        assert!(
            !release_gate(profile, &stale, Some("rollback")).passes,
            "stale evidence blocks"
        );
        let no_rollback = release_gate(profile, &evidence, None);
        assert!(
            no_rollback.missing.contains(&"rollback-plan".to_string()),
            "rollback plan is mandatory"
        );
    }

    /// A17 D50 ownership/runbook — RM-2850 (written, not verified).
    #[test]
    fn a17_d50_rm2850() {
        let subject = a17_subject();
        let profile = &A17_PROFILE;
        assert_eq!(subject.items[0].id, "fox-texture", "A17 fixture first item");
        assert!(
            subject.verdict.contains("allowed="),
            "A17 verdict: {}",
            subject.verdict
        );
        let book = runbook(profile);
        assert!(
            runbook_gaps(&book).is_empty(),
            "runbook complete: {:?}",
            runbook_gaps(&book)
        );
        assert_eq!(book.owner, profile.owner);
        assert_eq!(book.steps.len(), profile.runbook_steps.len());
        assert!(
            escalation_decision(profile, IncidentSeverity::Critical, 0)
                .contains(profile.escalation),
            "critical asset incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A18 D20 versioning/migration — RM-2870 (written, not verified).
    #[test]
    fn a18_d20_rm2870() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let v1 = subject_record(&subject, 1);
        let v2 = migrate_record(&v1, 2).expect("v1 migrates to v2");
        assert_eq!(v2.schema_version, 2);
        assert!(v2.migration_note.contains("v1->v2"));
        assert_eq!(v2.item_ids.len(), subject.items.len());
        assert_eq!(v2.subject_digest, subject.subject_digest());
        assert!(
            migrate_record(&subject_record(&subject, 3), 3).is_err(),
            "future schema refused"
        );
        assert!(migrate_record(&v2, 1).is_err(), "lossy downgrade refused");
    }

    /// A18 D29 CLI surface — RM-2879 (written, not verified).
    #[test]
    fn a18_d29_rm2879() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let plan = parse_cli(
            profile,
            &[
                profile.cli_verb,
                "--format",
                "json",
                "--dry-run",
                "--target",
                &subject.items[0].id,
            ],
        )
        .expect("cli parses");
        assert!(plan.format_json && plan.dry_run);
        assert_eq!(plan.target.as_deref(), Some(subject.items[0].id.as_str()));
        let json = cli_plan_json(&subject, &plan);
        assert!(
            json.contains(profile.cli_verb) && json.contains("\"dry_run\":true"),
            "{json}"
        );
        assert!(parse_cli(profile, &[profile.cli_verb, "--bogus"])
            .unwrap_err()
            .starts_with("cli.unknown_flag"));
        assert!(parse_cli(profile, &[])
            .unwrap_err()
            .starts_with("cli.missing_verb"));
        assert!(parse_cli(profile, &[profile.cli_verb, "--target"]).is_err());
    }

    /// A18 D30 web runtime surface — RM-2880 (written, not verified).
    #[test]
    fn a18_d30_rm2880() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let gpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gpu.tier, WebTier::WebGpu);
        assert!(gpu.degraded.is_empty());
        let gl2 = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gl2.tier, WebTier::WebGl2);
        assert_eq!(
            gl2.degraded.len(),
            profile.web_degraded.len(),
            "degradation is named"
        );
        let offline = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: false,
                storage_bytes: 0,
            },
        );
        assert_eq!(offline.tier, WebTier::OfflineQueued);
        assert_eq!(
            offline.queued_items,
            subject.items.len(),
            "offline task work queues, never drops"
        );
        assert_eq!(offline.fallback, profile.web_fallback);
        let cpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: false,
                online: true,
                storage_bytes: 0,
            },
        );
        assert_eq!(cpu.tier, WebTier::CpuFallback);
    }

    /// A18 D32 distributed worker surface — RM-2882 (written, not verified).
    #[test]
    fn a18_d32_rm2882() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every task is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no task is duplicated across workers"
        );
        let lease = match lease_chunk(None, &chunks[0].chunk_id, "worker-1", 100, 10) {
            LeaseOutcome::Granted(l) => l,
            other => panic!("lease granted: {other:?}"),
        };
        assert!(
            matches!(
                lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 105, 10),
                LeaseOutcome::HeldByOther { .. }
            ),
            "live lease blocks other workers"
        );
        match lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 111, 10) {
            LeaseOutcome::Granted(retry) => assert_eq!(retry.attempts, 2),
            other => panic!("expired lease is retryable: {other:?}"),
        }
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(
            !verify_chunk_artifact(&chunks[0], chunks[0].expected_digest ^ 1),
            "unverified artifacts never count as done"
        );
    }

    /// A18 D33 cache/streaming — RM-2883 (written, not verified).
    #[test]
    fn a18_d33_rm2883() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let mut cache = BoundedCache::new(profile);
        for (i, item) in subject.items.iter().enumerate() {
            let key = format!("{}/{}", profile.cache_namespace, item.id);
            assert!(cache.put(&key, item.bytes, i as u64), "item fits cache cap");
        }
        assert!(
            cache.used_bytes <= cache.cap_bytes,
            "cache stays byte-bounded"
        );
        let first_key = format!("{}/{}", profile.cache_namespace, subject.items[0].id);
        assert!(cache.get(&first_key, 1000));
        assert!(!cache.get("nope", 1000));
        assert!(
            !cache.put("oversize", profile.cache_cap_bytes + 1, 1001),
            "oversize never cached"
        );
        let removed = cache.invalidate_prefix(&format!("{}/", profile.cache_namespace));
        assert_eq!(removed, subject.items.len());
        assert_eq!(cache.used_bytes, 0);
        let windows = stream_windows(&subject, (subject.total_bytes() / 2).max(1));
        assert_eq!(
            windows.iter().map(|w| w.len()).sum::<usize>(),
            subject.items.len(),
            "streaming windows cover every task"
        );
    }

    /// A18 D34 low-resource fallback — RM-2884 (written, not verified).
    #[test]
    fn a18_d34_rm2884() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let needed = subject.total_bytes();
        let small = low_resource_plan(profile, &subject, needed / 4);
        assert!(small.scale_milli < 1000, "small device scales down");
        assert_eq!(
            small.quality_loss, profile.low_resource_loss,
            "quality loss is named"
        );
        assert!(small.resident_bytes < needed);
        let full = low_resource_plan(profile, &subject, needed);
        assert_eq!(full.scale_milli, 1000);
        assert_eq!(full.quality_loss, "none");
        assert!(full.within_budget);
    }

    /// A18 D35 quality tiers — RM-2885 (written, not verified).
    #[test]
    fn a18_d35_rm2885() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let final_tier = tier_settings(profile, QualityTier::Final);
        assert_eq!(final_tier.metric, profile.quality_metric);
        assert_eq!(
            final_tier.min_metric_milli,
            profile.quality_final_threshold_milli
        );
        assert!(tier_settings(profile, QualityTier::Preview).samples < final_tier.samples);
        assert!(tier_settings(profile, QualityTier::Archival).samples > final_tier.samples);
        assert!(tier_promotion_allowed(
            profile,
            QualityTier::Final,
            profile.quality_final_threshold_milli
        ));
        assert!(
            !tier_promotion_allowed(
                profile,
                QualityTier::Final,
                profile.quality_final_threshold_milli - 1
            ),
            "below-threshold task work never promotes to final"
        );
    }

    /// A18 D36 opt-in telemetry — RM-2886 (written, not verified).
    #[test]
    fn a18_d36_rm2886() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let mut spool = TelemetrySpool::new();
        let mut fields = BTreeMap::new();
        fields.insert("duration_ms".to_string(), "42".to_string());
        fields.insert("prompt_text".to_string(), "fox secret brief".to_string());
        assert!(
            !spool.record(profile, profile.telemetry_events[0], &fields),
            "telemetry is off by default"
        );
        assert_eq!(spool.dropped_not_opted_in, 1);
        assert!(spool.drain().is_err(), "opted-out spool never drains");
        spool.opted_in = true;
        assert!(spool.record(profile, profile.telemetry_events[0], &fields));
        assert_eq!(spool.stripped_fields, 1, "content fields are stripped");
        assert!(!spool.events[0].fields.contains_key("prompt_text"));
        assert_eq!(
            spool.events[0]
                .fields
                .get("duration_ms")
                .map(|s| s.as_str()),
            Some("42")
        );
        assert!(!spool.record(profile, "not_allowlisted_event", &fields));
        assert_eq!(spool.drain().unwrap().len(), 1);
    }

    /// A18 D41 plugin boundary — RM-2891 (written, not verified).
    #[test]
    fn a18_d41_rm2891() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let hooks = vec![
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[1].to_string(),
                required: Capability::Publish,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: "outside_boundary".to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR + 1,
            },
        ];
        let plan = hook_plan(profile, &hooks, Capability::Write);
        assert_eq!(plan.runnable, vec![profile.plugin_hooks[0].to_string()]);
        assert_eq!(
            plan.blocked.len(),
            3,
            "ungranted/outside/incompatible hooks never run"
        );
    }

    /// A18 D42 interoperability/DCC — RM-2892 (written, not verified).
    #[test]
    fn a18_d42_rm2892() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let envelope = dcc_export(profile, &subject);
        assert_eq!(envelope.target, profile.dcc_target);
        assert_eq!(
            envelope.losses.len(),
            profile.dcc_losses.len(),
            "exchange losses are reported"
        );
        assert!(
            dcc_import_check(profile, &envelope, false).is_err(),
            "unacknowledged losses block import"
        );
        let ids = dcc_import_check(profile, &envelope, true).expect("acknowledged import");
        assert_eq!(
            ids.len(),
            subject.items.len(),
            "every task id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A18 D43 asset pipeline — RM-2893 (written, not verified).
    #[test]
    fn a18_d43_rm2893() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let records: Vec<AssetRecord> = subject.items[..3]
            .iter()
            .enumerate()
            .map(|(i, item)| AssetRecord {
                asset_id: item.id.clone(),
                path: format!("assets/{}.bin", item.id),
                content_hash: item.digest,
                license_spdx: if i == 2 {
                    None
                } else {
                    Some("MIT".to_string())
                },
            })
            .collect();
        let mut present = BTreeMap::new();
        present.insert(records[0].path.clone(), records[0].content_hash);
        present.insert("moved/asset.bin".to_string(), records[1].content_hash);
        let plan = asset_plan(profile, &records, &present);
        assert_eq!(
            plan.relinked,
            vec![(records[1].asset_id.clone(), "moved/asset.bin".to_string())],
            "moved task assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A18 D45 API compatibility — RM-2895 (written, not verified).
    #[test]
    fn a18_d45_rm2895() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let old = profile_api_surface(profile);
        assert_eq!(api_compat(&old, &old).required_bump, "patch");
        let mut added = old.clone();
        added.push(ApiSurfaceEntry {
            name: "agent_new_surface".to_string(),
            required_args: vec![],
        });
        let minor = api_compat(&old, &added);
        assert_eq!(minor.required_bump, "minor");
        assert!(minor.breaking.is_empty());
        let removed: Vec<_> = old[1..].to_vec();
        let major = api_compat(&old, &removed);
        assert_eq!(major.required_bump, "major");
        assert!(
            major.breaking[0].contains(profile.api_surface[0]),
            "breaking change names the removed task surface"
        );
    }

    /// A18 D46 deprecation — RM-2896 (written, not verified).
    #[test]
    fn a18_d46_rm2896() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        assert_eq!(
            deprecation_state(profile, (0, 9), false),
            DeprecationState::Active
        );
        match deprecation_state(profile, (1, 5), false) {
            DeprecationState::Warning { hint } => assert_eq!(hint, profile.deprecation_hint),
            other => panic!("warning window: {other:?}"),
        }
        assert!(
            matches!(
                deprecation_state(profile, (1, 5), true),
                DeprecationState::RemovalBlocked { .. }
            ),
            "removing {} before the window closes is blocked",
            profile.deprecated_subject
        );
        assert_eq!(
            deprecation_state(profile, (2, 0), false),
            DeprecationState::Removed
        );
    }

    /// A18 D47 release gate — RM-2897 (written, not verified).
    #[test]
    fn a18_d47_rm2897() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous production-schedule snapshot"),
        );
        assert!(gate.passes, "complete fresh evidence passes: {gate:?}");
        let mut incomplete = evidence.clone();
        let dropped = incomplete.pop().unwrap();
        let blocked = release_gate(profile, &incomplete, Some("rollback"));
        assert!(
            !blocked.passes && blocked.missing.contains(&dropped.item),
            "missing evidence is named"
        );
        let mut stale = evidence.clone();
        stale[0].age_days = RELEASE_EVIDENCE_MAX_AGE_DAYS + 1;
        assert!(
            !release_gate(profile, &stale, Some("rollback")).passes,
            "stale evidence blocks"
        );
        let no_rollback = release_gate(profile, &evidence, None);
        assert!(
            no_rollback.missing.contains(&"rollback-plan".to_string()),
            "rollback plan is mandatory"
        );
    }

    /// A18 D50 ownership/runbook — RM-2900 (written, not verified).
    #[test]
    fn a18_d50_rm2900() {
        let subject = a18_subject();
        let profile = &A18_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A18 fixture first item");
        assert!(
            subject.verdict.contains("kept="),
            "A18 verdict: {}",
            subject.verdict
        );
        let book = runbook(profile);
        assert!(
            runbook_gaps(&book).is_empty(),
            "runbook complete: {:?}",
            runbook_gaps(&book)
        );
        assert_eq!(book.owner, profile.owner);
        assert_eq!(book.steps.len(), profile.runbook_steps.len());
        assert!(
            escalation_decision(profile, IncidentSeverity::Critical, 0)
                .contains(profile.escalation),
            "critical task incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A19 D13 memory budget — RM-2913 (written, not verified).
    #[test]
    fn a19_d13_rm2913() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let plan = memory_plan(&subject, profile.memory_cap_bytes);
        assert_eq!(
            plan.kept_ids.len() + plan.evicted_ids.len(),
            subject.items.len()
        );
        assert!(plan.used_bytes <= plan.cap_bytes || plan.pinned_overflow);
        assert!(
            plan.kept_ids
                .contains(&subject.items.iter().find(|i| i.pinned).unwrap().id),
            "pinned handoff-section is never evicted"
        );
        let tight = memory_plan(&subject, 1);
        assert!(
            tight.pinned_overflow,
            "pinned overflow is reported, not hidden"
        );
        assert_eq!(
            tight.evicted_ids.len(),
            subject.items.iter().filter(|i| !i.pinned).count()
        );
    }

    /// A19 D20 versioning/migration — RM-2920 (written, not verified).
    #[test]
    fn a19_d20_rm2920() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let v1 = subject_record(&subject, 1);
        let v2 = migrate_record(&v1, 2).expect("v1 migrates to v2");
        assert_eq!(v2.schema_version, 2);
        assert!(v2.migration_note.contains("v1->v2"));
        assert_eq!(v2.item_ids.len(), subject.items.len());
        assert_eq!(v2.subject_digest, subject.subject_digest());
        assert!(
            migrate_record(&subject_record(&subject, 3), 3).is_err(),
            "future schema refused"
        );
        assert!(migrate_record(&v2, 1).is_err(), "lossy downgrade refused");
    }

    /// A19 D29 CLI surface — RM-2929 (written, not verified).
    #[test]
    fn a19_d29_rm2929() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let plan = parse_cli(
            profile,
            &[
                profile.cli_verb,
                "--format",
                "json",
                "--dry-run",
                "--target",
                &subject.items[0].id,
            ],
        )
        .expect("cli parses");
        assert!(plan.format_json && plan.dry_run);
        assert_eq!(plan.target.as_deref(), Some(subject.items[0].id.as_str()));
        let json = cli_plan_json(&subject, &plan);
        assert!(
            json.contains(profile.cli_verb) && json.contains("\"dry_run\":true"),
            "{json}"
        );
        assert!(parse_cli(profile, &[profile.cli_verb, "--bogus"])
            .unwrap_err()
            .starts_with("cli.unknown_flag"));
        assert!(parse_cli(profile, &[])
            .unwrap_err()
            .starts_with("cli.missing_verb"));
        assert!(parse_cli(profile, &[profile.cli_verb, "--target"]).is_err());
    }

    /// A19 D30 web runtime surface — RM-2930 (written, not verified).
    #[test]
    fn a19_d30_rm2930() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let gpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gpu.tier, WebTier::WebGpu);
        assert!(gpu.degraded.is_empty());
        let gl2 = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gl2.tier, WebTier::WebGl2);
        assert_eq!(
            gl2.degraded.len(),
            profile.web_degraded.len(),
            "degradation is named"
        );
        let offline = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: false,
                storage_bytes: 0,
            },
        );
        assert_eq!(offline.tier, WebTier::OfflineQueued);
        assert_eq!(
            offline.queued_items,
            subject.items.len(),
            "offline handoff-section work queues, never drops"
        );
        assert_eq!(offline.fallback, profile.web_fallback);
        let cpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: false,
                online: true,
                storage_bytes: 0,
            },
        );
        assert_eq!(cpu.tier, WebTier::CpuFallback);
    }

    /// A19 D32 distributed worker surface — RM-2932 (written, not verified).
    #[test]
    fn a19_d32_rm2932() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every handoff-section is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no handoff-section is duplicated across workers"
        );
        let lease = match lease_chunk(None, &chunks[0].chunk_id, "worker-1", 100, 10) {
            LeaseOutcome::Granted(l) => l,
            other => panic!("lease granted: {other:?}"),
        };
        assert!(
            matches!(
                lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 105, 10),
                LeaseOutcome::HeldByOther { .. }
            ),
            "live lease blocks other workers"
        );
        match lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 111, 10) {
            LeaseOutcome::Granted(retry) => assert_eq!(retry.attempts, 2),
            other => panic!("expired lease is retryable: {other:?}"),
        }
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(
            !verify_chunk_artifact(&chunks[0], chunks[0].expected_digest ^ 1),
            "unverified artifacts never count as done"
        );
    }

    /// A19 D33 cache/streaming — RM-2933 (written, not verified).
    #[test]
    fn a19_d33_rm2933() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let mut cache = BoundedCache::new(profile);
        for (i, item) in subject.items.iter().enumerate() {
            let key = format!("{}/{}", profile.cache_namespace, item.id);
            assert!(cache.put(&key, item.bytes, i as u64), "item fits cache cap");
        }
        assert!(
            cache.used_bytes <= cache.cap_bytes,
            "cache stays byte-bounded"
        );
        let first_key = format!("{}/{}", profile.cache_namespace, subject.items[0].id);
        assert!(cache.get(&first_key, 1000));
        assert!(!cache.get("nope", 1000));
        assert!(
            !cache.put("oversize", profile.cache_cap_bytes + 1, 1001),
            "oversize never cached"
        );
        let removed = cache.invalidate_prefix(&format!("{}/", profile.cache_namespace));
        assert_eq!(removed, subject.items.len());
        assert_eq!(cache.used_bytes, 0);
        let windows = stream_windows(&subject, (subject.total_bytes() / 2).max(1));
        assert_eq!(
            windows.iter().map(|w| w.len()).sum::<usize>(),
            subject.items.len(),
            "streaming windows cover every handoff-section"
        );
    }

    /// A19 D34 low-resource fallback — RM-2934 (written, not verified).
    #[test]
    fn a19_d34_rm2934() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let needed = subject.total_bytes();
        let small = low_resource_plan(profile, &subject, needed / 4);
        assert!(small.scale_milli < 1000, "small device scales down");
        assert_eq!(
            small.quality_loss, profile.low_resource_loss,
            "quality loss is named"
        );
        assert!(small.resident_bytes < needed);
        let full = low_resource_plan(profile, &subject, needed);
        assert_eq!(full.scale_milli, 1000);
        assert_eq!(full.quality_loss, "none");
        assert!(full.within_budget);
    }

    /// A19 D35 quality tiers — RM-2935 (written, not verified).
    #[test]
    fn a19_d35_rm2935() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let final_tier = tier_settings(profile, QualityTier::Final);
        assert_eq!(final_tier.metric, profile.quality_metric);
        assert_eq!(
            final_tier.min_metric_milli,
            profile.quality_final_threshold_milli
        );
        assert!(tier_settings(profile, QualityTier::Preview).samples < final_tier.samples);
        assert!(tier_settings(profile, QualityTier::Archival).samples > final_tier.samples);
        assert!(tier_promotion_allowed(
            profile,
            QualityTier::Final,
            profile.quality_final_threshold_milli
        ));
        assert!(
            !tier_promotion_allowed(
                profile,
                QualityTier::Final,
                profile.quality_final_threshold_milli - 1
            ),
            "below-threshold handoff-section work never promotes to final"
        );
    }

    /// A19 D36 opt-in telemetry — RM-2936 (written, not verified).
    #[test]
    fn a19_d36_rm2936() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let mut spool = TelemetrySpool::new();
        let mut fields = BTreeMap::new();
        fields.insert("duration_ms".to_string(), "42".to_string());
        fields.insert("prompt_text".to_string(), "fox secret brief".to_string());
        assert!(
            !spool.record(profile, profile.telemetry_events[0], &fields),
            "telemetry is off by default"
        );
        assert_eq!(spool.dropped_not_opted_in, 1);
        assert!(spool.drain().is_err(), "opted-out spool never drains");
        spool.opted_in = true;
        assert!(spool.record(profile, profile.telemetry_events[0], &fields));
        assert_eq!(spool.stripped_fields, 1, "content fields are stripped");
        assert!(!spool.events[0].fields.contains_key("prompt_text"));
        assert_eq!(
            spool.events[0]
                .fields
                .get("duration_ms")
                .map(|s| s.as_str()),
            Some("42")
        );
        assert!(!spool.record(profile, "not_allowlisted_event", &fields));
        assert_eq!(spool.drain().unwrap().len(), 1);
    }

    /// A19 D37 cost controls — RM-2937 (written, not verified).
    #[test]
    fn a19_d37_rm2937() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "handoff-section work carries a cost estimate");
        let capped = cost_plan(&subject, total / 2, 0);
        assert_eq!(
            capped.kept_ids.len() + capped.deferred_ids.len(),
            subject.items.len()
        );
        assert!(!capped.within_cap);
        assert!(capped.needs_approval, "over-threshold spend needs approval");
        let funded = cost_plan(&subject, total, total + 1);
        assert!(funded.within_cap && !funded.needs_approval);
        assert_eq!(funded.deferred_ids.len(), 0);
        assert_eq!(profile.cost_unit, "handoff-credit");
    }

    /// A19 D38 approval gates — RM-2938 (written, not verified).
    #[test]
    fn a19_d38_rm2938() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        match approval_gate(profile, GateRisk::Publish, 10, 100) {
            GateDecision::RequireApproval { action, .. } => {
                assert_eq!(action, profile.approval_action)
            }
            other => panic!("publish gates: {other:?}"),
        }
        assert_eq!(
            approval_gate(profile, GateRisk::ReadOnly, 10, 100),
            GateDecision::Allow
        );
        assert!(
            matches!(
                approval_gate(profile, GateRisk::Expensive, 500, 100),
                GateDecision::RequireApproval { .. }
            ),
            "expensive handoff-section work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A19 D40 concurrency — RM-2940 (written, not verified).
    #[test]
    fn a19_d40_rm2940() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let mut guard = VersionGuard::new("agent-director", 100);
        assert_eq!(
            guard.compare_and_swap(1, "agent-rigger", 101),
            CasOutcome::Applied { new_version: 2 }
        );
        assert_eq!(
            guard.compare_and_swap(1, "agent-critic", 102),
            CasOutcome::StaleRejected { live_version: 2 },
            "stale handoff-section writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A19 D41 plugin boundary — RM-2941 (written, not verified).
    #[test]
    fn a19_d41_rm2941() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let hooks = vec![
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[1].to_string(),
                required: Capability::Publish,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: "outside_boundary".to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR,
            },
            PluginHook {
                name: profile.plugin_hooks[0].to_string(),
                required: Capability::Read,
                api_major: PLUGIN_API_MAJOR + 1,
            },
        ];
        let plan = hook_plan(profile, &hooks, Capability::Write);
        assert_eq!(plan.runnable, vec![profile.plugin_hooks[0].to_string()]);
        assert_eq!(
            plan.blocked.len(),
            3,
            "ungranted/outside/incompatible hooks never run"
        );
    }

    /// A19 D42 interoperability/DCC — RM-2942 (written, not verified).
    #[test]
    fn a19_d42_rm2942() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let envelope = dcc_export(profile, &subject);
        assert_eq!(envelope.target, profile.dcc_target);
        assert_eq!(
            envelope.losses.len(),
            profile.dcc_losses.len(),
            "exchange losses are reported"
        );
        assert!(
            dcc_import_check(profile, &envelope, false).is_err(),
            "unacknowledged losses block import"
        );
        let ids = dcc_import_check(profile, &envelope, true).expect("acknowledged import");
        assert_eq!(
            ids.len(),
            subject.items.len(),
            "every handoff-section id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A19 D45 API compatibility — RM-2945 (written, not verified).
    #[test]
    fn a19_d45_rm2945() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let old = profile_api_surface(profile);
        assert_eq!(api_compat(&old, &old).required_bump, "patch");
        let mut added = old.clone();
        added.push(ApiSurfaceEntry {
            name: "agent_new_surface".to_string(),
            required_args: vec![],
        });
        let minor = api_compat(&old, &added);
        assert_eq!(minor.required_bump, "minor");
        assert!(minor.breaking.is_empty());
        let removed: Vec<_> = old[1..].to_vec();
        let major = api_compat(&old, &removed);
        assert_eq!(major.required_bump, "major");
        assert!(
            major.breaking[0].contains(profile.api_surface[0]),
            "breaking change names the removed handoff-section surface"
        );
    }

    /// A19 D46 deprecation — RM-2946 (written, not verified).
    #[test]
    fn a19_d46_rm2946() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        assert_eq!(
            deprecation_state(profile, (0, 9), false),
            DeprecationState::Active
        );
        match deprecation_state(profile, (1, 5), false) {
            DeprecationState::Warning { hint } => assert_eq!(hint, profile.deprecation_hint),
            other => panic!("warning window: {other:?}"),
        }
        assert!(
            matches!(
                deprecation_state(profile, (1, 5), true),
                DeprecationState::RemovalBlocked { .. }
            ),
            "removing {} before the window closes is blocked",
            profile.deprecated_subject
        );
        assert_eq!(
            deprecation_state(profile, (2, 0), false),
            DeprecationState::Removed
        );
    }

    /// A19 D47 release gate — RM-2947 (written, not verified).
    #[test]
    fn a19_d47_rm2947() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous handoff-document snapshot"),
        );
        assert!(gate.passes, "complete fresh evidence passes: {gate:?}");
        let mut incomplete = evidence.clone();
        let dropped = incomplete.pop().unwrap();
        let blocked = release_gate(profile, &incomplete, Some("rollback"));
        assert!(
            !blocked.passes && blocked.missing.contains(&dropped.item),
            "missing evidence is named"
        );
        let mut stale = evidence.clone();
        stale[0].age_days = RELEASE_EVIDENCE_MAX_AGE_DAYS + 1;
        assert!(
            !release_gate(profile, &stale, Some("rollback")).passes,
            "stale evidence blocks"
        );
        let no_rollback = release_gate(profile, &evidence, None);
        assert!(
            no_rollback.missing.contains(&"rollback-plan".to_string()),
            "rollback plan is mandatory"
        );
    }

    /// A19 D50 ownership/runbook — RM-2950 (written, not verified).
    #[test]
    fn a19_d50_rm2950() {
        let subject = a19_subject();
        let profile = &A19_PROFILE;
        assert_eq!(subject.items[0].id, "goal", "A19 fixture first item");
        assert!(
            subject.verdict.contains("resumable="),
            "A19 verdict: {}",
            subject.verdict
        );
        let book = runbook(profile);
        assert!(
            runbook_gaps(&book).is_empty(),
            "runbook complete: {:?}",
            runbook_gaps(&book)
        );
        assert_eq!(book.owner, profile.owner);
        assert_eq!(book.steps.len(), profile.runbook_steps.len());
        assert!(
            escalation_decision(profile, IncidentSeverity::Critical, 0)
                .contains(profile.escalation),
            "critical handoff-section incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A20 D13 memory budget — RM-2963 (written, not verified).
    #[test]
    fn a20_d13_rm2963() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let plan = memory_plan(&subject, profile.memory_cap_bytes);
        assert_eq!(
            plan.kept_ids.len() + plan.evicted_ids.len(),
            subject.items.len()
        );
        assert!(plan.used_bytes <= plan.cap_bytes || plan.pinned_overflow);
        assert!(
            plan.kept_ids
                .contains(&subject.items.iter().find(|i| i.pinned).unwrap().id),
            "pinned package-field is never evicted"
        );
        let tight = memory_plan(&subject, 1);
        assert!(
            tight.pinned_overflow,
            "pinned overflow is reported, not hidden"
        );
        assert_eq!(
            tight.evicted_ids.len(),
            subject.items.iter().filter(|i| !i.pinned).count()
        );
    }

    /// A20 D17 accessibility/localization — RM-2967 (written, not verified).
    #[test]
    fn a20_d17_rm2967() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let verdict = label_pack_verdict(profile, (0, 0, 0), (255, 255, 255));
        assert!(
            verdict.complete,
            "en+bn labels present: {:?}",
            verdict.missing
        );
        assert!(verdict.contrast_passes_aa && verdict.contrast > 20.0);
        assert_eq!(profile.label_en, "Skill packaging");
        assert!(!profile.label_bn.is_empty());
        assert_eq!(text_direction("bn"), TextDirection::Ltr);
        assert_eq!(
            text_direction("ur"),
            TextDirection::Rtl,
            "RTL locales flip layout"
        );
    }

    /// A20 D29 CLI surface — RM-2979 (written, not verified).
    #[test]
    fn a20_d29_rm2979() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let plan = parse_cli(
            profile,
            &[
                profile.cli_verb,
                "--format",
                "json",
                "--dry-run",
                "--target",
                &subject.items[0].id,
            ],
        )
        .expect("cli parses");
        assert!(plan.format_json && plan.dry_run);
        assert_eq!(plan.target.as_deref(), Some(subject.items[0].id.as_str()));
        let json = cli_plan_json(&subject, &plan);
        assert!(
            json.contains(profile.cli_verb) && json.contains("\"dry_run\":true"),
            "{json}"
        );
        assert!(parse_cli(profile, &[profile.cli_verb, "--bogus"])
            .unwrap_err()
            .starts_with("cli.unknown_flag"));
        assert!(parse_cli(profile, &[])
            .unwrap_err()
            .starts_with("cli.missing_verb"));
        assert!(parse_cli(profile, &[profile.cli_verb, "--target"]).is_err());
    }

    /// A20 D30 web runtime surface — RM-2980 (written, not verified).
    #[test]
    fn a20_d30_rm2980() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let gpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gpu.tier, WebTier::WebGpu);
        assert!(gpu.degraded.is_empty());
        let gl2 = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: true,
                online: true,
                storage_bytes: u64::MAX,
            },
        );
        assert_eq!(gl2.tier, WebTier::WebGl2);
        assert_eq!(
            gl2.degraded.len(),
            profile.web_degraded.len(),
            "degradation is named"
        );
        let offline = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: true,
                webgl2: true,
                online: false,
                storage_bytes: 0,
            },
        );
        assert_eq!(offline.tier, WebTier::OfflineQueued);
        assert_eq!(
            offline.queued_items,
            subject.items.len(),
            "offline package-field work queues, never drops"
        );
        assert_eq!(offline.fallback, profile.web_fallback);
        let cpu = web_plan(
            profile,
            &subject,
            WebCapabilities {
                webgpu: false,
                webgl2: false,
                online: true,
                storage_bytes: 0,
            },
        );
        assert_eq!(cpu.tier, WebTier::CpuFallback);
    }

    /// A20 D32 distributed worker surface — RM-2982 (written, not verified).
    #[test]
    fn a20_d32_rm2982() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every package-field is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no package-field is duplicated across workers"
        );
        let lease = match lease_chunk(None, &chunks[0].chunk_id, "worker-1", 100, 10) {
            LeaseOutcome::Granted(l) => l,
            other => panic!("lease granted: {other:?}"),
        };
        assert!(
            matches!(
                lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 105, 10),
                LeaseOutcome::HeldByOther { .. }
            ),
            "live lease blocks other workers"
        );
        match lease_chunk(Some(&lease), &chunks[0].chunk_id, "worker-2", 111, 10) {
            LeaseOutcome::Granted(retry) => assert_eq!(retry.attempts, 2),
            other => panic!("expired lease is retryable: {other:?}"),
        }
        assert!(verify_chunk_artifact(&chunks[0], chunks[0].expected_digest));
        assert!(
            !verify_chunk_artifact(&chunks[0], chunks[0].expected_digest ^ 1),
            "unverified artifacts never count as done"
        );
    }

    /// A20 D33 cache/streaming — RM-2983 (written, not verified).
    #[test]
    fn a20_d33_rm2983() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let mut cache = BoundedCache::new(profile);
        for (i, item) in subject.items.iter().enumerate() {
            let key = format!("{}/{}", profile.cache_namespace, item.id);
            assert!(cache.put(&key, item.bytes, i as u64), "item fits cache cap");
        }
        assert!(
            cache.used_bytes <= cache.cap_bytes,
            "cache stays byte-bounded"
        );
        let first_key = format!("{}/{}", profile.cache_namespace, subject.items[0].id);
        assert!(cache.get(&first_key, 1000));
        assert!(!cache.get("nope", 1000));
        assert!(
            !cache.put("oversize", profile.cache_cap_bytes + 1, 1001),
            "oversize never cached"
        );
        let removed = cache.invalidate_prefix(&format!("{}/", profile.cache_namespace));
        assert_eq!(removed, subject.items.len());
        assert_eq!(cache.used_bytes, 0);
        let windows = stream_windows(&subject, (subject.total_bytes() / 2).max(1));
        assert_eq!(
            windows.iter().map(|w| w.len()).sum::<usize>(),
            subject.items.len(),
            "streaming windows cover every package-field"
        );
    }

    /// A20 D36 opt-in telemetry — RM-2986 (written, not verified).
    #[test]
    fn a20_d36_rm2986() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let mut spool = TelemetrySpool::new();
        let mut fields = BTreeMap::new();
        fields.insert("duration_ms".to_string(), "42".to_string());
        fields.insert("prompt_text".to_string(), "fox secret brief".to_string());
        assert!(
            !spool.record(profile, profile.telemetry_events[0], &fields),
            "telemetry is off by default"
        );
        assert_eq!(spool.dropped_not_opted_in, 1);
        assert!(spool.drain().is_err(), "opted-out spool never drains");
        spool.opted_in = true;
        assert!(spool.record(profile, profile.telemetry_events[0], &fields));
        assert_eq!(spool.stripped_fields, 1, "content fields are stripped");
        assert!(!spool.events[0].fields.contains_key("prompt_text"));
        assert_eq!(
            spool.events[0]
                .fields
                .get("duration_ms")
                .map(|s| s.as_str()),
            Some("42")
        );
        assert!(!spool.record(profile, "not_allowlisted_event", &fields));
        assert_eq!(spool.drain().unwrap().len(), 1);
    }

    /// A20 D37 cost controls — RM-2987 (written, not verified).
    #[test]
    fn a20_d37_rm2987() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "package-field work carries a cost estimate");
        let capped = cost_plan(&subject, total / 2, 0);
        assert_eq!(
            capped.kept_ids.len() + capped.deferred_ids.len(),
            subject.items.len()
        );
        assert!(!capped.within_cap);
        assert!(capped.needs_approval, "over-threshold spend needs approval");
        let funded = cost_plan(&subject, total, total + 1);
        assert!(funded.within_cap && !funded.needs_approval);
        assert_eq!(funded.deferred_ids.len(), 0);
        assert_eq!(profile.cost_unit, "packaging-credit");
    }

    /// A20 D38 approval gates — RM-2988 (written, not verified).
    #[test]
    fn a20_d38_rm2988() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        match approval_gate(profile, GateRisk::Publish, 10, 100) {
            GateDecision::RequireApproval { action, .. } => {
                assert_eq!(action, profile.approval_action)
            }
            other => panic!("publish gates: {other:?}"),
        }
        assert_eq!(
            approval_gate(profile, GateRisk::ReadOnly, 10, 100),
            GateDecision::Allow
        );
        assert!(
            matches!(
                approval_gate(profile, GateRisk::Expensive, 500, 100),
                GateDecision::RequireApproval { .. }
            ),
            "expensive package-field work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A20 D40 concurrency — RM-2990 (written, not verified).
    #[test]
    fn a20_d40_rm2990() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let mut guard = VersionGuard::new("agent-director", 100);
        assert_eq!(
            guard.compare_and_swap(1, "agent-rigger", 101),
            CasOutcome::Applied { new_version: 2 }
        );
        assert_eq!(
            guard.compare_and_swap(1, "agent-critic", 102),
            CasOutcome::StaleRejected { live_version: 2 },
            "stale package-field writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A20 D42 interoperability/DCC — RM-2992 (written, not verified).
    #[test]
    fn a20_d42_rm2992() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let envelope = dcc_export(profile, &subject);
        assert_eq!(envelope.target, profile.dcc_target);
        assert_eq!(
            envelope.losses.len(),
            profile.dcc_losses.len(),
            "exchange losses are reported"
        );
        assert!(
            dcc_import_check(profile, &envelope, false).is_err(),
            "unacknowledged losses block import"
        );
        let ids = dcc_import_check(profile, &envelope, true).expect("acknowledged import");
        assert_eq!(
            ids.len(),
            subject.items.len(),
            "every package-field id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A20 D45 API compatibility — RM-2995 (written, not verified).
    #[test]
    fn a20_d45_rm2995() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let old = profile_api_surface(profile);
        assert_eq!(api_compat(&old, &old).required_bump, "patch");
        let mut added = old.clone();
        added.push(ApiSurfaceEntry {
            name: "agent_new_surface".to_string(),
            required_args: vec![],
        });
        let minor = api_compat(&old, &added);
        assert_eq!(minor.required_bump, "minor");
        assert!(minor.breaking.is_empty());
        let removed: Vec<_> = old[1..].to_vec();
        let major = api_compat(&old, &removed);
        assert_eq!(major.required_bump, "major");
        assert!(
            major.breaking[0].contains(profile.api_surface[0]),
            "breaking change names the removed package-field surface"
        );
    }

    /// A20 D46 deprecation — RM-2996 (written, not verified).
    #[test]
    fn a20_d46_rm2996() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        assert_eq!(
            deprecation_state(profile, (0, 9), false),
            DeprecationState::Active
        );
        match deprecation_state(profile, (1, 5), false) {
            DeprecationState::Warning { hint } => assert_eq!(hint, profile.deprecation_hint),
            other => panic!("warning window: {other:?}"),
        }
        assert!(
            matches!(
                deprecation_state(profile, (1, 5), true),
                DeprecationState::RemovalBlocked { .. }
            ),
            "removing {} before the window closes is blocked",
            profile.deprecated_subject
        );
        assert_eq!(
            deprecation_state(profile, (2, 0), false),
            DeprecationState::Removed
        );
    }

    /// A20 D47 release gate — RM-2997 (written, not verified).
    #[test]
    fn a20_d47_rm2997() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous skill-package snapshot"),
        );
        assert!(gate.passes, "complete fresh evidence passes: {gate:?}");
        let mut incomplete = evidence.clone();
        let dropped = incomplete.pop().unwrap();
        let blocked = release_gate(profile, &incomplete, Some("rollback"));
        assert!(
            !blocked.passes && blocked.missing.contains(&dropped.item),
            "missing evidence is named"
        );
        let mut stale = evidence.clone();
        stale[0].age_days = RELEASE_EVIDENCE_MAX_AGE_DAYS + 1;
        assert!(
            !release_gate(profile, &stale, Some("rollback")).passes,
            "stale evidence blocks"
        );
        let no_rollback = release_gate(profile, &evidence, None);
        assert!(
            no_rollback.missing.contains(&"rollback-plan".to_string()),
            "rollback plan is mandatory"
        );
    }

    /// A20 D50 ownership/runbook — RM-3000 (written, not verified).
    #[test]
    fn a20_d50_rm3000() {
        let subject = a20_subject();
        let profile = &A20_PROFILE;
        assert_eq!(subject.items[0].id, "manifest", "A20 fixture first item");
        assert!(
            subject.verdict.contains("valid=true"),
            "A20 verdict: {}",
            subject.verdict
        );
        let book = runbook(profile);
        assert!(
            runbook_gaps(&book).is_empty(),
            "runbook complete: {:?}",
            runbook_gaps(&book)
        );
        assert_eq!(book.owner, profile.owner);
        assert_eq!(book.steps.len(), profile.runbook_steps.len());
        assert!(
            escalation_decision(profile, IncidentSeverity::Critical, 0)
                .contains(profile.escalation),
            "critical package-field incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }
}
