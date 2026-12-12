//! Wave 6: the error-code registry covers the codes dispatch
//! actually returns, and `docs/ERROR_CODES.md` mirrors it
//! exactly (RM-0111 / RM-0576).

use std::path::{Path, PathBuf};

use rm_session::{error_code_info, Capabilities, SessionConfig, SessionManager, ERROR_CODES};
use serde_json::json;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manager() -> SessionManager {
    let mut config = SessionConfig::new(repo_root());
    config.force_fallback_adapter = true;
    SessionManager::new(config).expect("manager")
}

fn assert_registered(code: &str, expected: &str) {
    assert_eq!(code, expected);
    assert!(
        error_code_info(code).is_some(),
        "code {code} missing from ERROR_CODES registry"
    );
}

#[test]
fn representative_dispatch_failures_use_registered_codes() {
    let mut mgr = manager();

    let err = mgr
        .dispatch("no_such_command", &json!({}))
        .expect_err("unknown command");
    assert_registered(&err.code, "unknown_tool");

    let err = mgr
        .dispatch("project_open", &json!({}))
        .expect_err("missing path argument");
    assert_registered(&err.code, "invalid_argument");

    let err = mgr
        .dispatch("project_open", &json!({"path": "/etc"}))
        .expect_err("outside workspace");
    assert_registered(&err.code, "path_outside_workspace");

    // Fresh session, nothing open yet.
    let err = mgr
        .dispatch("project_state", &json!({"session_id": "fresh"}))
        .expect_err("no project open");
    assert_registered(&err.code, "no_project_open");

    let mut read_only_config = SessionConfig::new(repo_root());
    read_only_config.capabilities = Capabilities::read_only();
    let mut read_only = SessionManager::new(read_only_config).expect("read-only manager");
    read_only
        .dispatch(
            "project_open",
            &json!({"path": "projects/examples/spinning-cube"}),
        )
        .expect("open is read");
    let err = read_only
        .dispatch(
            "edit_apply",
            &json!({"edit": {"type": "moveDialogue", "index": 0, "start_frame": 1}}),
        )
        .expect_err("edit denied");
    assert_registered(&err.code, "capability_denied");
}

#[test]
fn docs_error_codes_table_matches_registry_exactly() {
    let docs_path = repo_root().join("docs/ERROR_CODES.md");
    let docs = std::fs::read_to_string(&docs_path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", docs_path.display()));
    // Table rows look like: | `code` | meaning | yes |
    let mut rows: Vec<(String, String, bool)> = Vec::new();
    for line in docs.lines() {
        let line = line.trim();
        if !line.starts_with("| `") {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 3, "malformed ERROR_CODES.md row: {line}");
        let code = cells[0].trim_matches('`').to_string();
        let retryable = match cells[2] {
            "yes" => true,
            "no" => false,
            other => panic!("retryable cell for {code} must be yes/no, got {other:?}"),
        };
        rows.push((code, cells[1].to_string(), retryable));
    }
    assert_eq!(
        rows.len(),
        ERROR_CODES.len(),
        "docs/ERROR_CODES.md row count drifted from the registry"
    );
    for (row, entry) in rows.iter().zip(ERROR_CODES.iter()) {
        assert_eq!(row.0, entry.code, "docs/registry code order drifted");
        assert_eq!(
            row.1, entry.meaning,
            "docs meaning for {} drifted from the registry",
            entry.code
        );
        assert_eq!(
            row.2, entry.retryable,
            "docs retryable for {} drifted from the registry",
            entry.code
        );
    }
}
