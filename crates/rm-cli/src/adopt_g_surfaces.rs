//! Adoption Wave 2, Domain G (Production/Cloud
//! RM-8001..9000), D29 CLI/agent verb: the 19 cells zeroed
//! in `docs/mega/fix-g-audit.md` for invented verbs (G19 was
//! prior-counted). Each cell executes a shipped CLI verb
//! handler in-process (`asset`/`finish`/`host`/`queue`/
//! `worker`/`plan`/`diff`/`approvals`/`validate`/`pack`)
//! on shipped example projects or a temp queue/plan/archive,
//! and asserts handler success plus file side effects where
//! the verb writes. Distinct verb path per workstream.
//! Counting: `docs/mega/adopt-g-wave2.md`. Nothing counts
//! until the coordinator wires `mod adopt_g_surfaces;` in
//! `main.rs` and CI is green.
//!
//! Honest limits: handlers print JSON and return
//! `Result<(), CliError>`, so typed payload assertions are
//! mostly unavailable; success + side-effect files are the
//! evidence. `pack ... inspect` verbs validate/plan only
//! (no hosted queue, tenant service, or spend). G13 uses
//! `host journal-check` (journal recovery/observability),
//! not the heavier `host check` render exercise. G15 uses
//! `finish profiles` rather than `finish preflight`, whose
//! pass/fail depends on an ffmpeg binary in CI.

/// One adopted cell: workstream, RM id, shipped verb path.
#[allow(dead_code)]
pub struct AdoptRow {
    pub ws: u8,
    #[allow(dead_code)]
    pub workstream: &'static str,
    pub rm: &'static str,
    pub surface: &'static str,
}

const fn row(
    ws: u8,
    workstream: &'static str,
    rm: &'static str,
    surface: &'static str,
) -> AdoptRow {
    AdoptRow {
        ws,
        workstream,
        rm,
        surface,
    }
}

/// D29 cells adopted here (19; G19 prior-counted).
pub const D29_ROWS: &[AdoptRow] = &[
    row(1, "Asset ingestion", "RM-8029", "asset import --dry-run"),
    row(2, "DCC interchange", "RM-8079", "asset matrix"),
    row(3, "Project format", "RM-8129", "validate"),
    row(4, "Versioning, diff, merge", "RM-8179", "diff"),
    row(5, "Review and approval", "RM-8229", "approvals"),
    row(6, "Job queue", "RM-8279", "queue submit"),
    row(7, "Worker fleet", "RM-8329", "worker register"),
    row(8, "Distributed render", "RM-8379", "plan"),
    row(9, "Artifact storage", "RM-8429", "asset pack"),
    row(10, "Cost and budget", "RM-8479", "pack agent-plan inspect"),
    row(11, "Multi-tenant", "RM-8529", "pack pipeline-job inspect"),
    row(
        12,
        "Secrets and sandbox",
        "RM-8579",
        "pack security-redact inspect",
    ),
    row(13, "Observability and SRE", "RM-8629", "host journal-check"),
    row(14, "Backup and recovery", "RM-8679", "asset unpack"),
    row(15, "Encoding and finishing", "RM-8729", "finish profiles"),
    row(16, "Audio and subtitles", "RM-8779", "finish subtitles"),
    row(17, "Delivery and publishing", "RM-8829", "finish templates"),
    row(18, "Compliance and licensing", "RM-8879", "asset licenses"),
    row(
        20,
        "Production acceptance",
        "RM-8979",
        "pack proof-claim inspect",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmdpack_cmd::{cmd_pack, PackArgs};
    use crate::host_cmd::{cmd_host, HostCommand};
    use crate::wave18::{cmd_asset, AssetCommand};
    use crate::wave20::{cmd_finish, FinishCommand};
    use crate::wave5::{
        cmd_approvals, cmd_diff, cmd_queue, cmd_worker, QueueCommand, WorkerCommand,
    };
    use crate::{cmd_plan, cmd_validate};
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fox() -> PathBuf {
        repo_root().join("projects/examples/fox-dialogue")
    }

    fn cube() -> PathBuf {
        repo_root().join("projects/examples/spinning-cube")
    }

    fn pack(path: &[&str], args: serde_json::Value) -> Result<(), crate::CliError> {
        cmd_pack(PackArgs {
            path: path.iter().map(|s| s.to_string()).collect(),
            args: Some(args.to_string()),
            dry_run: false,
            json: true,
            read_only: false,
            workspace_root: Some(repo_root()),
        })
    }

    #[test]
    fn d29_rows_are_distinct() {
        assert_eq!(D29_ROWS.len(), 19, "19 D29 cells");
        let mut verbs = BTreeSet::new();
        for row in D29_ROWS {
            assert!(
                verbs.insert(row.surface),
                "D29 verb {} reused across workstreams",
                row.surface
            );
        }
    }

    #[test]
    fn d29_adopted_cells_execute_shipped_cli_verbs() {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let scratch = std::env::temp_dir().join(format!(
            "rm-adopt-g-cli-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).expect("scratch dir");

        // G01 RM-8029 asset import --dry-run: stages the plan,
        // mutates nothing in the shipped project.
        cmd_asset(AssetCommand::Import {
            project: fox(),
            files: vec![fox().join("assets/badge.png")],
            author: None,
            license: None,
            attribution: None,
            resolve_conflicts: false,
            dry_run: true,
        })
        .expect("G01 asset import --dry-run");

        // G02 RM-8079 asset matrix.
        cmd_asset(AssetCommand::Matrix).expect("G02 asset matrix");

        // G03 RM-8129 validate (loads assets/compositor/audio
        // and verifies referenced assets).
        cmd_validate(&fox()).expect("G03 validate fox-dialogue");

        // G04 RM-8179 diff between two shipped projects.
        cmd_diff(&fox(), &cube(), "json", None, None, None, None, 8.0)
            .expect("G04 diff fox vs cube");

        // G05 RM-8229 approvals list (absent sidecar = empty).
        cmd_approvals(&fox()).expect("G05 approvals");

        // G08 RM-8379 plan: chunk the cube render for workers.
        let plan_path = scratch.join("plan.json");
        cmd_plan(
            &cube(),
            Some(30),
            None,
            None,
            &plan_path,
            "standard",
            None,
            None,
            false,
        )
        .expect("G08 plan");
        let plan_text = std::fs::read_to_string(&plan_path).expect("G08 plan file written");
        let plan: serde_json::Value = serde_json::from_str(&plan_text).expect("G08 plan is JSON");
        assert!(
            plan["chunks"].as_array().is_some_and(|c| !c.is_empty()),
            "G08 plan chunks: {plan}"
        );

        // G06 RM-8279 queue submit: every plan chunk becomes a
        // job in the temp queue directory.
        let queue_dir = scratch.join("queue");
        cmd_queue(QueueCommand::Submit {
            queue: queue_dir.clone(),
            plan: plan_path.clone(),
            project: cube(),
            max_attempts: 3,
        })
        .expect("G06 queue submit");
        assert!(queue_dir.is_dir(), "G06 queue directory created");
        cmd_queue(QueueCommand::Status {
            queue: queue_dir.clone(),
        })
        .expect("G06 queue status after submit");

        // G07 RM-8329 worker register into the same queue.
        cmd_worker(WorkerCommand::Register {
            queue: queue_dir.clone(),
            id: "adopt-g-worker".to_string(),
            capabilities: "render".to_string(),
            adapter: "llvmpipe".to_string(),
        })
        .expect("G07 worker register");

        // G09 RM-8429 asset pack: deterministic archive written.
        let archive = scratch.join("cube-package.tar");
        cmd_asset(AssetCommand::Pack {
            project: cube(),
            output: archive.clone(),
        })
        .expect("G09 asset pack");
        assert!(
            std::fs::metadata(&archive).is_ok_and(|m| m.len() > 512),
            "G09 archive non-empty"
        );

        // G10 RM-8479 pack agent-plan inspect with a budget.
        pack(
            &["agent-plan", "inspect"],
            serde_json::json!({
                "goal": "60 second fox dialogue short",
                "scenes": ["forest", "river"],
                "with_audio": true,
                "budget_cost_units": 100000,
            }),
        )
        .expect("G10 pack agent-plan inspect");

        // G11 RM-8529 pack pipeline-job inspect, tenant-scoped.
        pack(
            &["pipeline-job", "inspect"],
            serde_json::json!({
                "kind": "render", "start_frame": 0, "end_frame": 90,
                "priority": "high", "tenant": "studio-a",
                "project": "fox-dialogue",
            }),
        )
        .expect("G11 pack pipeline-job inspect");

        // G12 RM-8579 pack security-redact inspect (synthetic
        // secret shape, not a real credential).
        pack(
            &["security-redact", "inspect"],
            serde_json::json!({
                "text": "deploy token=sk-test-0123456789abcdef0123456789abcdef done"
            }),
        )
        .expect("G12 pack security-redact inspect");

        // G13 RM-8629 host journal-check: journal file created
        // and replay state reported.
        let journal = scratch.join("host.journal");
        cmd_host(HostCommand::JournalCheck {
            path: journal.clone(),
        })
        .expect("G13 host journal-check");
        assert!(journal.is_file(), "G13 journal file created");

        // G14 RM-8679 asset unpack: restores the G09 archive.
        let unpacked = scratch.join("unpacked");
        cmd_asset(AssetCommand::Unpack {
            archive: archive.clone(),
            output: unpacked.clone(),
        })
        .expect("G14 asset unpack");
        assert!(
            unpacked.join("project.ron").is_file(),
            "G14 project.ron restored"
        );

        // G15 RM-8729 finish profiles (delivery encode presets).
        cmd_finish(FinishCommand::Profiles).expect("G15 finish profiles");

        // G16 RM-8779 finish subtitles: real cue text exported.
        let srt = scratch.join("fox.srt");
        cmd_finish(FinishCommand::Subtitles {
            project: fox(),
            format: "srt".to_string(),
            output: srt.clone(),
            per_language: false,
        })
        .expect("G16 finish subtitles");
        let srt_text = std::fs::read_to_string(&srt).expect("G16 srt written");
        assert!(srt_text.contains("-->"), "G16 srt cue timings: {srt_text}");

        // G17 RM-8829 finish templates (delivery bundles).
        cmd_finish(FinishCommand::Templates).expect("G17 finish templates");

        // G18 RM-8879 asset licenses.
        cmd_asset(AssetCommand::Licenses {
            project: fox(),
            markdown: false,
        })
        .expect("G18 asset licenses");

        // G20 RM-8979 pack proof-claim inspect: acceptance
        // evidence requirements.
        pack(
            &["proof-claim", "inspect"],
            serde_json::json!({"claim_kind": "acceptance_demo", "evidence": []}),
        )
        .expect("G20 pack proof-claim inspect");

        let _ = std::fs::remove_dir_all(&scratch);
    }
}
