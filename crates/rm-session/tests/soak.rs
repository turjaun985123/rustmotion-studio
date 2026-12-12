//! Wave 6 soak test: repeated open/edit/undo/redo/state/
//! validate/close cycles against a temp copy of an example
//! project. Ignored by default; CI runs it explicitly with
//! `-- --ignored`. Cycle count comes from
//! `RUSTMOTION_SOAK_CYCLES` (default 200). No rendering: each
//! cycle is model-only and cheap.

use std::path::{Path, PathBuf};
use std::time::Instant;

use rm_session::{SessionConfig, SessionManager};
use serde_json::json;

fn temp_workspace() -> PathBuf {
    let root = std::env::temp_dir().join(format!("rm-session-soak-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let project_dir = root.join("fox");
    std::fs::create_dir_all(&project_dir).expect("project dir");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../projects/examples/fox-dialogue/project.ron");
    std::fs::copy(&source, project_dir.join("project.ron")).expect("copy project");
    root
}

/// Resident set size in KiB from /proc/self/status, when the
/// platform exposes it (Linux CI does; elsewhere `None`).
fn rss_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest
                .trim()
                .trim_end_matches("kB")
                .trim()
                .parse::<u64>()
                .ok();
        }
    }
    None
}

#[test]
#[ignore = "soak test; CI runs it explicitly with --ignored"]
fn soak_open_edit_undo_redo_cycles() {
    let cycles: usize = match std::env::var("RUSTMOTION_SOAK_CYCLES") {
        Ok(text) => text
            .trim()
            .parse()
            .unwrap_or_else(|_| panic!("RUSTMOTION_SOAK_CYCLES={text:?} is not a count")),
        Err(_) => 200,
    };
    assert!(cycles > 0, "soak needs at least one cycle");

    let root = temp_workspace();
    let mut config = SessionConfig::new(root.clone());
    config.force_fallback_adapter = true;
    let mut mgr = SessionManager::new(config).expect("manager");

    let rss_before = rss_kib();
    let started = Instant::now();
    let mut errors: Vec<String> = Vec::new();
    for cycle in 0..cycles {
        // Alternate the target frame so every edit is a real
        // model change, not a no-op rewrite.
        let start_frame = if cycle % 2 == 0 { 30 } else { 36 };
        let steps: [(&str, serde_json::Value); 7] = [
            ("project_open", json!({"path": "fox"})),
            (
                "edit_apply",
                json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": start_frame}}),
            ),
            ("undo", json!({})),
            ("redo", json!({})),
            ("project_state", json!({})),
            ("project_validate", json!({})),
            ("project_close", json!({"confirm_discard": true})),
        ];
        for (command, args) in steps {
            if let Err(error) = mgr.dispatch(command, &args) {
                errors.push(format!("cycle {cycle} {command}: {error}"));
            }
        }
    }
    let elapsed = started.elapsed();
    let rss_after = rss_kib();
    println!(
        "soak: {cycles} cycles in {:.2?} ({:.2} cycles/s), errors: {}, RSS KiB: {:?} -> {:?}",
        elapsed,
        cycles as f64 / elapsed.as_secs_f64().max(f64::EPSILON),
        errors.len(),
        rss_before,
        rss_after
    );
    assert!(
        errors.is_empty(),
        "soak accumulated {} errors, first: {:?}",
        errors.len(),
        errors.first()
    );

    let _ = std::fs::remove_dir_all(&root);
}
