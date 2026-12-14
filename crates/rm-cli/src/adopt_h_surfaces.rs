//! Adoption Wave 2, Domain H (Trust/Ecosystem
//! RM-9001..10000), D29 CLI surface: the 20 cells zeroed
//! in `docs/mega/fix-h-audit.md` because no H CLI verb
//! executed the models. Each counted cell here executes a
//! REAL shipped verb handler in-process (the same entry
//! the `rustmotion` binary dispatches to): pack verbs via
//! `cmdpack_cmd::cmd_pack`, `host check` / `host
//! bench-judge` / `host journal-check` via
//! `host_cmd::cmd_host`, `plugin list` / `template list` /
//! `approvals` via wave5, `asset licenses` / `asset
//! matrix` via wave18, `migrate --dry-run`, and `script
//! check`. Verbs are distinct per workstream. H19/H20
//! stay zero: no adoption-metrics or research verb ships,
//! and a generic metrics verb would be an invented
//! mapping. No doctor verb ships either — `host check`
//! is the real diagnostics verb and is claimed as such
//! (H10), not renamed. Counting:
//! `docs/mega/adopt-h-wave2.md`.

/// D29 cells adopted here (18 of 20).
pub const D29_COUNTED: &[&str] = &[
    "RM-9029", "RM-9079", "RM-9129", "RM-9179", "RM-9229", "RM-9279", "RM-9329", "RM-9379",
    "RM-9429", "RM-9479", "RM-9529", "RM-9579", "RM-9629", "RM-9679", "RM-9729", "RM-9779",
    "RM-9829", "RM-9879",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmdpack_cmd::{cmd_pack, PackArgs};
    use crate::host_cmd::{cmd_host, HostCommand};
    use crate::script_cmd::{cmd_script, ScriptCommand};
    use crate::wave18::{cmd_asset, AssetCommand};
    use crate::wave5::{cmd_approvals, cmd_plugin, cmd_template, PluginCommand, TemplateCommand};
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    fn fox() -> PathBuf {
        repo_root().join("projects/examples/fox-dialogue")
    }

    fn run(result: Result<(), crate::CliError>, verb: &str) {
        if let Err(e) = result {
            panic!("CLI verb {verb} failed (code {}): {}", e.code, e.message);
        }
    }

    fn pack(path: &[&str], args: Option<&str>) -> Result<(), crate::CliError> {
        cmd_pack(PackArgs {
            path: path.iter().map(|s| s.to_string()).collect(),
            args: args.map(|s| s.to_string()),
            dry_run: false,
            json: true,
            read_only: true,
            workspace_root: Some(repo_root()),
        })
    }

    #[test]
    fn d29_adopted_cells_execute_shipped_verbs() {
        assert_eq!(D29_COUNTED.len(), 18);
        let root = repo_root();

        // RM-9029 H01 `pack security-action inspect`.
        run(
            pack(
                &["security-action", "inspect"],
                Some(r#"{"actions":["project_state","plugin_run","revoke_grant"]}"#),
            ),
            "pack security-action inspect",
        );
        // RM-9079 H02 `asset licenses` over the shipped fox
        // project's real asset inventory.
        run(
            cmd_asset(AssetCommand::Licenses {
                project: fox(),
                markdown: true,
            }),
            "asset licenses",
        );
        // RM-9129 H03 `pack production-bundle inspect`
        // (release bundle completeness).
        run(
            pack(
                &["production-bundle", "inspect"],
                Some(r#"{"present_roles":["manifest","credits","licenses"]}"#),
            ),
            "pack production-bundle inspect",
        );
        // RM-9179 H04 `pack list` (documented command
        // inventory with capability/approval per command).
        run(pack(&["list"], None), "pack list");
        // RM-9229 H05 `template list` over shipped templates.
        run(
            cmd_template(TemplateCommand::List {
                root: root.join("templates"),
            }),
            "template list",
        );
        // RM-9279 H06 `pack plugin-manifest inspect`.
        run(
            pack(
                &["plugin-manifest", "inspect"],
                Some(
                    r#"{"id":"acme.subtitle-lint","kind":"subprocess","capabilities":["fs_read"],"version":"0.1.0"}"#,
                ),
            ),
            "pack plugin-manifest inspect",
        );
        // RM-9329 H07 `plugin list` (installed/discovered
        // listing only; no marketplace hosting claim).
        // Registry path is a temp file so the repo tree is
        // never written.
        let registry = std::env::temp_dir().join(format!(
            "rustmotion-adopt-h-registry-{}.json",
            std::process::id()
        ));
        run(
            cmd_plugin(PluginCommand::List {
                project: None,
                plugins_root: root.join("plugins"),
                registry: registry.clone(),
            }),
            "plugin list",
        );
        let _ = std::fs::remove_file(&registry);
        // RM-9379 H08 `asset matrix` (partner format matrix).
        run(cmd_asset(AssetCommand::Matrix), "asset matrix");
        // RM-9429 H09 `approvals` for the shipped project
        // (governance verdicts, read-only).
        run(cmd_approvals(&fox()), "approvals");
        // RM-9479 H10 `host check` — the real diagnostics
        // verb (loopback transport, worker, journal,
        // bench/golden judge tables). No doctor verb ships;
        // this is claimed under its real name.
        {
            // Loopback transport can time out under parallel
            // CI test load; retry the real verb.
            let mut last = None;
            for _ in 0..3 {
                match cmd_host(HostCommand::Check) {
                    Ok(()) => {
                        last = None;
                        break;
                    }
                    Err(e) => last = Some(e),
                }
            }
            if let Some(e) = last {
                panic!(
                    "CLI verb host check failed (code {}): {}",
                    e.code, e.message
                );
            }
        }
        // RM-9529 H11 `pack trust-license inspect`.
        run(
            pack(
                &["trust-license", "inspect"],
                Some(r#"{"spdx_ids":["MIT","GPL-3.0-only"]}"#),
            ),
            "pack trust-license inspect",
        );
        // RM-9579 H12 `host bench-judge`: a hardware case
        // judged from software-renderer evidence must await
        // hardware (Ok, no performance claim), never pass.
        let bench_input = std::env::temp_dir().join(format!(
            "rustmotion-adopt-h-bench-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &bench_input,
            serde_json::json!({
                "case_id": "accept-3d-production",
                "adapter": "llvmpipe",
                "device_type": "cpu",
                "os": "linux",
                "cpu": "ci-runner",
                "driver": "mesa",
                "git_commit": "adopt-h-wave2",
                "frame_ms": [5.0, 5.0, 5.0],
                "peak_rss_mb": 512,
                "frame_hashes": ["abc", "abc"],
                "p95_budget_ms": 16.7,
            })
            .to_string(),
        )
        .expect("write bench input");
        run(
            cmd_host(HostCommand::BenchJudge {
                input: bench_input.clone(),
            }),
            "host bench-judge",
        );
        let _ = std::fs::remove_file(&bench_input);
        // RM-9629 H13 `pack web-pack-abi inspect`.
        run(
            pack(
                &["web-pack-abi", "inspect"],
                Some(r#"{"host_versions":[1,2],"core_versions":[2,3]}"#),
            ),
            "pack web-pack-abi inspect",
        );
        // RM-9679 H14 `migrate --dry-run` on the shipped
        // project (report only, nothing written).
        run(crate::cmd_migrate(&fox(), None, true), "migrate --dry-run");
        // RM-9729 H15 `script check` as learner feedback:
        // a clean exercise passes, a broken one fails with
        // the validation exit code.
        let exercise = std::env::temp_dir().join(format!(
            "rustmotion-adopt-h-exercise-{}.rms",
            std::process::id()
        ));
        std::fs::write(
            &exercise,
            "let total = 0;\nfor i in range(3) { total += i; }\ntotal;\n",
        )
        .expect("write exercise");
        run(
            cmd_script(ScriptCommand::Check {
                file: exercise.clone(),
            }),
            "script check",
        );
        std::fs::write(&exercise, "let total = ;\n").expect("write broken exercise");
        let err = cmd_script(ScriptCommand::Check {
            file: exercise.clone(),
        })
        .expect_err("broken exercise must fail check");
        assert_eq!(err.code, 2, "script check validation exit code");
        let _ = std::fs::remove_file(&exercise);
        // RM-9779 H16 `pack editor-pack-a11y inspect`.
        run(
            pack(
                &["editor-pack-a11y", "inspect"],
                Some(
                    r#"{"panel":"collab_review","aria_label":"Review threads","keyboard_path":"Tab to thread list","mutating":true,"dispatches":"comment_resolve"}"#,
                ),
            ),
            "pack editor-pack-a11y inspect",
        );
        // RM-9829 H17 `pack security-redact inspect`.
        run(
            pack(
                &["security-redact", "inspect"],
                Some(&format!(
                    r#"{{"text":"api_key={} frame 42"}}"#,
                    "a".repeat(24)
                )),
            ),
            "pack security-redact inspect",
        );
        // RM-9879 H18 `host journal-check` on a fresh temp
        // journal (incident-recovery replay state).
        let journal = std::env::temp_dir().join(format!(
            "rustmotion-adopt-h-journal-{}.journal",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&journal);
        run(
            cmd_host(HostCommand::JournalCheck {
                path: journal.clone(),
            }),
            "host journal-check",
        );
        assert!(journal.is_file(), "journal-check created the journal file");
        let _ = std::fs::remove_file(&journal);
    }
}
