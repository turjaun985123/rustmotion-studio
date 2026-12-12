# Capability and Proof Matrix

## Legend

- **Proven**: exercised by CI or documented with a run ID.
- **Partial**: exists but has known limitations.
- **Missing**: not implemented.
- **Unverified**: implemented or claimed but not proven in the stated environment.

## Core

| Capability | State | Notes |
| --- | --- | --- |
| Versioned RON project format | Proven | v1/v2/v3, backward compatible |
| Deterministic keyframe sampling | Proven | Exact frame, no wall clock |
| Validation and typed errors | Proven | Extensive range/reference checks |
| Headless PNG rendering | Proven | llvmpipe software Vulkan in CI |
| Frame verification | Proven | Count, dimensions, non-blank, motion |
| Render manifest with adapter | Proven | JSON manifest |
| Golden-image statistics | Proven | Tolerance-based, no golden PNGs |
| Resource governance | Proven | Profiles, workers, memory budget |

## 3D and characters

| Capability | State | Notes |
| --- | --- | --- |
| Cube/plane/sphere primitives | Proven | Diffuse shading |
| Perspective camera | Proven | Static and animated |
| Directional + ambient light | Proven | No shadows |
| GLB/glTF import | Proven | Owned parser, not a full glTF implementation |
| Skeletal animation clips | Proven | CPU skinning, up to 4 joints/vertex |
| Crossfade and action timeline | Proven | Speed, blend, loop |
| Base-color textures and vertex colors | Proven | Alpha mask and double-sided |
| PBR/metallic/roughness | Missing | Typed as not shaded |
| Morph targets | Missing | Typed load error |
| Transparency/alpha blend | Missing | Alpha mask only |
| Shadows | Missing | No shadow map |
| Post-processing | Missing | No bloom, AO, DOF, color grading |

## Audio

| Capability | State | Notes |
| --- | --- | --- |
| WAV/MP3/OGG/FLAC decode | Proven | Symphonia |
| 48 kHz stereo mix | Proven | Deterministic |
| Trim/gain/fade/loop | Proven | Per clip |
| Soft limiter | Proven | Peak/RMS stats |
| Windowed-sinc resampling | Missing | Linear interpolation today |
| Surround downmix | Missing | First two channels only |
| Real-time audio preview | Missing | Offline mix only |
| Waveform editing | Missing | No waveform UI |

## Subtitles and text

| Capability | State | Notes |
| --- | --- | --- |
| Bangla + English shaping | Proven | Bundled OFL Noto fonts |
| SRT/VTT/JSON | Proven | Round-trip tests |
| Burn-in + soft mov_text | Proven | FFmpeg path |
| Karaoke word highlight | Proven | Word timing model |
| Multi-language font fallback | Partial | Cosmetic fallback, custom font per style |
| Rich text markup | Missing | Plain text |
| RTL/bidi layout | Missing | Not explicitly handled |
| Subtitle collision/placement engine | Missing | Basic top/bottom |

## Editing and UI

| Capability | State | Notes |
| --- | --- | --- |
| Open/edit/save/undo/redo | Proven | Atomic save |
| Hierarchy, inspector, timeline | Built | Screenshot-verified in CI |
| Browser demo mode | Built | Local in-memory edits |
| Real-display interaction | Unverified | No human usability proof |
| Embedded live 3D viewport | Missing | Rendered-frame preview only |
| Asset drag/drop and relink | Missing | Import is path-based |
| Autosave/crash recovery | Missing | No autosave journal |
| Keyboard-first workflow | Partial | Some shortcuts |
| Multi-window/project tabs | Missing | One session |

## Automation and distribution

| Capability | State | Notes |
| --- | --- | --- |
| JSON-lines CLI output | Proven | Agent-friendly |
| Distributed chunk plan | Proven | Hash-sealed plan |
| Chunk render + manifest | Proven | Per-frame hashes |
| Assembly verification | Proven | Rejects missing/duplicate/mixed |
| MCP server | Missing | No live agent control |
| HTTP/WebSocket API | Missing | No service surface |
| Persistent job queue | Missing | Workflow matrix is scheduler |
| Cancellation/progress streaming | Partial | CLI logs, no structured stream |
| Remote worker identity/leases | Missing | No worker registry |

## Proof boundaries

All “Proven” items above mean the repository’s CI or docs demonstrate them on software Vulkan. They do not prove:

- real-GPU performance,
- real-display editor usability,
- production render-farm behavior,
- long-duration or large-project scalability,
- security under hostile project files or MCP clients.
