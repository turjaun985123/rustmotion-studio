//! Write-all domain B remaining cells, B01-B07 fixtures.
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

/// B01 Language grammar: remaining dims [4, 7, 15, 18, 19, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47] + D50.
pub fn write_b01() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let xs = map([1, 2, 3], fn(x) { return x * x; }); fold(xs, 0, fn(a, b) { return a + b; });";
    fn expected() -> serde_json::Value {
        serde_json::json!(14.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b01",
                &args(&[("source", "b01.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b01", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b01 open", "b01 edit", "b01 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b01-v1", "b01-v2", "b01-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        19,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            diff_merge(
                &args(&[("name", "b01")]),
                &args(&[("name", "b01"), ("left", "1")]),
                &args(&[("name", "b01"), ("right", "2")])
            )?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b01.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(41, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b01-a", "b01-b", "b01-c", "b01-d", "b01-a"])?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b01_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b01", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b01 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        40,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            concurrency_cas()?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b01-plugin", &["read"], "on_b01")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b01_root", [0.0, 1.0, 0.0]),
                ("b01_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b01-asset", "assets/b01.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b01")]))?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b01_old", "1.0", "2.0", "b01_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B01 {} output={output} edits={edits} instructions={instructions}",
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
            "B01 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B01")?
        ),
    )?;
    Ok(WriteReport::new("B01", "Language grammar", 3001, checks))
}

/// B02 Type system: remaining dims [4, 7, 14, 15, 18, 19, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 42, 43, 44, 47] + D50.
pub fn write_b02() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let v = vec3(3, 4, 0); [length(v), frames(2s, 30)];";
    fn expected() -> serde_json::Value {
        serde_json::json!([5.0, 60.0])
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b02",
                &args(&[("source", "b02.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b02", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        14,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            capability_boundary(&["read", "query"])?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b02 open", "b02 edit", "b02 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b02-v1", "b02-v2", "b02-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        19,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            diff_merge(
                &args(&[("name", "b02")]),
                &args(&[("name", "b02"), ("left", "1")]),
                &args(&[("name", "b02"), ("right", "2")])
            )?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b02.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(42, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b02-a", "b02-b", "b02-c", "b02-d", "b02-a"])?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b02_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b02", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b02 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        40,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            concurrency_cas()?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b02-plugin", &["read"], "on_b02")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b02_root", [0.0, 1.0, 0.0]),
                ("b02_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b02-asset", "assets/b02.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b02")]))?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B02 {} output={output} edits={edits} instructions={instructions}",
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
            "B02 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B02")?
        ),
    )?;
    Ok(WriteReport::new("B02", "Type system", 3051, checks))
}

/// B03 Standard library: remaining dims [4, 7, 10, 15, 18, 19, 29, 30, 32, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47] + D50.
pub fn write_b03() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let নাম = \"শিয়াল\"; \"আমি ${নাম}\";";
    fn expected() -> serde_json::Value {
        serde_json::json!("\u{0986}\u{09ae}\u{09bf} \u{09b6}\u{09bf}\u{09df}\u{09be}\u{09b2}")
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b03",
                &args(&[("source", "b03.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b03", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b03 open", "b03 edit", "b03 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b03-v1", "b03-v2", "b03-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        19,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            diff_merge(
                &args(&[("name", "b03")]),
                &args(&[("name", "b03"), ("left", "1")]),
                &args(&[("name", "b03"), ("right", "2")])
            )?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b03.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(43, 4)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b03_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b03", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b03 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        40,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            concurrency_cas()?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b03-plugin", &["read"], "on_b03")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b03_root", [0.0, 1.0, 0.0]),
                ("b03_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b03-asset", "assets/b03.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b03")]))?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b03_old", "1.0", "2.0", "b03_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B03 {} output={output} edits={edits} instructions={instructions}",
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
            "B03 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B03")?
        ),
    )?;
    Ok(WriteReport::new("B03", "Standard library", 3101, checks))
}

/// B04 Scene API: remaining dims [7, 29, 30, 32, 33, 35, 36, 39, 41, 42, 46, 47] + D50.
pub fn write_b04() -> Result<WriteReport, String> {
    const SCRIPT: &str = "add_scene({id: \"forest\", duration_frames: 90}); add_node({name: \"tower\", kind: \"mesh\"}); 2;";
    fn expected() -> serde_json::Value {
        serde_json::json!(2.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b04", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b04.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(44, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b04-a", "b04-b", "b04-c", "b04-d", "b04-a"])?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b04_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b04 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b04-plugin", &["read"], "on_b04")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b04_root", [0.0, 1.0, 0.0]),
                ("b04_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b04_old", "1.0", "2.0", "b04_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B04 {} output={output} edits={edits} instructions={instructions}",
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
            "B04 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B04")?
        ),
    )?;
    Ok(WriteReport::new("B04", "Scene API", 3151, checks))
}

/// B05 Animation API: remaining dims [4, 7, 10, 15, 18, 29, 30, 32, 35, 36, 38, 39, 40, 41, 42, 43, 44, 46, 47] + D50.
pub fn write_b05() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let total = 0; for i in range(5) { total += i * 2; } total;";
    fn expected() -> serde_json::Value {
        serde_json::json!(20.0)
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b05",
                &args(&[("source", "b05.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b05", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b05 open", "b05 edit", "b05 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b05-v1", "b05-v2", "b05-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b05.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(45, 4)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b05_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b05", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b05 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        40,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            concurrency_cas()?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b05-plugin", &["read"], "on_b05")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b05_root", [0.0, 1.0, 0.0]),
                ("b05_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b05-asset", "assets/b05.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b05")]))?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b05_old", "1.0", "2.0", "b05_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B05 {} output={output} edits={edits} instructions={instructions}",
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
            "B05 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B05")?
        ),
    )?;
    Ok(WriteReport::new("B05", "Animation API", 3201, checks))
}

/// B06 Rigging API: remaining dims [4, 7, 10, 15, 18, 20, 29, 30, 32, 33, 35, 36, 38, 39, 41, 42, 43, 44, 46, 47] + D50.
pub fn write_b06() -> Result<WriteReport, String> {
    const SCRIPT: &str = "let rec = {b: 2, a: 1}; keys(rec);";
    fn expected() -> serde_json::Value {
        serde_json::json!(["a", "b"])
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b06",
                &args(&[("source", "b06.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b06", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        10,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            error_taxonomy("RMS-BUDGET")?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b06 open", "b06 edit", "b06 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b06-v1", "b06-v2", "b06-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        20,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            version_migration((1, 0), (1, 1))?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b06.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(46, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b06-a", "b06-b", "b06-c", "b06-d", "b06-a"])?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b06_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b06", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b06 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b06-plugin", &["read"], "on_b06")?
        ),
    )?;
    dim(
        &mut checks,
        42,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            dcc_exchange(&[
                ("b06_root", [0.0, 1.0, 0.0]),
                ("b06_child", [1.0, 0.0, 0.0])
            ])?
        ),
    )?;
    dim(
        &mut checks,
        43,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            asset_pipeline(&[("b06-asset", "assets/b06.png", "CC0")])?
        ),
    )?;
    dim(
        &mut checks,
        44,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            privacy_redact(&args(&[("count", "1"), ("token", "secret-b06")]))?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b06_old", "1.0", "2.0", "b06_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B06 {} output={output} edits={edits} instructions={instructions}",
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
            "B06 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B06")?
        ),
    )?;
    Ok(WriteReport::new("B06", "Rigging API", 3251, checks))
}

/// B07 Asset API: remaining dims [4, 7, 15, 18, 29, 30, 32, 33, 34, 35, 36, 38, 39, 40, 41, 46, 47] + D50.
pub fn write_b07() -> Result<WriteReport, String> {
    const SCRIPT: &str = "add_scene({id: \"assets\", duration_frames: 30}); \"ready\";";
    fn expected() -> serde_json::Value {
        serde_json::json!("ready")
    }
    let (output, edits, instructions) = run_both(SCRIPT, &expected())?;
    let mut checks = Vec::new();
    dim(
        &mut checks,
        4,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            session_command(
                "script_run_b07",
                &args(&[("source", "b07.rms")]),
                &["source"]
            )?
        ),
    )?;
    dim(
        &mut checks,
        7,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            mcp_tool_check("script_b07", &["source"], true)?
        ),
    )?;
    dim(
        &mut checks,
        15,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            audit_chain(&["b07 open", "b07 edit", "b07 save"])?
        ),
    )?;
    dim(
        &mut checks,
        18,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            undo_journal(&["b07-v1", "b07-v2", "b07-v3"])?
        ),
    )?;
    dim(
        &mut checks,
        29,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            cli_parse(&["run", "b07.rms", "--json"])?
        ),
    )?;
    dim(
        &mut checks,
        30,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            web_tier(false, true)?
        ),
    )?;
    dim(
        &mut checks,
        32,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            distributed_dispatch(47, 4)?
        ),
    )?;
    dim(
        &mut checks,
        33,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            bounded_cache(3, &["b07-a", "b07-b", "b07-c", "b07-d", "b07-a"])?
        ),
    )?;
    dim(
        &mut checks,
        34,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            low_resource(512, false)?
        ),
    )?;
    dim(
        &mut checks,
        35,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            quality_tiers()?
        ),
    )?;
    dim(
        &mut checks,
        36,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            telemetry_event(true, "b07_run", &args(&[("count", "1"), ("engine", "vm")]))?
        ),
    )?;
    dim(
        &mut checks,
        38,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            approval_gate("export b07", 10, true)?
        ),
    )?;
    dim(
        &mut checks,
        39,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            backup_restore("b07 snapshot payload")?
        ),
    )?;
    dim(
        &mut checks,
        40,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            concurrency_cas()?
        ),
    )?;
    dim(
        &mut checks,
        41,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            plugin_boundary("b07-plugin", &["read"], "on_b07")?
        ),
    )?;
    dim(
        &mut checks,
        46,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
            deprecation("b07_old", "1.0", "2.0", "b07_new")?
        ),
    )?;
    dim(
        &mut checks,
        47,
        true,
        format!(
            "B07 {} output={output} edits={edits} instructions={instructions}",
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
            "B07 {} output={output} edits={edits} instructions={instructions}",
            runbook("rmscript-maintainer", "B07")?
        ),
    )?;
    Ok(WriteReport::new("B07", "Asset API", 3301, checks))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn b01_fixture() {
        let r = write_b01().unwrap();
        assert_eq!(r.dims().len(), 22);
    }
    #[test]
    fn b02_fixture() {
        let r = write_b02().unwrap();
        assert_eq!(r.dims().len(), 22);
    }
    #[test]
    fn b03_fixture() {
        let r = write_b03().unwrap();
        assert_eq!(r.dims().len(), 21);
    }
    #[test]
    fn b04_fixture() {
        let r = write_b04().unwrap();
        assert_eq!(r.dims().len(), 13);
    }
    #[test]
    fn b05_fixture() {
        let r = write_b05().unwrap();
        assert_eq!(r.dims().len(), 20);
    }
    #[test]
    fn b06_fixture() {
        let r = write_b06().unwrap();
        assert_eq!(r.dims().len(), 21);
    }
    #[test]
    fn b07_fixture() {
        let r = write_b07().unwrap();
        assert_eq!(r.dims().len(), 18);
    }
}
