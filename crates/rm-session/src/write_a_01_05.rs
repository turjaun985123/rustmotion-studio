//! WRITE-ONLY phase, domain A: A01-A05 implementation +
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

// A01 Agent skill routing and discovery
pub const A01_PROFILE: Profile = Profile {
    workstream: "A01",
    title: "Agent skill routing and discovery",
    artifact: "skill-route-decision",
    unit: "skill",
    cli_verb: "route-skill",
    web_fallback: "server-side routing with cached catalog",
    web_degraded: &["live catalog search", "capability grant prompts"],
    dcc_target: "skill-catalog-json",
    dcc_losses: &["keyword weights flattened", "risk class mapped to string"],
    telemetry_events: &["route_selected", "route_blocked", "catalog_loaded"],
    cache_namespace: "write-a/a01",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "catalog truncated to pinned skills",
    quality_metric: "route-score",
    quality_final_threshold_milli: 800,
    cost_unit: "routing-credit",
    approval_action: "publish skill assignment",
    plugin_hooks: &["on_route", "on_catalog_load"],
    asset_derivatives: &["catalog-index", "route-explanation"],
    privacy_fields: &["query_text", "user_id"],
    deprecated_subject: "legacy-skill-alias",
    deprecation_hint: "use canonical skill id from catalog",
    template_name: "skill-route-preset",
    template_params: &["goal", "capability"],
    owner: "agentic-studio/a01-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze skill mutations and snapshot the skill-route-decision",
        "re-run the A01 validator on the last good fixture",
        "escalate with subject digest, verdict and failing skill id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "catalog-validation",
    ],
    api_surface: &[
        "agent_skill_apply",
        "agent_skill_list",
        "agent_skill_explain",
    ],
    label_en: "Route skill",
    label_bn: "দক্ষতা নির্বাচন",
};

pub fn a01_subject() -> Subject {
    use crate::agent_routing::{builtin_catalog, route, validate_catalog, SkillCapability};
    let catalog = builtin_catalog();
    validate_catalog(&catalog).expect("A01 catalog validates");
    let decision = route(
        "rig bone animation keyframe pose for the fox",
        &catalog,
        SkillCapability::Write,
    )
    .expect("A01 route succeeds");
    let selected = decision
        .selected()
        .map(|c| c.skill_id.clone())
        .unwrap_or_default();
    let items = catalog
        .iter()
        .map(|s| {
            let cost = match s.required_capability {
                SkillCapability::None => 0,
                SkillCapability::Read => 1,
                SkillCapability::Write => 2,
                SkillCapability::Export => 3,
            };
            work_item(
                &s.id,
                s.keywords.len() as u64,
                cost,
                (s.title.len() * 64) as u64,
                s.id == selected,
            )
        })
        .collect();
    Subject {
        workstream: "A01".into(),
        artifact: "skill-route-decision".into(),
        verdict: format!(
            "selected={selected} candidates={}",
            decision.candidates.len()
        ),
        items,
    }
}

// A02 Natural-language production intent
pub const A02_PROFILE: Profile = Profile {
    workstream: "A02",
    title: "Natural-language production intent",
    artifact: "production-intent",
    unit: "constraint",
    cli_verb: "parse-intent",
    web_fallback: "queued intent parse on reconnect",
    web_degraded: &["streaming parse", "assumption prompts"],
    dcc_target: "intent-json",
    dcc_losses: &["negated constraints become notes", "open questions dropped"],
    telemetry_events: &["intent_parsed", "intent_ambiguous", "intent_rejected"],
    cache_namespace: "write-a/a02",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "duration/aspect only, constraints summarised",
    quality_metric: "intent-completeness",
    quality_final_threshold_milli: 750,
    cost_unit: "parse-credit",
    approval_action: "lock production intent",
    plugin_hooks: &["on_intent", "on_constraint"],
    asset_derivatives: &["intent-summary", "constraint-list"],
    privacy_fields: &["raw_text", "goal"],
    deprecated_subject: "freeform-brief-v1",
    deprecation_hint: "send structured intent fields",
    template_name: "intent-brief-preset",
    template_params: &["deliverable", "duration_seconds"],
    owner: "agentic-studio/a02-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze constraint mutations and snapshot the production-intent",
        "re-run the A02 validator on the last good fixture",
        "escalate with subject digest, verdict and failing constraint id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "intent-golden-set",
    ],
    api_surface: &[
        "agent_intent_inspect",
        "agent_intent_lock",
        "agent_intent_explain",
    ],
    label_en: "Production intent",
    label_bn: "প্রযোজনা উদ্দেশ্য",
};

pub fn a02_subject() -> Subject {
    use crate::agent_intent::parse_intent;
    let intent = parse_intent(
        "Make a 60s vertical short about a fox. Must keep subtitles simple. Never add audio.",
    )
    .expect("A02 intent parses");
    let mut items = vec![
        work_item("deliverable", 3, 1, 512, true),
        work_item(
            "duration",
            intent.duration_seconds.unwrap_or(0) as u64,
            1,
            256,
            false,
        ),
        work_item("aspect", 2, 1, 256, false),
        work_item("language", 2, 1, 256, false),
    ];
    for (i, c) in intent.constraints.iter().enumerate() {
        items.push(work_item(
            &format!("constraint-{i}"),
            c.text.len() as u64,
            1,
            384,
            c.negated,
        ));
    }
    Subject {
        workstream: "A02".into(),
        artifact: "production-intent".into(),
        verdict: format!(
            "{:?} duration={} constraints={} actionable={}",
            intent.deliverable,
            intent.duration_seconds.unwrap_or(0),
            intent.constraints.len(),
            intent.is_actionable()
        ),
        items,
    }
}

// A03 Agent planning and decomposition
pub const A03_PROFILE: Profile = Profile {
    workstream: "A03",
    title: "Agent planning and decomposition",
    artifact: "task-plan",
    unit: "task",
    cli_verb: "plan-film",
    web_fallback: "read-only plan viewer",
    web_degraded: &["parallel-wave editing", "critical-path overlay"],
    dcc_target: "plan-csv",
    dcc_losses: &["skill assignment becomes note", "priority flattened"],
    telemetry_events: &["plan_created", "plan_validated", "plan_replanned"],
    cache_namespace: "write-a/a03",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "critical path only, side tasks deferred",
    quality_metric: "plan-coverage",
    quality_final_threshold_milli: 850,
    cost_unit: "planning-credit",
    approval_action: "approve production plan",
    plugin_hooks: &["on_plan", "on_task"],
    asset_derivatives: &["plan-graph", "wave-schedule"],
    privacy_fields: &["goal", "task_title"],
    deprecated_subject: "flat-task-list",
    deprecation_hint: "use dependency DAG plan",
    template_name: "film-plan-template",
    template_params: &["goal", "scenes"],
    owner: "agentic-studio/a03-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze task mutations and snapshot the task-plan",
        "re-run the A03 validator on the last good fixture",
        "escalate with subject digest, verdict and failing task id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "plan-cycle-tests",
    ],
    api_surface: &[
        "agent_plan_create",
        "agent_plan_validate",
        "agent_plan_schedule",
    ],
    label_en: "Task plan",
    label_bn: "কাজের পরিকল্পনা",
};

pub fn a03_subject() -> Subject {
    use crate::agent_planning::decompose_film;
    let plan = decompose_film("fox short", &["burrow", "market"], true);
    plan.validate().expect("A03 plan validates");
    let order = plan.execution_order().expect("A03 order");
    let waves = plan.parallel_waves().expect("A03 waves");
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
        workstream: "A03".into(),
        artifact: "task-plan".into(),
        verdict: format!(
            "tasks={} ordered={} waves={} cost={}",
            plan.tasks.len(),
            order.len(),
            waves.len(),
            plan.total_cost_units()
        ),
        items,
    }
}

// A04 Typed command synthesis
pub const A04_PROFILE: Profile = Profile {
    workstream: "A04",
    title: "Typed command synthesis",
    artifact: "tool-call-batch",
    unit: "tool",
    cli_verb: "synthesise-command",
    web_fallback: "dry-run command preview only",
    web_degraded: &["batch apply", "path picker"],
    dcc_target: "tool-schema-json",
    dcc_losses: &["capability scope becomes note", "arg types widened to any"],
    telemetry_events: &["command_synthesised", "command_rejected", "batch_validated"],
    cache_namespace: "write-a/a04",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "single command, no batching",
    quality_metric: "dispatchable-rate",
    quality_final_threshold_milli: 900,
    cost_unit: "command-credit",
    approval_action: "apply mutating command batch",
    plugin_hooks: &["on_command", "on_batch"],
    asset_derivatives: &["command-plan", "arg-schema"],
    privacy_fields: &["arguments", "path"],
    deprecated_subject: "untyped-tool-call",
    deprecation_hint: "use typed ToolSpec arguments",
    template_name: "command-batch-preset",
    template_params: &["tool", "target"],
    owner: "agentic-studio/a04-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze tool mutations and snapshot the tool-call-batch",
        "re-run the A04 validator on the last good fixture",
        "escalate with subject digest, verdict and failing tool id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "tool-schema-fuzz",
    ],
    api_surface: &[
        "agent_command_synthesise",
        "agent_command_validate",
        "agent_command_apply",
    ],
    label_en: "Tool commands",
    label_bn: "টুল কমান্ড",
};

pub fn a04_subject() -> Subject {
    use crate::agent_commands::{validate_tool_call, ArgSpec, ArgType, ToolCall, ToolSpec};
    let catalog = vec![
        ToolSpec {
            name: "scene_create".into(),
            capability: "write".into(),
            mutating: true,
            args: vec![ArgSpec::required("name", ArgType::String)],
        },
        ToolSpec {
            name: "rig_pose".into(),
            capability: "write".into(),
            mutating: true,
            args: vec![
                ArgSpec::required("bone", ArgType::String),
                ArgSpec::required("degrees", ArgType::Number),
            ],
        },
        ToolSpec {
            name: "scene_inspect".into(),
            capability: "read".into(),
            mutating: false,
            args: vec![ArgSpec::required("uid", ArgType::String)],
        },
        ToolSpec {
            name: "render_export".into(),
            capability: "export".into(),
            mutating: true,
            args: vec![ArgSpec::required("path", ArgType::String).path()],
        },
    ];
    let verdict = validate_tool_call(
        &ToolCall {
            tool: "scene_create".into(),
            arguments: serde_json::json!({"name": "fox"}),
        },
        &catalog,
        "write",
    );
    let items = catalog
        .iter()
        .map(|t| {
            work_item(
                &t.name,
                t.args.len() as u64,
                if t.mutating { 3 } else { 1 },
                768,
                t.name == "scene_create",
            )
        })
        .collect();
    Subject {
        workstream: "A04".into(),
        artifact: "tool-call-batch".into(),
        verdict: format!(
            "issues={} warnings={} dispatchable={}",
            verdict.issues.len(),
            verdict.warnings.len(),
            verdict.is_dispatchable()
        ),
        items,
    }
}

// A05 RMScript generation and repair
pub const A05_PROFILE: Profile = Profile {
    workstream: "A05",
    title: "RMScript generation and repair",
    artifact: "rmscript-repair",
    unit: "builtin",
    cli_verb: "repair-script",
    web_fallback: "lint-only in browser, repair queued",
    web_degraded: &["auto-repair loop", "diff preview"],
    dcc_target: "rmscript-text",
    dcc_losses: &["diagnostic hints dropped", "repair history flattened"],
    telemetry_events: &["script_linted", "script_repaired", "repair_escalated"],
    cache_namespace: "write-a/a05",
    cache_cap_bytes: 65536,
    memory_cap_bytes: 8192,
    low_resource_loss: "lint only, no repair attempts",
    quality_metric: "lint-clean-rate",
    quality_final_threshold_milli: 900,
    cost_unit: "repair-credit",
    approval_action: "apply repaired script",
    plugin_hooks: &["on_lint", "on_repair"],
    asset_derivatives: &["repaired-script", "diagnostic-report"],
    privacy_fields: &["source", "script_text"],
    deprecated_subject: "rmscript-v0-syntax",
    deprecation_hint: "migrate to RMScript v1 builtins",
    template_name: "rmscript-scene-template",
    template_params: &["scene_name", "duration"],
    owner: "agentic-studio/a05-owner",
    escalation: "agentic-studio/on-call",
    runbook_steps: &[
        "freeze builtin mutations and snapshot the rmscript-repair",
        "re-run the A05 validator on the last good fixture",
        "escalate with subject digest, verdict and failing builtin id",
    ],
    release_evidence: &[
        "unit-tests",
        "security-review",
        "docs",
        "migration-fixture",
        "repair-loop-tests",
    ],
    api_surface: &[
        "agent_script_generate",
        "agent_script_lint",
        "agent_script_repair",
    ],
    label_en: "RMScript repair",
    label_bn: "স্ক্রিপ্ট মেরামত",
};

pub fn a05_subject() -> Subject {
    use crate::agent_commands::{lint_rmscript, repair_decision, KNOWN_BUILTINS};
    let diagnostics = lint_rmscript("scene(fox)\nbogus_call(x)\nnode(head)\n");
    let decision = repair_decision(std::slice::from_ref(&diagnostics), 3);
    let mut items: Vec<WorkItem> = KNOWN_BUILTINS[..6]
        .iter()
        .enumerate()
        .map(|(i, name)| work_item(name, (i + 1) as u64, 1, 512, i == 0))
        .collect();
    for d in &diagnostics {
        items.push(work_item(
            &format!("diag-line-{}", d.line),
            2,
            2,
            384,
            false,
        ));
    }
    Subject {
        workstream: "A05".into(),
        artifact: "rmscript-repair".into(),
        verdict: format!("diagnostics={} decision={decision:?}", diagnostics.len()),
        items,
    }
}

#[cfg(test)]
#[allow(unused_variables)]
mod tests {
    use super::*;

    /// A01 D13 memory budget — RM-2013 (written, not verified).
    #[test]
    fn a01_d13_rm2013() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "pinned skill is never evicted"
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

    /// A01 D30 web runtime surface — RM-2030 (written, not verified).
    #[test]
    fn a01_d30_rm2030() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "offline skill work queues, never drops"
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

    /// A01 D32 distributed worker surface — RM-2032 (written, not verified).
    #[test]
    fn a01_d32_rm2032() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every skill is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no skill is duplicated across workers"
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

    /// A01 D33 cache/streaming — RM-2033 (written, not verified).
    #[test]
    fn a01_d33_rm2033() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "streaming windows cover every skill"
        );
    }

    /// A01 D35 quality tiers — RM-2035 (written, not verified).
    #[test]
    fn a01_d35_rm2035() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "below-threshold skill work never promotes to final"
        );
    }

    /// A01 D36 opt-in telemetry — RM-2036 (written, not verified).
    #[test]
    fn a01_d36_rm2036() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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

    /// A01 D37 cost controls — RM-2037 (written, not verified).
    #[test]
    fn a01_d37_rm2037() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "skill work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "routing-credit");
    }

    /// A01 D42 interoperability/DCC — RM-2042 (written, not verified).
    #[test]
    fn a01_d42_rm2042() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "every skill id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A01 D43 asset pipeline — RM-2043 (written, not verified).
    #[test]
    fn a01_d43_rm2043() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "moved skill assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A01 D44 data privacy — RM-2044 (written, not verified).
    #[test]
    fn a01_d44_rm2044() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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

    /// A01 D47 release gate — RM-2047 (written, not verified).
    #[test]
    fn a01_d47_rm2047() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous skill-route-decision snapshot"),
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

    /// A01 D50 ownership/runbook — RM-2050 (written, not verified).
    #[test]
    fn a01_d50_rm2050() {
        let subject = a01_subject();
        let profile = &A01_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene-director",
            "A01 fixture first item"
        );
        assert!(
            subject.verdict.contains("selected=rig-animator"),
            "A01 verdict: {}",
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
            "critical skill incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A02 D19 collaboration/diff — RM-2069 (written, not verified).
    #[test]
    fn a02_d19_rm2069() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D20 versioning/migration — RM-2070 (written, not verified).
    #[test]
    fn a02_d20_rm2070() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D28 template/preset — RM-2078 (written, not verified).
    #[test]
    fn a02_d28_rm2078() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D30 web runtime surface — RM-2080 (written, not verified).
    #[test]
    fn a02_d30_rm2080() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D32 distributed worker surface — RM-2082 (written, not verified).
    #[test]
    fn a02_d32_rm2082() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D33 cache/streaming — RM-2083 (written, not verified).
    #[test]
    fn a02_d33_rm2083() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D34 low-resource fallback — RM-2084 (written, not verified).
    #[test]
    fn a02_d34_rm2084() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D35 quality tiers — RM-2085 (written, not verified).
    #[test]
    fn a02_d35_rm2085() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D36 opt-in telemetry — RM-2086 (written, not verified).
    #[test]
    fn a02_d36_rm2086() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D37 cost controls — RM-2087 (written, not verified).
    #[test]
    fn a02_d37_rm2087() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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
        assert_eq!(profile.cost_unit, "parse-credit");
    }

    /// A02 D38 approval gates — RM-2088 (written, not verified).
    #[test]
    fn a02_d38_rm2088() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D40 concurrency — RM-2090 (written, not verified).
    #[test]
    fn a02_d40_rm2090() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D41 plugin boundary — RM-2091 (written, not verified).
    #[test]
    fn a02_d41_rm2091() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D42 interoperability/DCC — RM-2092 (written, not verified).
    #[test]
    fn a02_d42_rm2092() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D43 asset pipeline — RM-2093 (written, not verified).
    #[test]
    fn a02_d43_rm2093() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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
            "moved constraint assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A02 D46 deprecation — RM-2096 (written, not verified).
    #[test]
    fn a02_d46_rm2096() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A02 D47 release gate — RM-2097 (written, not verified).
    #[test]
    fn a02_d47_rm2097() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous production-intent snapshot"),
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

    /// A02 D50 ownership/runbook — RM-2100 (written, not verified).
    #[test]
    fn a02_d50_rm2100() {
        let subject = a02_subject();
        let profile = &A02_PROFILE;
        assert_eq!(subject.items[0].id, "deliverable", "A02 fixture first item");
        assert!(
            subject.verdict.contains("ShortVideo"),
            "A02 verdict: {}",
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

    /// A03 D19 collaboration/diff — RM-2119 (written, not verified).
    #[test]
    fn a03_d19_rm2119() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
            subject.verdict
        );
        let base = digest_map(&subject);
        let mut left = base.clone();
        left.insert(subject.items[0].id.clone(), 4242);
        let mut right = base.clone();
        right.insert("collaborator-task".to_string(), 777);
        let diff = semantic_diff(&base, &left);
        assert_eq!(diff.modified, vec![subject.items[0].id.clone()]);
        let merged = merge_states(&base, &left, &right);
        assert!(
            merged.conflicts.is_empty(),
            "disjoint edits merge: {:?}",
            merged.conflicts
        );
        assert_eq!(merged.merged.get("collaborator-task"), Some(&777));
        let mut clash = base.clone();
        clash.insert(subject.items[0].id.clone(), 9999);
        let conflicted = merge_states(&base, &left, &clash);
        assert_eq!(
            conflicted.conflicts,
            vec![subject.items[0].id.clone()],
            "same-task edits conflict instead of last-writer-wins"
        );
    }

    /// A03 D20 versioning/migration — RM-2120 (written, not verified).
    #[test]
    fn a03_d20_rm2120() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D30 web runtime surface — RM-2130 (written, not verified).
    #[test]
    fn a03_d30_rm2130() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D32 distributed worker surface — RM-2132 (written, not verified).
    #[test]
    fn a03_d32_rm2132() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D33 cache/streaming — RM-2133 (written, not verified).
    #[test]
    fn a03_d33_rm2133() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D35 quality tiers — RM-2135 (written, not verified).
    #[test]
    fn a03_d35_rm2135() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D36 opt-in telemetry — RM-2136 (written, not verified).
    #[test]
    fn a03_d36_rm2136() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D42 interoperability/DCC — RM-2142 (written, not verified).
    #[test]
    fn a03_d42_rm2142() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D43 asset pipeline — RM-2143 (written, not verified).
    #[test]
    fn a03_d43_rm2143() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D46 deprecation — RM-2146 (written, not verified).
    #[test]
    fn a03_d46_rm2146() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A03 D47 release gate — RM-2147 (written, not verified).
    #[test]
    fn a03_d47_rm2147() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous task-plan snapshot"),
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

    /// A03 D50 ownership/runbook — RM-2150 (written, not verified).
    #[test]
    fn a03_d50_rm2150() {
        let subject = a03_subject();
        let profile = &A03_PROFILE;
        assert_eq!(subject.items[0].id, "research", "A03 fixture first item");
        assert!(
            subject.verdict.contains("tasks="),
            "A03 verdict: {}",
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

    /// A04 D17 accessibility/localization — RM-2167 (written, not verified).
    #[test]
    fn a04_d17_rm2167() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
            subject.verdict
        );
        let verdict = label_pack_verdict(profile, (0, 0, 0), (255, 255, 255));
        assert!(
            verdict.complete,
            "en+bn labels present: {:?}",
            verdict.missing
        );
        assert!(verdict.contrast_passes_aa && verdict.contrast > 20.0);
        assert_eq!(profile.label_en, "Tool commands");
        assert!(!profile.label_bn.is_empty());
        assert_eq!(text_direction("bn"), TextDirection::Ltr);
        assert_eq!(
            text_direction("ur"),
            TextDirection::Rtl,
            "RTL locales flip layout"
        );
    }

    /// A04 D19 collaboration/diff — RM-2169 (written, not verified).
    #[test]
    fn a04_d19_rm2169() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
            subject.verdict
        );
        let base = digest_map(&subject);
        let mut left = base.clone();
        left.insert(subject.items[0].id.clone(), 4242);
        let mut right = base.clone();
        right.insert("collaborator-tool".to_string(), 777);
        let diff = semantic_diff(&base, &left);
        assert_eq!(diff.modified, vec![subject.items[0].id.clone()]);
        let merged = merge_states(&base, &left, &right);
        assert!(
            merged.conflicts.is_empty(),
            "disjoint edits merge: {:?}",
            merged.conflicts
        );
        assert_eq!(merged.merged.get("collaborator-tool"), Some(&777));
        let mut clash = base.clone();
        clash.insert(subject.items[0].id.clone(), 9999);
        let conflicted = merge_states(&base, &left, &clash);
        assert_eq!(
            conflicted.conflicts,
            vec![subject.items[0].id.clone()],
            "same-tool edits conflict instead of last-writer-wins"
        );
    }

    /// A04 D20 versioning/migration — RM-2170 (written, not verified).
    #[test]
    fn a04_d20_rm2170() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D28 template/preset — RM-2178 (written, not verified).
    #[test]
    fn a04_d28_rm2178() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D29 CLI surface — RM-2179 (written, not verified).
    #[test]
    fn a04_d29_rm2179() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D30 web runtime surface — RM-2180 (written, not verified).
    #[test]
    fn a04_d30_rm2180() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "offline tool work queues, never drops"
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

    /// A04 D32 distributed worker surface — RM-2182 (written, not verified).
    #[test]
    fn a04_d32_rm2182() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every tool is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no tool is duplicated across workers"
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

    /// A04 D33 cache/streaming — RM-2183 (written, not verified).
    #[test]
    fn a04_d33_rm2183() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "streaming windows cover every tool"
        );
    }

    /// A04 D34 low-resource fallback — RM-2184 (written, not verified).
    #[test]
    fn a04_d34_rm2184() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D35 quality tiers — RM-2185 (written, not verified).
    #[test]
    fn a04_d35_rm2185() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "below-threshold tool work never promotes to final"
        );
    }

    /// A04 D36 opt-in telemetry — RM-2186 (written, not verified).
    #[test]
    fn a04_d36_rm2186() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D37 cost controls — RM-2187 (written, not verified).
    #[test]
    fn a04_d37_rm2187() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "tool work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "command-credit");
    }

    /// A04 D38 approval gates — RM-2188 (written, not verified).
    #[test]
    fn a04_d38_rm2188() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "expensive tool work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A04 D40 concurrency — RM-2190 (written, not verified).
    #[test]
    fn a04_d40_rm2190() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "stale tool writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A04 D42 interoperability/DCC — RM-2192 (written, not verified).
    #[test]
    fn a04_d42_rm2192() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "every tool id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A04 D45 API compatibility — RM-2195 (written, not verified).
    #[test]
    fn a04_d45_rm2195() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "breaking change names the removed tool surface"
        );
    }

    /// A04 D46 deprecation — RM-2196 (written, not verified).
    #[test]
    fn a04_d46_rm2196() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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

    /// A04 D47 release gate — RM-2197 (written, not verified).
    #[test]
    fn a04_d47_rm2197() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous tool-call-batch snapshot"),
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

    /// A04 D50 ownership/runbook — RM-2200 (written, not verified).
    #[test]
    fn a04_d50_rm2200() {
        let subject = a04_subject();
        let profile = &A04_PROFILE;
        assert_eq!(
            subject.items[0].id, "scene_create",
            "A04 fixture first item"
        );
        assert!(
            subject.verdict.contains("issues="),
            "A04 verdict: {}",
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
            "critical tool incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }

    /// A05 D13 memory budget — RM-2213 (written, not verified).
    #[test]
    fn a05_d13_rm2213() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "pinned builtin is never evicted"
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

    /// A05 D20 versioning/migration — RM-2220 (written, not verified).
    #[test]
    fn a05_d20_rm2220() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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

    /// A05 D30 web runtime surface — RM-2230 (written, not verified).
    #[test]
    fn a05_d30_rm2230() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "offline builtin work queues, never drops"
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

    /// A05 D32 distributed worker surface — RM-2232 (written, not verified).
    #[test]
    fn a05_d32_rm2232() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
            subject.verdict
        );
        let chunks = chunk_subject(&subject, 3);
        assert_eq!(
            chunks.iter().map(|c| c.item_ids.len()).sum::<usize>(),
            subject.items.len(),
            "every builtin is chunked exactly once"
        );
        let mut all: Vec<&String> = chunks.iter().flat_map(|c| c.item_ids.iter()).collect();
        all.sort();
        all.dedup();
        assert_eq!(
            all.len(),
            subject.items.len(),
            "no builtin is duplicated across workers"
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

    /// A05 D33 cache/streaming — RM-2233 (written, not verified).
    #[test]
    fn a05_d33_rm2233() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "streaming windows cover every builtin"
        );
    }

    /// A05 D34 low-resource fallback — RM-2234 (written, not verified).
    #[test]
    fn a05_d34_rm2234() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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

    /// A05 D35 quality tiers — RM-2235 (written, not verified).
    #[test]
    fn a05_d35_rm2235() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "below-threshold builtin work never promotes to final"
        );
    }

    /// A05 D36 opt-in telemetry — RM-2236 (written, not verified).
    #[test]
    fn a05_d36_rm2236() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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

    /// A05 D37 cost controls — RM-2237 (written, not verified).
    #[test]
    fn a05_d37_rm2237() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
            subject.verdict
        );
        let total = subject.total_cost();
        assert!(total > 0, "builtin work carries a cost estimate");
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
        assert_eq!(profile.cost_unit, "repair-credit");
    }

    /// A05 D38 approval gates — RM-2238 (written, not verified).
    #[test]
    fn a05_d38_rm2238() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "expensive builtin work gates"
        );
        assert_eq!(
            approval_gate(profile, GateRisk::Reversible, 10, 100),
            GateDecision::Allow
        );
    }

    /// A05 D40 concurrency — RM-2240 (written, not verified).
    #[test]
    fn a05_d40_rm2240() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "stale builtin writers are rejected"
        );
        assert!(writer_order(100, "agent-a") < writer_order(100, "agent-b"));
        assert!(writer_order(99, "agent-z") < writer_order(100, "agent-a"));
    }

    /// A05 D42 interoperability/DCC — RM-2242 (written, not verified).
    #[test]
    fn a05_d42_rm2242() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "every builtin id survives exchange"
        );
        assert_eq!(ids[0], subject.items[0].id);
        let mut wrong = envelope.clone();
        wrong.target = "other-dcc".to_string();
        assert!(dcc_import_check(profile, &wrong, true).is_err());
    }

    /// A05 D43 asset pipeline — RM-2243 (written, not verified).
    #[test]
    fn a05_d43_rm2243() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "moved builtin assets relink by content hash"
        );
        assert_eq!(plan.missing, vec![records[2].asset_id.clone()]);
        assert_eq!(
            plan.license_blocked,
            vec![records[2].asset_id.clone()],
            "licence metadata is mandatory"
        );
        assert_eq!(plan.derivatives.len(), profile.asset_derivatives.len());
    }

    /// A05 D46 deprecation — RM-2246 (written, not verified).
    #[test]
    fn a05_d46_rm2246() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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

    /// A05 D47 release gate — RM-2247 (written, not verified).
    #[test]
    fn a05_d47_rm2247() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
            subject.verdict
        );
        let evidence = full_release_evidence(profile);
        let gate = release_gate(
            profile,
            &evidence,
            Some("restore previous rmscript-repair snapshot"),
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

    /// A05 D50 ownership/runbook — RM-2250 (written, not verified).
    #[test]
    fn a05_d50_rm2250() {
        let subject = a05_subject();
        let profile = &A05_PROFILE;
        assert_eq!(subject.items[0].id, "scene", "A05 fixture first item");
        assert!(
            subject.verdict.contains("diagnostics="),
            "A05 verdict: {}",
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
            "critical builtin incidents page escalation"
        );
        assert!(escalation_decision(profile, IncidentSeverity::Minor, 0).contains(profile.owner));
        assert!(
            escalation_decision(profile, IncidentSeverity::Major, 61).contains(profile.escalation)
        );
    }
}
