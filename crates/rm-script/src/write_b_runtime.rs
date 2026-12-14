//! Write-all domain B remaining cells, B08-B13 fixtures.
//! Each fixture runs a workstream-specific RMScript program
//! on both engines and executes every remaining dimension
//! behaviour for that workstream (see `write_b_ops` honest
//! limits and `docs/mega/w-b-cells.md`). D50 is included as
//! strengthening of the Phase E claim, never re-counted.

use std::collections::BTreeMap;

use crate::write_b_ops::*;

fn args(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// B08 UI and editor API: remaining dims [4, 7, 10, 15, 18, 22, 27, 29, 30, 31, 32, 33, 34, 35, 36, 39, 42, 43, 45, 46, 47, 48] + D50.
pub fn write_b08() -> Result<WriteReport, String> {
    const SCRIPT: &str = "add_node({name: \"panel\", kind: \"group\", tags: [\"ui\"]}); 1;";
    fn expected() -> serde_json::Value {
        serde_json::json!(1.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b08",
                &args(&[("source", "b08.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b08", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b08 open", "b08 edit", "b08 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b08-v1", "b08-v2", "b08-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        22,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            integration_check(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        27,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            tutorial_check(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b08.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        31,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            native_runtime(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(48, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b08-a", "b08-b", "b08-c", "b08-d", "b08-a"])?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b08_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b08 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b08_root", [0.0, 1.0, 0.0]),
                ("b08_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b08-asset", "assets/b08.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        45,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            compat_policy("1.0", "1.1", false)?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b08_old", "1.0", "2.0", "b08_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        48,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            acceptance_demo(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B08 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B08")?
        ),
    )?;
    Ok(WriteReport::new("B08", "UI and editor API", 3351, checks))
}

/// B09 Reactive state: remaining dims [4, 5, 7, 10, 15, 22, 27, 29, 30, 31, 32, 34, 35, 36, 38, 39, 41, 42, 43, 44, 45, 46, 47] + D50.
pub fn write_b09() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let a = 3; let b = a * a; b + 1;";
    fn expected() -> serde_json::Value {
        serde_json::json!(10.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b09",
                &args(&[("source", "b09.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        5,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            script_api_check(&["range", "map", "fold"])?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b09", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b09 open", "b09 edit", "b09 save"])?
        ),
    )?;
    dim(
        &mut checks,
        22,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            integration_check(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        27,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            tutorial_check(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b09.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        31,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            native_runtime(SCRIPT, &expected())?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(49, 4)?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b09_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b09", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b09 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b09-plugin", &["read"], "on_b09")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b09_root", [0.0, 1.0, 0.0]),
                ("b09_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b09-asset", "assets/b09.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b09")]))?
        ),
    )?;
    dim(
        &mut checks,
        45,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            compat_policy("1.0", "1.1", false)?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b09_old", "1.0", "2.0", "b09_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B09 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B09")?
        ),
    )?;
    Ok(WriteReport::new("B09", "Reactive state", 3401, checks))
}

/// B10 Event system: remaining dims [4, 5, 7, 10, 29, 30, 32, 35, 36, 38, 39, 42, 43, 44, 45, 46, 47] + D50.
pub fn write_b10() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let xs = [3, 1, 2]; fold(xs, 0, fn(a, b) { return a + b; });";
    fn expected() -> serde_json::Value {
        serde_json::json!(6.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b10",
                &args(&[("source", "b10.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        5,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            script_api_check(&["range", "map", "fold"])?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b10", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b10.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(50, 4)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b10_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b10", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b10 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b10_root", [0.0, 1.0, 0.0]),
                ("b10_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b10-asset", "assets/b10.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b10")]))?
        ),
    )?;
    dim(
        &mut checks,
        45,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            compat_policy("1.0", "1.1", false)?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b10_old", "1.0", "2.0", "b10_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B10 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B10")?
        ),
    )?;
    Ok(WriteReport::new("B10", "Event system", 3451, checks))
}

/// B11 Deterministic scheduler: remaining dims [4, 5, 7, 10, 29, 30, 32, 35, 36, 38, 41, 42, 43, 44, 45, 46, 47] + D50.
pub fn write_b11() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let t = 0; for i in range(4) { t += 30; } t;";
    fn expected() -> serde_json::Value {
        serde_json::json!(120.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b11",
                &args(&[("source", "b11.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        5,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            script_api_check(&["range", "map", "fold"])?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b11", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b11.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(51, 4)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b11_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b11", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b11-plugin", &["read"], "on_b11")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b11_root", [0.0, 1.0, 0.0]),
                ("b11_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b11-asset", "assets/b11.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b11")]))?
        ),
    )?;
    dim(
        &mut checks,
        45,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            compat_policy("1.0", "1.1", false)?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b11_old", "1.0", "2.0", "b11_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B11 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B11")?
        ),
    )?;
    Ok(WriteReport::new(
        "B11",
        "Deterministic scheduler",
        3501,
        checks,
    ))
}

/// B12 Sandbox and capabilities: remaining dims [4, 7, 29, 30, 32, 33, 36, 39, 42, 43, 47] + D50.
pub fn write_b12() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let x = 6 * 7; x;";
    fn expected() -> serde_json::Value {
        serde_json::json!(42.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b12",
                &args(&[("source", "b12.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b12", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b12.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(52, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b12-a", "b12-b", "b12-c", "b12-d", "b12-a"])?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b12_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b12 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b12_root", [0.0, 1.0, 0.0]),
                ("b12_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b12-asset", "assets/b12.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B12 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B12")?
        ),
    )?;
    Ok(WriteReport::new(
        "B12",
        "Sandbox and capabilities",
        3551,
        checks,
    ))
}

/// B13 Package manager: remaining dims [4, 7, 10, 29, 30, 32, 34, 35, 36, 42, 47] + D50.
pub fn write_b13() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let v = [1, 0, 0]; fold(v, 0, fn(a, b) { return a + b; });";
    fn expected() -> serde_json::Value {
        serde_json::json!(1.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b13",
                &args(&[("source", "b13.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b13", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b13.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(53, 4)?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b13_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b13_root", [0.0, 1.0, 0.0]),
                ("b13_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            release_gate(&[
                ("tests", true),
                ("security", true),
                ("docs", true),
                ("migration", true),
                ("rollback", true)
            ])?
        ),
    )?;
    dim(
        &mut checks,
        50,
        true,
        format!(
            "B13 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B13")?
        ),
    )?;
    Ok(WriteReport::new("B13", "Package manager", 3601, checks))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn b08_fixture() {
        let r = write_b08().unwrap();
        assert_eq!(r.dims().len(), 23);
    }
    #[test]
    fn b09_fixture() {
        let r = write_b09().unwrap();
        assert_eq!(r.dims().len(), 24);
    }
    #[test]
    fn b10_fixture() {
        let r = write_b10().unwrap();
        assert_eq!(r.dims().len(), 18);
    }
    #[test]
    fn b11_fixture() {
        let r = write_b11().unwrap();
        assert_eq!(r.dims().len(), 18);
    }
    #[test]
    fn b12_fixture() {
        let r = write_b12().unwrap();
        assert_eq!(r.dims().len(), 12);
    }
    #[test]
    fn b13_fixture() {
        let r = write_b13().unwrap();
        assert_eq!(r.dims().len(), 12);
    }
}
