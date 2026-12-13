# Install paths: native, portable, headless worker (RM-1954, RM-1976, RM-1977)

Honest status first. Existing, CI-proven paths are marked
**exists**; the rest are specifications for later waves, not
downloads you can fetch today.

## Exists today

| Path | Artifact | Proof |
| --- | --- | --- |
| Release CLI tarball (Linux x86_64) | GitHub release asset | v0.1.0 released; `docs/INSTALLATION.md` |
| Editor package (`.deb`) | GitHub release asset | Built in CI; real-display use unverified |
| Editor AppImage | Only if CI bundle step attached one | Check release listing per release |
| Build from source (Cargo) | `cargo run --release -p rm-cli --` | README quick start |
| Headless worker (chunk render) | Same CLI: `plan`/`render-chunk`/`assemble` | Dispatch-proven in CI, proof/preview only |
| Web runtime bundle | `export-web` output (~5 MB, Wave 19) | `docs/WEB.md`; headless Chrome WebGL2 tier in CI |

Requirements on every path: Vulkan driver or Mesa lavapipe;
FFmpeg+ffprobe only for export/assemble. Verify any install with
the first-render tutorial (`product-tutorial-first-render.md`)
steps 2-4; a binary that cannot validate+render+verify the
spinning-cube example is not installed, whatever `--version` says.

## Specified, not yet shipped

### Native installer (RM-1954)
- Per-OS installer only where CI can build and smoke-test it;
  an installer that CI cannot exercise does not ship.
- Must preserve existing projects/plugins on upgrade (see
  `product-release-policy.md`, signed updates RM-1978) and offer
  uninstall that never deletes user projects.
- Acceptance: fresh VM -> installer -> tutorial steps 2-4 green,
  recorded in the release checklist.

### Portable package (RM-1954)
- Single directory, no writes outside it except explicit output
  paths; templates/examples included; version + source hash in a
  `BUILD-IDENTITY.json` (RM-1999).
- Acceptance: unpack on a machine without the repo, run tutorial
  from the unpacked tree only.

### Container image for headless render/CI (RM-1976)
- Base must include Mesa lavapipe + FFmpeg; entrypoint is the CLI;
  JSON-lines output unchanged; no GPU assumed, `--force-fallback-adapter`
  default inside the image.
- Image is proof/preview class, same as GitHub Actions: not a
  production render farm, no GPU performance claim.
- Acceptance: `docker run <image> validate <example>` and a
  60-frame render+verify inside CI, image digest recorded in the
  release manifest. **Not built yet — do not reference an image
  name until this acceptance exists.**

### Package-manager distribution (RM-1977)
- Only where platform conventions justify it and CI can publish +
  verify the package (e.g. a distro package built from the same
  tagged source). No hand-uploaded binaries.
- Each channel lists: version, source tag, checksum, and the
  support window (`product-support-runbook.md`).

## Headless worker checklist (exists, operational notes)

1. Pin the exact release/tag on every worker; mixed versions in
   one plan are unsupported.
2. `plan` output is hash-sealed; workers render chunks against
   that plan only; `assemble` verifies before encoding.
3. Resource governance flags (`--profile`, `--workers`,
   `--memory-budget-mb`) are set per worker class, invalid values
   exit 2 — treat exit 2 as configuration bug, never retry-loop it.
4. Collect `render-manifest.json` per chunk; adapter identity in
   the manifest is the record of where frames were produced.
