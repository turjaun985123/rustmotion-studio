# Physics, Cloth, Hair, Particles & Simulation (Wave 15)

The simulation layer (`simulation` in the project RON, schema
v1, RM-1451..1500) is additive: projects without `simulation`
serialize and render exactly as before (golden gate).
Multi-scene projects carry it per scene; single-scene at top
level. Downgrade to format v3 refuses simulation projects
rather than dropping data.

Example: `projects/examples/sim-showcase` (12 s: crate stack,
CCD ball + trigger, cloth flag in wind, particle title burst,
ragdoll collapse + recovery, destruction wall, pendulum,
convex gem, mesh rock, kinematic platform, soft jelly,
terrain mound, Bangla dialogue with karaoke subtitles).

## Determinism contract

Simulation is a pure function of the system definition +
frame:

- **Fixed timestep** (`settings.timestep`, default 1/60 s)
  with substeps; project frames interpolate between fixed
  steps. Frame-exact seek re-simulates from frame 0 (or
  replays a hash-keyed cache), so scrubbing never drifts.
- **Seeded randomness only** (`settings.seed`, per-emitter /
  per-group seeds, SplitMix64 streams). No wall clock, no
  HashMap iteration order: broadphase pairs, islands and
  particle order are sorted deterministically.
- **Parallel = sequential**: islands may solve on worker
  threads (`--workers N`); results merge in island order and
  the state hash is byte-identical to the sequential run
  (CI-proven).
- **Cache/bake/replay**: `sim bake` writes a cache keyed by
  the SHA-256 of the canonical definition. Editing anything
  that can change a result changes the key; replaying a stale
  cache is a typed `CacheMismatch` error, never a silent
  wrong answer. `bake_keyframes` exports body motion as
  keyframe tracks.
- The render manifest carries `simulation_hash` (the cache
  key) whenever a project has simulation.

## Solver

Position-based dynamics (XPBD-style): predict → broadphase
(spatial hash, deterministic pair order, layer/mask filter)
→ narrowphase contacts → iterate positional constraints
(contacts with friction clamped by μ·λ, joints) → derive
velocities → restitution pass. Chosen for stack/cloth
stability at bounded iteration counts on low-resource
hardware. Islands (union-find over contacts/joints) sleep
and wake as units.

## Model

- **Bodies** (`bodies`): `Dynamic | Kinematic | Static`,
  optional `target` scene-object id whose transform the body
  drives, mass/inertia from collider, friction, restitution,
  linear/angular damping, gravity scale, collision
  layer/mask, CCD flag, sleeping, start frame, initial
  impulse/angular impulse.
- **Colliders**: `Sphere`, `Box`, `Capsule`, `Plane`
  (infinite, static only), `Convex` and `Mesh` point clouds.
  Convex/mesh are approximated by their oriented bounds box;
  `approximation_report` states exactness, bounds volume,
  estimated hull volume and overestimate ratio. Exact
  mesh-mesh collision is **not** claimed.
- **Joints** (`joints`): `Fixed`, `Hinge`, `Ball`, `Spring`,
  `Distance`, `Angular` with local anchors, hinge axis,
  angle limits, rest length, stiffness/damping, and
  breakable joints (`break_force`, emits a `joint_break`
  event).
- **Force fields** (`force_fields`): `Wind`, `Turbulence`
  (deterministic value noise), `Attractor`, `Vortex`, with
  center/radius falloff; optionally affect cloth/hair/
  particles.
- **Triggers** (`triggers`): AABB volumes emitting
  `trigger_enter` / `trigger_exit` events (session/RMScript
  visible in evaluation output); entering wakes sleepers.
- **Cloth** (`cloths`): verlet grid, structural + shear
  constraints, pins `[col, row]`, wind scale, collision with
  static bodies/terrain, optional self-collision
  approximation. Rendered as oriented thin-box cells.
- **Hair** (`hairs`): verlet guide strands from authored
  roots, segment length/stiffness/damping, force-field
  response. (Guide curves only; no render-time strand
  interpolation is claimed.)
- **Soft bodies** (`soft_bodies`): squash-and-stretch sphere
  approximation with ground squash; can drive a target
  object.
- **Particles** (`emitters`): seeded rate + burst emission,
  spread, lifetime, size/color over life, gravity scale,
  drag, collision with static bodies/terrain with bounce,
  emissive. Rendered as instanced-style dynamic primitives
  in deterministic spawn order.
- **Destruction** (`destruction`): pre-fractured chunk
  bodies held fixed until `trigger_frame`, then seeded
  fracture impulses + a `destruction` event.
- **Terrain** (`terrains`): bilinear heightfield with
  `height_at` / `normal_at`, ground queries
  (`sim ground`), and contact support.
- **Ragdolls** (`ragdolls`): bone bodies + joint limits,
  held at the authored animated pose before `start_frame`,
  fully simulated until `recover_frame`, then blended back
  to the animated pose over `recover_duration_frames`
  (weight 1 → 0). `ragdoll_from_bones` generates capsule
  bodies + ball joints from bone definitions. Bones render
  as colored boxes; skinning a character mesh to the
  ragdoll is not claimed.

## Budgets, presets, limits

Hard limits (`settings.limits`, defaults: 512 bodies,
20 000 particles, 50 000 pairs, 200 000 steps, 256 MiB
estimated) are enforced by preflight with typed errors —
never panics, never silent clamps. The low-resource profile
caps at 128 bodies / 4 000 particles.

Quality presets scale the authored settings:

| Preset | Substeps | Iterations | Particle cap |
| --- | --- | --- | --- |
| Preview | authored | half (min 4) | 50% |
| Review | authored | authored | 100% |
| Final | ×2 | ×2 | 100% |
| LowResource | authored | half (min 4) | 25% |

`sim metrics [--profile low-resource]` reports bodies,
particles, steps and memory estimates against the caps;
`sim health` adds validation, compatibility and collider
approximation reports. Native evaluation is fully supported;
the wasm32 build compiles (`rm-web`), but browser runtime
simulation is not yet claimed.

## Surfaces

- **CLI**: `rustmotion sim inspect|validate|evaluate
  [--workers N]|metrics|bake|replay|explain|ground|export|
  import|preset|health` (JSON per line, exit 2 validation).
- **Session/MCP**: `sim_state`, `sim_inspect`, `sim_validate`,
  `sim_evaluate`, `sim_set`, `sim_body_set`,
  `sim_body_delete`, `sim_joint_set`, `sim_emitter_set`,
  `sim_bake`, `sim_replay`, `sim_metrics`, `sim_explain`,
  `sim_ground`, `sim_export`, `sim_import`, `sim_health`.
  Mutations go through typed bridge edits
  (`setSimulation`, `upsertSimBody`, …), scene-aware.
- **RMScript**: queries `sim_state()`, `sim_evaluate({frame})`,
  `sim_metrics()`; construction `set_simulation`,
  `add_sim_body`, `delete_sim_body`, `add_sim_joint`,
  `add_sim_emitter`. Example: `examples/scripts/sim-fox.rms`.
- **Editor**: Simulation bottom panel (summary, quality
  budget, body/joint/emitter/ragdoll/cloth lists, ragdoll
  weight at playhead, problems) with a working debug-overlay
  toggle (colliders/contacts/velocities/field markers drawn
  as primitives). EN/বাংলা strings; Ctrl+K palette entry.

## Invariants

`SIM_INVARIANTS` (also in `sim inspect` output):

1. fixed timestep: state at a frame depends only on the system definition, seed and frame
2. seeded randomness only; no wall clock or hash-map ordering in result paths
3. contacts, pairs and islands are processed in sorted body-id order
4. cache replay is byte-identical to fresh simulation when the cache key matches
5. parallel island solving merges in island order and equals sequential results
6. hard limits reject oversized simulations with typed errors, never silent clamps
7. sleeping bodies wake on new contacts, forces, triggers or edits
8. simulation never mutates the authored project; bake writes explicit keyframes

## Honest limits

- Convex/mesh colliders are bounds-box approximations with
  reports; no exact mesh-mesh narrowphase.
- Cloth self-collision is a coarse approximation; hair is
  guide strands without render interpolation.
- Ragdoll bones render as boxes; no skinned-mesh ragdoll.
- Soft bodies are a squash sphere, not FEM/pressure volume.
- Browser/WebGPU runtime simulation is compile-proven only.
- CI rendering is Mesa llvmpipe software Vulkan; the user's
  Vega 7 PC remains the production renderer and visual gate.
