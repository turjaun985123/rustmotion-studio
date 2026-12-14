//! Write-all domain H catalog (RM-9001..=10000) plus
//! Plan 2 WS18/WS19/WS20 (RM-1851..=2000).
//!
//! Honesty contract: every cell/item below is **WRITTEN**
//! (code or a written gate/checklist exists in the
//! `write_h_*` modules), **unwired** (no `lib.rs` edit in
//! this slice), **unverified** (no CI under the user's
//! no-CI-until-10000-written order) and **uncounted**
//! (zero ledger movement). A cell whose proof needs CI,
//! a live surface, hardware, hosting, spending or a human
//! decision is classified as such instead of being faked
//! as modelled-complete. The integrator adjudicates any
//! overlap with prior slices (security/plugin/product/
//! trust/g-gh) before counting anything.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// How far the written code in this slice can honestly go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WrittenState {
    /// Pure-logic model + unit tests written in a
    /// `write_h_*` module; needs wiring + CI to count.
    ModelWritten,
    /// Gate/checklist/contract written; proof needs CI,
    /// a runtime, a browser or real hardware.
    GateWrittenNeedsProof,
    /// Contract written; proof needs a wired editor/CLI/
    /// web/native/distributed surface.
    ContractWrittenNeedsSurface,
    /// Policy/runbook written; completion needs hosting,
    /// spending, staffing or a maintainer decision.
    PolicyWrittenNeedsHuman,
}

impl WrittenState {
    pub fn code(self) -> &'static str {
        match self {
            Self::ModelWritten => "written-model",
            Self::GateWrittenNeedsProof => "written-gate-needs-proof",
            Self::ContractWrittenNeedsSurface => "written-contract-needs-surface",
            Self::PolicyWrittenNeedsHuman => "written-policy-needs-human",
        }
    }
    /// Nothing in this slice is counted, ever, by itself.
    pub fn counted(self) -> bool {
        false
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Workstream {
    pub code: &'static str,
    pub base: u32,
    pub title: &'static str,
    pub outcome: &'static str,
    pub proof_artifact: &'static str,
    /// Module in this slice carrying the written logic.
    pub module: &'static str,
}

/// H01..H20, bases RM-9001, 9051, ..., 9951.
pub const WORKSTREAMS: [Workstream; 20] = [
    Workstream { code: "H01", base: 9001, title: "Security architecture", outcome: "Threats, boundaries, capabilities and approvals are explicit across the stack.", proof_artifact: "Threat model and security test report.", module: "write_h_security" },
    Workstream { code: "H02", base: 9051, title: "Supply chain", outcome: "Dependencies, builds, plugins and releases are inventoried and verifiable.", proof_artifact: "SBOM, provenance and signature evidence.", module: "write_h_security" },
    Workstream { code: "H03", base: 9101, title: "Release engineering", outcome: "Stable, beta and nightly releases are repeatable and reversible.", proof_artifact: "Release checklist and rollback drill.", module: "write_h_release" },
    Workstream { code: "H04", base: 9151, title: "Documentation", outcome: "Language, API, editor, rigging, web and production docs are complete and versioned.", proof_artifact: "Docs build, link and example checks.", module: "write_h_docs" },
    Workstream { code: "H05", base: 9201, title: "Templates and examples", outcome: "Users can start from production-grade scenes, rigs, materials and workflows.", proof_artifact: "Template gallery and acceptance renders.", module: "write_h_docs" },
    Workstream { code: "H06", base: 9251, title: "Plugin SDK", outcome: "Extensions are typed, capability-scoped, versioned and testable.", proof_artifact: "SDK examples and conformance suite.", module: "rm-plugin::write_h_sdk" },
    Workstream { code: "H07", base: 9301, title: "Marketplace", outcome: "Plugins, templates, rigs and assets have signing, licensing and compatibility metadata.", proof_artifact: "Marketplace package verification.", module: "rm-plugin::write_h_marketplace" },
    Workstream { code: "H08", base: 9351, title: "Partner integrations", outcome: "DCC, web, cloud and agent partners integrate through stable contracts.", proof_artifact: "Partner integration matrix.", module: "write_h_ecosystem" },
    Workstream { code: "H09", base: 9401, title: "Community and governance", outcome: "Contribution, moderation, roadmap and decision processes are transparent.", proof_artifact: "Governance docs and decision records.", module: "write_h_ecosystem" },
    Workstream { code: "H10", base: 9451, title: "Support and operations", outcome: "Support bundles, diagnostics, SLAs and escalation paths are defined.", proof_artifact: "Support runbook and drill.", module: "write_h_support" },
    Workstream { code: "H11", base: 9501, title: "Licensing and business model", outcome: "Open-source, commercial and hosted boundaries are clear and enforceable.", proof_artifact: "License matrix and policy tests.", module: "write_h_business" },
    Workstream { code: "H12", base: 9551, title: "Benchmarking and showcases", outcome: "Claims about 3D quality and performance are backed by reproducible benchmarks.", proof_artifact: "Public benchmark and showcase report.", module: "write_h_business" },
    Workstream { code: "H13", base: 9601, title: "Compatibility matrix", outcome: "Scene, script, plugin, web and renderer compatibility is documented per release.", proof_artifact: "Generated compatibility matrix.", module: "write_h_release" },
    Workstream { code: "H14", base: 9651, title: "Migration services", outcome: "Teams can move from Three.js or other tools with guided, reversible migration.", proof_artifact: "Migration pilot and comparison report.", module: "write_h_ecosystem" },
    Workstream { code: "H15", base: 9701, title: "Training and certification", outcome: "Users and agents can learn the studio through graded exercises and certifications.", proof_artifact: "Course fixtures and certification rubric.", module: "write_h_access" },
    Workstream { code: "H16", base: 9751, title: "Accessibility and localization", outcome: "The product works for Bangla, RTL, complex scripts and accessible workflows.", proof_artifact: "Localization and accessibility audits.", module: "write_h_access" },
    Workstream { code: "H17", base: 9801, title: "Data privacy", outcome: "Telemetry, review, cloud and agent data follow minimization and retention rules.", proof_artifact: "Privacy impact assessment.", module: "write_h_access" },
    Workstream { code: "H18", base: 9851, title: "Incident response", outcome: "Security, corruption and outage incidents have tested response procedures.", proof_artifact: "Incident simulation and postmortem template.", module: "write_h_support" },
    Workstream { code: "H19", base: 9901, title: "Adoption metrics", outcome: "Product health is measured by real task success, not vanity counts.", proof_artifact: "Adoption dashboard and definitions.", module: "write_h_business" },
    Workstream { code: "H20", base: 9951, title: "Long-horizon research", outcome: "Future work is framed as bounded experiments with evidence and exit criteria.", proof_artifact: "Research portfolio and decision log.", module: "write_h_business" },
];

/// D01..D50 (`analysis/plan-3/00-dimensions.md`).
pub const DIMENSIONS: [&str; 50] = [
    "User outcome and scope",
    "Domain model and schema",
    "Stable identity and references",
    "Command and session API",
    "RMScript API",
    "Editor surface",
    "Agent and MCP tool",
    "Import and export",
    "Validation and preflight",
    "Error taxonomy",
    "Determinism",
    "Performance budget",
    "Memory budget",
    "Security and capability",
    "Audit and provenance",
    "Observability",
    "Accessibility and localization",
    "Undo and recovery",
    "Collaboration and diff",
    "Versioning and migration",
    "Unit tests",
    "Integration tests",
    "Golden fixtures",
    "Fuzz and property tests",
    "CI gate",
    "Documentation",
    "Tutorial and example",
    "Template and preset",
    "CLI surface",
    "Web runtime surface",
    "Native runtime surface",
    "Distributed worker surface",
    "Cache and streaming",
    "Low-resource fallback",
    "Quality tiers",
    "Opt-in telemetry",
    "Cost controls",
    "Approval gates",
    "Backup and recovery",
    "Concurrency",
    "Plugin and extension boundary",
    "Interoperability and DCC",
    "Asset pipeline",
    "Data privacy",
    "API compatibility",
    "Deprecation",
    "Release gate",
    "Acceptance demo",
    "Proof artifact",
    "Ownership and runbook",
];

/// Classify a dimension (1-based) by what its proof needs
/// beyond written pure logic. This is the anti-fake-count
/// rule for the whole domain.
pub fn dimension_state(dimension: u32) -> WrittenState {
    match dimension {
        // Integration/golden/CI/acceptance/perf proof.
        12 | 22 | 23 | 25 | 48 => WrittenState::GateWrittenNeedsProof,
        // Editor/CLI/web/native/distributed/DCC surfaces.
        6 | 29 | 30 | 31 | 32 | 42 => WrittenState::ContractWrittenNeedsSurface,
        // Cost, ownership: hosting/spending/staffing calls.
        37 | 50 => WrittenState::PolicyWrittenNeedsHuman,
        _ => WrittenState::ModelWritten,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub id: u32,
    pub workstream: String,
    pub dimension: u32,
    pub dimension_name: String,
    pub state: WrittenState,
    pub module: String,
    pub proof_artifact: String,
}

/// All 1,000 domain-H cells, RM-9001..=10000, in order.
pub fn all_cells() -> Vec<Cell> {
    let mut cells = Vec::with_capacity(1000);
    for ws in WORKSTREAMS {
        for (i, name) in DIMENSIONS.iter().enumerate() {
            let dimension = i as u32 + 1;
            cells.push(Cell {
                id: ws.base + dimension - 1,
                workstream: ws.code.to_string(),
                dimension,
                dimension_name: (*name).to_string(),
                state: dimension_state(dimension),
                module: ws.module.to_string(),
                proof_artifact: ws.proof_artifact.to_string(),
            });
        }
    }
    cells
}

pub fn cell(id: u32) -> Option<Cell> {
    if !(9001..=10000).contains(&id) {
        return None;
    }
    all_cells().into_iter().find(|c| c.id == id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogTally {
    pub cells: usize,
    pub model_written: usize,
    pub gate_needs_proof: usize,
    pub contract_needs_surface: usize,
    pub policy_needs_human: usize,
    /// Always zero in this slice.
    pub counted: usize,
}

pub fn tally() -> CatalogTally {
    let cells = all_cells();
    let count = |s: WrittenState| cells.iter().filter(|c| c.state == s).count();
    CatalogTally {
        cells: cells.len(),
        model_written: count(WrittenState::ModelWritten),
        gate_needs_proof: count(WrittenState::GateWrittenNeedsProof),
        contract_needs_surface: count(WrittenState::ContractWrittenNeedsSurface),
        policy_needs_human: count(WrittenState::PolicyWrittenNeedsHuman),
        counted: 0,
    }
}

/// Structural problems in the catalog itself (empty = sound).
pub fn catalog_problems() -> Vec<String> {
    let mut problems = Vec::new();
    let cells = all_cells();
    if cells.len() != 1000 {
        problems.push(format!("expected 1000 cells, got {}", cells.len()));
    }
    let ids: BTreeSet<u32> = cells.iter().map(|c| c.id).collect();
    if ids.len() != cells.len() {
        problems.push("duplicate cell ids".to_string());
    }
    if ids.iter().next() != Some(&9001) || ids.iter().next_back() != Some(&10000) {
        problems.push("cell range is not RM-9001..=10000".to_string());
    }
    for ws in WORKSTREAMS {
        let n = cells.iter().filter(|c| c.workstream == ws.code).count();
        if n != 50 {
            problems.push(format!("{} has {n} cells, expected 50", ws.code));
        }
        if ws.outcome.is_empty() || ws.proof_artifact.is_empty() || ws.module.is_empty() {
            problems.push(format!("{} missing outcome/proof/module", ws.code));
        }
    }
    problems
}

// ---- Plan 2 WS18/WS19/WS20 (RM-1851..=2000) ----

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WsItem {
    pub id: u32,
    pub workstream: String,
    pub title: String,
    pub state: WrittenState,
    pub module: String,
}

/// WS item titles, verbatim-shortened from
/// `analysis/plan-2/roadmap/{18,19,20}-*.md`.
pub const WS_TITLES: &[(u32, &str)] = &[
    (1851, "Define a stable error taxonomy for scene, script, rig, render, web, and production failures"),
    (1852, "Add golden 3D scenes covering transforms, materials, lights, shadows, transparency, and text"),
    (1853, "Add deterministic frame hashes with documented tolerances"),
    (1854, "Add a determinism matrix across native, WebGPU, WebGL2, CPU fallback, and platforms"),
    (1855, "Add parser, compiler, VM, and script-runtime fuzzing"),
    (1856, "Add asset parser fuzzing for glTF, images, audio, fonts, archives, and scene files"),
    (1857, "Add rig tests for hierarchy, skinning, constraints, IK, and retargeting"),
    (1858, "Add animation tests for curves, blending, state machines, and export sampling"),
    (1859, "Add physics determinism and collision regression fixtures"),
    (1860, "Add web runtime tests for load, render, playback, teardown, and browser differences"),
    (1861, "Add MCP contract tests for schemas, errors, approvals, and job events"),
    (1862, "Add agent-skill evaluations for realistic production tasks"),
    (1863, "Sandbox RMScript by default with no ambient filesystem, network, or process access"),
    (1864, "Add capability grants for assets, scripts, render, export, network, and plugins"),
    (1865, "Enforce path canonicalization, root allowlists, and symlink-escape denial"),
    (1866, "Add script memory, CPU, allocation, and execution-time limits"),
    (1867, "Isolate plugins and native extensions behind a capability boundary"),
    (1868, "Keep secrets out of projects, scripts, logs, manifests, previews, and agent outputs"),
    (1869, "Add an append-only audit trail for sensitive commands and approvals"),
    (1870, "Add dependency scanning and SBOM generation"),
    (1871, "Sign releases, installers, and update manifests"),
    (1872, "Add build provenance and reproducible-release checks"),
    (1873, "Write a threat model covering project files, scripts, assets, fonts, plugins, browsers, workers, and MCP"),
    (1874, "Treat project text, scripts, subtitles, and metadata as untrusted prompt-injection content"),
    (1875, "Add decompression, media, node-count, and script-size limits"),
    (1876, "Add denial-of-service protections for huge scenes, loops, shaders, and render graphs"),
    (1877, "Add rate limits and request-size limits to local and remote services"),
    (1878, "Authenticate and scope MCP and web-review access"),
    (1879, "Use TLS and origin validation for browser-facing services"),
    (1880, "Enforce CSP and secure webview defaults"),
    (1881, "Apply least-privilege desktop capabilities and filesystem scopes"),
    (1882, "Protect archive extraction from traversal, bombs, and device-file attacks"),
    (1883, "Harden media and model parsers with bounds and integrity checks"),
    (1884, "Use secure temporary directories and cleanup verification"),
    (1885, "Redact usernames, tokens, paths, and private URLs from diagnostics"),
    (1886, "Add project permission manifests declaring required capabilities"),
    (1887, "Add approval gates for destructive, paid, networked, and published actions"),
    (1888, "Add security incident response and advisory procedures"),
    (1889, "Add security regression tests for path, archive, argument, and secret cases"),
    (1890, "Add fuzz and security checks to the release pipeline"),
    (1891, "Add a compatibility matrix for script, scene, plugin, and web-runtime versions"),
    (1892, "Add release gates for tests, determinism, security, docs, and migrations"),
    (1893, "Add support bundles with versions, profiles, and redacted diagnostics"),
    (1894, "Document every security boundary and unsupported trust assumption"),
    (1895, "Add a vulnerability reporting and disclosure policy"),
    (1896, "Add an end-to-end security acceptance scenario with an untrusted project"),
    (1897, "Add a preflight that blocks render on invalid rigs, missing assets, or insecure scripts"),
    (1898, "Add governance for human approval of agent-produced final assets"),
    (1899, "Add an auditable release evidence bundle"),
    (1900, "Document what is verified in CI, what needs real hardware, and what remains unknown"),
    (1901, "Publish a plugin API for commands, events, asset adapters, render hooks, and editor panels"),
    (1902, "Define a plugin manifest with ID, version, compatibility, capabilities, and entry points"),
    (1903, "Add capability declarations for filesystem, network, render, asset, and editor access"),
    (1904, "Add install, enable, disable, update, and uninstall lifecycle operations"),
    (1905, "Isolate plugins so crashes and faults cannot corrupt the core session"),
    (1906, "Add a local plugin registry for development and offline installations"),
    (1907, "Add a curated marketplace or index with signing and compatibility metadata"),
    (1908, "Publish an SDK with templates, examples, and typed API bindings"),
    (1909, "Add WASM plugins as the default portable extension format"),
    (1910, "Define a native-plugin ABI only for cases that cannot be served by WASM"),
    (1911, "Add editor extension points for panels, inspectors, commands, and overlays"),
    (1912, "Add renderer extension points for passes, materials, and post effects"),
    (1913, "Add asset importer and derivative-provider extension points"),
    (1914, "Add DCC bridge plugins for Blender and other interchange tools"),
    (1915, "Add agent-tool extension points with schema validation and permission checks"),
    (1916, "Add RMScript package support for reusable scene, rig, and animation libraries"),
    (1917, "Add template packages for scenes, materials, rigs, cameras, and production presets"),
    (1918, "Add plugin signing and checksum verification"),
    (1919, "Add license and attribution metadata to plugin packages"),
    (1920, "Add compatibility checks against engine, scene, script, and MCP versions"),
    (1921, "Version plugin APIs with deprecation windows"),
    (1922, "Document the plugin SDK and security model"),
    (1923, "Add runnable plugin examples for importers, panels, render passes, and agent tools"),
    (1924, "Add plugin unit, integration, and compatibility tests"),
    (1925, "Add conformance tests for marketplace and registry packages"),
    (1926, "Add security review and permission auditing for plugins"),
    (1927, "Add performance budgets and profiling for plugins"),
    (1928, "Add dependency management and lockfiles for plugin packages"),
    (1929, "Add distribution through local files, registries, and optional marketplace"),
    (1930, "Add secure update channels and rollback"),
    (1931, "Add revocation for compromised plugins"),
    (1932, "Add opt-in telemetry with no content leakage"),
    (1933, "Add marketplace moderation and review policy"),
    (1934, "Add plugin usage analytics for maintainers with privacy controls"),
    (1935, "Add partner integration guidelines"),
    (1936, "Add an optional Three.js migration plugin that generates RMScript and reports gaps"),
    (1937, "Add a Blender bridge plugin example"),
    (1938, "Add a web embedding plugin example"),
    (1939, "Add a render-backend plugin example behind a capability boundary"),
    (1940, "Add an asset-provider plugin example"),
    (1941, "Add plugin tooling for scaffolding, validation, signing, and publishing"),
    (1942, "Add CLI commands for plugin management"),
    (1943, "Add MCP tools for discovering and controlling approved plugins"),
    (1944, "Add community templates and contribution guidelines"),
    (1945, "Add plugin ecosystem governance and compatibility policy"),
    (1946, "Add an acceptance plugin that extends the editor and renderer"),
    (1947, "Add plugin migration guidance across API versions"),
    (1948, "Add support policy for first-party and third-party plugins"),
    (1949, "Add a public roadmap for extension points"),
    (1950, "Document the security and compatibility invariants of every extension boundary"),
    (1951, "Rewrite product positioning around deterministic, agent-directed 3D production with proof-carrying output"),
    (1952, "Rewrite the README with a 3D-first quick start, screenshots, limits, and clear non-goals"),
    (1953, "Add an install-to-first-3D-render tutorial with no hidden steps"),
    (1954, "Add native installer, portable package, and headless worker installation paths"),
    (1955, "Add starter templates for 3D product scenes, character dialogue, explainers, and social clips"),
    (1956, "Add example projects for lifecycle, materials, rigging, animation, physics, and web embedding"),
    (1957, "Add a 3D showcase scene that demonstrates the engine rather than a primitive cube"),
    (1958, "Add a rigged-character showcase with animation and facial performance"),
    (1959, "Add a browser showcase with WebGPU/WebGL2 fallback and embed code"),
    (1960, "Add an agent/MCP showcase that builds and renders a scene live"),
    (1961, "Document the architecture, crate boundaries, and session flow"),
    (1962, "Publish the RMScript language reference and standard library"),
    (1963, "Publish the public Rust, CLI, MCP, and web API references"),
    (1964, "Publish the editor guide with viewport, timeline, rigging, and render workflows"),
    (1965, "Publish the rigging and character-animation guide"),
    (1966, "Publish the web runtime and Three.js migration guide"),
    (1967, "Publish the production delivery guide for video, audio, and subtitles"),
    (1968, "Publish the security and governance guide for agent-operated studios"),
    (1969, "Publish migration guides for every breaking scene, script, and plugin change"),
    (1970, "Version documentation with releases and provide offline-readable output"),
    (1971, "Add documentation search and cross-linking"),
    (1972, "Add automated checks for broken links, stale examples, and schema drift"),
    (1973, "Add stable, beta, and nightly release channels"),
    (1974, "Adopt semantic versioning for app, scene, script, plugin, web, and MCP APIs"),
    (1975, "Maintain a structured changelog"),
    (1976, "Add container images for headless 3D rendering and CI"),
    (1977, "Add package-manager distribution where platform conventions justify it"),
    (1978, "Add signed updates that preserve projects and plugin compatibility"),
    (1979, "Add crash reporting and diagnostics with explicit consent and redaction"),
    (1980, "Add a doctor command for GPU, browser, codec, font, and asset health"),
    (1981, "Add a support policy with supported versions and escalation paths"),
    (1982, "Add community forums or discussion channels with moderation"),
    (1983, "Add contribution guides for engine, renderer, editor, docs, and plugins"),
    (1984, "Add a code of conduct"),
    (1985, "Add a vulnerability disclosure policy"),
    (1986, "Add a public roadmap with status labels and non-goals"),
    (1987, "Add issue and pull-request templates requesting reproductions and fixtures"),
    (1988, "Add partner integration guidelines and compatibility marks"),
    (1989, "Package the `rustmotion-control` skill with install and version checks"),
    (1990, "Add skill evaluations across 3D, rigging, animation, render, and failure scenarios"),
    (1991, "Add a benchmark showcase comparing Three.js-style scenes and documenting tradeoffs"),
    (1992, "Add a capability matrix for native, web, editor, renderer, rigging, and production features"),
    (1993, "Add licensing and attribution guidance for templates, assets, and plugins"),
    (1994, "Add accessibility documentation and acceptance criteria"),
    (1995, "Add localization guidance for the editor and subtitles, including Bangla and RTL"),
    (1996, "Add adoption metrics for time-to-first-render, agent success, and crash-free sessions"),
    (1997, "Add a release-readiness checklist covering tests, security, docs, migrations, and rollback"),
    (1998, "Add a complete 3D production acceptance demo with RMScript, rigging, web export, and manifest"),
    (1999, "Make every released artifact proof-carrying: source hash, build identity, asset hashes, and verification instructions"),
    (2000, "Make this roadmap executable: every item has an owner, evidence, status, and proof artifact before completion"),
];

fn ws_module(id: u32) -> &'static str {
    match id {
        1851..=1900 => "write_h_security",
        1901..=1950 => "rm-plugin::write_h_sdk+write_h_marketplace",
        _ => "write_h_docs+write_h_business+write_h_access",
    }
}

fn ws_state(id: u32) -> WrittenState {
    // Items whose whole-item proof is execution/hosting/
    // human, per security/plugin/product cell docs.
    match id {
        // Golden scenes, determinism matrix, domain test
        // suites, evals, signing keys, TLS, CI pipeline.
        1852 | 1854 | 1855 | 1856 | 1857 | 1858 | 1859 | 1860 | 1861 | 1862 | 1871 | 1879
        | 1890 | 1896 => WrittenState::GateWrittenNeedsProof,
        // DCC/Three.js/web examples, acceptance plugin,
        // installer/container/package-manager surfaces.
        1914 | 1936 | 1937 | 1938 | 1946 | 1954 | 1976 | 1977 | 1980 => {
            WrittenState::ContractWrittenNeedsSurface
        }
        // Incident/disclosure process, marketplace hosting,
        // governance/support policy, community operations.
        1888 | 1895 | 1907 | 1933 | 1945 | 1948 | 1978 | 1982 => {
            WrittenState::PolicyWrittenNeedsHuman
        }
        _ => WrittenState::ModelWritten,
    }
}

pub fn ws_items() -> Vec<WsItem> {
    WS_TITLES
        .iter()
        .map(|(id, title)| WsItem {
            id: *id,
            workstream: match id {
                1851..=1900 => "WS18".to_string(),
                1901..=1950 => "WS19".to_string(),
                _ => "WS20".to_string(),
            },
            title: (*title).to_string(),
            state: ws_state(*id),
            module: ws_module(*id).to_string(),
        })
        .collect()
}

pub fn ws_problems() -> Vec<String> {
    let mut problems = Vec::new();
    let items = ws_items();
    if items.len() != 150 {
        problems.push(format!("expected 150 WS items, got {}", items.len()));
    }
    let ids: BTreeSet<u32> = items.iter().map(|i| i.id).collect();
    if ids.len() != items.len() {
        problems.push("duplicate WS ids".to_string());
    }
    for id in 1851..=2000u32 {
        if !ids.contains(&id) {
            problems.push(format!("missing RM-{id}"));
        }
    }
    problems
}

/// Total written entries in this slice: 1000 cells + 150
/// WS items. Written is not counted; see module docs.
pub fn written_total() -> usize {
    all_cells().len() + ws_items().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_complete_and_uncounted() {
        assert!(catalog_problems().is_empty(), "{:?}", catalog_problems());
        let t = tally();
        assert_eq!(t.cells, 1000);
        assert_eq!(t.counted, 0);
        // 37 model dims, 5 proof, 6 surface, 2 human, x20.
        assert_eq!(t.model_written, 740);
        assert_eq!(t.gate_needs_proof, 100);
        assert_eq!(t.contract_needs_surface, 120);
        assert_eq!(t.policy_needs_human, 40);
    }

    #[test]
    fn cell_lookup_bounds() {
        assert_eq!(cell(9001).unwrap().workstream, "H01");
        assert_eq!(cell(10000).unwrap().workstream, "H20");
        assert_eq!(cell(10000).unwrap().dimension, 50);
        assert!(cell(9000).is_none());
        assert!(cell(10001).is_none());
        assert!(!cell(9251).unwrap().state.counted());
    }

    #[test]
    fn ws_items_complete() {
        assert!(ws_problems().is_empty(), "{:?}", ws_problems());
        assert_eq!(written_total(), 1150);
    }
}
