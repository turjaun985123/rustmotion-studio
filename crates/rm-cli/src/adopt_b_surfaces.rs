//! Adoption Wave 1, Domain B (RMScript RM-3001..4000), D29
//! CLI surface: the 20 cells zeroed in
//! `docs/mega/fix-b-audit.md` because w-b's `cli_parse` was
//! an invented local parser and the real CLI never executed.
//! Each cell here executes a REAL shipped `rustmotion script`
//! verb (`crate::script_cmd::cmd_script`, the same entry the
//! binary dispatches to) in-process on the per-workstream
//! subject shared from `rm_session::adopt_b_surfaces`, and
//! asserts the verb's Ok/Err outcome (plus file side effects
//! where the verb has them: `fmt --write`, package check).
//! Reused verbs differ in subject file, flags, and assertion
//! per workstream. The stdin-driven verbs (`debug`, `repl`,
//! `lsp`) are not executed in-process — they would block on
//! test stdin — so B16 uses `check`+`lint` on the debugger
//! subject instead; that limit is stated in
//! docs/mega/adopt-b-wave1.md.

/// D29 cells adopted here (20, every B workstream).
pub const D29_COUNTED: &[&str] = &[
    "RM-3029", "RM-3079", "RM-3129", "RM-3179", "RM-3229", "RM-3279", "RM-3329", "RM-3379",
    "RM-3429", "RM-3479", "RM-3529", "RM-3579", "RM-3629", "RM-3679", "RM-3729", "RM-3779",
    "RM-3829", "RM-3879", "RM-3929", "RM-3979",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script_cmd::{cmd_script, ScriptCommand};
    use rm_session::adopt_b_surfaces::subject;
    use std::path::PathBuf;

    /// Fresh temp dir per workstream; subject written as
    /// `<ws>.rms`. Returns (dir, file).
    fn fixture(workstream: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "rustmotion-adopt-b-{workstream}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let file = dir.join(format!("{workstream}.rms"));
        std::fs::write(&file, subject(workstream).source).expect("write subject");
        (dir, file)
    }

    fn run_verb(file: PathBuf) -> ScriptCommand {
        ScriptCommand::Run {
            file: Some(file),
            project: None,
            dry_run: true,
            save: false,
            workspace_root: None,
            engine: None,
            capabilities: None,
            max_steps: None,
            deadline_ms: None,
            max_heap_bytes: None,
            package: None,
            registry: None,
        }
    }

    #[test]
    fn d29_adopted_cells_execute_shipped_script_verbs() {
        assert_eq!(D29_COUNTED.len(), 20);
        // RM-3029 B01 `script fmt --write` normalizes grammar
        // indentation in place; the formatted file then checks.
        let (dir, file) = fixture("B01");
        std::fs::write(&file, "fn scale(n) {\nreturn n * 3;\n}\nscale(7);\n").expect("write");
        cmd_script(ScriptCommand::Fmt {
            file: file.clone(),
            write: true,
        })
        .expect("fmt B01");
        let formatted = std::fs::read_to_string(&file).expect("read formatted");
        assert!(formatted.contains("    return n * 3;"), "{formatted}");
        cmd_script(ScriptCommand::Check { file }).expect("check formatted B01");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3079 B02 `script check` accepts the type subject
        // and rejects a truncated constructor call.
        let (dir, file) = fixture("B02");
        cmd_script(ScriptCommand::Check { file: file.clone() }).expect("check B02");
        std::fs::write(&file, "let v = vec3(3,;\n").expect("write broken");
        let err = cmd_script(ScriptCommand::Check { file }).expect_err("broken B02");
        assert_eq!(err.code, 2);
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3129 B03 `script doc <file>` generates the
        // reference for the stdlib subject; missing file errs.
        let (dir, file) = fixture("B03");
        cmd_script(ScriptCommand::Doc { file: Some(file) }).expect("doc B03");
        let err = cmd_script(ScriptCommand::Doc {
            file: Some(dir.join("missing.rms")),
        })
        .expect_err("doc missing file");
        assert_eq!(err.code, 4, "io error code");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3179 B04 `script run --dry-run` collects the six
        // scene edits against the null host.
        let (dir, file) = fixture("B04");
        cmd_script(run_verb(file)).expect("run B04");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3229 B05 `script run --engine interpreter`.
        let (dir, file) = fixture("B05");
        let mut verb = run_verb(file);
        if let ScriptCommand::Run { engine, .. } = &mut verb {
            *engine = Some("interpreter".to_string());
        }
        cmd_script(verb).expect("run B05 interpreter");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3279 B06 `script lint` clean on rig builtins,
        // errors on an unknown call.
        let (dir, file) = fixture("B06");
        cmd_script(ScriptCommand::Lint { file: file.clone() }).expect("lint B06");
        std::fs::write(&file, "two_bone_ik(1, 2, 3); no_such_rig_fn();\n").expect("write");
        let err = cmd_script(ScriptCommand::Lint { file }).expect_err("lint unknown");
        assert_eq!(err.code, 2);
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3329 B07 `script run --capabilities read,query`
        // (asset preflight is pure; no write grant needed).
        let (dir, file) = fixture("B07");
        let mut verb = run_verb(file);
        if let ScriptCommand::Run { capabilities, .. } = &mut verb {
            *capabilities = Some("read,query".to_string());
        }
        cmd_script(verb).expect("run B07");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3379 B08 `script run --dry-run` panel node edit.
        let (dir, file) = fixture("B08");
        cmd_script(run_verb(file)).expect("run B08");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3429 B09 `script run --dry-run` reactive parameter.
        let (dir, file) = fixture("B09");
        cmd_script(run_verb(file)).expect("run B09");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3479 B10 `script run --dry-run` animation event.
        let (dir, file) = fixture("B10");
        cmd_script(run_verb(file)).expect("run B10");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3529 B11 `script run --max-steps` scheduler ticks.
        let (dir, file) = fixture("B11");
        let mut verb = run_verb(file);
        if let ScriptCommand::Run { max_steps, .. } = &mut verb {
            *max_steps = Some(100_000);
        }
        cmd_script(verb).expect("run B11");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3579 B12 `script run --capabilities query` runs
        // the sandbox subject; the same grant refuses a
        // write builtin.
        let (dir, file) = fixture("B12");
        let mut verb = run_verb(file.clone());
        if let ScriptCommand::Run { capabilities, .. } = &mut verb {
            *capabilities = Some("query".to_string());
        }
        cmd_script(verb).expect("run B12 query-only");
        std::fs::write(&file, "add_scene({id: \"x\", duration_frames: 30});\n").expect("write");
        let mut verb = run_verb(file);
        if let ScriptCommand::Run { capabilities, .. } = &mut verb {
            *capabilities = Some("query".to_string());
        }
        let err = cmd_script(verb).expect_err("write denied query-only");
        assert_eq!(err.code, 2);
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3629 B13 `script package check` on a real package
        // directory, then `script run --package` executes its
        // entry (the semver subject).
        let (dir, _file) = fixture("B13");
        let pkg = dir.join("pkg");
        std::fs::create_dir_all(&pkg).expect("pkg dir");
        std::fs::write(
            pkg.join("rmscript-package.json"),
            "{\"name\": \"adopt-b13\", \"version\": \"1.2.3\", \"entry\": \"main.rms\", \"capabilities\": [\"query\"]}",
        )
        .expect("write manifest");
        std::fs::write(pkg.join("main.rms"), subject("B13").source).expect("write entry");
        cmd_script(ScriptCommand::Package {
            action: "check".to_string(),
            dir: pkg.clone(),
            registry: None,
            capabilities: None,
        })
        .expect("package check B13");
        let mut verb = run_verb(PathBuf::new());
        if let ScriptCommand::Run { file, package, .. } = &mut verb {
            *file = None;
            *package = Some(pkg);
        }
        cmd_script(verb).expect("run --package B13");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3679 B14 `script check` + `script lint` on the
        // compiler purity subject.
        let (dir, file) = fixture("B14");
        cmd_script(ScriptCommand::Check { file: file.clone() }).expect("check B14");
        cmd_script(ScriptCommand::Lint { file }).expect("lint B14");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3729 B15 `script profile --json` on the VM loop.
        let (dir, file) = fixture("B15");
        cmd_script(ScriptCommand::Profile {
            file,
            project: None,
            json: true,
            workspace_root: None,
        })
        .expect("profile B15");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3779 B16 `script check` + `script lint` on the
        // debugger subject (debug verb is stdin-driven; see
        // module docs).
        let (dir, file) = fixture("B16");
        cmd_script(ScriptCommand::Check { file: file.clone() }).expect("check B16");
        cmd_script(ScriptCommand::Lint { file }).expect("lint B16");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3829 B17 `script profile` (markdown) on the
        // Bangla-function subject.
        let (dir, file) = fixture("B17");
        cmd_script(ScriptCommand::Profile {
            file,
            project: None,
            json: false,
            workspace_root: None,
        })
        .expect("profile B17");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3879 B18 `script lint` + `script doc` on the
        // language-server subject.
        let (dir, file) = fixture("B18");
        cmd_script(ScriptCommand::Lint { file: file.clone() }).expect("lint B18");
        cmd_script(ScriptCommand::Doc { file: Some(file) }).expect("doc B18");
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3929 B19 `script test` passes the assert subject
        // and fails a broken assert file.
        let (dir, file) = fixture("B19");
        std::fs::write(&file, format!("assert(true);\n{}", subject("B19").source))
            .expect("write test subject");
        cmd_script(ScriptCommand::Test {
            files: vec![file.clone()],
        })
        .expect("test B19");
        std::fs::write(&file, "assert(1 == 2, \"boom\");\n").expect("write failing");
        let err =
            cmd_script(ScriptCommand::Test { files: vec![file] }).expect_err("failing script test");
        assert_eq!(err.code, 2);
        let _ = std::fs::remove_dir_all(&dir);
        // RM-3979 B20 `script run` compatibility subject +
        // `script check`.
        let (dir, file) = fixture("B20");
        cmd_script(ScriptCommand::Check { file: file.clone() }).expect("check B20");
        cmd_script(run_verb(file)).expect("run B20");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
