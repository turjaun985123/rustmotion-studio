//! Wave 6 property/fuzz-ish test: deterministic mutations of a
//! valid Edit JSON, dispatched through `edit_apply`, must never
//! panic and every failure must be a structured error whose
//! code is in the registry. Seeded LCG, no new dependencies.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rm_session::{error_code_info, SessionConfig, SessionManager};
use serde_json::{json, Value};

static COUNTER: AtomicU64 = AtomicU64::new(0);

struct Lcg(u64);

impl Lcg {
    fn next_u64(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 11
    }

    fn below(&mut self, bound: usize) -> usize {
        assert!(bound > 0);
        (self.next_u64() % bound as u64) as usize
    }
}

const INJECT: &[u8] = b"{}[]\":,0123456789.eE+-truefalsn_";

fn mutate(rng: &mut Lcg, original: &[u8]) -> Vec<u8> {
    let mut bytes = original.to_vec();
    if rng.below(8) == 0 {
        let cut = rng.below(bytes.len() + 1);
        bytes.truncate(cut);
        return bytes;
    }
    let mutations = 1 + rng.below(5);
    for _ in 0..mutations {
        if bytes.is_empty() {
            break;
        }
        match rng.below(3) {
            0 => {
                let pos = rng.below(bytes.len());
                bytes[pos] = INJECT[rng.below(INJECT.len())];
            }
            1 => {
                let pos = rng.below(bytes.len() + 1);
                bytes.insert(pos, INJECT[rng.below(INJECT.len())]);
            }
            _ => {
                let pos = rng.below(bytes.len());
                bytes.remove(pos);
            }
        }
    }
    bytes
}

/// Temp workspace with the fox-dialogue project file only, so
/// successful edits validate cheaply (assets reported missing,
/// never decoded) and the repo examples stay untouched.
fn temp_workspace() -> PathBuf {
    let unique = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "rm-session-property-{}-{unique}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    let project_dir = root.join("fox");
    std::fs::create_dir_all(&project_dir).expect("project dir");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../projects/examples/fox-dialogue/project.ron");
    std::fs::copy(&source, project_dir.join("project.ron")).expect("copy project");
    root
}

#[test]
fn mutated_edit_json_never_panics_and_errors_are_registered() {
    let root = temp_workspace();
    let mut config = SessionConfig::new(root.clone());
    config.force_fallback_adapter = true;
    let mut mgr = SessionManager::new(config).expect("manager");
    mgr.dispatch("project_open", &json!({"path": "fox"}))
        .expect("open");

    let base_edit = r#"{"type":"moveDialogue","index":0,"start_frame":30}"#;
    let mut rng = Lcg(0x5eed_ed17_600d);
    let cases = 2_000usize;
    let mut dispatched = 0usize;
    let mut applied = 0usize;
    let mut rejected = 0usize;
    for _ in 0..cases {
        let mutated = mutate(&mut rng, base_edit.as_bytes());
        // Mutations that no longer parse as JSON never reach
        // dispatch in production either (the transport rejects
        // them); only well-formed JSON values are dispatched.
        let Ok(edit) = serde_json::from_slice::<Value>(&mutated) else {
            continue;
        };
        dispatched += 1;
        match mgr.dispatch("edit_apply", &json!({"edit": edit})) {
            Ok(_) => applied += 1,
            Err(error) => {
                rejected += 1;
                assert!(
                    error_code_info(&error.code).is_some(),
                    "unregistered error code {:?} ({}) for mutated edit {}",
                    error.code,
                    error.message,
                    String::from_utf8_lossy(&mutated)
                );
            }
        }
    }
    assert_eq!(applied + rejected, dispatched);
    assert!(dispatched > 0, "mutations must reach dispatch");
    println!(
        "mutated edits: {dispatched} dispatched, {applied} applied, {rejected} rejected, 0 panics"
    );

    // The session is still alive and consistent after the storm.
    let state = mgr
        .dispatch("project_state", &json!({}))
        .expect("state after mutated edits");
    assert_eq!(state["project_name"], "fox-dialogue");

    let _ = std::fs::remove_dir_all(&root);
}
