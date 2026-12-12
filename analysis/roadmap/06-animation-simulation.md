# 06 — Animation & Simulation

Scope: make motion authorable, inspectable, and deterministic across keyframes, procedural systems, constraints, physics, and agent-driven edits.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0251** P0/H — Formalize a typed animation model covering channels, keyframes, interpolation, modifiers, and ownership by node or component.
- [ ] **RM-0252** P1/M — Add scalar, vector, quaternion, color, and discrete keyframe types with unit-aware validation.
- [ ] **RM-0253** P0/M — Implement linear, stepped, cubic, and bezier interpolation with identical evaluation in preview, render, and CLI.
- [ ] **RM-0254** P1/M — Add editable bezier handles with tangent modes, broken-handle support, and overshoot warnings.
- [ ] **RM-0255** P1/H — Build a curve editor data model that supports multi-channel selection, normalization, and zoom-independent editing.
- [ ] **RM-0256** P1/M — Add easing presets and reusable curve assets for consistent motion language across a production.
- [ ] **RM-0257** P2/H — Add animation layers with replace, add, multiply, and mask modes for iterative motion editing.
- [ ] **RM-0258** P2/H — Add additive animation clips for breathing, secondary motion, and procedural overlays.
- [ ] **RM-0259** P1/H — Introduce named animation clips with in/out ranges, loop modes, and event tracks.
- [ ] **RM-0260** P1/H — Add clip blending with crossfade, weighted stacks, and deterministic evaluation order.
- [ ] **RM-0261** P2/H — Add a state machine with states, transitions, conditions, and a runtime that can be inspected by the session API.
- [ ] **RM-0262** P2/M — Add transition interruption rules and blend durations so agent-triggered state changes remain predictable.
- [ ] **RM-0263** P1/M — Add animation events for footfalls, dialogue cues, particle bursts, and render-time hooks.
- [ ] **RM-0264** P1/M — Add loop markers, cycle offsets, and phase controls for walk, run, and ambient loops.
- [ ] **RM-0265** P1/M — Add root-motion extraction and application with explicit options for in-place versus world movement.
- [ ] **RM-0266** P1/H — Add parent, position, rotation, scale, and aim constraints with evaluation-order diagnostics.
- [ ] **RM-0267** P2/M — Add look-at constraints with up-vector controls, damping, and target-weight blending.
- [ ] **RM-0268** P1/M — Add constraint influence animation and a visible dependency graph for debugging.
- [ ] **RM-0269** P2/M — Add spring and damped secondary motion for hair, tails, accessories, and camera shake.
- [ ] **RM-0270** P2/H — Implement two-bone IK with pole-vector control, stretch limits, and deterministic solver settings.
- [ ] **RM-0271** P2/H — Add full-body or multi-joint IK with iteration budgets and failure diagnostics instead of silent approximation.
- [ ] **RM-0272** P2/H — Add foot-planting and ground-alignment helpers that work with uneven terrain and moving platforms.
- [ ] **RM-0273** P2/M — Add motion warping for aligning authored clips to targets such as ledges, marks, and interaction points.
- [ ] **RM-0274** P2/M — Add path-constrained animation with arc-length parameterization and tangent orientation.
- [ ] **RM-0275** P2/M — Add editable spline paths with automatic handles and a consistent path evaluator shared by camera and motion systems.
- [ ] **RM-0276** P2/M — Add procedural noise and wiggle modifiers with deterministic seeds and frequency controls.
- [ ] **RM-0277** P2/H — Add a safe driver system for linking parameters such as speed-to-cycle-rate or camera-distance-to-FOV.
- [ ] **RM-0278** P1/M — Add animation sampling with explicit rates, tolerance, and key reduction for export.
- [ ] **RM-0279** P1/M — Add animation baking with before/after comparison and preservation of unselected channels.
- [ ] **RM-0280** P2/H — Add skeleton and animation retargeting with bone mapping profiles and scale compensation.
- [ ] **RM-0281** P1/H — Import animation clips from supported interchange formats into the internal normalized animation model.
- [ ] **RM-0282** P1/M — Export animation clips with documented sampling behavior and deterministic metadata.
- [ ] **RM-0283** P1/M — Add loop validation that detects discontinuities in position, rotation, and velocity.
- [ ] **RM-0284** P2/M — Add time-remapping curves for slow motion, speed ramps, and reversed sections.
- [ ] **RM-0285** P2/M — Add reverse playback that correctly handles quaternion and bezier evaluation.
- [ ] **RM-0286** P1/M — Add motion-trail visualization for debugging path and timing without changing render output.
- [ ] **RM-0287** P2/H — Add a deterministic rigid-body simulation layer with explicit gravity, damping, and solver settings.
- [ ] **RM-0288** P2/M — Add sphere, box, capsule, and mesh colliders with a clear approximation report for unsupported shapes.
- [ ] **RM-0289** P2/H — Add fixed and hinged joints plus breakable constraints for props and simple machines.
- [ ] **RM-0290** P2/H — Add cloth and soft-body simulation hooks with bounded substeps and cacheable results.
- [ ] **RM-0291** P2/H — Add a particle system with emitters, lifetime, velocity, forces, color, and size curves.
- [ ] **RM-0292** P2/M — Add particle collision, spawning, and death events with deterministic ordering.
- [ ] **RM-0293** P0/M — Define a fixed-timestep simulation contract so identical inputs produce identical outputs across machines.
- [ ] **RM-0294** P1/M — Add simulation caching keyed by scene digest, settings, and seed for fast re-renders.
- [ ] **RM-0295** P1/M — Add simulation invalidation rules so editing an unrelated object does not discard expensive caches.
- [ ] **RM-0296** P2/M — Add simulation debug overlays for colliders, contacts, constraints, and active particles.
- [ ] **RM-0297** P1/M — Add agent-facing commands to query animated values at a time, list channels, and preview a pose without rendering.
- [ ] **RM-0298** P1/M — Add regression tests for interpolation, constraints, retargeting, and simulation determinism.
- [ ] **RM-0299** P2/L — Add motion presets and reusable animation graphs for common explainer and social-video patterns.
- [ ] **RM-0300** P0/M — Document evaluation order and failure modes for every animation and simulation subsystem.
