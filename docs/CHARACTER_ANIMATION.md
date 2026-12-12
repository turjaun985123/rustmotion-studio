# Character animation

Phase 2 adds imported glTF/GLB characters with skeletal
animation, driven from the project timeline. Everything is
evaluated by exact frame number: rendering frame 50 alone gives
the identical pose to frame 50 inside a sequence, which is what
makes chunked/CI rendering safe.

## Inspect an asset first

```sh
rustmotion inspect path/to/model.glb
```

Prints one JSON object: joint names, animation clips with
durations, mesh/material/texture counts, vertex/triangle counts,
and rest-pose bounds. This is the asset manifest an AI agent (or
you) uses to author actions without guessing clip names.

## Add a character to a project (format version 2)

```ron
characters: [
    (
        id: "fox",
        asset: "assets/Fox.glb",   // relative to the project dir
        transform: (
            position: (x: 0.0, y: 0.0, z: 0.0),
            rotation_euler_deg: (x: 0.0, y: 90.0, z: 0.0),
            scale: (x: 0.01, y: 0.01, z: 0.01),
        ),
        root_motion: false,
    ),
],
actions: [
    (character: "fox", clip: "Survey", start_frame: 0,
     duration_frames: 30, loop_mode: Once),
    (character: "fox", clip: "Walk", start_frame: 20,
     duration_frames: 70, blend_in_frames: 10, loop_mode: Loop),
],
```

- `asset` must be project-relative; absolute paths and `..` are
  rejected so projects stay portable. `rustmotion validate` opens
  the asset and checks every named clip exists.
- Action fields: `start_frame`, `duration_frames`, `speed`
  (default 1.0), `blend_in_frames` (default 0), `loop_mode`
  (`Once` / `Loop` / `PingPong`, default `Loop`).
- Overlapping actions for one character are allowed only when the
  later action's `blend_in_frames` covers the overlap — that is
  the crossfade. During the blend, poses interpolate (translation
  and scale lerp, rotation slerp) with smoothstep weighting.
- Before the first action its opening pose holds; after the last
  action its closing pose holds; gaps hold the previous pose.
- `root_motion: false` (default) pins horizontal translation of
  scene roots and top-level joints to rest, so the character
  animates in place at its placement. Vertical bob and hip sway
  are preserved. Set it true to apply authored root translation.

## What the importer supports

glTF 2.0 and GLB: node hierarchy (TRS or matrix), meshes with
POSITION / NORMAL / TEXCOORD_0 / COLOR_0 / JOINTS_0 / WEIGHTS_0,
indexed or non-indexed triangles, PBR base color factor + base
color texture (PNG/JPEG), double-sided materials, alpha mask,
skins with inverse bind matrices, and animation channels
(translation/rotation/scale; linear, step, and cubic-spline
interpolation per the glTF specification). Assets without NORMAL
get smooth computed normals. External buffers/images of a `.gltf`
resolve relative to the model file and may not escape its folder.

Typed load errors (never silent wrong rendering) for: morph
targets, Draco/meshopt, sparse accessors, alpha-blend materials,
non-base-color textures (normal/occlusion/emissive/
metallic-roughness), non-triangle primitive modes, animation
weight channels, and unknown required extensions.

Honest limits: shading is diffuse-only (metallic/roughness
factors are not shaded yet), no shadows or PBR, skinning is CPU
linear-blend with up to 4 joints per vertex, and cameras/lights
inside the asset are ignored — the project owns those.

## Example

`projects/examples/character-walk` — the Khronos Fox (CC0 model,
CC BY 4.0 rig/animation; see its `assets/LICENSE.md`) surveys,
crossfades into a walk cycle, and the camera orbits with a
push-in. 640x360, 30fps, 90 frames, rendered headlessly in CI.
