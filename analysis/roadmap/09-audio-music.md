# 09 — Audio & Music

Scope: build a trustworthy audio pipeline for dialogue, music, effects, mixing, and sample-accurate export across desktop and headless workflows.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0401** P0/H — Define a versioned audio model for clips, buses, sends, automation, fades, and master output.
- [ ] **RM-0402** P0/H — Standardize internal sample rate, channel layout, and sample format with explicit conversion at boundaries.
- [ ] **RM-0403** P1/H — Implement a documented windowed-sinc resampler with selectable quality tiers and anti-aliasing tests.
- [ ] **RM-0404** P1/M — Add sample-accurate clip placement independent of video frame boundaries.
- [ ] **RM-0405** P1/M — Support mono, stereo, and multichannel source assets with deterministic channel mapping.
- [ ] **RM-0406** P2/H — Add surround and immersive downmix rules with explicit speaker layouts and metadata.
- [ ] **RM-0407** P1/H — Build an audio bus graph with master, dialogue, music, effects, and user-defined groups.
- [ ] **RM-0408** P1/M — Add per-bus gain, mute, solo, pan, and metering with safe defaults.
- [ ] **RM-0409** P2/M — Add sends and returns for shared reverb and delay without duplicating processing.
- [ ] **RM-0410** P1/M — Add fade-in, fade-out, crossfade, and equal-power curves with click-free boundaries.
- [ ] **RM-0411** P1/M — Add waveform peak generation at multiple zoom levels and cache peaks by asset digest.
- [ ] **RM-0412** P1/M — Add waveform and spectral views that remain responsive for long recordings.
- [ ] **RM-0413** P2/M — Add audio scrubbing and frame-synced audition in the preview system.
- [ ] **RM-0414** P2/H — Add time stretching and pitch shifting with quality presets and deterministic output.
- [ ] **RM-0415** P1/M — Add silence detection, trim markers, and non-destructive region editing.
- [ ] **RM-0416** P1/M — Add peak normalization and loudness normalization as separate, explicitly labeled operations.
- [ ] **RM-0417** P1/H — Implement ITU/EBU loudness measurement and target presets for web, broadcast, and podcast delivery.
- [ ] **RM-0418** P1/M — Add true-peak limiting with oversampling and configurable ceiling.
- [ ] **RM-0419** P2/M — Add compression and expansion controls with attack, release, ratio, threshold, and makeup gain.
- [ ] **RM-0420** P2/M — Add parametric EQ bands with frequency, gain, Q, and bypass per band.
- [ ] **RM-0421** P2/M — Add convolution or algorithmic reverb with bounded impulse lengths and cacheable presets.
- [ ] **RM-0422** P2/M — Add delay, chorus, and modulation effects for music beds and stylized dialogue.
- [ ] **RM-0423** P2/H — Add dialogue ducking and sidechain compression driven by a dedicated voice bus.
- [ ] **RM-0424** P2/M — Add noise-gate and de-essing tools for voiceover cleanup.
- [ ] **RM-0425** P1/M — Add parameter automation for volume, pan, sends, and effect controls with curve editing.
- [ ] **RM-0426** P1/M — Add audio clip gain and fade handles independent from bus and effect settings.
- [ ] **RM-0427** P1/M — Add loop points, loop metadata, and deterministic loop rendering for music beds.
- [ ] **RM-0428** P1/M — Add audio markers for beats, cues, dialogue starts, and sound-effect accents.
- [ ] **RM-0429** P2/H — Add beat detection and tempo metadata as optional assistance, never as an unverified source of truth.
- [ ] **RM-0430** P1/M — Add sample-accurate synchronization between audio events and animation/subtitle markers.
- [ ] **RM-0431** P1/M — Add stem export for dialogue, music, effects, and master with matching durations.
- [ ] **RM-0432** P1/M — Add channel-layout-aware AAC, Opus, PCM, and WAV export profiles.
- [ ] **RM-0433** P1/M — Add deterministic audio mixdown metadata including sample rate, channels, loudness, and peak.
- [ ] **RM-0434** P2/M — Add audio-only preview and monitoring controls without requiring a video render.
- [ ] **RM-0435** P2/M — Add mix snapshots and A/B comparison for reviewing alternate balances.
- [ ] **RM-0436** P2/M — Add per-platform loudness and codec presets for YouTube, Reels, TikTok, and podcast delivery.
- [ ] **RM-0437** P1/M — Add asset import validation for corrupt files, unsupported codecs, and misleading extensions.
- [ ] **RM-0438** P2/M — Add audio metadata extraction for title, artist, album, license, and source provenance.
- [ ] **RM-0439** P1/M — Add voiceover recording support only if the editor can keep capture isolated from render and playback paths.
- [ ] **RM-0440** P2/M — Add a safe plugin boundary for third-party effects with capability declarations and crash isolation.
- [ ] **RM-0441** P1/M — Add agent-facing commands to inspect buses, set gain, place clips, query peaks, and validate a mix.
- [ ] **RM-0442** P1/M — Add a mix health report covering clipping, silence, missing assets, mono/stereo mismatches, and loudness.
- [ ] **RM-0443** P2/M — Add automated dialogue intelligibility checks using measurable level and masking heuristics.
- [ ] **RM-0444** P1/M — Add regression fixtures for resampling, fades, loudness, ducking, and channel mapping.
- [ ] **RM-0445** P2/M — Add deterministic offline rendering tests that compare audio hashes with documented tolerances.
- [ ] **RM-0446** P2/L — Add royalty-free music search integration as an optional external provider, not a core dependency.
- [ ] **RM-0447** P2/L — Add a reusable sound-effect library format with categories, tags, and license metadata.
- [ ] **RM-0448** P2/M — Add audio-safe export checks that prevent accidental truncated tails or clipped starts.
- [ ] **RM-0449** P1/M — Add clear errors for unsupported channel layouts, sample rates, and codec combinations.
- [ ] **RM-0450** P0/M — Document the audio graph, latency model, clipping semantics, and export guarantees.
