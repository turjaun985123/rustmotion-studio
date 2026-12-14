//! WRITE-ONLY phase, domain A: A06-A10 implementation +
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

// A06 Visual grounding and reference analysis
pub const A06_PROFILE: Profile = Profile {
    workstream: "A06",
    title: "Visual grounding and reference analysis",
    artifact: "reference-constraints",
    unit: "constraint",
    cli_verb: "ground-reference",
    web_fallback: "manual measurement entry",
    web_degraded: &["image overlay", "hue sampling"],
    dcc_target: "reference-usd",
    dcc_losses: &["tolerance becomes note", "source provenance dropped"],
    telemetry_events: &[
        "reference_grounded",
        "constraint_failed",
        "grounding_scored",
    ],
    cache_namespace: "write-a/a06",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "coverage and horizon only",
    quality_metric: "constraint-score",
    quality_final_threshold_milli: 800,
    cost_unit: "grounding-credit",
    approval_action: "lock reference constraints",
    plugin_hooks: &["on_ground", "on_measure"],
    asset_derivatives: &["constraint-overlay", "measurement-report"],
    privacy_fields: &["reference_path", "image_name"],
    deprecated_subject: "pixel-guess-grounding",
    deprecation_hint: "supply measured constraint values",
    template_name: "reference-grounding-preset",
    template_params: &["subject", "coverage"],
    owner: "agentic-studio/a06-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze constraint mutations and snapshot the reference-constraints",
        "re-run the A06 validator on the last good fixture",
        "escalate with subject digest, verdict and failing constraint id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "constraint-tolerance-tests",
    ],
    api_surface: &[
        "agent_ground_reference",
        "agent_ground_measure",
        "agent_ground_score",
    ],
    label_en: "Visual grounding",
    label_bn: "দৃশ্য মিল",
};

pub fn a06_subject() -> Subject {
    use crate::agent_grounding::{
        constraint_score, evaluate_constraints, ConstraintKind, ReferenceConstraint,
    };
    let constraints = vec![
        ReferenceConstraint {
            kind: ConstraintKind::SubjectCoverage,
            target: 0.45,
            tolerance: 0.08,
            source: "reference-still".into(),
        },
        ReferenceConstraint {
            kind: ConstraintKind::HorizonHeight,
            target: 0.62,
            tolerance: 0.05,
            source: "reference-still".into(),
        },
        ReferenceConstraint {
            kind: ConstraintKind::DominantHue,
            target: 28.0,
            tolerance: 12.0,
            source: "fox-fur".into(),
        },
        ReferenceConstraint {
            kind: ConstraintKind::Headroom,
            target: 0.12,
            tolerance: 0.04,
            source: "composition".into(),
        },
    ];
    let verdicts = evaluate_constraints(
        &constraints,
        &[
            (ConstraintKind::SubjectCoverage, 0.47),
            (ConstraintKind::HorizonHeight, 0.60),
            (ConstraintKind::DominantHue, 31.0),
            (ConstraintKind::Headroom, 0.13),
        ],
    );
    let items = constraints
        .iter()
        .map(|c| {
            work_item(
                &format!("{:?}", c.kind),
                (c.tolerance * 100.0) as u64 + 1,
                2,
                640,
                c.kind == ConstraintKind::SubjectCoverage,
            )
        })
        .collect();
    Subject {
        workstream: "A06".into(),
        artifact: "reference-constraints".into(),
        verdict: format!(
            "score_milli={} within={}",
            (constraint_score(&verdicts) * 1000.0) as u64,
            verdicts.iter().filter(|v| v.within_tolerance).count()
        ),
        items,
    }
}

// A07 Scene inspection and reasoning
pub const A07_PROFILE: Profile = Profile {
    workstream: "A07",
    title: "Scene inspection and reasoning",
    artifact: "scene-summary",
    unit: "scene-node",
    cli_verb: "inspect-scene",
    web_fallback: "flattened scene list",
    web_degraded: &["blast-radius overlay", "material graph"],
    dcc_target: "scene-gltf",
    dcc_losses: &["depends_on edges dropped", "hidden nodes exported visible"],
    telemetry_events: &[
        "scene_inspected",
        "blast_radius_computed",
        "scene_summarised",
    ],
    cache_namespace: "write-a/a07",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "roots and characters only",
    quality_metric: "scene-coverage",
    quality_final_threshold_milli: 850,
    cost_unit: "inspection-credit",
    approval_action: "delete scene subtree",
    plugin_hooks: &["on_inspect", "on_blast_radius"],
    asset_derivatives: &["scene-summary", "node-index"],
    privacy_fields: &["node_name", "scene_path"],
    deprecated_subject: "name-based-node-lookup",
    deprecation_hint: "use stable node uid",
    template_name: "scene-inspection-preset",
    template_params: &["root_uid", "depth"],
    owner: "agentic-studio/a07-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze scene-node mutations and snapshot the scene-summary",
        "re-run the A07 validator on the last good fixture",
        "escalate with subject digest, verdict and failing scene-node id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "scene-cycle-tests",
    ],
    api_surface: &[
        "agent_scene_inspect",
        "agent_scene_blast_radius",
        "agent_scene_material_users",
    ],
    label_en: "Scene reasoning",
    label_bn: "দৃশ্য বিশ্লেষণ",
};

pub fn a07_subject() -> Subject {
    use crate::agent_grounding::{blast_radius, summarize_scene, SceneNodeInfo, SceneNodeKind};
    let node = |uid: &str,
                kind: SceneNodeKind,
                parent: Option<&str>,
                material: Option<&str>,
                deps: &[&str]| SceneNodeInfo {
        uid: uid.into(),
        name: uid.into(),
        kind,
        parent_uid: parent.map(|s| s.to_string()),
        visible: true,
        material_id: material.map(|s| s.to_string()),
        depends_on: deps.iter().map(|s| s.to_string()).collect(),
    };
    let nodes = vec![
        node("root", SceneNodeKind::Group, None, None, &[]),
        node(
            "fox-body",
            SceneNodeKind::Character,
            Some("root"),
            Some("fur"),
            &[],
        ),
        node(
            "fox-head",
            SceneNodeKind::Mesh,
            Some("fox-body"),
            Some("fur"),
            &[],
        ),
        node(
            "key-prop",
            SceneNodeKind::Prop,
            Some("root"),
            Some("brass"),
            &["fox-head"],
        ),
        node(
            "camera-main",
            SceneNodeKind::Camera,
            Some("root"),
            None,
            &[],
        ),
        node("key-light", SceneNodeKind::Light, Some("root"), None, &[]),
    ];
    let summary = summarize_scene(&nodes).expect("A07 scene summarises");
    let blast = blast_radius(&nodes, "fox-head");
    let items = nodes
        .iter()
        .map(|n| {
            work_item(
                &n.uid,
                n.depends_on.len() as u64 + 1,
                1,
                896,
                n.uid == "root",
            )
        })
        .collect();
    Subject {
        workstream: "A07".into(),
        artifact: "scene-summary".into(),
        verdict: format!(
            "nodes={} depth={} characters={} blast={}",
            summary.total_nodes,
            summary.max_depth,
            summary.characters,
            blast.len()
        ),
        items,
    }
}

// A08 Rig and animation reasoning
pub const A08_PROFILE: Profile = Profile {
    workstream: "A08",
    title: "Rig and animation reasoning",
    artifact: "rig-report",
    unit: "bone",
    cli_verb: "inspect-rig",
    web_fallback: "static rig diagram",
    web_degraded: &["IK reach preview", "weight painting"],
    dcc_target: "rig-gltf-skin",
    dcc_losses: &["bone limits become notes", "retarget map dropped"],
    telemetry_events: &["rig_inspected", "ik_checked", "retarget_scored"],
    cache_namespace: "write-a/a08",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "chain reach only, no weights",
    quality_metric: "rig-health",
    quality_final_threshold_milli: 850,
    cost_unit: "rig-credit",
    approval_action: "apply retargeted rig",
    plugin_hooks: &["on_rig", "on_pose"],
    asset_derivatives: &["rig-diagram", "weight-report"],
    privacy_fields: &["bone_name", "character_name"],
    deprecated_subject: "unnamed-bone-chain",
    deprecation_hint: "name bones with stable ids",
    template_name: "rig-inspection-preset",
    template_params: &["root_bone", "tip_bone"],
    owner: "agentic-studio/a08-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze bone mutations and snapshot the rig-report",
        "re-run the A08 validator on the last good fixture",
        "escalate with subject digest, verdict and failing bone id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "rig-limit-tests",
    ],
    api_surface: &["agent_rig_inspect", "agent_rig_ik", "agent_rig_retarget"],
    label_en: "Rig reasoning",
    label_bn: "রিগ বিশ্লেষণ",
};

pub fn a08_subject() -> Subject {
    use crate::agent_grounding::{chain_reach, ik_reachable, inspect_rig, BoneInfo};
    let bone = |name: &str, parent: Option<&str>, length: f64| BoneInfo {
        name: name.into(),
        parent: parent.map(|s| s.to_string()),
        length,
        limit_degrees: Some((-150.0, 150.0)),
    };
    let bones = vec![
        bone("hips", None, 0.40),
        bone("spine", Some("hips"), 0.35),
        bone("head", Some("spine"), 0.25),
        bone("arm-l", Some("spine"), 0.30),
        bone("forearm-l", Some("arm-l"), 0.28),
    ];
    let issues = inspect_rig(&bones);
    let reach = chain_reach(&bones, "forearm-l").unwrap_or(0.0);
    let items = bones
        .iter()
        .map(|b| work_item(&b.name, (b.length * 100.0) as u64, 2, 640, b.name == "hips"))
        .collect();
    Subject {
        workstream: "A08".into(),
        artifact: "rig-report".into(),
        verdict: format!(
            "issues={} reach_milli={} ik={}",
            issues.len(),
            (reach * 1000.0) as u64,
            ik_reachable(&bones, "forearm-l", 0.40)
        ),
        items,
    }
}

// A09 Preview critique and iteration
pub const A09_PROFILE: Profile = Profile {
    workstream: "A09",
    title: "Preview critique and iteration",
    artifact: "preview-critique",
    unit: "metric",
    cli_verb: "critique-preview",
    web_fallback: "still-frame critique only",
    web_degraded: &["frame scrubbing", "subtitle overlay"],
    dcc_target: "critique-json",
    dcc_losses: &["frame hash dropped", "suggested fixes flattened"],
    telemetry_events: &["preview_critiqued", "iteration_accepted", "iteration_stuck"],
    cache_namespace: "write-a/a09",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "luminance and contrast only",
    quality_metric: "critique-score",
    quality_final_threshold_milli: 800,
    cost_unit: "critique-credit",
    approval_action: "accept preview iteration",
    plugin_hooks: &["on_critique", "on_iterate"],
    asset_derivatives: &["critique-report", "contact-sheet"],
    privacy_fields: &["frame_path", "preview_title"],
    deprecated_subject: "score-only-critique",
    deprecation_hint: "use issue list with fixes",
    template_name: "preview-critique-preset",
    template_params: &["scene", "frame"],
    owner: "agentic-studio/a09-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze metric mutations and snapshot the preview-critique",
        "re-run the A09 validator on the last good fixture",
        "escalate with subject digest, verdict and failing metric id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "critique-threshold-tests",
    ],
    api_surface: &[
        "agent_preview_critique",
        "agent_preview_iterate",
        "agent_preview_accept",
    ],
    label_en: "Preview critique",
    label_bn: "প্রিভিউ সমালোচনা",
};

pub fn a09_subject() -> Subject {
    use crate::agent_critique::{
        critique_preview, iteration_decision, CritiqueThresholds, PreviewMetrics,
    };
    let metrics = PreviewMetrics {
        mean_luminance: 0.52,
        contrast: 0.42,
        sharpness: 0.61,
        subject_coverage: 0.44,
        subject_center_offset: 0.08,
        clipped_highlight_fraction: 0.01,
        clipped_shadow_fraction: 0.02,
        subtitle_contrast: 0.81,
        frame_hash: 0xF0C5,
    };
    let report = critique_preview(&metrics, &CritiqueThresholds::default(), true);
    let decision = iteration_decision(std::slice::from_ref(&report), &[metrics.frame_hash], 3);
    let fields = [
        ("luminance", metrics.mean_luminance),
        ("contrast", metrics.contrast),
        ("sharpness", metrics.sharpness),
        ("coverage", metrics.subject_coverage),
        ("subtitle-contrast", metrics.subtitle_contrast),
    ];
    let items = fields
        .iter()
        .enumerate()
        .map(|(i, (name, value))| work_item(name, (*value * 100.0) as u64 + 1, 1, 512, i == 0))
        .collect();
    Subject {
        workstream: "A09".into(),
        artifact: "preview-critique".into(),
        verdict: format!(
            "accepted={} score_milli={} issues={} decision={decision:?}",
            report.accepted,
            (report.score * 1000.0) as u64,
            report.issues.len()
        ),
        items,
    }
}

// A10 Multi-agent coordination
pub const A10_PROFILE: Profile = Profile {
    workstream: "A10",
    title: "Multi-agent coordination",
    artifact: "coordination-state",
    unit: "agent",
    cli_verb: "coordinate-agents",
    web_fallback: "presence list, leases queued",
    web_degraded: &["live presence", "lease renewal"],
    dcc_target: "coordination-json",
    dcc_losses: &["activity detail dropped", "staleness ticks rounded"],
    telemetry_events: &["agent_joined", "lease_acquired", "duplicate_claim"],
    cache_namespace: "write-a/a10",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "presence only, no activity feed",
    quality_metric: "coordination-health",
    quality_final_threshold_milli: 800,
    cost_unit: "coordination-credit",
    approval_action: "force-release agent lease",
    plugin_hooks: &["on_presence", "on_lease"],
    asset_derivatives: &["presence-board", "lease-table"],
    privacy_fields: &["display_name", "task_title"],
    deprecated_subject: "unleased-task-claim",
    deprecation_hint: "acquire a work lease first",
    template_name: "multi-agent-preset",
    template_params: &["goal", "agents"],
    owner: "agentic-studio/a10-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze agent mutations and snapshot the coordination-state",
        "re-run the A10 validator on the last good fixture",
        "escalate with subject digest, verdict and failing agent id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "lease-expiry-tests",
    ],
    api_surface: &[
        "agent_coordination_presence",
        "agent_coordination_lease",
        "agent_coordination_feed",
    ],
    label_en: "Multi-agent coordination",
    label_bn: "বহু-এজেন্ট সমন্বয়",
};

pub fn a10_subject() -> Subject {
    use crate::agent_coordination::{duplicate_claims, AgentPresence, AgentState, LeaseTable};
    let presence = |id: &str, task: Option<&str>, tick: u64| AgentPresence {
        agent_id: id.into(),
        display_name: id.into(),
        state: AgentState::Working,
        current_task_id: task.map(|s| s.to_string()),
        last_seen_tick: tick,
    };
    let agents = vec![
        presence("agent-director", Some("scene-1-layout"), 100),
        presence("agent-rigger", Some("scene-1-animation"), 100),
        presence("agent-critic", Some("scene-1-review"), 98),
        presence("agent-scout", None, 100),
    ];
    let duplicates = duplicate_claims(&agents);
    let mut leases = LeaseTable::default();
    let lease = leases
        .acquire("scene-1-animation", "agent-rigger", 100, 50)
        .expect("A10 lease");
    let items = agents
        .iter()
        .map(|a| work_item(&a.agent_id, 2, 1, 512, a.agent_id == "agent-director"))
        .collect();
    Subject {
        workstream: "A10".into(),
        artifact: "coordination-state".into(),
        verdict: format!(
            "duplicates={} holder={:?} expires={}",
            duplicates.len(),
            leases.holder("scene-1-animation", 110),
            lease.expires_tick
        ),
        items,
    }
}

#[cfg(test)]
#[allow(unused_variables)]
mod tests {
    use super::*;

    /// A06 D13 memory budget — RM-2263 (written, not verified).
    #[test]
    fn a06_d13_rm2263() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "pinned constraint is never evicted"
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

    /// A06 D18 undo/recovery — RM-2268 (written, not verified).
    #[test]
    fn a06_d18_rm2268() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-constraint", subject.subject_digest() ^ 0xABCD);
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

    /// A06 D19 collaboration/diff — RM-2269 (written, not verified).
    #[test]
    fn a06_d19_rm2269() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let base = digest_map(&subject);
        let mut left = base.clone();
        left.insert(subject.items[0].id.clone(), 4242);
        let mut right = base.clone();
        right.insert("collaborator-constraint".to_string(), 777);
        let diff = semantic_diff(&base, &left);
        assert_eq!(diff.modified, vec![subject.items[0].id.clone()]);
        let merged = merge_states(&base, &left, &right);
        assert!(
            merged.conflicts.is_empty(),
            "disjoint edits merge: {:?}",
            merged.conflicts
        );
        assert_eq!(merged.merged.get("collaborator-constraint"), Some(&777));
        let mut clash = base.clone();
        clash.insert(subject.items[0].id.clone(), 9999);
        let conflicted = merge_states(&base, &left, &clash);
        assert_eq!(
            conflicted.conflicts,
            vec![subject.items[0].id.clone()],
            "same-constraint edits conflict instead of last-writer-wins"
        );
    }

    /// A06 D20 versioning/migration — RM-2270 (written, not verified).
    #[test]
    fn a06_d20_rm2270() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D29 CLI surface — RM-2279 (written, not verified).
    #[test]
    fn a06_d29_rm2279() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D30 web runtime surface — RM-2280 (written, not verified).
    #[test]
    fn a06_d30_rm2280() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "offline constraint work queues, never drops"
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

    /// A06 D32 distributed worker surface — RM-2282 (written, not verified).
    #[test]
    fn a06_d32_rm2282() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every constraint is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no constraint is duplicated across workers"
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

    /// A06 D33 cache/streaming — RM-2283 (written, not verified).
    #[test]
    fn a06_d33_rm2283() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "streaming windows cover every constraint"
        );
    }

    /// A06 D34 low-resource fallback — RM-2284 (written, not verified).
    #[test]
    fn a06_d34_rm2284() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D35 quality tiers — RM-2285 (written, not verified).
    #[test]
    fn a06_d35_rm2285() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "below-threshold constraint work never promotes to final"
        );
    }

    /// A06 D36 opt-in telemetry — RM-2286 (written, not verified).
    #[test]
    fn a06_d36_rm2286() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D37 cost controls — RM-2287 (written, not verified).
    #[test]
    fn a06_d37_rm2287() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "constraint work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "grounding-credit");
    }

    /// A06 D38 approval gates — RM-2288 (written, not verified).
    #[test]
    fn a06_d38_rm2288() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "expensive constraint work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A06 D40 concurrency — RM-2290 (written, not verified).
    #[test]
    fn a06_d40_rm2290() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "stale constraint writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A06 D41 plugin boundary — RM-2291 (written, not verified).
    #[test]
    fn a06_d41_rm2291() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D42 interoperability/DCC — RM-2292 (written, not verified).
    #[test]
    fn a06_d42_rm2292() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "every constraint id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A06 D44 data privacy — RM-2294 (written, not verified).
    #[test]
    fn a06_d44_rm2294() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let mut records = vec![
            PrivacyRecord {
                record_id: "live".to_string(),
                age_days: 1,
                fields: [
                    (profile.privacy_fields[0].to_string(), "secret".to_string()),
                    ("verdict".to_string(), subject.verdict.clone()),
                ]
                .into_iter()
                .collect(),
            },
            PrivacyRecord {
                record_id: "expired".to_string(),
                age_days: 999,
                fields: [(
                    profile.privacy_fields[0].to_string(),
                    "old secret".to_string(),
                )]
                .into_iter()
                .collect(),
            },
        ];
        let outcome = privacy_sweep(profile, &mut records, 30);
        assert_eq!(outcome.retained_ids, vec!["live".to_string()]);
        assert_eq!(
            outcome.deleted_ids,
            vec!["expired".to_string()],
            "retention expiry deletes"
        );
        assert!(records[1].fields.is_empty());
        assert_eq!(
            records[0]
                .fields
                .get(profile.privacy_fields[0])
                .map(|s| s.as_str()),
            Some("[redacted]"),
            "profile-named fields are redacted"
        );
        assert!(outcome.redacted_fields >= 1);
    }

    /// A06 D45 API compatibility — RM-2295 (written, not verified).
    #[test]
    fn a06_d45_rm2295() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "breaking change names the removed constraint surface"
        );
    }

    /// A06 D46 deprecation — RM-2296 (written, not verified).
    #[test]
    fn a06_d46_rm2296() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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

    /// A06 D47 release gate — RM-2297 (written, not verified).
    #[test]
    fn a06_d47_rm2297() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous reference-constraints snapshot"),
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

    /// A06 D50 ownership/runbook — RM-2300 (written, not verified).
    #[test]
    fn a06_d50_rm2300() {
        let subject = a06_subject();
        let profile = &A06_PROFILE;
        assert_eq!(
            subject.items[0].id, "SubjectCoverage",
            "A06 fixture first item"
        );
        assert!(
            subject.verdict.contains("score_milli="),
            "A06 verdict: {}",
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
            "critical constraint incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A07 D13 memory budget — RM-2313 (written, not verified).
    #[test]
    fn a07_d13_rm2313() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "pinned scene-node is never evicted"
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

    /// A07 D18 undo/recovery — RM-2318 (written, not verified).
    #[test]
    fn a07_d18_rm2318() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-scene-node", subject.subject_digest() ^ 0xABCD);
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

    /// A07 D20 versioning/migration — RM-2320 (written, not verified).
    #[test]
    fn a07_d20_rm2320() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D28 template/preset — RM-2328 (written, not verified).
    #[test]
    fn a07_d28_rm2328() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D29 CLI surface — RM-2329 (written, not verified).
    #[test]
    fn a07_d29_rm2329() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D30 web runtime surface — RM-2330 (written, not verified).
    #[test]
    fn a07_d30_rm2330() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "offline scene-node work queues, never drops"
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

    /// A07 D32 distributed worker surface — RM-2332 (written, not verified).
    #[test]
    fn a07_d32_rm2332() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every scene-node is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no scene-node is duplicated across workers"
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

    /// A07 D33 cache/streaming — RM-2333 (written, not verified).
    #[test]
    fn a07_d33_rm2333() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "streaming windows cover every scene-node"
        );
    }

    /// A07 D34 low-resource fallback — RM-2334 (written, not verified).
    #[test]
    fn a07_d34_rm2334() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D35 quality tiers — RM-2335 (written, not verified).
    #[test]
    fn a07_d35_rm2335() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "below-threshold scene-node work never promotes to final"
        );
    }

    /// A07 D36 opt-in telemetry — RM-2336 (written, not verified).
    #[test]
    fn a07_d36_rm2336() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D37 cost controls — RM-2337 (written, not verified).
    #[test]
    fn a07_d37_rm2337() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "scene-node work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "inspection-credit");
    }

    /// A07 D38 approval gates — RM-2338 (written, not verified).
    #[test]
    fn a07_d38_rm2338() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "expensive scene-node work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A07 D40 concurrency — RM-2340 (written, not verified).
    #[test]
    fn a07_d40_rm2340() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "stale scene-node writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A07 D41 plugin boundary — RM-2341 (written, not verified).
    #[test]
    fn a07_d41_rm2341() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D42 interoperability/DCC — RM-2342 (written, not verified).
    #[test]
    fn a07_d42_rm2342() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "every scene-node id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A07 D44 data privacy — RM-2344 (written, not verified).
    #[test]
    fn a07_d44_rm2344() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
            subject.verdict
        );
        let mut records = vec![
            PrivacyRecord {
                record_id: "live".to_string(),
                age_days: 1,
                fields: [
                    (profile.privacy_fields[0].to_string(), "secret".to_string()),
                    ("verdict".to_string(), subject.verdict.clone()),
                ]
                .into_iter()
                .collect(),
            },
            PrivacyRecord {
                record_id: "expired".to_string(),
                age_days: 999,
                fields: [(
                    profile.privacy_fields[0].to_string(),
                    "old secret".to_string(),
                )]
                .into_iter()
                .collect(),
            },
        ];
        let outcome = privacy_sweep(profile, &mut records, 30);
        assert_eq!(outcome.retained_ids, vec!["live".to_string()]);
        assert_eq!(
            outcome.deleted_ids,
            vec!["expired".to_string()],
            "retention expiry deletes"
        );
        assert!(records[1].fields.is_empty());
        assert_eq!(
            records[0]
                .fields
                .get(profile.privacy_fields[0])
                .map(|s| s.as_str()),
            Some("[redacted]"),
            "profile-named fields are redacted"
        );
        assert!(outcome.redacted_fields >= 1);
    }

    /// A07 D45 API compatibility — RM-2345 (written, not verified).
    #[test]
    fn a07_d45_rm2345() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "breaking change names the removed scene-node surface"
        );
    }

    /// A07 D46 deprecation — RM-2346 (written, not verified).
    #[test]
    fn a07_d46_rm2346() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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

    /// A07 D47 release gate — RM-2347 (written, not verified).
    #[test]
    fn a07_d47_rm2347() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous scene-summary snapshot"),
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

    /// A07 D50 ownership/runbook — RM-2350 (written, not verified).
    #[test]
    fn a07_d50_rm2350() {
        let subject = a07_subject();
        let profile = &A07_PROFILE;
        assert_eq!(subject.items[0].id, "root", "A07 fixture first item");
        assert!(
            subject.verdict.contains("nodes="),
            "A07 verdict: {}",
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
            "critical scene-node incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A08 D18 undo/recovery — RM-2368 (written, not verified).
    #[test]
    fn a08_d18_rm2368() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-bone", subject.subject_digest() ^ 0xABCD);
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

    /// A08 D20 versioning/migration — RM-2370 (written, not verified).
    #[test]
    fn a08_d20_rm2370() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D28 template/preset — RM-2378 (written, not verified).
    #[test]
    fn a08_d28_rm2378() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D29 CLI surface — RM-2379 (written, not verified).
    #[test]
    fn a08_d29_rm2379() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D30 web runtime surface — RM-2380 (written, not verified).
    #[test]
    fn a08_d30_rm2380() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "offline bone work queues, never drops"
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

    /// A08 D32 distributed worker surface — RM-2382 (written, not verified).
    #[test]
    fn a08_d32_rm2382() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every bone is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no bone is duplicated across workers"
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

    /// A08 D33 cache/streaming — RM-2383 (written, not verified).
    #[test]
    fn a08_d33_rm2383() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "streaming windows cover every bone"
        );
    }

    /// A08 D34 low-resource fallback — RM-2384 (written, not verified).
    #[test]
    fn a08_d34_rm2384() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D35 quality tiers — RM-2385 (written, not verified).
    #[test]
    fn a08_d35_rm2385() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "below-threshold bone work never promotes to final"
        );
    }

    /// A08 D36 opt-in telemetry — RM-2386 (written, not verified).
    #[test]
    fn a08_d36_rm2386() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D37 cost controls — RM-2387 (written, not verified).
    #[test]
    fn a08_d37_rm2387() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "bone work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "rig-credit");
    }

    /// A08 D38 approval gates — RM-2388 (written, not verified).
    #[test]
    fn a08_d38_rm2388() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "expensive bone work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A08 D40 concurrency — RM-2390 (written, not verified).
    #[test]
    fn a08_d40_rm2390() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "stale bone writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A08 D41 plugin boundary — RM-2391 (written, not verified).
    #[test]
    fn a08_d41_rm2391() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D43 asset pipeline — RM-2393 (written, not verified).
    #[test]
    fn a08_d43_rm2393() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "moved bone assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A08 D44 data privacy — RM-2394 (written, not verified).
    #[test]
    fn a08_d44_rm2394() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
            subject.verdict
        );
        let mut records = vec![
            PrivacyRecord {
                record_id: "live".to_string(),
                age_days: 1,
                fields: [
                    (profile.privacy_fields[0].to_string(), "secret".to_string()),
                    ("verdict".to_string(), subject.verdict.clone()),
                ]
                .into_iter()
                .collect(),
            },
            PrivacyRecord {
                record_id: "expired".to_string(),
                age_days: 999,
                fields: [(
                    profile.privacy_fields[0].to_string(),
                    "old secret".to_string(),
                )]
                .into_iter()
                .collect(),
            },
        ];
        let outcome = privacy_sweep(profile, &mut records, 30);
        assert_eq!(outcome.retained_ids, vec!["live".to_string()]);
        assert_eq!(
            outcome.deleted_ids,
            vec!["expired".to_string()],
            "retention expiry deletes"
        );
        assert!(records[1].fields.is_empty());
        assert_eq!(
            records[0]
                .fields
                .get(profile.privacy_fields[0])
                .map(|s| s.as_str()),
            Some("[redacted]"),
            "profile-named fields are redacted"
        );
        assert!(outcome.redacted_fields >= 1);
    }

    /// A08 D45 API compatibility — RM-2395 (written, not verified).
    #[test]
    fn a08_d45_rm2395() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "breaking change names the removed bone surface"
        );
    }

    /// A08 D46 deprecation — RM-2396 (written, not verified).
    #[test]
    fn a08_d46_rm2396() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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

    /// A08 D47 release gate — RM-2397 (written, not verified).
    #[test]
    fn a08_d47_rm2397() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous rig-report snapshot"),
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

    /// A08 D50 ownership/runbook — RM-2400 (written, not verified).
    #[test]
    fn a08_d50_rm2400() {
        let subject = a08_subject();
        let profile = &A08_PROFILE;
        assert_eq!(subject.items[0].id, "hips", "A08 fixture first item");
        assert!(
            subject.verdict.contains("issues="),
            "A08 verdict: {}",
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
            "critical bone incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A09 D13 memory budget — RM-2413 (written, not verified).
    #[test]
    fn a09_d13_rm2413() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "pinned metric is never evicted"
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

    /// A09 D15 audit/provenance — RM-2415 (written, not verified).
    #[test]
    fn a09_d15_rm2415() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
            subject.verdict
        );
        let chain = audit_chain(&subject, "agent-director");
        assert_eq!(chain.entries.len(), subject.items.len());
        assert!(audit_verify(&subject, "agent-director", &chain));
        let mut tampered = subject.clone();
        tampered.items[0].digest ^= 1;
        assert!(
            !audit_verify(&tampered, "agent-director", &chain),
            "tampered metric breaks the chain"
        );
        assert!(
            !audit_verify(&subject, "agent-other", &chain),
            "actor is bound into the chain"
        );
    }

    /// A09 D18 undo/recovery — RM-2418 (written, not verified).
    #[test]
    fn a09_d18_rm2418() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
            subject.verdict
        );
        let mut journal = UndoJournal::new("before", subject.subject_digest());
        journal.apply("edit-metric", subject.subject_digest() ^ 0xABCD);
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

    /// A09 D20 versioning/migration — RM-2420 (written, not verified).
    #[test]
    fn a09_d20_rm2420() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D29 CLI surface — RM-2429 (written, not verified).
    #[test]
    fn a09_d29_rm2429() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D30 web runtime surface — RM-2430 (written, not verified).
    #[test]
    fn a09_d30_rm2430() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "offline metric work queues, never drops"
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

    /// A09 D32 distributed worker surface — RM-2432 (written, not verified).
    #[test]
    fn a09_d32_rm2432() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every metric is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no metric is duplicated across workers"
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

    /// A09 D33 cache/streaming — RM-2433 (written, not verified).
    #[test]
    fn a09_d33_rm2433() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "streaming windows cover every metric"
        );
    }

    /// A09 D34 low-resource fallback — RM-2434 (written, not verified).
    #[test]
    fn a09_d34_rm2434() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D36 opt-in telemetry — RM-2436 (written, not verified).
    #[test]
    fn a09_d36_rm2436() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D40 concurrency — RM-2440 (written, not verified).
    #[test]
    fn a09_d40_rm2440() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "stale metric writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A09 D41 plugin boundary — RM-2441 (written, not verified).
    #[test]
    fn a09_d41_rm2441() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D42 interoperability/DCC — RM-2442 (written, not verified).
    #[test]
    fn a09_d42_rm2442() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "every metric id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A09 D45 API compatibility — RM-2445 (written, not verified).
    #[test]
    fn a09_d45_rm2445() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "breaking change names the removed metric surface"
        );
    }

    /// A09 D46 deprecation — RM-2446 (written, not verified).
    #[test]
    fn a09_d46_rm2446() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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

    /// A09 D47 release gate — RM-2447 (written, not verified).
    #[test]
    fn a09_d47_rm2447() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous preview-critique snapshot"),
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

    /// A09 D50 ownership/runbook — RM-2450 (written, not verified).
    #[test]
    fn a09_d50_rm2450() {
        let subject = a09_subject();
        let profile = &A09_PROFILE;
        assert_eq!(subject.items[0].id, "luminance", "A09 fixture first item");
        assert!(
            subject.verdict.contains("accepted="),
            "A09 verdict: {}",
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
            "critical metric incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A10 D20 versioning/migration — RM-2470 (written, not verified).
    #[test]
    fn a10_d20_rm2470() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D28 template/preset — RM-2478 (written, not verified).
    #[test]
    fn a10_d28_rm2478() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D29 CLI surface — RM-2479 (written, not verified).
    #[test]
    fn a10_d29_rm2479() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D30 web runtime surface — RM-2480 (written, not verified).
    #[test]
    fn a10_d30_rm2480() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "offline agent work queues, never drops"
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

    /// A10 D32 distributed worker surface — RM-2482 (written, not verified).
    #[test]
    fn a10_d32_rm2482() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every agent is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no agent is duplicated across workers"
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

    /// A10 D35 quality tiers — RM-2485 (written, not verified).
    #[test]
    fn a10_d35_rm2485() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "below-threshold agent work never promotes to final"
        );
    }

    /// A10 D36 opt-in telemetry — RM-2486 (written, not verified).
    #[test]
    fn a10_d36_rm2486() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D38 approval gates — RM-2488 (written, not verified).
    #[test]
    fn a10_d38_rm2488() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "expensive agent work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A10 D41 plugin boundary — RM-2491 (written, not verified).
    #[test]
    fn a10_d41_rm2491() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D42 interoperability/DCC — RM-2492 (written, not verified).
    #[test]
    fn a10_d42_rm2492() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "every agent id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A10 D43 asset pipeline — RM-2493 (written, not verified).
    #[test]
    fn a10_d43_rm2493() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "moved agent assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A10 D45 API compatibility — RM-2495 (written, not verified).
    #[test]
    fn a10_d45_rm2495() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "breaking change names the removed agent surface"
        );
    }

    /// A10 D46 deprecation — RM-2496 (written, not verified).
    #[test]
    fn a10_d46_rm2496() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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

    /// A10 D47 release gate — RM-2497 (written, not verified).
    #[test]
    fn a10_d47_rm2497() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous coordination-state snapshot"),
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

    /// A10 D50 ownership/runbook — RM-2500 (written, not verified).
    #[test]
    fn a10_d50_rm2500() {
        let subject = a10_subject();
        let profile = &A10_PROFILE;
        assert_eq!(
            subject.items[0].id, "agent-director",
            "A10 fixture first item"
        );
        assert!(
            subject.verdict.contains("duplicates="),
            "A10 verdict: {}",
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
            "critical agent incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }
}
