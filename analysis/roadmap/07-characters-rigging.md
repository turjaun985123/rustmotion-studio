# 07 — Characters & Rigging

Scope: support believable character production from import and rig validation through facial animation, retargeting, and export.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0301** P0/H — Define a normalized skeleton model with stable bone IDs, hierarchy, bind poses, and transform conventions.
- [ ] **RM-0302** P1/H — Add rig import validation for duplicate bones, missing parents, zero-length bones, and invalid bind matrices.
- [ ] **RM-0303** P1/M — Add bone naming profiles and fuzzy mapping suggestions for common Mixamo, Blender, and Unreal conventions.
- [ ] **RM-0304** P1/H — Add a humanoid rig abstraction with pelvis, spine, chest, neck, head, arms, hands, and legs.
- [ ] **RM-0305** P2/M — Add optional finger, toe, tail, wing, and prop attachment definitions.
- [ ] **RM-0306** P0/H — Implement deterministic linear-blend skinning with normalized weights and explicit influence limits.
- [ ] **RM-0307** P2/H — Add dual-quaternion skinning as an optional mode for reducing candy-wrapper deformation.
- [ ] **RM-0308** P1/M — Add weight validation tools that flag unweighted vertices, excessive influences, and non-normalized groups.
- [ ] **RM-0309** P2/M — Add weight painting data exchange and preview support without requiring the full editor.
- [ ] **RM-0310** P1/H — Add morph targets and blend shapes with name mapping, weight ranges, and deterministic ordering.
- [ ] **RM-0311** P2/M — Add corrective blend-shape hooks for elbows, knees, shoulders, and facial expressions.
- [ ] **RM-0312** P1/M — Add facial rig channels for jaw, eyes, brows, lids, and visemes with a shared naming profile.
- [ ] **RM-0313** P2/M — Add viseme-driven lip-sync mapping from subtitles or audio timing to facial channels.
- [ ] **RM-0314** P2/H — Add eye tracking and look-at targets that coordinate with head and camera constraints.
- [ ] **RM-0315** P2/M — Add blink and micro-expression procedural layers with deterministic timing.
- [ ] **RM-0316** P1/H — Add character retargeting between humanoid rigs with bone-length and bind-pose compensation.
- [ ] **RM-0317** P1/M — Add retarget profiles for locomotion, upper-body gestures, and facial animation.
- [ ] **RM-0318** P2/H — Add foot-planting correction and hip-height solving for retargeted locomotion.
- [ ] **RM-0319** P2/M — Add hand IK targets and grip poses for props, tools, and interaction points.
- [ ] **RM-0320** P2/M — Add prop attachment sockets with offset transforms and optional physics.
- [ ] **RM-0321** P2/M — Add character LOD rigs with simplified bones, meshes, and materials.
- [ ] **RM-0322** P1/M — Add character bounds and collision proxies for camera framing and crowd placement.
- [ ] **RM-0323** P2/H — Add crowd instancing with per-instance animation phase, color, and accessory variation.
- [ ] **RM-0324** P1/M — Add character material presets and a skinning-safe normal/tangent workflow.
- [ ] **RM-0325** P2/M — Add clothing and hair attachment guidance without requiring a full simulation dependency.
- [ ] **RM-0326** P1/M — Add character thumbnails and preview poses for asset discovery.
- [ ] **RM-0327** P2/M — Add animation clip compatibility checks against a rig before assignment.
- [ ] **RM-0328** P1/M — Add agent-facing commands to list bones, query bone transforms, set poses, and inspect skinning health.
- [ ] **RM-0329** P2/M — Add deterministic pose snapshots for review, diffing, and regression tests.
- [ ] **RM-0330** P2/L — Add rig template presets for stylized humanoids, simple mascots, and mannequins.
- [ ] **RM-0331** P2/M — Add support for attaching text, badges, and UI elements to character bones.
- [ ] **RM-0332** P2/M — Add animation curve cleanup for retargeted clips with noisy rotations or redundant keys.
- [ ] **RM-0333** P2/M — Add a character inspector that reports bone count, vertex count, materials, morphs, and weights.
- [ ] **RM-0334** P1/M — Add robust handling of missing texture and material references during character import.
- [ ] **RM-0335** P2/M — Add multi-character scene support with independent animation graphs and shared asset reuse.
- [ ] **RM-0336** P2/M — Add character interaction anchors for dialogue, handshakes, pointing, and object pickup.
- [ ] **RM-0337** P2/M — Add pose libraries and reusable gesture clips for quick blocking.
- [ ] **RM-0338** P2/L — Add facial expression presets for neutral, happy, concerned, surprised, and explainer emphasis.
- [ ] **RM-0339** P2/M — Add mouth-shape and jaw controls that respond to subtitle timing in the session layer.
- [ ] **RM-0340** P2/M — Add character-level visibility and render flags without disabling the underlying skeleton.
- [ ] **RM-0341** P1/M — Add deterministic character export contracts for geometry, skeleton, morphs, and animation clips.
- [ ] **RM-0342** P1/M — Add regression tests for skinning deformation, morph weights, and retargeting mappings.
- [ ] **RM-0343** P2/M — Add an import report with warnings, repaired fields, and unsupported-feature inventory.
- [ ] **RM-0344** P2/L — Add a character preset marketplace format with license and compatibility metadata.
- [ ] **RM-0345** P2/M — Add animation retarget previews that compare source and target poses side by side.
- [ ] **RM-0346** P2/M — Add support for animated props driven by the same rig graph as characters.
- [ ] **RM-0347** P2/M — Add character shadow and contact-shadow tuning controls.
- [ ] **RM-0348** P2/L — Add a reusable dialogue character template with rig, visemes, subtitles, and camera presets.
- [ ] **RM-0349** P1/M — Add clear capability errors when a character feature is unsupported by the active renderer.
- [ ] **RM-0350** P0/M — Document the complete character pipeline and validate each stage with fixture assets.
