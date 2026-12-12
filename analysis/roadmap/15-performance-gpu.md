# 15 — Performance & GPU

Scope: establish measured performance budgets and remove structural bottlenecks in scene evaluation, GPU submission, encoding, and editor interaction.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0701** P0/H — Define per-operation performance budgets for startup, project load, scrubbing, preview, frame render, encode, and export.
- [ ] **RM-0702** P0/M — Add a repeatable benchmark suite covering core evaluation, renderer, audio, compositor, and encoding paths.
- [ ] **RM-0703** P1/M — Add benchmark result storage with machine metadata and regression thresholds.
- [ ] **RM-0704** P1/H — Profile frame time by phase and identify the dominant CPU and GPU costs before optimizing.
- [ ] **RM-0705** P1/H — Persist GPU buffers, textures, pipelines, and bind groups across frames where contents are unchanged.
- [ ] **RM-0706** P1/H — Add staging-buffer pooling and asynchronous uploads to avoid per-frame allocation stalls.
- [ ] **RM-0707** P2/H — Use a frame task graph to overlap independent CPU evaluation, GPU submission, and readback work.
- [ ] **RM-0708** P1/M — Add bounded multithreaded command encoding where the graphics backend supports it safely.
- [ ] **RM-0709** P1/M — Add memory budgets for meshes, textures, render targets, and caches with explicit eviction.
- [ ] **RM-0710** P1/H — Add allocation tracking and leak detection for long-running editor and worker sessions.
- [ ] **RM-0711** P1/M — Reduce per-frame allocations in scene traversal, animation evaluation, and draw-list construction.
- [ ] **RM-0712** P2/M — Add buffer and texture suballocation for small resources without fragmenting memory.
- [ ] **RM-0713** P1/M — Sort draw calls by pipeline, material, and mesh to reduce redundant state changes.
- [ ] **RM-0714** P1/M — Add spatial partitioning for large scenes to accelerate culling and picking.
- [ ] **RM-0715** P2/M — Add hierarchical bounds updates so animated objects do not force full-scene recomputation.
- [ ] **RM-0716** P1/M — Add texture mipmaps, anisotropy controls, and compression policies tuned for preview and final quality.
- [ ] **RM-0717** P2/M — Add shader variant caching and pipeline cache persistence across runs where supported.
- [ ] **RM-0718** P2/M — Reduce shader permutations by composing features through bounded defines and fallback variants.
- [ ] **RM-0719** P1/M — Add async readback for preview, thumbnails, and verification so the render loop is not blocked.
- [ ] **RM-0720** P2/M — Add occlusion culling or coarse visibility data for dense interior and city scenes.
- [ ] **RM-0721** P1/M — Add CPU/GPU work counters to identify unnecessary skinning, morph, or material updates.
- [ ] **RM-0722** P2/M — Add SIMD-friendly data layouts for transforms, skinning, particles, and audio mixing.
- [ ] **RM-0723** P1/M — Add a thread pool with bounded queues and avoid blocking the UI or render thread.
- [ ] **RM-0724** P1/M — Add lock-contention instrumentation and remove global locks from hot paths.
- [ ] **RM-0725** P2/M — Add parallel asset import and thumbnail generation with deterministic ordering of results.
- [ ] **RM-0726** P1/M — Add content-addressed decoding caches so repeated asset use avoids repeated CPU work.
- [ ] **RM-0727** P1/M — Add incremental scene evaluation that reuses unchanged animation, transforms, and material state.
- [ ] **RM-0728** P2/M — Add dirty-region rendering for preview updates that only affect part of the frame.
- [ ] **RM-0729** P1/M — Add startup profiling and defer nonessential initialization until after the first usable frame.
- [ ] **RM-0730** P2/M — Add lazy loading for heavy assets and optional preloading hints based on timeline proximity.
- [ ] **RM-0731** P1/M — Add adaptive quality that trades samples, resolution, and effects against frame budget.
- [ ] **RM-0732** P2/M — Add GPU timing queries and per-pass breakdowns to the performance overlay.
- [ ] **RM-0733** P2/M — Add device-selection overrides and a benchmark-derived default adapter choice.
- [ ] **RM-0734** P2/M — Add fallback behavior for low-memory, integrated, and software-rendered GPUs.
- [ ] **RM-0735** P2/M — Add thermal and power-state awareness only where platform APIs expose reliable signals.
- [ ] **RM-0736** P1/M — Add frame-time percentile reporting rather than relying on averages alone.
- [ ] **RM-0737** P2/M — Add large-scene stress fixtures with thousands of objects, materials, and animation channels.
- [ ] **RM-0738** P1/M — Add a fast path for static scenes with no animation or simulation changes.
- [ ] **RM-0739** P1/M — Add batching for text and UI overlay rendering to reduce draw calls.
- [ ] **RM-0740** P2/M — Add substep and budget controls for expensive simulation and post-processing effects.
- [ ] **RM-0741** P1/M — Add memory-mapped or streaming reads for large assets instead of full-file copies where safe.
- [ ] **RM-0742** P1/M — Add bounded worker concurrency to prevent oversubscription during distributed rendering.
- [ ] **RM-0743** P2/M — Add encoding pipeline profiling and tune queue depth, threads, and preset choices.
- [ ] **RM-0744** P2/M — Add cache warming for repeated renders of the same project and camera.
- [ ] **RM-0745** P1/M — Add performance regression gates that report deltas without failing on noisy microbenchmarks.
- [ ] **RM-0746** P2/M — Add capability-aware defaults so the same project remains usable across GPU tiers.
- [ ] **RM-0747** P2/M — Add documented performance profiles for laptop, desktop, and headless worker classes.
- [ ] **RM-0748** P1/M — Add resource cleanup verification after project close, render completion, and worker shutdown.
- [ ] **RM-0749** P2/M — Add an optimization backlog generated from measured profiles rather than speculative rewrites.
- [ ] **RM-0750** P0/M — Document measured baselines, hardware assumptions, and the cost of every quality tier.
