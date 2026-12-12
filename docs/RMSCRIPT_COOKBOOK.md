# RMScript Cookbook

Worked examples for scene, animation, and production work.
Every snippet runs with `rustmotion script run <file>` (edits
collected) or against a project with `--project <dir> --save`.

## A seeded forest in ten lines

```rmscript
for i in range(12) {
    let height = 0.8 + random(7, i) * 0.9;
    add_object({
        id: "tree-${i}", kind: "cube",
        position: vec3(-4 + i * 0.7, height / 2, -2),
        scale: vec3(0.3, height, 0.3),
        color: color("#2c5227"),
    });
}
```

Seeded `random(seed, index)` makes the forest identical on
every run and every machine — diffs stay meaningful.

## Dialogue with karaoke timing

```rmscript
let lines = [
    "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!",
    "ক্ষমা করো… বনটা অনেক বড়!",
    "বন্ধু, চলো একসাথে হাঁটি।",
];
for i in range(len(lines)) {
    add_dialogue({
        scene: i, character: "fox", text: lines[i],
        language: "bn", start_frame: 12, duration_frames: 66,
    });
}
```

## Keyframed sun arc

```rmscript
set_camera({
    scene: 0,
    position: vec3(0, 1.6, 6),
    look_at: vec3(0, 0.8, 0),
    fov: 42,
});
keyframes({
    target: "sun", property: "position",
    keys: [[0, vec3(-2.2, 1.6, -3), "smoothstep"],
           [3s, vec3(2.2, 0.9, -3), "smoothstep"]],
});
```

## Reuse with packages

```rmscript
// @capabilities: read, write
let helpers = import("fox-helpers");
helpers.dress_forest(0, 5, 7);
helpers.fox_line(0, "আমি স্কুলে যাচ্ছি, বিশ্বাস করো!", 12);
```

Resolve and run the full example:

```bash
rustmotion script package resolve examples/packages/fox-story-app \
  --registry examples/registry
rustmotion script run --package examples/packages/fox-story-app \
  --registry examples/registry --project target/scripted-scene --save
```

## Debugging a scene builder

```bash
printf 'continue\nwatch total + n\nlocals\ncontinue\nquit\n' | \
  rustmotion script debug examples/scripts/fox-story.rms --break 30
rustmotion script profile examples/scripts/fox-story.rms
```

## Query before you edit

```rmscript
let summary = scene_summary();
log("scenes: ${len(summary.scenes)}");
if len(summary.scenes) < 3 {
    add_scene({id: "sunset", duration_frames: 90});
}
```

Queries see the project as it was when the run started;
collected edits apply atomically after the script finishes.

## Assert-based script tests

```rmscript
fn fib(n) { if n < 2 { return n; } return fib(n - 1) + fib(n - 2); }
assert(fib(10) == 55, "fib(10)");
```

```bash
rustmotion script test examples/scripts/runtime-test.rms
```
