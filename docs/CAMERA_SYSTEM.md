# Camera system

Format version 2 adds a camera track: one motion over a frame
range, plus optional seeded shake. Evaluation is a pure function
of the exact frame number. Progress is clamped outside the track
range, so earlier frames hold the opening framing and later
frames hold the closing framing. Presets ease with smoothstep;
keyframed tracks carry their own per-key easing.

```ron
camera_track: Some((
    start_frame: 0,
    duration_frames: Some(90),   // default: project duration
    motion: Orbit(
        center: (x: 0.0, y: 0.35, z: 0.0),
        radius_start: 3.4,
        radius_end: Some(2.6),   // push-in; larger = pull-back
        height_start: 1.0,
        height_end: Some(0.7),
        angle_start_deg: -40.0,
        angle_end_deg: 40.0,
    ),
    shake: Some((amplitude: 0.02, frequency_hz: 8.0, seed: 42)),
)),
```

## Motions

- **Keyframed** — `position_keys`, `look_at_keys` (Vec3 keys with
  time in seconds and easing), `fov_keys` (scalar keys). Empty
  lists keep the project's static camera values. This covers
  pan/tilt/dolly-zoom style moves authored by hand.
- **Orbit** — around `center`, or around a named object/character
  via `look_target`. Angle 0 is +Z from the focus, increasing
  toward +X. Radius/height start/end give push-in, pull-back, and
  crane moves. Optional `fov_degrees`.
- **Dolly** — `from` to `to`, looking at `look_at` or a named
  `look_target`. Closer `to` = push-in, farther = pull-back,
  wide-to-wide = establishing shot.
- **Follow** — `target` (object or character id), `offset`,
  `look_offset`, and `smoothing` (responsiveness per second;
  0 = rigid lock, up to 20). Smoothing is integrated
  frame-by-frame from frame 0 on every evaluation, so any frame
  is identical regardless of render order; cost is O(frame) per
  frame, documented and bounded by project length.
- **Tracking** — camera travels `from` to `to` while looking at a
  moving `target` plus `look_offset`.

Camera targets track object positions (animation tracks applied)
and character placement positions. Character root motion is not
included in the target position.

## Shake

`shake: Some((amplitude, frequency_hz, seed))` adds deterministic
value-noise offset to the camera position (and half of it to the
look-at). Same seed + frame = same offset on every machine, in
any render order. Amplitude is peak offset in world units.

## Validation

Unknown targets, non-positive orbit radius, out-of-range fov,
bad key tracks, and invalid shake/smoothing values are rejected
by `rustmotion validate` with named errors.
