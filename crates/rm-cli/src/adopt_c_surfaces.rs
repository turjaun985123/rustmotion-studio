//! Adoption Wave 1 Domain C D29: shipped CLI verbs executed
//! as the real `rustmotion` binary (CARGO_BIN_EXE), cases
//! from rm-session's CLI_CASES table.

#[cfg(test)]
mod tests {
    use rm_session::adopt_c_surfaces::CLI_CASES;
    use serde_json::Value;

    #[test]
    fn d29_cli_verbs_per_workstream() {
        let binary = env!("CARGO_BIN_EXE_rustmotion");
        let repo_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for case in CLI_CASES {
            let output = std::process::Command::new(binary)
                .args(case.argv)
                .current_dir(&repo_root)
                .output()
                .unwrap_or_else(|e| panic!("{} D29 spawn: {e}", case.workstream));
            assert!(
                output.status.success(),
                "{} D29 {:?} exit {:?}: {}",
                case.workstream,
                case.argv,
                output.status.code(),
                String::from_utf8_lossy(&output.stderr)
            );
            let stdout = String::from_utf8_lossy(&output.stdout);
            let first = stdout.lines().next().unwrap_or("");
            let value: Value = serde_json::from_str(first).unwrap_or_else(|e| {
                panic!("{} D29 stdout not JSON ({e}): {first}", case.workstream)
            });
            (case.check)(&value);
        }
    }
}
