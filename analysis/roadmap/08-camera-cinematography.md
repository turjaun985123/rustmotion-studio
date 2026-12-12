# 08 — Camera & Cinematography

Scope: turn the single camera into a controllable shot system with practical framing, lens, focus, motion, and review tools.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0351** P0/H — Introduce first-class camera entities with stable IDs, transform, projection, clipping, and target metadata.
- [ ] **RM-0352** P1/H — Support multiple cameras per scene and an explicit active-camera selection for preview and render.
- [ ] **RM-0353** P1/H — Add a shot list with camera assignments, frame ranges, names, notes, and export ordering.
- [ ] **RM-0354** P1/M — Add perspective and orthographic projection with validated sensor, focal length, and clipping settings.
- [ ] **RM-0355** P1/M — Add camera presets for wide, standard, portrait, macro, product, and cinematic looks.
- [ ] **RM-0356** P2/M — Add anamorphic, spherical, and custom lens metadata with safe-area implications.
- [ ] **RM-0357** P1/M — Add framing guides for rule of thirds, center cross, title-safe, and social aspect-ratio zones.
- [ ] **RM-0358** P1/M — Add subject framing helpers that report headroom, look-room, and subject scale against a target.
- [ ] **RM-0359** P2/H — Add camera-target tracking with damped follow and explicit target-offset controls.
- [ ] **RM-0360** P1/M — Add look-at and aim constraints with roll control and up-vector validation.
- [ ] **RM-0361** P2/H — Add handheld noise and shake profiles with deterministic seeds and amplitude/frequency controls.
- [ ] **RM-0362** P2/M — Add shoulder, dolly, crane, and orbit rigs as reusable camera-rig components.
- [ ] **RM-0363** P2/M — Add rail and spline camera paths with arc-length timing and tangent alignment.
- [ ] **RM-0364** P2/M — Add focus distance and aperture animation with a depth-of-field preview.
- [ ] **RM-0365** P2/M — Add focus pull targets and rack-focus helpers linked to subjects or marks.
- [ ] **RM-0366** P2/M — Add camera collision and obstruction avoidance for interior and crowd scenes.
- [ ] **RM-0367** P2/M — Add camera shake and roll limits that can be validated before render.
- [ ] **RM-0368** P1/M — Add shot transitions such as cut, dissolve, fade, and match-cut at the sequence level.
- [ ] **RM-0369** P2/M — Add camera-space overlays for frame borders, center marks, and subject labels in review renders.
- [ ] **RM-0370** P1/M — Add safe-area and aspect-ratio validation for horizontal, vertical, square, and custom outputs.
- [ ] **RM-0371** P1/M — Add camera keyframe channels for transform, lens, focus, exposure, and clipping.
- [ ] **RM-0372** P2/M — Add camera animation baking for export while preserving editable source curves.
- [ ] **RM-0373** P2/M — Add camera motion trails and path visualization in preview without affecting final output.
- [ ] **RM-0374** P2/M — Add shot thumbnails and storyboard frames generated from each camera range.
- [ ] **RM-0375** P2/M — Add a shot comparison mode that renders the same frame through multiple cameras.
- [ ] **RM-0376** P1/M — Add camera metadata to render manifests for reproducibility and review.
- [ ] **RM-0377** P2/M — Add exposure lock and auto-exposure simulation with explicit metering regions.
- [ ] **RM-0378** P2/M — Add white-balance presets and camera-level color temperature controls.
- [ ] **RM-0379** P2/M — Add camera-level post-effect overrides for lens distortion, vignette, and grain.
- [ ] **RM-0380** P2/M — Add a virtual monitor view with letterboxing and output-resolution preview.
- [ ] **RM-0381** P1/M — Add agent-facing commands to create cameras, set transforms, assign shots, and query framing metrics.
- [ ] **RM-0382** P1/M — Add deterministic camera interpolation that handles quaternion shortest-path rotation.
- [ ] **RM-0383** P2/M — Add camera collision warnings when near clipping planes intersect subject geometry.
- [ ] **RM-0384** P2/M — Add per-shot render settings overrides without mutating the project-level defaults.
- [ ] **RM-0385** P2/M — Add camera animation retargeting from a reference shot for consistent motion language.
- [ ] **RM-0386** P2/L — Add a shot-pattern library for explainer videos, interviews, product spins, and social hooks.
- [ ] **RM-0387** P2/M — Add moving-subject framing guidance with adjustable composition weights.
- [ ] **RM-0388** P2/M — Add camera-aware selection and gizmo behavior in the editor.
- [ ] **RM-0389** P2/M — Add camera visibility masks for UI layers, characters, and environment groups.
- [ ] **RM-0390** P2/M — Add stereoscopic metadata hooks without claiming stereo rendering support.
- [ ] **RM-0391** P1/M — Add shot-range validation for gaps, overlaps, and missing cameras before export.
- [ ] **RM-0392** P2/M — Add a shot notes and approval field that can be surfaced in review workflows.
- [ ] **RM-0393** P2/M — Add deterministic camera shake tests across seeds and frame rates.
- [ ] **RM-0394** P2/M — Add camera clipping and near-plane diagnostics for tiny props and close-up shots.
- [ ] **RM-0395** P2/M — Add camera motion smoothing with explicit preservation of intentional snaps.
- [ ] **RM-0396** P1/M — Add regression fixtures for focal length, framing guides, focus, and shot transitions.
- [ ] **RM-0397** P2/L — Add an interview two-camera template with alternating shot ranges and safe framing.
- [ ] **RM-0398** P2/L — Add a product turntable camera template with lighting and export presets.
- [ ] **RM-0399** P2/M — Add camera diagnostics to the session telemetry stream without leaking scene content.
- [ ] **RM-0400** P0/M — Document camera conventions, coordinate handedness, units, and interpolation rules.
