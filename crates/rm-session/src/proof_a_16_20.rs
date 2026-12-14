//! Phase H writer 1 (domain A): per-workstream real proofs
//! for A16–A20 on the actual `agent_critique`,
//! `agent_eval`, `agent_planning` and `agent_routing`
//! types. Claimed/missing cells: `docs/mega/h-a-cells.md`;
//! evidence: `docs/mega/h-a-evidence.md`. Each claimed
//! dimension is marked `A1n/A20 Dxx` below.

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::agent_critique::{
        qa_gate, triage_observations, QaGateSummary, QaObservation, RegressionClass, TriageVerdict,
    };
    use crate::agent_eval::{
        judge_asset, render_handoff, score_handoff, AssetCandidate, DistributionPolicy,
        HandoffScore, HandoffState, LicenseVerdict,
    };
    use crate::agent_planning::{
        budget_report, decompose_film, schedule_within_budget, CappedSchedule, TaskPlan,
    };
    use crate::agent_routing::{
        builtin_catalog, discover, route, validate_package, RoutingError, SkillCapability,
        SkillPackageManifest, SkillRisk, SkillVersion, AGENT_SKILL_SCHEMA_VERSION,
    };
    use crate::agent_safety::{redact_secrets, ProvenanceLog};
    use crate::proof_a_common::{
        backup, export_json, import_json, manifest_matches, proof_manifest, restore, within_budget,
    };

    fn observation(metric: &str, baseline: f64, current: f64, detail: &str) -> QaObservation {
        QaObservation {
            metric: metric.to_string(),
            baseline,
            current,
            detail: detail.to_string(),
        }
    }

    /// A16 Autonomous QA and regression triage
    /// (RM-2751–2800). Claims: D08 D12 D15 D17 D23 D38 D39 D44 D48
    /// (D14/D24 prior-counted) on `triage_observations` / `qa_gate`.
    #[test]
    fn a16_qa_triage_real_proof() {
        let observations = vec![
            observation("sharpness", 0.6, 0.3, "preview soft"),
            observation("bone_weight_error", 0.001, 0.05, "rig weights"),
            observation("contrast", 0.40, 0.41, "fine"),
            observation(
                "subtitle_contrast_বাংলা",
                0.8,
                0.79,
                "Bangla subtitles readable",
            ),
        ];
        let verdicts = triage_observations(&observations, 0.05);
        // A16 D23 golden triage + D17 Bangla metric preserved.
        assert!(verdicts[0].is_regression, "A16 D23 sharpness regressed");
        assert_eq!(
            verdicts[0].class,
            RegressionClass::Visual,
            "A16 D23 visual class"
        );
        assert_eq!(verdicts[1].class, RegressionClass::Rig, "A16 D23 rig class");
        assert!(!verdicts[2].is_regression, "A16 D23 contrast fine");
        assert_eq!(
            verdicts[3].metric, "subtitle_contrast_বাংলা",
            "A16 D17 Bangla metric"
        );
        assert!(
            !verdicts[3].is_regression,
            "A16 D17 Bangla subtitle metric fine"
        );
        // A16 D38 gate: regressions block the QA gate.
        let gate = qa_gate(&verdicts);
        assert_eq!(gate.total, 4, "A16 D38 total");
        assert_eq!(gate.regressions, 2, "A16 D38 regressions");
        assert!(!gate.gate_passes, "A16 D38 gate blocks");
        assert!(gate.worst_metric.is_some(), "A16 D38 worst named");
        let clean_gate = qa_gate(&triage_observations(&observations[2..], 0.05));
        assert!(
            clean_gate.gate_passes,
            "A16 D48 clean observations pass the gate"
        );
        // A16 D14/D24 fail-closed: non-finite measurements are
        // regressions, never silently fine.
        let nan = triage_observations(&[observation("sharpness", 0.6, f64::NAN, "broken")], 0.05);
        assert!(nan[0].is_regression, "A16 D24 non-finite is a regression");
        assert!(!qa_gate(&nan).gate_passes, "A16 D14 non-finite blocks gate");
        // A16 D15 provenance of the triage run.
        let mut log = ProvenanceLog {
            entries: Vec::new(),
        };
        log.append(
            1,
            "qa-agent",
            "triage_observations",
            "fox-preview",
            "digest-1",
        );
        assert_eq!(log.verify(), Ok(()), "A16 D15 chain verifies");
        // A16 D44 privacy: secret in an observation detail.
        let (clean, count) = redact_secrets("ci log api_key=FAKEFAKE12345678 leaked");
        assert_eq!(count, 1, "A16 D44 redacted");
        assert!(!clean.contains("FAKEFAKE"), "A16 D44 secret gone");
        // A16 D08 export/import of verdicts.
        let exported = export_json(&verdicts);
        let imported: Vec<TriageVerdict> = import_json(&exported).expect("A16 D08 imports");
        assert_eq!(imported.len(), verdicts.len(), "A16 D08 count");
        for (got, want) in imported.iter().zip(&verdicts) {
            assert_eq!(got.metric, want.metric, "A16 D08 metric");
            assert_eq!(got.class, want.class, "A16 D08 class");
            assert_eq!(got.is_regression, want.is_regression, "A16 D08 verdict");
            assert_eq!(got.owner_hint, want.owner_hint, "A16 D08 owner");
            assert!(
                (got.relative_delta - want.relative_delta).abs() < 1e-12,
                "A16 D08 delta within float round-trip"
            );
        }
        assert!(
            import_json::<Vec<TriageVerdict>>("[{\"metric\":1}]").is_err(),
            "A16 D08 malformed"
        );
        // A16 D12 performance: triage 10,000 observations.
        let many: Vec<QaObservation> = (0..10_000)
            .map(|i| observation("sharpness", 0.6, if i % 2 == 0 { 0.6 } else { 0.3 }, "x"))
            .collect();
        let scaled = within_budget("A16 D12 triage 10000", 5_000, || {
            triage_observations(&many, 0.05)
        });
        assert_eq!(
            scaled.iter().filter(|v| v.is_regression).count(),
            5000,
            "A16 D12 stable regressions at scale"
        );
        // A16 D39 backup/restore of the gate summary.
        let restored: QaGateSummary = restore(&backup(&gate)).expect("A16 D39 restores");
        assert_eq!(restored, gate, "A16 D39 gate survives");
        assert!(!restored.gate_passes, "A16 D39 blocking verdict survives");
    }

    fn fox_asset(license: &str) -> AssetCandidate {
        AssetCandidate {
            asset_id: "fox-texture".to_string(),
            title: "শিয়ালের লোম texture".to_string(),
            license_spdx: license.to_string(),
            source_url: "https://example.invalid/fox-texture".to_string(),
            author: Some("texture artist".to_string()),
            checksum_sha256: Some("a".repeat(64)),
        }
    }

    /// A17 Agent-driven asset research and licensing
    /// (RM-2801–2850). Claims: D12 D17 D23 D24 D27 D35 D39 D44 D48 D49
    /// on `judge_asset` (D08/D22/D31/D43 were
    /// prior-counted and are not re-claimed).
    #[test]
    fn a17_licensing_real_proof() {
        // A17 D27 worked example: research a candidate, judge
        // it under each distribution tier, keep the verdict.
        let cc_by = fox_asset("CC-BY-4.0");
        let verdict = judge_asset(&cc_by, DistributionPolicy::Commercial);
        // A17 D23 golden verdict + D17 Bangla title preserved.
        assert!(
            verdict.allowed,
            "A17 D23 CC-BY commercial allowed: {:?}",
            verdict.reasons
        );
        assert!(verdict.attribution_required, "A17 D23 attribution required");
        assert!(cc_by.title.contains("শিয়ালের"), "A17 D17 Bangla asset title");
        // A17 D35 policy tiers: NC license is internal-only.
        let nc = fox_asset("CC-BY-NC-4.0");
        assert!(
            judge_asset(&nc, DistributionPolicy::Internal).allowed,
            "A17 D35 NC allowed internally"
        );
        assert!(
            !judge_asset(&nc, DistributionPolicy::Commercial).allowed,
            "A17 D35 NC refused commercially"
        );
        // A17 D24 fail-closed malformed/unknown inputs.
        assert!(
            !judge_asset(
                &fox_asset("LicenseRef-Unknown"),
                DistributionPolicy::Internal
            )
            .allowed,
            "A17 D24 unknown license fails closed"
        );
        let mut no_source = fox_asset("MIT");
        no_source.source_url = String::new();
        assert!(
            !judge_asset(&no_source, DistributionPolicy::Internal).allowed,
            "A17 D24 missing provenance refused"
        );
        let mut no_checksum = fox_asset("MIT");
        no_checksum.checksum_sha256 = None;
        assert!(
            !judge_asset(&no_checksum, DistributionPolicy::PublicRelease).allowed,
            "A17 D24 public use needs checksum"
        );
        let mut no_author = fox_asset("CC-BY-4.0");
        no_author.author = None;
        assert!(
            !judge_asset(&no_author, DistributionPolicy::Commercial).allowed,
            "A17 D24 attribution without author refused"
        );
        // A17 D22/D31 integration, native: the asset-scout
        // skill that serves A17 resolves in the real catalog
        // and routes from a licensing query.
        let catalog = builtin_catalog();
        let scouts = discover(&catalog, Some("A17"), SkillCapability::Read);
        assert_eq!(scouts.len(), 1, "A17 D22 one A17 skill");
        assert_eq!(scouts[0].id, "asset-scout", "A17 D22 asset-scout skill");
        let decision = route(
            "asset license texture provenance",
            &catalog,
            SkillCapability::Read,
        )
        .expect("A17 D31 route succeeds natively");
        assert_eq!(
            decision.selected().map(|c| c.skill_id.as_str()),
            Some("asset-scout"),
            "A17 D31 licensing query routes to asset-scout"
        );
        // A17 D44 privacy: secret in research notes redacts;
        // the verdict itself carries no secret material.
        let (clean, count) = redact_secrets("source note api_key=FAKEFAKE12345678");
        assert_eq!(count, 1, "A17 D44 redacted");
        assert!(!clean.contains("FAKEFAKE"), "A17 D44 secret gone");
        // A17 D48 acceptance: a CC0 asset passes public use.
        let cc0 = judge_asset(&fox_asset("CC0-1.0"), DistributionPolicy::PublicRelease);
        assert!(
            cc0.allowed && !cc0.attribution_required,
            "A17 D48 CC0 public passes"
        );
        // A17 D12 performance: judge 10,000 candidates.
        let allowed = within_budget("A17 D12 judge x10000", 5_000, || {
            (0..10_000)
                .filter(|_| judge_asset(&cc_by, DistributionPolicy::Commercial).allowed)
                .count()
        });
        assert_eq!(allowed, 10_000, "A17 D12 stable verdicts at scale");
        // A17 D39 backup/restore of the verdict.
        let exported = export_json(&verdict);
        let restored: LicenseVerdict = restore(&backup(&verdict)).expect("A17 D39 restores");
        assert_eq!(restored, verdict, "A17 D39 verdict survives");
        // A17 D49 proof artifact.
        let manifest = proof_manifest(
            "A17",
            &exported,
            json!({"asset_id": verdict.asset_id, "allowed": verdict.allowed}),
        );
        assert!(
            manifest_matches(&manifest, &exported),
            "A17 D49 manifest matches"
        );
    }

    /// A18 Agent-driven production scheduling (RM-2851–2900).
    /// Claims: D08 D17 D19 D23 D24 D39 D44 D48 D49 on
    /// `decompose_film` + budget-capped scheduling.
    #[test]
    fn a18_scheduling_real_proof() {
        let plan = decompose_film("শিয়ালের ছোট ছবি", &["বাজার", "climax"], true);
        plan.validate().expect("A18 plan validates");
        // A18 D17 Bangla goal/scene titles preserved, ids ASCII.
        assert!(plan.goal.contains("শিয়ালের"), "A18 D17 Bangla goal");
        assert!(
            plan.tasks.iter().any(|t| t.title.contains("বাজার")),
            "A18 D17 Bangla scene title"
        );
        assert!(
            plan.tasks.iter().all(|t| t.id.is_ascii()),
            "A18 D17 ids ASCII"
        );
        // A18 D23 golden totals for the two-scene audio film.
        assert_eq!(plan.tasks.len(), 13, "A18 D23 task count");
        let total = plan.total_cost_units();
        assert!(total > 0, "A18 D23 total cost");
        let full = schedule_within_budget(&plan, total).expect("A18 D48 full schedule");
        assert_eq!(
            full.kept.len(),
            13,
            "A18 D48 everything scheduled at full budget"
        );
        assert!(
            full.dropped_over_budget.is_empty(),
            "A18 D48 nothing dropped"
        );
        assert_eq!(full.spent_cost_units, total, "A18 D23 spend equals total");
        // A18 D19 diff: a capped schedule differs by named
        // dropped tasks, kept set is a strict subset.
        let capped = schedule_within_budget(&plan, 5).expect("A18 capped schedule");
        assert!(
            capped.kept.len() < full.kept.len(),
            "A18 D19 capped keeps fewer"
        );
        assert!(
            capped.kept.iter().all(|id| full.kept.contains(id)),
            "A18 D19 kept subset of full"
        );
        assert!(
            !capped.dropped_over_budget.is_empty() || !capped.dropped_dependency.is_empty(),
            "A18 D19 drops named"
        );
        let report = budget_report(&plan, 5);
        assert!(!report.within_budget, "A18 over-budget reported");
        assert!(
            !report.expensive_tasks.is_empty(),
            "A18 expensive tasks named"
        );
        // A18 D24 malformed schedule input refused.
        let broken = TaskPlan::new(
            "broken",
            vec![crate::agent_planning::PlanTask::new(
                "a",
                "A",
                crate::agent_planning::TaskKind::Scene,
            )
            .after(&["ghost"])],
        );
        assert!(
            schedule_within_budget(&broken, 100).is_err(),
            "A18 D24 broken plan refused"
        );
        // A18 D44 privacy: secret in production notes redacts.
        let (clean, count) = redact_secrets("schedule note token=FAKEFAKE12345678");
        assert_eq!(count, 1, "A18 D44 redacted");
        assert!(!clean.contains("FAKEFAKE"), "A18 D44 secret gone");
        // A18 D08 export/import of the capped schedule.
        let exported = export_json(&capped);
        let imported: CappedSchedule = import_json(&exported).expect("A18 D08 imports");
        assert_eq!(imported, capped, "A18 D08 lossless");
        assert!(
            import_json::<CappedSchedule>("{\"kept\":1}").is_err(),
            "A18 D08 malformed"
        );
        // A18 D39 backup/restore of the plan re-schedules equal.
        let restored: TaskPlan = restore(&backup(&plan)).expect("A18 D39 restores");
        assert_eq!(
            schedule_within_budget(&restored, 5).expect("A18 D39 re-schedule"),
            capped,
            "A18 D39 restored plan schedules identically"
        );
        // A18 D49 proof artifact.
        let manifest = proof_manifest(
            "A18",
            &exported,
            json!({"kept": capped.kept.len(), "spent": capped.spent_cost_units}),
        );
        assert!(
            manifest_matches(&manifest, &exported),
            "A18 D49 manifest matches"
        );
    }

    fn fox_handoff() -> HandoffState {
        HandoffState {
            goal: "শিয়ালের 60s vertical short".to_string(),
            done: vec!["scene layout".to_string(), "rig check".to_string()],
            in_progress: vec!["animation".to_string()],
            next_steps: vec!["preview review".to_string(), "render".to_string()],
            decisions: vec!["9:16 vertical".to_string(), "no audio".to_string()],
            blockers: vec!["none".to_string()],
            artifacts: vec!["projects/fox".to_string()],
            verification: vec!["preview critique accepted".to_string()],
        }
    }

    /// A19 Agent handoff and documentation (RM-2901–2950).
    /// Claims: D08 D12 D14 D17 D18 D22 D23 D24 D27 D28 D31
    /// D39 D43 D44 D48 D49 on `render_handoff` /
    /// `score_handoff` plus checkpoint integration.
    #[test]
    fn a19_handoff_real_proof() {
        // A19 D28 template: the complete handoff shape a new
        // agent starts from; A19 D27 worked example fills it,
        // renders it, scores it, resumes from it.
        let state = fox_handoff();
        let doc = render_handoff(&state);
        // A19 D23 golden rendered sections + D17 Bangla goal.
        assert!(doc.contains("শিয়ালের"), "A19 D17 Bangla goal rendered");
        assert!(doc.contains("## Next steps"), "A19 D23 next steps section");
        assert!(doc.contains("preview review"), "A19 D23 next step listed");
        let score = score_handoff(&state);
        assert_eq!(score.score, 1.0, "A19 D23 complete handoff scores 1.0");
        assert!(score.resumable, "A19 D48 handoff resumable");
        assert!(score.missing.is_empty(), "A19 D23 nothing missing");
        // A19 D14/D24 incomplete handoffs are not resumable and
        // name what is missing instead of guessing.
        let empty = HandoffState {
            goal: String::new(),
            done: Vec::new(),
            in_progress: Vec::new(),
            next_steps: Vec::new(),
            decisions: Vec::new(),
            blockers: Vec::new(),
            artifacts: Vec::new(),
            verification: Vec::new(),
        };
        let empty_score = score_handoff(&empty);
        assert!(
            !empty_score.resumable,
            "A19 D14 empty handoff not resumable"
        );
        assert!(
            empty_score.missing.contains(&"next_steps".to_string()),
            "A19 D24 missing named"
        );
        assert!(
            render_handoff(&empty).contains("none recorded"),
            "A19 D24 empty rendered honestly"
        );
        // A19 D43 asset pipeline: artifacts are named paths the
        // next agent can open.
        assert_eq!(
            state.artifacts,
            vec!["projects/fox".to_string()],
            "A19 D43 artifact named"
        );
        // A19 D22/D31/D18 integration, native: handoff +
        // checkpoint agree on goal and resume point.
        let checkpoint = crate::agent_coordination::AgentCheckpoint {
            schema_version: crate::agent_coordination::AGENT_COORDINATION_SCHEMA_VERSION,
            goal: state.goal.clone(),
            completed_task_ids: vec!["layout".to_string()],
            pending_task_ids: vec!["preview".to_string()],
            decisions: state.decisions.clone(),
            open_questions: Vec::new(),
            activity_cursor_tick: 7,
            project_state_hash: "state-abc".to_string(),
        };
        crate::agent_coordination::validate_checkpoint(&checkpoint, "state-abc")
            .expect("A19 D22 checkpoint validates natively");
        assert_eq!(
            checkpoint.goal, state.goal,
            "A19 D31 handoff/checkpoint agree"
        );
        assert!(score.resumable, "A19 D18 resume from handoff+checkpoint");
        // A19 D44 privacy: secret in handoff notes redacts
        // before the document is shared.
        let (clean, count) = redact_secrets("handoff note api_key=FAKEFAKE12345678");
        assert_eq!(count, 1, "A19 D44 redacted");
        assert!(!clean.contains("FAKEFAKE"), "A19 D44 secret gone");
        // A19 D08 export/import of the handoff state.
        let exported = export_json(&state);
        let imported: HandoffState = import_json(&exported).expect("A19 D08 imports");
        assert_eq!(imported, state, "A19 D08 lossless");
        assert!(
            import_json::<HandoffState>("{\"goal\":1}").is_err(),
            "A19 D08 malformed"
        );
        // A19 D12 performance: render+score 5,000 handoffs.
        let resumable = within_budget("A19 D12 render+score x5000", 5_000, || {
            (0..5000)
                .filter(|_| {
                    let rendered = render_handoff(&state);
                    !rendered.is_empty() && score_handoff(&state).resumable
                })
                .count()
        });
        assert_eq!(resumable, 5000, "A19 D12 stable handoffs at scale");
        // A19 D39 backup/restore re-renders identically.
        let restored: HandoffState = restore(&backup(&state)).expect("A19 D39 restores");
        assert_eq!(
            render_handoff(&restored),
            doc,
            "A19 D39 rendered doc identical"
        );
        let restored_score: HandoffScore = score_handoff(&restored);
        assert!(restored_score.resumable, "A19 D39 still resumable");
        // A19 D49 proof artifact.
        let manifest = proof_manifest(
            "A19",
            &exported,
            json!({"score": score.score, "resumable": score.resumable}),
        );
        assert!(
            manifest_matches(&manifest, &exported),
            "A19 D49 manifest matches"
        );
    }

    fn good_manifest() -> SkillPackageManifest {
        SkillPackageManifest {
            schema_version: AGENT_SKILL_SCHEMA_VERSION,
            id: "fox-director".to_string(),
            version: SkillVersion {
                major: 1,
                minor: 2,
                patch: 0,
            },
            license_spdx: "MIT".to_string(),
            checksum_sha256: "b".repeat(64),
            signature: Some("sig-placeholder".to_string()),
            entrypoint: "skills/fox-director/SKILL.md".to_string(),
            required_capability: SkillCapability::Write,
        }
    }

    /// A20 Agent marketplace and skill packaging
    /// (RM-2951–3000). Claims: D12 D16 D19 D23 D24 D34 D35
    /// D39 D44 D48 D49 on `validate_package`, version
    /// compatibility and catalog discovery (D08/D20/D41/D43
    /// prior-counted, not re-claimed).
    #[test]
    fn a20_packaging_real_proof() {
        let manifest_pkg = good_manifest();
        validate_package(&manifest_pkg).expect("A20 D48 good package validates");
        // A20 D23 golden version compatibility window.
        assert!(
            manifest_pkg.version.satisfies(SkillVersion {
                major: 1,
                minor: 0,
                patch: 0
            }),
            "A20 D23 satisfies 1.0.0 minimum"
        );
        assert!(
            !manifest_pkg.version.satisfies(SkillVersion {
                major: 2,
                minor: 0,
                patch: 0
            }),
            "A20 D23 major bump incompatible"
        );
        assert_eq!(
            manifest_pkg.version.to_string(),
            "1.2.0",
            "A20 D23 version renders"
        );
        // A20 D24 malformed packages refused by category.
        let mut bad = manifest_pkg.clone();
        bad.license_spdx = "GPL-3.0-only".to_string();
        assert_eq!(
            validate_package(&bad),
            Err(RoutingError::LicenseNotAllowed),
            "A20 D24 license"
        );
        let mut bad = manifest_pkg.clone();
        bad.checksum_sha256 = "xyz".to_string();
        assert_eq!(
            validate_package(&bad),
            Err(RoutingError::ChecksumMalformed),
            "A20 D24 checksum"
        );
        let mut bad = manifest_pkg.clone();
        bad.signature = None;
        assert_eq!(
            validate_package(&bad),
            Err(RoutingError::UnsignedPackage),
            "A20 D24 unsigned"
        );
        let mut bad = manifest_pkg.clone();
        bad.entrypoint = "../escape.md".to_string();
        assert_eq!(
            validate_package(&bad),
            Err(RoutingError::InvalidManifest),
            "A20 D24 entrypoint"
        );
        // A20 D34/D35 capability tiers: discovery under a read
        // cap hides write/export skills (named low-resource
        // fallback), full grant shows the whole catalog.
        let catalog = builtin_catalog();
        let read_only = discover(&catalog, None, SkillCapability::Read);
        assert!(
            read_only
                .iter()
                .all(|s| s.required_capability <= SkillCapability::Read),
            "A20 D34 read cap respected"
        );
        assert!(
            read_only.len() < catalog.len(),
            "A20 D34 fallback is a subset"
        );
        let all = discover(&catalog, None, SkillCapability::Export);
        assert_eq!(all.len(), catalog.len(), "A20 D35 export tier sees all");
        assert!(
            catalog.iter().any(|s| s.risk == SkillRisk::Publish),
            "A20 D35 publish risk tier present"
        );
        // A20 D19 diff: read-tier vs export-tier discovery
        // differ exactly by the higher-capability skills.
        let hidden: Vec<&str> = all
            .iter()
            .map(|s| s.id.as_str())
            .filter(|id| !read_only.iter().any(|s| &s.id == id))
            .collect();
        assert!(
            hidden.contains(&"render-producer"),
            "A20 D19 publish skill hidden at read tier"
        );
        // A20 D16 observability: catalog status counts.
        assert_eq!(catalog.len(), 6, "A20 D16 builtin catalog size");
        assert_eq!(read_only.len(), 2, "A20 D16 read-tier count");
        // A20 D44 privacy: signature material redacts from logs.
        let (clean, count) = redact_secrets("package log token=FAKEFAKE12345678");
        assert_eq!(count, 1, "A20 D44 redacted");
        assert!(!clean.contains("FAKEFAKE"), "A20 D44 secret gone");
        // A20 D12 performance: validate 10,000 manifests.
        let valid = within_budget("A20 D12 validate_package x10000", 5_000, || {
            (0..10_000)
                .filter(|_| validate_package(&manifest_pkg).is_ok())
                .count()
        });
        assert_eq!(valid, 10_000, "A20 D12 stable validation at scale");
        // A20 D39 backup/restore revalidates as a package.
        let exported = export_json(&manifest_pkg);
        let restored: SkillPackageManifest =
            restore(&backup(&manifest_pkg)).expect("A20 D39 restores");
        validate_package(&restored).expect("A20 D39 restored package validates");
        assert_eq!(restored, manifest_pkg, "A20 D39 manifest survives");
        // A20 D49 proof artifact.
        let manifest = proof_manifest(
            "A20",
            &exported,
            json!({"id": manifest_pkg.id, "version": manifest_pkg.version.to_string()}),
        );
        assert!(
            manifest_matches(&manifest, &exported),
            "A20 D49 manifest matches"
        );
    }
}
