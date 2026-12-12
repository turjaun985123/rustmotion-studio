# 13 — Preview & Playback

Scope: deliver fast, honest previews that match final rendering closely enough for creative decisions while remaining controllable from the session API.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0601** P0/H — Define a preview contract covering resolution, quality, color, frame rate, and expected mismatch from final output.
- [ ] **RM-0602** P0/H — Add a live viewport path that renders the active camera through the same scene evaluator as final rendering.
- [ ] **RM-0603** P1/H — Add frame streaming from the renderer to the editor with bounded queues and cancellation.
- [ ] **RM-0604** P1/H — Add proxy rendering with reduced resolution, samples, effects, and texture detail.
- [ ] **RM-0605** P1/M — Add adaptive quality that responds to interaction, playback, and device load.
- [ ] **RM-0606** P1/H — Add responsive scrubbing with frame coalescing so dragging never blocks indefinitely.
- [ ] **RM-0607** P1/H — Add deterministic playback with play, pause, stop, loop, step, and in/out range controls.
- [ ] **RM-0608** P1/M — Add audio/video synchronization with drift measurement and correction thresholds.
- [ ] **RM-0609** P1/M — Add dropped-frame and late-frame indicators that report actual preview behavior.
- [ ] **RM-0610** P1/M — Add resolution scaling and aspect-fit modes for editor panels and external monitors.
- [ ] **RM-0611** P1/M — Add camera switching in preview without recompiling the scene.
- [ ] **RM-0612** P1/M — Add safe-area, framing, and composition overlays that can be toggled independently.
- [ ] **RM-0613** P1/M — Add bounds, grid, origin, and light debug overlays.
- [ ] **RM-0614** P2/M — Add histogram, waveform, vectorscope, and false-color exposure tools.
- [ ] **RM-0615** P2/M — Add focus peaking and zebra exposure warnings.
- [ ] **RM-0616** P2/M — Add color picker sampling from the preview with correct color-space reporting.
- [ ] **RM-0617** P1/M — Add A/B comparison against a saved render, reference image, or previous version.
- [ ] **RM-0618** P1/M — Add snapshot capture with frame number, camera, settings, and digest metadata.
- [ ] **RM-0619** P1/M — Add preview caching keyed by scene digest, camera, frame, and quality profile.
- [ ] **RM-0620** P2/H — Add background preview rendering that does not steal foreground interaction resources.
- [ ] **RM-0621** P1/M — Add cancellation and supersession when a newer preview request arrives.
- [ ] **RM-0622** P1/M — Add frame stepping with exact timecode and frame-number display.
- [ ] **RM-0623** P2/M — Add loop-region audition for animation and audio review.
- [ ] **RM-0624** P1/M — Add playhead synchronization between timeline, curve editor, viewport, and audio waveform.
- [ ] **RM-0625** P2/M — Add remote preview clients that receive streams through a documented, authenticated protocol.
- [ ] **RM-0626** P2/H — Add low-latency preview streaming for browser-based review without exposing raw filesystem paths.
- [ ] **RM-0627** P2/M — Add encoder-backed preview for long timelines where frame-by-frame rendering is too slow.
- [ ] **RM-0628** P1/M — Add preview quality presets for blocking, animation review, lighting review, and final-check.
- [ ] **RM-0629** P2/M — Add per-pass preview modes for beauty, depth, normals, alpha, and mattes.
- [ ] **RM-0630** P2/M — Add render-region preview for checking a small area at full quality.
- [ ] **RM-0631** P1/M — Add failure recovery when the GPU device is lost or the preview process crashes.
- [ ] **RM-0632** P1/M — Add a preview health report covering quality, dropped frames, cache status, and estimated final cost.
- [ ] **RM-0633** P2/M — Add configurable preview frame rate independent from project frame rate.
- [ ] **RM-0634** P2/M — Add motion smoothing or frame interpolation only as an explicitly labeled preview aid.
- [ ] **RM-0635** P2/M — Add multi-viewport layouts for camera, top, front, and side inspection.
- [ ] **RM-0636** P1/M — Add deterministic snapshot tests comparing preview and final output at matched settings.
- [ ] **RM-0637** P2/M — Add preview profiling counters for upload, evaluation, render, readback, and encode time.
- [ ] **RM-0638** P2/M — Add a “final render mismatch” warning when preview shortcuts change visible output materially.
- [ ] **RM-0639** P2/M — Add watch mode that rerenders the current frame after relevant project changes.
- [ ] **RM-0640** P1/M — Add manual refresh and stale-preview indicators instead of silently showing outdated frames.
- [ ] **RM-0641** P2/M — Add preview annotations that can be attached to frames without modifying scene data.
- [ ] **RM-0642** P2/M — Add short animated preview exports for sharing review clips.
- [ ] **RM-0643** P2/M — Add an external-monitor output path with frame pacing and color assumptions documented.
- [ ] **RM-0644** P2/M — Add preview authorization so remote agents can request but not necessarily view restricted content.
- [ ] **RM-0645** P1/M — Add agent-facing commands to seek, play a range, request a still, and query preview status.
- [ ] **RM-0646** P2/M — Add session events for preview started, progressed, completed, cancelled, and failed.
- [ ] **RM-0647** P1/M — Add memory budgets for preview caches with eviction policies and pressure reporting.
- [ ] **RM-0648** P2/L — Add optional hardware-accelerated display preview using platform-native surfaces.
- [ ] **RM-0649** P1/M — Add regression tests for scrubbing, cancellation, cache invalidation, and audio sync.
- [ ] **RM-0650** P0/M — Document preview limitations and ensure every degraded mode is surfaced to the user and API client.
