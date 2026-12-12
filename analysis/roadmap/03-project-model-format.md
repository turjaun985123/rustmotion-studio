# 03 — Project Model & Format

Scope: evolve the v3 single-document model into a durable, migratable, multi-scene production format shared by the CLI, editor, session layer, and MCP control plane.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0101** P0/H — Introduce stable UUID entity identifiers for every scene, node, clip, track, asset, and effect so references survive renames and reorders.
- [ ] **RM-0102** P0/H — Split projects into scenes and sequences while preserving a compatibility adapter for existing v3 single-scene files.
- [ ] **RM-0103** P0/M — Add nested groups and group transforms as first-class model entities instead of relying on flat node lists.
- [ ] **RM-0104** P0/H — Replace implicit filesystem asset assumptions with explicit, validated asset references carrying stable IDs and resolved paths.
- [ ] **RM-0105** P0/M — Implement schema-version negotiation with clear supported-range errors for newer and older project files.
- [ ] **RM-0106** P0/H — Build a stepwise migration framework with ordered migrations, dry-run output, and rollback-safe writes.
- [ ] **RM-0107** P0/M — Preserve unknown future fields during load/save so older tools do not silently destroy data authored by newer tools.
- [ ] **RM-0108** P0/M — Canonicalize JSON serialization ordering to make project files byte-stable for diffs, hashing, and review.
- [ ] **RM-0109** P0/M — Publish a machine-readable JSON Schema for the project format and validate it in CI-independent tooling.
- [ ] **RM-0110** P0/M — Generate Rust and TypeScript model types from the schema to eliminate CLI, engine, and editor drift.
- [ ] **RM-0111** P0/M — Add a project validation command that reports structural, referential, and semantic errors with stable codes.
- [ ] **RM-0112** P1/M — Add crash-recovery snapshots separate from user-facing autosaves, with timestamps and atomic replacement.
- [ ] **RM-0113** P0/M — Write project and asset metadata through temporary files plus atomic rename to avoid truncated projects.
- [ ] **RM-0114** P1/M — Implement advisory project locks with owner identity and stale-lock detection for concurrent editor sessions.
- [ ] **RM-0115** P1/M — Canonicalize asset paths relative to the project root and reject traversal outside allowed roots by default.
- [ ] **RM-0116** P1/M — Add an interactive relink workflow that resolves missing assets by hash, basename, and folder heuristics.
- [ ] **RM-0117** P1/L — Provide project templates for explainer, social clip, dialogue scene, product demo, and title sequence workflows.
- [ ] **RM-0118** P1/H — Add reusable components with instance overrides so repeated lower-thirds, characters, and prop rigs stay synchronized.
- [ ] **RM-0119** P1/M — Define component override precedence and expose resolved values for debugging through the session API.
- [ ] **RM-0120** P2/M — Support scene inheritance for shared lighting, render settings, and branding while allowing local overrides.
- [ ] **RM-0121** P1/M — Add timeline markers and named regions that can be referenced by automation, export, and review workflows.
- [ ] **RM-0122** P1/M — Model timeline layers independently from scene hierarchy so graphic overlays, audio, and 3D content can be organized separately.
- [ ] **RM-0123** P1/M — Introduce typed tracks for video, audio, subtitle, camera, and effect lanes with explicit ordering semantics.
- [ ] **RM-0124** P2/H — Support nested sequences so a title sequence or character insert can be reused as a single timeline block.
- [ ] **RM-0125** P2/H — Add data bindings that map external JSON or CSV records to text, transforms, visibility, and material parameters.
- [ ] **RM-0126** P1/M — Add project variables and parameter sets so branding colors, durations, and copy can be changed once.
- [ ] **RM-0127** P2/H — Introduce a safe expression language for procedural values with deterministic evaluation and resource limits.
- [ ] **RM-0128** P2/M — Add scene-reference nodes for instancing another scene with explicit transform and time offsets.
- [ ] **RM-0129** P2/L — Create a project-level prefab library with version metadata and upgrade notices for shared reusable content.
- [ ] **RM-0130** P1/M — Move render settings to per-scene and per-export-preset scopes instead of one global configuration block.
- [ ] **RM-0131** P1/M — Define reusable export presets for resolution, codec, bitrate, color space, audio layout, and subtitle handling.
- [ ] **RM-0132** P1/H — Add explicit color-management metadata covering working space, display space, transfer function, and bit depth.
- [ ] **RM-0133** P0/M — Store a rational frame rate and an explicit time base so timing is exact and portable across hosts.
- [ ] **RM-0134** P1/M — Add SMPTE timecode support with drop-frame rules and a single conversion utility shared by all crates.
- [ ] **RM-0135** P1/M — Separate creative frame ranges, shot ranges, and export ranges to prevent accidental truncation.
- [ ] **RM-0136** P2/L — Add project metadata for title, description, author, client, campaign, copyright, and localization status.
- [ ] **RM-0137** P2/L — Record license and attribution metadata for every asset and propagate it into an export credits manifest.
- [ ] **RM-0138** P0/M — Generate a deterministic provenance manifest listing model version, tool version, inputs, and policy decisions.
- [ ] **RM-0139** P1/H — Build a dependency graph for scenes, components, assets, fonts, and external data with cycle detection.
- [ ] **RM-0140** P1/M — Add orphan detection and an explicit cleanup command that never deletes assets without a confirmation token.
- [ ] **RM-0141** P1/H — Add portable project packing that copies referenced assets, hashes them, and rewrites paths atomically.
- [ ] **RM-0142** P1/M — Support unpacking a portable bundle without overwriting existing files and with a machine-readable conflict report.
- [ ] **RM-0143** P2/H — Define a semantic project diff format covering entity additions, removals, moves, parameter changes, and renames.
- [ ] **RM-0144** P2/H — Add merge metadata such as stable IDs, change timestamps, and author IDs to make three-way merges practical.
- [ ] **RM-0145** P2/M — Serialize command history separately from the project document so undo stacks are optional and reviewable.
- [ ] **RM-0146** P1/H — Record every mutation as a typed command journal entry suitable for replay, audit, and collaborative sync.
- [ ] **RM-0147** P2/M — Publish a schema deprecation policy with supported migration windows and warnings emitted by the validator.
- [ ] **RM-0148** P0/M — Add committed migration fixtures for every historical project version and validate round-trip behavior without launching the editor.
- [ ] **RM-0149** P1/M — Add property tests for serialize-load-serialize stability across generated valid project graphs.
- [ ] **RM-0150** P2/M — Expose the model as a documented public API with invariants, commands, and compatibility guarantees for SDK consumers.
