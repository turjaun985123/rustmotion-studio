# 18 — Asset Pipeline & Content

Scope: make asset ingestion, deduplication, provenance, previewing, relinking, and reuse reliable enough for real productions and automated content generation.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0851** P0/H — Define a content-addressed asset record with ID, digest, media type, dimensions, duration, and source provenance.
- [ ] **RM-0852** P0/H — Separate import modes for copy, link, and managed cache with explicit behavior for each.
- [ ] **RM-0853** P1/H — Deduplicate identical assets by digest while preserving original names and usage relationships.
- [ ] **RM-0854** P1/M — Add atomic asset writes and metadata updates so interrupted imports do not leave partial records.
- [ ] **RM-0855** P1/M — Add import validation for corrupt media, mismatched extensions, unsupported codecs, and missing dependencies.
- [ ] **RM-0856** P1/H — Extract useful metadata for images, video, audio, fonts, models, and subtitle files.
- [ ] **RM-0857** P1/M — Generate thumbnails and contact sheets with cache keys tied to content and settings.
- [ ] **RM-0858** P2/H — Generate preview proxies for video, high-resolution images, and heavy models.
- [ ] **RM-0859** P1/M — Add image format normalization and optional transcoding with explicit quality tradeoffs.
- [ ] **RM-0860** P2/M — Add model import normalization for glTF and future formats into the internal mesh representation.
- [ ] **RM-0861** P1/M — Add font ingestion with family/style metadata, glyph coverage, and license fields.
- [ ] **RM-0862** P1/M — Add missing-asset detection with relink suggestions based on digest, basename, and directory hints.
- [ ] **RM-0863** P1/H — Add asset packing and unpacking with path rewriting, hashes, and conflict reporting.
- [ ] **RM-0864** P1/M — Add dependency traversal from scenes and components to every referenced asset.
- [ ] **RM-0865** P2/M — Add asset usage counts and “used by” reports without deleting anything automatically.
- [ ] **RM-0866** P1/M — Add orphan and duplicate reports with exportable cleanup plans.
- [ ] **RM-0867** P2/M — Add project asset audit covering missing, corrupt, oversized, unlicensed, and unused files.
- [ ] **RM-0868** P1/M — Add search by name, tag, type, dimensions, duration, hash, and usage.
- [ ] **RM-0869** P2/M — Add collections, favorites, and saved filters for large libraries.
- [ ] **RM-0870** P1/M — Add cache invalidation rules tied to asset digest and derivative settings.
- [ ] **RM-0871** P2/M — Add bounded cache eviction that never removes assets still referenced by an active project.
- [ ] **RM-0872** P1/M — Add concurrency-safe imports and metadata updates with per-asset locking.
- [ ] **RM-0873** P1/M — Add batch import with per-file results and a dry-run conflict summary.
- [ ] **RM-0874** P2/M — Add drag/drop ingestion from folders while preserving relative structure when requested.
- [ ] **RM-0875** P1/M — Add deterministic naming and collision handling for copied assets.
- [ ] **RM-0876** P2/M — Add generated variants such as thumbnails, proxies, LODs, and compressed textures as explicit derivatives.
- [ ] **RM-0877** P2/M — Add derivative regeneration without touching source assets.
- [ ] **RM-0878** P1/M — Add license and attribution metadata to every asset and propagate it to credits manifests.
- [ ] **RM-0879** P2/M — Add warnings when an asset license is unknown or incompatible with a distribution preset.
- [ ] **RM-0880** P2/M — Add content provenance for generated assets, including model or provider identity where applicable.
- [ ] **RM-0881** P1/H — Add quarantine for malformed or suspicious assets that fail validation.
- [ ] **RM-0882** P1/M — Add asset health checks and repair suggestions for missing sidecars or stale caches.
- [ ] **RM-0883** P1/M — Add remote asset import with checksum verification and explicit trust state.
- [ ] **RM-0884** P2/H — Add download retry, resume, and cache behavior for large remote assets.
- [ ] **RM-0885** P2/M — Add asset source adapters for local folders, project bundles, and optional cloud storage.
- [ ] **RM-0886** P1/M — Add stable asset IDs so replacing a file does not break scene references when intended.
- [ ] **RM-0887** P2/M — Add replace-in-place workflows with dependency and compatibility checks.
- [ ] **RM-0888** P1/M — Add media compatibility checks for renderer features such as alpha, HDR, and animation.
- [ ] **RM-0889** P2/M — Add texture channel and color-space validation at import.
- [ ] **RM-0890** P2/M — Add audio channel-layout and sample-rate validation at import.
- [ ] **RM-0891** P1/M — Add asset metadata editing with schema validation and undoable commands.
- [ ] **RM-0892** P2/M — Add tag suggestions based on filename and metadata without making them authoritative.
- [ ] **RM-0893** P2/M — Add a content browser API for the editor, CLI, and MCP to share search and preview behavior.
- [ ] **RM-0894** P1/M — Add MCP tools to search, inspect, import, relink, and report on assets with capability checks.
- [ ] **RM-0895** P2/M — Add a template asset pack for title cards, lower thirds, backgrounds, and placeholders.
- [ ] **RM-0896** P2/M — Add sample projects that exercise every asset type without network dependencies.
- [ ] **RM-0897** P1/M — Add import and derivative regression tests using small licensed fixtures.
- [ ] **RM-0898** P2/M — Add storage reports showing project size by asset category and derivative.
- [ ] **RM-0899** P1/M — Add clear errors and recovery guidance when an asset backend is unavailable.
- [ ] **RM-0900** P0/M — Document asset identity, cache, derivative, license, and deletion semantics end to end.
