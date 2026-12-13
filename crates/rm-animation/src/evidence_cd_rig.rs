//! Phase E writer 2: per-workstream evidence, domain D
//! (rigging/animation/simulation, D01..D20, RM-5001..RM-6000).
//!
//! Concrete evidence records for dimensions D01 outcome, D02
//! model, D03 identity, D09 validation, D10 errors, D12 cost
//! model (labelled, never measured), D26 docs, D27 tutorial and
//! D50 ownership/runbook, each referencing real code already in
//! the tree. Golden producers are specs as data only.
//!
//! Honesty: code-exists evidence, 0 cells closed. This module is
//! not wired into `lib.rs` by this slice (new-files-only law);
//! the integrator declares it and CI judges it. No measured
//! performance or look-quality claim is made anywhere here.

/// One error-taxonomy entry (dimension D10). Codes that exist in
/// `docs/ERROR_CODES.md` / module issue enums are referenced as-is;
/// any other code is a *proposed* subcode for integrator
/// registration, never claimed as already registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdErrorSpec {
    pub code: &'static str,
    pub hint: &'static str,
    pub retryable: bool,
}

/// Performance budget (dimension D12). The only kind this pack may
/// carry is a labelled cost model: no measured frame/GPU number is
/// stated anywhere in these records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdCostKind {
    ModelNotMeasured,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdCostModel {
    pub kind: CdCostKind,
    pub unit: &'static str,
    pub formula: &'static str,
    pub target: &'static str,
}

/// Golden-producer specification as data (feeds dimension D23 at
/// integration; this pack produces no fixture and claims none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdGoldenState {
    /// Spec only: producer not run for this workstream yet.
    SpecOnly,
    /// Image/look judgement owed by a human or real hardware.
    AwaitingVerdict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdGoldenProducer {
    pub id: &'static str,
    pub producer_path: &'static str,
    pub producer_symbol: &'static str,
    pub fixture: &'static str,
    pub tolerance: &'static str,
    pub state: CdGoldenState,
}

/// Per-workstream evidence record for dimensions
/// D01/D02/D03/D09/D10/D12/D26/D27/D50. `owner_person` is `None`
/// by construction: naming owners is a human decision (D50 is
/// therefore partial, never closed by this pack).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CdEvidence {
    pub ws: &'static str,
    pub title: &'static str,
    /// First RM cell of the workstream range.
    pub cell_base: u32,
    /// D01 outcome (one paragraph in docs/mega/e-cd-evidence.md).
    pub outcome: &'static str,
    pub non_goals: &'static str,
    pub target_user: &'static str,
    /// D02 model/schema: real code path + symbol.
    pub model_path: &'static str,
    pub model_symbol: &'static str,
    /// D03 stable identity/reference rule.
    pub identity_rule: &'static str,
    /// D09 validation/preflight: real code path + symbol + check.
    pub validation_path: &'static str,
    pub validation_symbol: &'static str,
    pub validation_check: &'static str,
    /// D10 error taxonomy (at least two entries).
    pub errors: &'static [CdErrorSpec],
    /// D12 labelled cost model.
    pub cost: CdCostModel,
    /// D26 documentation reference (existing doc).
    pub docs_ref: &'static str,
    /// D27 tutorial: runnable steps against the real symbols.
    pub tutorial_steps: &'static [&'static str],
    /// D50 ownership/runbook (role only; person unnamed).
    pub owner_role: &'static str,
    pub owner_person: Option<&'static str>,
    pub runbook_steps: &'static [&'static str],
    pub golden: CdGoldenProducer,
}

/// Dimensions this pack evidences per workstream, in order.
pub const CD_CLAIMED_DIMENSIONS: [u32; 9] = [1, 2, 3, 9, 10, 12, 26, 27, 50];

impl CdEvidence {
    /// RM cell number for a 1-based dimension in this workstream.
    pub fn cell(&self, dimension: u32) -> u32 {
        self.cell_base + dimension - 1
    }

    /// The nine claimed cells (code-exists evidence, 0 closed).
    pub fn claimed_cells(&self) -> [u32; 9] {
        let mut out = [0u32; 9];
        let mut i = 0;
        while i < CD_CLAIMED_DIMENSIONS.len() {
            out[i] = self.cell(CD_CLAIMED_DIMENSIONS[i]);
            i += 1;
        }
        out
    }
}

/// Structural validation of an evidence table. Returns one string
/// per problem; empty means the table is internally honest
/// (complete fields, sequential cell bases, labelled cost models,
/// unnamed owners, spec-only goldens).
pub fn validate_cd_evidence(records: &[CdEvidence], first_base: u32) -> Vec<String> {
    let mut problems = Vec::new();
    if records.len() != 20 {
        problems.push(format!("expected 20 workstreams, got {}", records.len()));
    }
    for (i, r) in records.iter().enumerate() {
        let want_base = first_base + (i as u32) * 50;
        if r.cell_base != want_base {
            problems.push(format!(
                "{} cell_base {} != {}",
                r.ws, r.cell_base, want_base
            ));
        }
        for (field, value) in [
            ("title", r.title),
            ("outcome", r.outcome),
            ("non_goals", r.non_goals),
            ("target_user", r.target_user),
            ("identity_rule", r.identity_rule),
            ("validation_check", r.validation_check),
            ("docs_ref", r.docs_ref),
            ("owner_role", r.owner_role),
        ] {
            if value.trim().is_empty() {
                problems.push(format!("{} empty {}", r.ws, field));
            }
        }
        for path in [r.model_path, r.validation_path, r.golden.producer_path] {
            if !path.starts_with("crates/") || !path.ends_with(".rs") {
                problems.push(format!("{} bad code path {}", r.ws, path));
            }
        }
        if !r.docs_ref.starts_with("docs/") {
            problems.push(format!("{} docs_ref not under docs/", r.ws));
        }
        if r.errors.len() < 2 {
            problems.push(format!("{} needs >=2 error specs", r.ws));
        }
        for e in r.errors {
            if e.code.is_empty() || e.hint.trim().is_empty() {
                problems.push(format!("{} error spec incomplete", r.ws));
            }
        }
        if r.cost.kind != CdCostKind::ModelNotMeasured {
            problems.push(format!("{} cost model not labelled", r.ws));
        }
        if r.tutorial_steps.len() < 3 || r.runbook_steps.len() < 3 {
            problems.push(format!("{} tutorial/runbook too short", r.ws));
        }
        if r.owner_person.is_some() {
            problems.push(format!("{} owner person invented", r.ws));
        }
        if r.golden.id.is_empty() || r.golden.tolerance.trim().is_empty() {
            problems.push(format!("{} golden spec incomplete", r.ws));
        }
        if records[..i]
            .iter()
            .any(|p| p.ws == r.ws || p.golden.id == r.golden.id)
        {
            problems.push(format!("{} duplicate ws/golden id", r.ws));
        }
    }
    problems
}

pub const CD_RIG_EVIDENCE: &[CdEvidence] = &[
    CdEvidence {
        ws: "D01",
        title: "Skeleton model",
        cell_base: 5001,
        outcome: "Bones, joints, bind poses and stable IDs durable across import/export.",
        non_goals: "Not mesh deformation (D02) or control rigs (D03).",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_skeleton.rs",
        model_symbol: "PackSkeleton",
        identity_rule: "Bone id stable across import/export; remap_ids records migration, names/roles never identity.",
        validation_path: "crates/rm-character/src/pack_skeleton.rs",
        validation_symbol: "PackSkeleton::validate",
        validation_check: "duplicate id/role, parent order, depth, non-unit rotation",
        errors: &[
            CdErrorSpec {
                code: "SKEL_DUPLICATE_ID",
                hint: "rename/remap one bone id; ids are never reused",
                retryable: false,
            },
            CdErrorSpec {
                code: "SKEL_PARENT_ORDER",
                hint: "order parents before children or remap",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "bones",
            formula: "O(b) validate + FK; MAX_BONES/MAX_DEPTH caps",
            target: "cost model only: bone count bounded, ms not claimed",
        },
        docs_ref: "docs/RIGGING.md",
        tutorial_steps: &[
            "Build humanoid_template skeleton",
            "Validate and read SkeletonIssue codes",
            "Remap ids and verify content_hash changes only as recorded",
        ],
        owner_role: "rig/skeleton owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Reproduce with round-trip fixture before importer changes",
            "Check schema PACK_SKELETON_SCHEMA version first",
            "Escalate role loss to retarget (D06) owner",
        ],
        golden: CdGoldenProducer {
            id: "d01-skeleton-roundtrip",
            producer_path: "crates/rm-character/src/pack_skeleton.rs",
            producer_symbol: "humanoid_template",
            fixture: "skeleton hash + remap fixture",
            tolerance: "exact hash",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D02",
        title: "Skinning",
        cell_base: 5051,
        outcome: "Linear and dual-quaternion skinning deterministic and validated.",
        non_goals: "Not weight painting UI (editor domain).",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_skinning.rs",
        model_symbol: "VertexWeights",
        identity_rule: "Vertex identity is mesh vertex index; influences keyed by bone id, capped at MAX_INFLUENCES.",
        validation_path: "crates/rm-character/src/pack_skinning.rs",
        validation_symbol: "VertexWeights::normalize",
        validation_check: "sum-to-one, negative weight, empty vertex, influence cap",
        errors: &[
            CdErrorSpec {
                code: "SKIN_SUM_NOT_ONE",
                hint: "normalize weights or repaint the vertex",
                retryable: false,
            },
            CdErrorSpec {
                code: "SKIN_TOO_MANY_INFLUENCES",
                hint: "prune weakest influences to the cap",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "vertices",
            formula: "O(v x influences) LBS/DQS model",
            target: "cost model only: influences per vertex is the unit",
        },
        docs_ref: "docs/CHARACTER.md",
        tutorial_steps: &[
            "Normalize VertexWeights and check total",
            "Skin a point with LBS and DQS",
            "Read influence_stats for a painted mesh",
        ],
        owner_role: "rig/skinning owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Compare candy-wrapper metric before changing solver",
            "DQS is rigid-only; label limits",
            "Escalate unweighted vertices to preflight (D20)",
        ],
        golden: CdGoldenProducer {
            id: "d02-skin-poses",
            producer_path: "crates/rm-character/src/pack_skinning.rs",
            producer_symbol: "skin_point_lbs",
            fixture: "golden pose point set LBS vs DQS",
            tolerance: "1e-6 per point",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D03",
        title: "Rig builder and control rigs",
        cell_base: 5101,
        outcome: "Reusable control rigs composed and inspected without DCC dependency.",
        non_goals: "Not a full animation authoring UI.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_control_rig.rs",
        model_symbol: "PackControlRig",
        identity_rule: "Control id + role identify a control; IK chain bindings reference bone ids, not names.",
        validation_path: "crates/rm-character/src/pack_control_rig.rs",
        validation_symbol: "PackControlRig::validate",
        validation_check: "duplicate control, unknown target/pole, blend range",
        errors: &[
            CdErrorSpec {
                code: "CTRL_DUPLICATE",
                hint: "rename one control; ids are unique per rig",
                retryable: false,
            },
            CdErrorSpec {
                code: "CTRL_UNKNOWN_TARGET",
                hint: "bind to an existing bone/control id",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "controls",
            formula: "O(c) validate/compose model",
            target: "cost model only: control count bounded",
        },
        docs_ref: "docs/RIGGING.md",
        tutorial_steps: &[
            "Compose biped template controls",
            "Validate picker shapes and IK bindings",
            "Blend FK/IK and snap between them",
        ],
        owner_role: "rig/control owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Check composition order before solver debugging",
            "Space-switch errors name the control id",
            "Escalate template gaps as scope, not silent defaults",
        ],
        golden: CdGoldenProducer {
            id: "d03-rig-builder",
            producer_path: "crates/rm-character/src/pack_control_rig.rs",
            producer_symbol: "PackControlRig::compose",
            fixture: "biped/quadruped composition report",
            tolerance: "exact control list",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D04",
        title: "Auto-rigging",
        cell_base: 5151,
        outcome: "Humanoid meshes auto-rigged with confidence and repair guidance.",
        non_goals: "Not creature/quadruped auto-rigging guarantees.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_autorig.rs",
        model_symbol: "fit_humanoid",
        identity_rule: "Fitted joint identity is skeleton role; confidence travels with the joint, never dropped.",
        validation_path: "crates/rm-character/src/pack_autorig.rs",
        validation_symbol: "MeshBounds::is_valid",
        validation_check: "invalid bounds rejection, symmetry error, per-joint confidence",
        errors: &[
            CdErrorSpec {
                code: "asset_error",
                hint: "mesh bounds invalid; check Y-up humanoid assumption",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "landmarks outside mesh bounds",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "joints",
            formula: "O(j) fit from bounds/landmarks model",
            target: "cost model only: joint count, no ms claimed",
        },
        docs_ref: "docs/RIGGING.md",
        tutorial_steps: &[
            "Fit humanoid from MeshBounds + Landmarks",
            "Read per-joint confidence and repair guidance",
            "Seed weights with distance falloff",
        ],
        owner_role: "rig/autorig owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Low-confidence joints need human repair, never auto-accept",
            "Check symmetry error before weight seeding",
            "Escalate non-humanoid meshes as out of scope",
        ],
        golden: CdGoldenProducer {
            id: "d04-autorig-acceptance",
            producer_path: "crates/rm-character/src/pack_autorig.rs",
            producer_symbol: "fit_humanoid",
            fixture: "bounds fixture joint positions+confidence",
            tolerance: "1e-4 positions; confidence exact buckets",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D05",
        title: "IK and constraints",
        cell_base: 5201,
        outcome: "IK, pole vectors, limits, foot planting and constraints solve predictably.",
        non_goals: "Not full-body IK research solver.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_ik.rs",
        model_symbol: "solve_two_bone",
        identity_rule: "Chain identity is ordered bone-id list; constraint stack order is explicit data.",
        validation_path: "crates/rm-animation/src/pack_ik.rs",
        validation_symbol: "constraint_order",
        validation_check: "cycle detection, joint limits, bounded iterations",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "IK target unreachable within chain length/limits",
                retryable: false,
            },
            CdErrorSpec {
                code: "project_error",
                hint: "constraint cycle; break the named loop",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "chains",
            formula: "bounded FABRIK/CCD iterations per chain",
            target: "cost model only: iteration cap is the budget",
        },
        docs_ref: "docs/CHARACTER_ANIMATION.md",
        tutorial_steps: &[
            "Solve two-bone IK with a pole vector",
            "Run FABRIK/CCD and compare residuals",
            "Plant a foot and check pelvis drop",
        ],
        owner_role: "anim/ik owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Residual first: solver vs limits vs target",
            "Cycle reports name the constraint loop",
            "Escalate foot-slide to locomotion (D09)",
        ],
        golden: CdGoldenProducer {
            id: "d05-ik-regression",
            producer_path: "crates/rm-animation/src/pack_ik.rs",
            producer_symbol: "solve_fabrik",
            fixture: "chain target/residual table",
            tolerance: "residual < 1e-4 model units",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D06",
        title: "Retargeting",
        cell_base: 5251,
        outcome: "Animation moves between proportionally different rigs without silent drift.",
        non_goals: "Not motion-capture cleanup.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_retarget.rs",
        model_symbol: "build_role_map",
        identity_rule: "Retarget identity is role map (source bone id -> role -> target bone id); unmapped bones reported.",
        validation_path: "crates/rm-character/src/pack_retarget.rs",
        validation_symbol: "detect_role",
        validation_check: "role detection, unmapped report, drift/foot-slide metrics",
        errors: &[
            CdErrorSpec {
                code: "CHAR_RETARGET_UNMAPPED",
                hint: "map or explicitly drop the named bones",
                retryable: false,
            },
            CdErrorSpec {
                code: "CHAR_FOOT_SLIDE",
                hint: "adjust root scaling/stride; slide metric attached",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "bones",
            formula: "O(b) rotation transfer model",
            target: "cost model only: mapped-bone count",
        },
        docs_ref: "docs/CHARACTER_ANIMATION.md",
        tutorial_steps: &[
            "Detect roles from bone names",
            "Build role map and read unmapped report",
            "Transfer rotation and check drift_report",
        ],
        owner_role: "anim/retarget owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Unmapped bones are never silently dropped",
            "Compare pose hashes before/after transfer",
            "Escalate name-convention gaps as interoperability scope",
        ],
        golden: CdGoldenProducer {
            id: "d06-retarget-poses",
            producer_path: "crates/rm-character/src/pack_retarget.rs",
            producer_symbol: "transfer_rotation",
            fixture: "pose hash + drift table",
            tolerance: "exact hash; drift bounded",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D07",
        title: "Facial rig",
        cell_base: 5301,
        outcome: "Jaw, eyes, brows, lids and blend shapes first-class and editable.",
        non_goals: "Not photoreal face capture.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-character/src/pack_facial.rs",
        model_symbol: "standard_channels",
        identity_rule: "Channel identity is channel name from standard set; presets are named channel vectors.",
        validation_path: "crates/rm-character/src/pack_facial.rs",
        validation_symbol: "FacialPose::blend",
        validation_check: "duplicate/unknown channel, clamp, symmetry/asymmetry",
        errors: &[
            CdErrorSpec {
                code: "FACE_DUPLICATE_CHANNEL",
                hint: "keep one definition per channel name",
                retryable: false,
            },
            CdErrorSpec {
                code: "FACE_MISSING_CORE",
                hint: "add the missing core channels listed",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "channels",
            formula: "O(ch) pose blend model",
            target: "cost model only: channel count",
        },
        docs_ref: "docs/CHARACTER.md",
        tutorial_steps: &[
            "List standard_channels and core set",
            "Apply expression_preset and symmetrize",
            "Check gaze/lid-follow and seeded blink",
        ],
        owner_role: "rig/facial owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Asymmetry metric before preset changes",
            "Seeded blink/saccade reproduce by seed",
            "Escalate look verdicts to human eyes",
        ],
        golden: CdGoldenProducer {
            id: "d07-facial-fixture",
            producer_path: "crates/rm-character/src/pack_facial.rs",
            producer_symbol: "expression_preset",
            fixture: "preset channel vectors",
            tolerance: "exact values",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D08",
        title: "Lip-sync and visemes",
        cell_base: 5351,
        outcome: "Audio/subtitle timing drives coherent mouth shapes, Bangla included.",
        non_goals: "Not speech recognition; cue/phoneme track is input.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_viseme.rs",
        model_symbol: "cue_to_viseme_track",
        identity_rule: "Cue identity is (start,end,text hash); viseme keys keyed by time, coarticulation sampled deterministically.",
        validation_path: "crates/rm-animation/src/pack_viseme.rs",
        validation_symbol: "segment_bangla",
        validation_check: "Bangla conjunct segmentation, matra visemes, cue timing",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "cue end must be after start",
                retryable: false,
            },
            CdErrorSpec {
                code: "parse_error",
                hint: "subtitle cue text could not be segmented",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "cues",
            formula: "O(cues x graphemes) segmentation model",
            target: "cost model only: cue count, no realtime claim",
        },
        docs_ref: "docs/SUBTITLES.md",
        tutorial_steps: &[
            "Segment a Bangla conjunct word",
            "Map matra/letter to visemes",
            "Build cue_to_viseme_track and sample_mouth",
        ],
        owner_role: "anim/lipsync owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "English grapheme visemes are approximate; prefer phoneme track",
            "Bangla fixtures must include conjuncts+matras",
            "Escalate timing drift to timeline (D11)",
        ],
        golden: CdGoldenProducer {
            id: "d08-lipsync-clips",
            producer_path: "crates/rm-animation/src/pack_viseme.rs",
            producer_symbol: "visemes_for_bangla",
            fixture: "Bangla+EN viseme key tables",
            tolerance: "exact keys/times",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D09",
        title: "Locomotion",
        cell_base: 5401,
        outcome: "Idle, walk, run, turn, stop and root motion as a production set.",
        non_goals: "Not navigation/pathfinding.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_locomotion.rs",
        model_symbol: "GaitClip",
        identity_rule: "Gait identity is clip id + phase; footsteps keyed by distance-driven phase, not wall time.",
        validation_path: "crates/rm-animation/src/pack_locomotion.rs",
        validation_symbol: "blend_weights",
        validation_check: "speed/stride matching, skate metric, slope adjust",
        errors: &[
            CdErrorSpec {
                code: "CHAR_FOOT_SLIDE",
                hint: "match playback_rate to stride/speed",
                retryable: false,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "gait speed/stride must be positive",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "agents",
            formula: "O(1) blend/phase per agent model",
            target: "cost model only: per-agent constant",
        },
        docs_ref: "docs/CHARACTER_ANIMATION.md",
        tutorial_steps: &[
            "Blend idle/walk/run by speed",
            "Advance phase by distance and read footsteps",
            "Turn in place and check root motion",
        ],
        owner_role: "anim/locomotion owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Skate metric before clip edits",
            "Slope adjust checked on incline fixture",
            "Escalate crowd scale to D14 budget",
        ],
        golden: CdGoldenProducer {
            id: "d09-locomotion-scene",
            producer_path: "crates/rm-animation/src/pack_locomotion.rs",
            producer_symbol: "advance_phase",
            fixture: "phase/footstep table at speeds",
            tolerance: "exact footsteps for distance",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D10",
        title: "State machines",
        cell_base: 5451,
        outcome: "Character states, transitions and blend trees inspectable and deterministic.",
        non_goals: "Not behaviour-tree AI.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_state.rs",
        model_symbol: "PackStateMachine",
        identity_rule: "State/transition identity is name within machine; trace records (from,to,trigger) exactly.",
        validation_path: "crates/rm-animation/src/pack_state.rs",
        validation_symbol: "validate_machine",
        validation_check: "unknown entry/from/to/parameter, unreachable, bad crossfade",
        errors: &[
            CdErrorSpec {
                code: "SM_UNKNOWN_ENTRY",
                hint: "set entry to an existing state",
                retryable: false,
            },
            CdErrorSpec {
                code: "SM_UNREACHABLE_STATE",
                hint: "connect or remove the unreachable state",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "states",
            formula: "O(s+t) validate; O(t) step model",
            target: "cost model only: transition count",
        },
        docs_ref: "docs/CHARACTER_ANIMATION.md",
        tutorial_steps: &[
            "Build locomotion preset machine",
            "Step with parameters/triggers and read trace",
            "Validate and fix unreachable state",
        ],
        owner_role: "anim/state owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Trace fixture before transition edits",
            "Exit-time/priority conflicts named in trace",
            "Escalate blend-tree gaps separately from transitions",
        ],
        golden: CdGoldenProducer {
            id: "d10-state-traces",
            producer_path: "crates/rm-animation/src/pack_state.rs",
            producer_symbol: "step_machine",
            fixture: "transition trace fixture",
            tolerance: "exact trace",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D11",
        title: "Timeline and clips",
        cell_base: 5501,
        outcome: "Clips, tracks, shots, events and nested sequences share one timeline model.",
        non_goals: "Not a video editor NLE surface.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_timeline.rs",
        model_symbol: "PackTimeline",
        identity_rule: "Strip/shot identity is id within timeline; nested flatten preserves source strip id.",
        validation_path: "crates/rm-animation/src/pack_timeline.rs",
        validation_symbol: "PackTimeline::validate",
        validation_check: "overlap rules, blend exceeds, fps, negative duration",
        errors: &[
            CdErrorSpec {
                code: "TL_OVERLAP",
                hint: "move/trim strips; overlap pair named",
                retryable: false,
            },
            CdErrorSpec {
                code: "TL_BAD_FPS",
                hint: "fps must be positive and finite",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "strips",
            formula: "O(n log n) active_at/flatten model",
            target: "cost model only: strip count",
        },
        docs_ref: "docs/ANIMATION.md",
        tutorial_steps: &[
            "Build strips/shots/events timeline",
            "Query active_at and blend envelopes",
            "Ripple-edit and flatten nested sequence",
        ],
        owner_role: "anim/timeline owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Overlap report before ripple changes",
            "Time remap checked against frame table",
            "Escalate subtitle timing to D08",
        ],
        golden: CdGoldenProducer {
            id: "d11-timeline-tests",
            producer_path: "crates/rm-animation/src/pack_timeline.rs",
            producer_symbol: "flatten_nested",
            fixture: "flattened strip table",
            tolerance: "exact frames/weights",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D12",
        title: "Curve editor",
        cell_base: 5551,
        outcome: "Curves, tangents, layers and easing editable and scriptable.",
        non_goals: "Not graph-editor UI polish (editor domain).",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_curves.rs",
        model_symbol: "PackCurve",
        identity_rule: "Curve identity is channel id; keys keyed by time, layers by name+mode (override/additive).",
        validation_path: "crates/rm-animation/src/pack_curves.rs",
        validation_symbol: "PackCurve::validate",
        validation_check: "empty, non-finite, not-increasing keys",
        errors: &[
            CdErrorSpec {
                code: "CURVE_NOT_INCREASING",
                hint: "sort keys; duplicate times merged explicitly",
                retryable: false,
            },
            CdErrorSpec {
                code: "CURVE_NON_FINITE",
                hint: "replace NaN/inf key values",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "keys",
            formula: "O(log k) sample; bake O(frames) model",
            target: "cost model only: key/frame counts",
        },
        docs_ref: "docs/ANIMATION.md",
        tutorial_steps: &[
            "Sample Hermite curve with tangent modes",
            "Simplify with error bound and bake",
            "Layer override/additive and compare",
        ],
        owner_role: "anim/curves owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Simplify error bound before accepting reduction",
            "Easing library values are fixtures, not taste",
            "Escalate script surface gaps to RMScript domain",
        ],
        golden: CdGoldenProducer {
            id: "d12-curve-states",
            producer_path: "crates/rm-animation/src/pack_curves.rs",
            producer_symbol: "PackCurve::sample",
            fixture: "sample table per tangent mode",
            tolerance: "1e-6",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D13",
        title: "Procedural animation",
        cell_base: 5601,
        outcome: "Noise, springs, drivers and secondary motion deterministic and sandboxed.",
        non_goals: "Not arbitrary user code execution.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_procedural.rs",
        model_symbol: "noise1",
        identity_rule: "Procedural identity is (seed, driver expression hash); replay is seed+step count.",
        validation_path: "crates/rm-animation/src/pack_procedural.rs",
        validation_symbol: "eval_driver",
        validation_check: "whitelist driver parser, spring settle bounds",
        errors: &[
            CdErrorSpec {
                code: "capability_denied",
                hint: "driver expression uses a non-whitelisted function",
                retryable: false,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "spring stiffness/damping out of stable range",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "chains",
            formula: "O(n) secondary chain step model",
            target: "cost model only: chain length x substeps",
        },
        docs_ref: "docs/ANIMATION.md",
        tutorial_steps: &[
            "Sample seeded noise/fBm",
            "Step analytic vs damped spring to settle",
            "Evaluate a whitelisted driver expression",
        ],
        owner_role: "anim/procedural owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Seed reproduction before parameter tuning",
            "Sandbox escapes are security bugs, escalate immediately",
            "Idle/breathing look verdict is human",
        ],
        golden: CdGoldenProducer {
            id: "d13-procedural-fixtures",
            producer_path: "crates/rm-animation/src/pack_procedural.rs",
            producer_symbol: "fbm1",
            fixture: "seeded noise/spring sample tables",
            tolerance: "exact for seed",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D14",
        title: "Crowds",
        cell_base: 5651,
        outcome: "Many characters share assets while varying phase, motion and appearance.",
        non_goals: "Not crowd AI/pathfinding simulation.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_crowd.rs",
        model_symbol: "generate_crowd",
        identity_rule: "Agent identity is (seed, agent index); variant/phase derived deterministically from identity.",
        validation_path: "crates/rm-animation/src/pack_crowd.rs",
        validation_symbol: "crowd_budget",
        validation_check: "anim LOD + hysteresis, staggered updates, budget accounting",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "crowd count/area must be positive",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "crowd budget exceeded; lower anim LOD tier",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "agents",
            formula: "O(n) generate; separation O(n^2) reference model labelled",
            target: "cost model only: agent count per LOD tier",
        },
        docs_ref: "docs/CHARACTER_ANIMATION.md",
        tutorial_steps: &[
            "Generate seeded crowd and variants",
            "Assign anim LOD by distance with hysteresis",
            "Check crowd_budget and due_this_frame staggering",
        ],
        owner_role: "anim/crowd owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Separation reference is O(n^2); label before scaling claims",
            "Budget overruns lower tier, never drop agents silently",
            "Escalate benchmark to perf loop",
        ],
        golden: CdGoldenProducer {
            id: "d14-crowd-bench",
            producer_path: "crates/rm-animation/src/pack_crowd.rs",
            producer_symbol: "generate_crowd",
            fixture: "seeded agent table + budget report",
            tolerance: "exact agents for seed",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D15",
        title: "Physics rigid bodies",
        cell_base: 5701,
        outcome: "Bodies, colliders, joints, forces and contacts production-bounded.",
        non_goals: "Not soft-body/fluid physics.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-core/src/sim_pack_rigid.rs",
        model_symbol: "PackBody",
        identity_rule: "Body identity is id within world; contacts keyed by ordered body-id pair.",
        validation_path: "crates/rm-core/src/sim_pack_rigid.rs",
        validation_symbol: "narrowphase",
        validation_check: "broad+narrowphase subset, sleeping, islands, CCD TOI",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "body mass/shape invalid; static bodies explicit",
                retryable: false,
            },
            CdErrorSpec {
                code: "project_error",
                hint: "joint references a missing body id",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "bodies",
            formula: "broadphase pairs + bounded solver iterations model",
            target: "cost model only: body/contact counts",
        },
        docs_ref: "docs/SIMULATION.md",
        tutorial_steps: &[
            "Step bodies with gravity and friction",
            "Check sleeping/islands settle",
            "Run sphere CCD time-of-impact case",
        ],
        owner_role: "sim/physics owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Narrowphase subset limits labelled (capsule/AABB-AABB broadphase-only)",
            "Determinism fixture before solver tuning",
            "Full solver is rm-core sim.rs; reconcile duplicates",
        ],
        golden: CdGoldenProducer {
            id: "d15-physics-determinism",
            producer_path: "crates/rm-core/src/sim_pack_rigid.rs",
            producer_symbol: "step_bodies",
            fixture: "seeded body state hash after N steps",
            tolerance: "exact hash",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D16",
        title: "Cloth and hair",
        cell_base: 5751,
        outcome: "Cloth/hair simulation cacheable, budgeted and visually credible.",
        non_goals: "Not groom authoring tools.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-core/src/sim_pack_cloth.rs",
        model_symbol: "PackCloth",
        identity_rule: "Cloth identity is grid id + pin set hash; hair strand identity is root bone id + index.",
        validation_path: "crates/rm-core/src/sim_pack_cloth.rs",
        validation_symbol: "PackCloth::max_stretch",
        validation_check: "Verlet constraints, pinning, wind, sphere collision, tiers",
        errors: &[
            CdErrorSpec {
                code: "CHAR_CLOTH_BUDGET",
                hint: "lower cloth tier or grid resolution",
                retryable: false,
            },
            CdErrorSpec {
                code: "CHAR_HAIR_BUDGET",
                hint: "reduce strand count/substeps",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "particles",
            formula: "iterations x substeps x constraints model per tier",
            target: "cost model only: tier table, ms not claimed",
        },
        docs_ref: "docs/SIMULATION.md",
        tutorial_steps: &[
            "Build cloth grid and pin an edge",
            "Step with wind and sphere collision",
            "Read max_stretch per quality tier",
        ],
        owner_role: "sim/cloth owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Stretch metric before iteration increases",
            "Cache via D18 before long sims",
            "Look verdict human; llvmpipe proves nothing visual",
        ],
        golden: CdGoldenProducer {
            id: "d16-cloth-scenes",
            producer_path: "crates/rm-core/src/sim_pack_cloth.rs",
            producer_symbol: "PackCloth::step",
            fixture: "seeded cloth state hash per tier",
            tolerance: "exact hash",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D17",
        title: "Particles and destruction",
        cell_base: 5801,
        outcome: "Effects, debris and fracture hooks deterministic and renderable.",
        non_goals: "Not structural engineering fracture accuracy.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-core/src/sim_pack_particles.rs",
        model_symbol: "ParticleSystem",
        identity_rule: "Emitter identity is id + seed; replay identity is seed + step count + state_hash.",
        validation_path: "crates/rm-core/src/sim_pack_particles.rs",
        validation_symbol: "ParticleSystem::state_hash",
        validation_check: "seeded emitter, forces, ground bounce, life envelope",
        errors: &[
            CdErrorSpec {
                code: "invalid_argument",
                hint: "emitter rate/life must be positive",
                retryable: false,
            },
            CdErrorSpec {
                code: "render_failed",
                hint: "particle/fracture budget exceeded",
                retryable: true,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "particles",
            formula: "O(p) step; fracture chunks budgeted model",
            target: "cost model only: particle/chunk counts",
        },
        docs_ref: "docs/SIMULATION.md",
        tutorial_steps: &[
            "Burst seeded emitter and step forces",
            "Check ground bounce and life envelope",
            "Fracture a box under chunk budget",
        ],
        owner_role: "sim/effects owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Replay hash mismatch = determinism bug, stop and bisect",
            "Budget cuts are explicit tier changes",
            "Renderability checked via C16, not assumed",
        ],
        golden: CdGoldenProducer {
            id: "d17-effect-replay",
            producer_path: "crates/rm-core/src/sim_pack_particles.rs",
            producer_symbol: "fracture_box",
            fixture: "replay hash + chunk table",
            tolerance: "exact hash/counts",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D18",
        title: "Simulation caching",
        cell_base: 5851,
        outcome: "Simulation baked, resumed, invalidated and verified.",
        non_goals: "Not distributed cache service.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-core/src/sim_pack_cache.rs",
        model_symbol: "PackSimCache",
        identity_rule: "Cache identity is CacheKey fingerprint of inputs; frames hash-chained, stale keys rejected.",
        validation_path: "crates/rm-core/src/sim_pack_cache.rs",
        validation_symbol: "PackSimCache::verify",
        validation_check: "hash chain, invalidation keys, resume, LRU byte budget",
        errors: &[
            CdErrorSpec {
                code: "CACHE_HASH_BROKEN",
                hint: "rebake from last verified frame; chain break named",
                retryable: false,
            },
            CdErrorSpec {
                code: "CACHE_KEY_MISMATCH",
                hint: "inputs changed; invalidate and rebake",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "frames",
            formula: "LRU byte budget; O(1) resume lookup model",
            target: "cost model only: bytes/frames counted",
        },
        docs_ref: "docs/SIMULATION.md",
        tutorial_steps: &[
            "Push baked frames and verify hash chain",
            "Resume from resume_point after interruption",
            "Invalidate on key change and check stale rejection",
        ],
        owner_role: "sim/cache owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Never serve stale-key frames",
            "Hash break stops replay at that frame",
            "Escalate storage growth to byte-budget owner",
        ],
        golden: CdGoldenProducer {
            id: "d18-cache-replay",
            producer_path: "crates/rm-core/src/sim_pack_cache.rs",
            producer_symbol: "resume_point",
            fixture: "invalidation/resume fixture table",
            tolerance: "exact frames",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D19",
        title: "Animation compression and export",
        cell_base: 5901,
        outcome: "Animation faithful after compression, baking and interchange.",
        non_goals: "Not lossy quality claims without fidelity report.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-animation/src/pack_compression.rs",
        model_symbol: "reduce_keys",
        identity_rule: "Track identity is channel id; quantized track records scale/offset so dequantize is exact-inverse model.",
        validation_path: "crates/rm-animation/src/pack_compression.rs",
        validation_symbol: "fidelity",
        validation_check: "key reduction error bound, u16 quantization round-trip",
        errors: &[
            CdErrorSpec {
                code: "export_failed",
                hint: "export comparison exceeded fidelity bound",
                retryable: true,
            },
            CdErrorSpec {
                code: "invalid_argument",
                hint: "error bound must be positive",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "keys",
            formula: "O(k) reduce/quantize model; size counted bytes",
            target: "cost model only: bytes + max error, no ms",
        },
        docs_ref: "docs/EXPORT.md",
        tutorial_steps: &[
            "Reduce keys under an error bound",
            "Quantize/dequantize and measure error",
            "Read fidelity report before export",
        ],
        owner_role: "anim/export owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Fidelity report attached to every export claim",
            "Interchange loss reported, never silent",
            "Escalate format gaps as interoperability scope",
        ],
        golden: CdGoldenProducer {
            id: "d19-export-comparison",
            producer_path: "crates/rm-animation/src/pack_compression.rs",
            producer_symbol: "fidelity",
            fixture: "fidelity report fixture",
            tolerance: "max error within bound",
            state: CdGoldenState::SpecOnly,
        },
    },
    CdEvidence {
        ws: "D20",
        title: "Character validation",
        cell_base: 5951,
        outcome: "Rigs, clips, skinning, facial data and retargeting checked before render.",
        non_goals: "Not artistic quality judgement.",
        target_user: "character animator / rigging integrator",
        model_path: "crates/rm-core/src/sim_pack_validate.rs",
        model_symbol: "preflight_character",
        identity_rule: "Finding identity is (code, subject id); report identity is character summary hash.",
        validation_path: "crates/rm-core/src/sim_pack_validate.rs",
        validation_symbol: "preflight_batch",
        validation_check: "roles/weights/facial/clips/retarget/sim budgets, severities, fix hints",
        errors: &[
            CdErrorSpec {
                code: "CHAR_MISSING_ROLE",
                hint: "add/map the required roles listed",
                retryable: false,
            },
            CdErrorSpec {
                code: "CHAR_UNWEIGHTED_VERTICES",
                hint: "paint or prune the named vertices",
                retryable: false,
            },
        ],
        cost: CdCostModel {
            kind: CdCostKind::ModelNotMeasured,
            unit: "characters",
            formula: "O(summary) preflight; batch gate model",
            target: "cost model only: findings counted by severity",
        },
        docs_ref: "docs/CHARACTER.md",
        tutorial_steps: &[
            "Run preflight_character on a summary",
            "Read severities and fix hints",
            "Gate a batch with preflight_batch",
        ],
        owner_role: "rig/validation owner (unnamed)",
        owner_person: None,
        runbook_steps: &[
            "Gate failures block render claims, not just warn",
            "Fix hints are smallest safe fix per finding",
            "Escalate budget thresholds as product decisions",
        ],
        golden: CdGoldenProducer {
            id: "d20-preflight-report",
            producer_path: "crates/rm-core/src/sim_pack_validate.rs",
            producer_symbol: "preflight_character",
            fixture: "preflight report fixture",
            tolerance: "exact findings/severities",
            state: CdGoldenState::SpecOnly,
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_structurally_honest() {
        assert_eq!(
            validate_cd_evidence(CD_RIG_EVIDENCE, 5001),
            Vec::<String>::new()
        );
    }

    #[test]
    fn twenty_workstreams_sequential_ranges() {
        assert_eq!(CD_RIG_EVIDENCE.len(), 20);
        assert_eq!(CD_RIG_EVIDENCE[0].ws, "D01");
        assert_eq!(CD_RIG_EVIDENCE[19].ws, "D20");
        assert_eq!(CD_RIG_EVIDENCE[19].cell(50), 6000);
    }

    #[test]
    fn claimed_cells_are_the_nine_dimensions() {
        let cells = CD_RIG_EVIDENCE[0].claimed_cells();
        assert_eq!(cells[0], 5001);
        assert_eq!(cells[8], 5050);
        let total: usize = CD_RIG_EVIDENCE
            .iter()
            .map(|r| r.claimed_cells().len())
            .sum();
        assert_eq!(total, 180);
    }

    #[test]
    fn cost_models_labelled_and_owners_unnamed() {
        for r in CD_RIG_EVIDENCE {
            assert_eq!(r.cost.kind, CdCostKind::ModelNotMeasured);
            assert!(r.owner_person.is_none());
            assert!(r.errors.len() >= 2);
            assert!(r.tutorial_steps.len() >= 3);
            assert!(r.runbook_steps.len() >= 3);
        }
    }

    #[test]
    fn golden_producers_are_specs_not_fixtures() {
        for r in CD_RIG_EVIDENCE {
            assert!(matches!(
                r.golden.state,
                CdGoldenState::SpecOnly | CdGoldenState::AwaitingVerdict
            ));
            assert!(r.golden.producer_path.starts_with("crates/"));
        }
    }

    #[test]
    fn validator_catches_tampering() {
        let mut bad = CD_RIG_EVIDENCE.to_vec();
        bad[3].cell_base += 1;
        assert!(!validate_cd_evidence(&bad, 5001).is_empty());
    }

    #[test]
    fn phase_e_refs_exist_in_tree() {
        // Integrator audit: D02/D09/D26 refs must resolve to
        // real files/symbols in CI, not just non-empty text.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for record in CD_RIG_EVIDENCE {
            for (path, symbol) in [
                (record.model_path, record.model_symbol),
                (record.validation_path, record.validation_symbol),
            ] {
                let text = std::fs::read_to_string(root.join(path))
                    .unwrap_or_else(|e| panic!("{} {path}: {e}", record.ws));
                let base = symbol.rsplit("::").next().unwrap_or(symbol);
                assert!(text.contains(base), "{} {path} lacks {symbol}", record.ws);
            }
            assert!(
                root.join(record.docs_ref).exists(),
                "{} {}",
                record.ws,
                record.docs_ref
            );
            assert!(record.tutorial_steps.len() >= 3, "{}", record.ws);
        }
    }
}
