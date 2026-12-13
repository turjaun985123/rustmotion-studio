//! Wave 6: crash-recovery journal — successful mutating
//! commands are recorded with their arguments, reads and
//! failures are not, and `recover_from_journal` replays them
//! into a fresh manager, stopping honestly at corruption.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rm_session::{recover_from_journal, SessionConfig, SessionManager};
use serde_json::{json, Value};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Temp workspace root holding a copy of the fox-dialogue
/// project file (assets intentionally absent: opening reports
/// them in validation but still succeeds, and edits stay cheap).
fn temp_workspace(tag: &str) -> PathBuf {
    let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "rm-session-journal-{tag}-{}-{unique}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let project_dir = root.join("fox");
    std::fs::create_dir_all(&project_dir).expect("project dir");
    std::fs::copy(
        repo_root().join("projects/examples/fox-dialogue/project.ron"),
        project_dir.join("project.ron"),
    )
    .expect("copy project");
    root
}

fn journal_config(root: &Path) -> SessionConfig {
    let mut config = SessionConfig::new(root.to_path_buf());
    config.journal_log = Some(root.join("journal.jsonl"));
    config.force_fallback_adapter = true;
    config
}

fn journal_lines(root: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(root.join("journal.jsonl")).expect("journal");
    text.lines()
        .map(|line| serde_json::from_str(line).expect("journal line is JSON"))
        .collect()
}

#[test]
fn journal_records_only_successful_mutations_and_recovers() {
    let root = temp_workspace("recover");
    {
        let mut mgr = SessionManager::new(journal_config(&root)).expect("manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open");
        // Reads are not journaled.
        mgr.dispatch("project_state", &json!({})).expect("state");
        mgr.dispatch("timeline_summary", &json!({}))
            .expect("timeline");
        mgr.dispatch(
            "edit_apply",
            &json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}),
        )
        .expect("edit");
        // Failed mutations are not journaled.
        let err = mgr
            .dispatch(
                "edit_apply",
                &json!({"edit": {"type": "deleteAction", "index": 99}}),
            )
            .expect_err("bad edit");
        assert_eq!(err.code, "validation_failed");
        mgr.dispatch("playhead_set", &json!({"frame": 10}))
            .expect("playhead");
        mgr.dispatch("selection_set", &json!({"kind": "dialogue", "id": "0"}))
            .expect("selection");
        // Manager dropped here without saving: the "crash".
    }

    let entries = journal_lines(&root);
    let commands: Vec<&str> = entries
        .iter()
        .map(|e| e["command"].as_str().expect("command"))
        .collect();
    assert_eq!(
        commands,
        [
            "project_open",
            "edit_apply",
            "playhead_set",
            "selection_set"
        ]
    );
    let seqs: Vec<u64> = entries
        .iter()
        .map(|e| e["seq"].as_u64().expect("seq"))
        .collect();
    assert_eq!(seqs, [1, 2, 3, 4]);
    assert_eq!(entries[1]["args"]["edit"]["start_frame"], 30);

    let journal_path = root.join("journal.jsonl");
    let (mut recovered, report) =
        recover_from_journal(journal_config(&root), &journal_path).expect("recover");
    assert!(report.is_clean(), "report: {report:?}");
    assert_eq!(report.replayed, 4);
    assert_eq!(report.skipped, 0);

    let state = recovered
        .dispatch("project_state", &json!({}))
        .expect("recovered state");
    assert_eq!(state["project_name"], "fox-dialogue");
    assert_eq!(state["dirty"], true, "replayed edit is unsaved");
    assert_eq!(state["playhead_frame"], 10);
    assert_eq!(state["selection"]["kind"], "dialogue");
    let timeline = recovered
        .dispatch("timeline_summary", &json!({}))
        .expect("recovered timeline");
    assert_eq!(timeline["dialogue"][0]["start_frame"], 30);

    // Replay must not duplicate journal entries, and journaling
    // resumes on the recovered manager with continuing seq.
    assert_eq!(journal_lines(&root).len(), 4);
    recovered
        .dispatch(
            "edit_apply",
            &json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 36}}),
        )
        .expect("post-recovery edit");
    let entries = journal_lines(&root);
    assert_eq!(entries.len(), 5);
    assert_eq!(entries[4]["seq"], 5);
    assert_eq!(entries[4]["command"], "edit_apply");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn corrupt_journal_line_stops_replay_and_is_reported() {
    let root = temp_workspace("corrupt");
    let journal_path = root.join("journal.jsonl");
    let open = json!({
        "seq": 1, "timestamp": 1, "session_id": "default",
        "command": "project_open", "args": {"path": "fox"},
    });
    let edit = json!({
        "seq": 3, "timestamp": 2, "session_id": "default",
        "command": "edit_apply",
        "args": {"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}},
    });
    std::fs::write(&journal_path, format!("{open}\nthis is not json\n{edit}\n"))
        .expect("write journal");

    let (mut recovered, report) =
        recover_from_journal(journal_config(&root), &journal_path).expect("recover");
    assert_eq!(report.replayed, 1);
    assert_eq!(report.skipped, 1, "entry after corruption is skipped");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].line, 2);
    assert_eq!(report.errors[0].error.code, "journal_corrupt");

    // The open landed; the edit after the corrupt line did not.
    let timeline = recovered
        .dispatch("timeline_summary", &json!({}))
        .expect("timeline");
    assert_ne!(timeline["dialogue"][0]["start_frame"], 30);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn non_allowlisted_journal_entries_are_skipped_not_executed() {
    let root = temp_workspace("allowlist");
    let journal_path = root.join("journal.jsonl");
    let lines = [
        json!({"seq": 1, "timestamp": 1, "session_id": "default",
               "command": "project_open", "args": {"path": "fox"}}),
        // Must never execute during recovery (would render).
        json!({"seq": 2, "timestamp": 2, "session_id": "default",
               "command": "preview_frame", "args": {"frame": 0}}),
        json!({"seq": 3, "timestamp": 3, "session_id": "default",
               "command": "edit_apply",
               "args": {"edit": {"type": "moveDialogue", "index": 0, "start_frame": 30}}}),
    ];
    let text: Vec<String> = lines.iter().map(Value::to_string).collect();
    std::fs::write(&journal_path, text.join("\n") + "\n").expect("write journal");

    let (mut recovered, report) =
        recover_from_journal(journal_config(&root), &journal_path).expect("recover");
    assert!(report.is_clean(), "report: {report:?}");
    assert_eq!(report.replayed, 2);
    assert_eq!(report.skipped, 1);
    let timeline = recovered
        .dispatch("timeline_summary", &json!({}))
        .expect("timeline");
    assert_eq!(timeline["dialogue"][0]["start_frame"], 30);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn journal_startup_fails_closed_and_missing_journal_is_unreadable() {
    let root = temp_workspace("failclosed");
    // A regular file where the journal's parent directory must
    // be: creating the directory (and thus the journal) fails.
    let blocker = root.join("blocker");
    std::fs::write(&blocker, "not a directory").expect("blocker");
    let mut config = SessionConfig::new(root.clone());
    config.journal_log = Some(blocker.join("journal.jsonl"));
    let err = SessionManager::new(config)
        .err()
        .expect("journal must fail closed");
    assert_eq!(err.code, "journal_log_unwritable");

    let missing = root.join("no-such-journal.jsonl");
    let err = recover_from_journal(journal_config(&root), &missing)
        .err()
        .expect("missing journal");
    assert_eq!(err.code, "journal_unreadable");

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn journal_covers_sim_and_viewport_mutations_not_read_actions() {
    // Wave 17 journal completeness (RM-1566/1600): sim mutating
    // commands and viewport sidecar mutations are journaled;
    // read actions of the same multi-action commands are not.
    let root = temp_workspace("wave17");
    {
        let mut mgr = SessionManager::new(journal_config(&root)).expect("manager");
        mgr.dispatch("project_open", &json!({"path": "fox"}))
            .expect("open");
        let exported = mgr.dispatch("sim_export", &json!({})).expect("sim export");
        mgr.dispatch("sim_import", &json!({"simulation": exported["simulation"]}))
            .expect("sim import");
        // Read actions: not journaled.
        mgr.dispatch("viewport_state", &json!({"action": "get"}))
            .expect("viewport get");
        mgr.dispatch("viewport_bookmark", &json!({"action": "list"}))
            .expect("bookmark list");
        mgr.dispatch("viewport_agent_presence", &json!({}))
            .expect("presence");
        // Mutating actions: journaled.
        mgr.dispatch(
            "viewport_state",
            &json!({"action": "set", "state": {"camera": {"yaw_deg": 30.0}}}),
        )
        .expect("viewport set");
        mgr.dispatch(
            "viewport_bookmark",
            &json!({"action": "add", "name": "hero", "shot": "SH010"}),
        )
        .expect("bookmark add");
        mgr.dispatch("script_run", &json!({"source": "1 + 1;", "dry_run": true}))
            .expect("dry-run script not journaled");
    }
    let entries = journal_lines(&root);
    let commands: Vec<&str> = entries
        .iter()
        .map(|e| e["command"].as_str().expect("command"))
        .collect();
    assert_eq!(
        commands,
        [
            "project_open",
            "sim_import",
            "viewport_state",
            "viewport_bookmark"
        ]
    );

    let journal_path = root.join("journal.jsonl");
    let (mut recovered, report) =
        recover_from_journal(journal_config(&root), &journal_path).expect("recover");
    assert!(report.is_clean(), "report: {report:?}");
    assert_eq!(report.replayed, 4);
    let list = recovered
        .dispatch("viewport_bookmark", &json!({"action": "list"}))
        .expect("recovered bookmarks");
    assert_eq!(list["bookmarks"][0]["name"], "hero");
    let state = recovered
        .dispatch("viewport_state", &json!({"action": "get"}))
        .expect("recovered viewport state");
    assert_eq!(state["state"]["camera"]["yaw_deg"], 30.0);

    let _ = std::fs::remove_dir_all(&root);
}
