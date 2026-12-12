# 11 — Compositing & Motion Graphics

Scope: provide a compositor and graphics layer strong enough for titles, callouts, data visuals, overlays, and multi-pass finishing without leaving the project format.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0501** P0/H — Define a compositing graph with explicit layer ordering, blend modes, alpha semantics, and output color space.
- [ ] **RM-0502** P1/H — Add 2D transform layers with anchor, position, scale, rotation, skew, and opacity.
- [ ] **RM-0503** P1/M — Add group and precomposition nodes that isolate transforms and reusable effect stacks.
- [ ] **RM-0504** P1/H — Add rectangular, elliptical, polygon, and bezier masks with feather and expansion controls.
- [ ] **RM-0505** P1/M — Add mask modes for add, subtract, intersect, and difference with deterministic evaluation.
- [ ] **RM-0506** P1/M — Add track mattes and alpha/luma matte workflows with explicit source assignment.
- [ ] **RM-0507** P1/H — Implement standard blend modes including normal, add, multiply, screen, overlay, soft light, and difference.
- [ ] **RM-0508** P2/M — Add advanced blend modes with documented color-space behavior and fallback rendering.
- [ ] **RM-0509** P1/M — Add opacity and fill controls that behave consistently with premultiplied alpha.
- [ ] **RM-0510** P2/H — Add adjustment layers that apply effects to everything below them inside a group.
- [ ] **RM-0511** P1/M — Add blur, glow, shadow, and outline effects with quality tiers and deterministic sampling.
- [ ] **RM-0512** P2/M — Add distortion effects such as wave, bulge, displacement, and lens warp.
- [ ] **RM-0513** P2/H — Add chroma keying with spill suppression, edge refinement, and preview diagnostics.
- [ ] **RM-0514** P2/H — Add planar tracking and stabilization hooks derived from analyzed footage.
- [ ] **RM-0515** P2/M — Add corner-pin and perspective placement for screens, signs, and product surfaces.
- [ ] **RM-0516** P1/H — Add vector shape layers with fills, strokes, joins, caps, dashes, and compound paths.
- [ ] **RM-0517** P2/H — Add shape morphing between compatible paths with explicit point-matching rules.
- [ ] **RM-0518** P2/M — Add trim-path and reveal animations for lines, arrows, and diagrams.
- [ ] **RM-0519** P1/H — Add text layers with paragraph layout, alignment, spacing, and transform controls.
- [ ] **RM-0520** P2/H — Add text animators for per-character, per-word, and per-line transforms and opacity.
- [ ] **RM-0521** P2/M — Add typewriter, highlight, slide, pop, and kinetic typography presets.
- [ ] **RM-0522** P1/M — Add reusable lower-third, title-card, callout, and end-screen components.
- [ ] **RM-0523** P2/M — Add shape and text boolean operations for badges, labels, and infographic elements.
- [ ] **RM-0524** P1/M — Add transitions including cut, dissolve, slide, wipe, zoom, and luma-matte transitions.
- [ ] **RM-0525** P2/M — Add transition customization with direction, easing, border, and duration controls.
- [ ] **RM-0526** P2/H — Add a safe expression or parameter-binding system for motion-graphics repetition and timing.
- [ ] **RM-0527** P1/M — Add cloning and repeater tools for grids, patterns, and stepped animations.
- [ ] **RM-0528** P2/M — Add procedural backgrounds such as gradients, noise, grids, and animated patterns.
- [ ] **RM-0529** P1/M — Add overlay-safe rendering for transparent video and alpha-containing image sequences.
- [ ] **RM-0530** P1/M — Add compositor color management with explicit linear/sRGB boundaries and premultiplication rules.
- [ ] **RM-0531** P2/M — Add LUT and color-grade effects that can be scoped to layers or groups.
- [ ] **RM-0532** P2/M — Add masks and effects to 3D scene renders without flattening editable camera metadata prematurely.
- [ ] **RM-0533** P2/M — Add depth-based compositing hooks for fog, depth blur, and atmospheric overlays.
- [ ] **RM-0534** P1/M — Add nested compositions with independent resolution, duration, and color settings.
- [ ] **RM-0535** P2/M — Add composition instancing with time offsets and parameter overrides.
- [ ] **RM-0536** P2/M — Add cached render nodes so unchanged subgraphs do not recompute every frame.
- [ ] **RM-0537** P2/M — Add GPU and CPU compositor parity tests for blend modes, masks, and effects.
- [ ] **RM-0538** P1/M — Add layer bounds, region-of-interest rendering, and crop controls for faster previews.
- [ ] **RM-0539** P2/M — Add motion blur and frame blending for 2D layers where applicable.
- [ ] **RM-0540** P2/M — Add glow, bloom, and light-wrap effects tuned for titles and UI overlays.
- [ ] **RM-0541** P1/M — Add graph and chart primitives for bars, lines, pies, progress rings, and counters.
- [ ] **RM-0542** P2/M — Add data-driven motion-graphics bindings from project variables and external JSON.
- [ ] **RM-0543** P2/M — Add an overlay inspector that reports blend mode, bounds, masks, effects, and dependencies.
- [ ] **RM-0544** P1/M — Add agent-facing commands to create layers, apply effects, set blend modes, and inspect composition output.
- [ ] **RM-0545** P1/M — Add deterministic compositor snapshots and digest checks for regression testing.
- [ ] **RM-0546** P2/M — Add alpha and premultiplication validation to prevent dark fringes and incorrect compositing.
- [ ] **RM-0547** P2/L — Add a motion-graphics template pack with editable colors, text, and timing variables.
- [ ] **RM-0548** P2/M — Add render-order and dependency visualization for complex compositions.
- [ ] **RM-0549** P1/M — Add regression fixtures for masks, mattes, blend modes, text, and transitions.
- [ ] **RM-0550** P0/M — Document compositor semantics and make unsupported effect combinations fail explicitly.
