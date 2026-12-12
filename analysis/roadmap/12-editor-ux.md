# 12 — Editor UX & Workflow

Scope: replace the monolithic editor shell with a typed, command-driven workspace that humans and agents can operate through the same semantics.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0551** P0/H — Replace ad hoc editor state with a typed store backed by the shared session command API.
- [ ] **RM-0552** P0/H — Make every editor mutation an undoable command with stable IDs and human-readable summaries.
- [ ] **RM-0553** P1/H — Add a command palette for scene operations, render actions, asset actions, and navigation.
- [ ] **RM-0554** P1/M — Add customizable keyboard shortcuts with conflict detection and printable reference sheets.
- [ ] **RM-0555** P1/M — Add a consistent selection model across scene graph, timeline, viewport, and asset browser.
- [ ] **RM-0556** P1/H — Add multi-select with additive, range, and filtered selection semantics shared by agent and UI commands.
- [ ] **RM-0557** P1/H — Add translate, rotate, and scale gizmos with local/world/parent spaces and snapping.
- [ ] **RM-0558** P1/M — Add grid, angle, vertex, and frame snapping with configurable increments.
- [ ] **RM-0559** P1/M — Add numeric transform entry and copy/paste of transforms between objects.
- [ ] **RM-0560** P1/M — Add scene outliner filtering, search, grouping, visibility, locking, and inline rename.
- [ ] **RM-0561** P1/H — Add an asset browser with thumbnails, tags, type filters, favorites, and drag/drop placement.
- [ ] **RM-0562** P1/M — Add import staging that previews conflicts, formats, and missing dependencies before modifying a project.
- [ ] **RM-0563** P1/M — Add drag/drop from the OS and browser with clear copy-versus-link behavior.
- [ ] **RM-0564** P1/H — Add a timeline with tracks, clips, keyframes, markers, zoom, snapping, and multi-select.
- [ ] **RM-0565** P1/H — Add a curve editor panel that works with the same animation model as the CLI and MCP.
- [ ] **RM-0566** P1/M — Add an inspector that renders controls from schema metadata rather than hand-coded per-property panels.
- [ ] **RM-0567** P2/M — Add dockable panels with saved workspace layouts and reset-to-default behavior.
- [ ] **RM-0568** P2/M — Add a project dashboard with recent files, templates, recovery snapshots, and health warnings.
- [ ] **RM-0569** P1/M — Add contextual onboarding that explains the scene, timeline, preview, and render pipeline.
- [ ] **RM-0570** P1/H — Add visible autosave, recovery, and save-state indicators that never imply data is safe when it is not.
- [ ] **RM-0571** P1/M — Add crash recovery review with side-by-side project and snapshot comparison.
- [ ] **RM-0572** P1/H — Add accessible focus management, keyboard navigation, and screen-reader labels for core workflows.
- [ ] **RM-0573** P2/M — Add high-contrast and reduced-motion modes that do not alter the rendered project.
- [ ] **RM-0574** P2/M — Add scalable UI, high-DPI support, and consistent spacing/typography tokens.
- [ ] **RM-0575** P2/L — Add editor localization infrastructure with translatable UI strings and RTL layout support.
- [ ] **RM-0576** P1/M — Add structured error panels with stable codes, suggested actions, and copyable diagnostics.
- [ ] **RM-0577** P1/M — Add non-blocking progress for imports, renders, thumbnails, and background tasks.
- [ ] **RM-0578** P1/M — Add a task center with cancellation, retry, logs, and artifact links.
- [ ] **RM-0579** P2/M — Add plugin panels that run through a capability-scoped UI extension boundary.
- [ ] **RM-0580** P1/M — Add command history and a read-only activity log for debugging agent and human edits.
- [ ] **RM-0581** P1/M — Add context menus generated from the command registry so every UI action remains scriptable.
- [ ] **RM-0582** P1/M — Add duplicate, clone, instance, and replace operations with predictable naming and references.
- [ ] **RM-0583** P1/M — Add project-wide search across entities, text, assets, markers, and parameters.
- [ ] **RM-0584** P2/M — Add saved filters and smart collections for large asset libraries.
- [ ] **RM-0585** P1/M — Add thumbnail generation with cache invalidation tied to content digests.
- [ ] **RM-0586** P2/M — Add responsive panel behavior for small laptop screens and large studio displays.
- [ ] **RM-0587** P2/L — Add optional touch and pen-friendly transform interactions without degrading desktop precision.
- [ ] **RM-0588** P1/H — Add a clear agent-presence indicator showing connected sessions, active commands, and affected entities.
- [ ] **RM-0589** P1/H — Add approval gates for destructive or expensive agent actions such as delete, overwrite, and final render.
- [ ] **RM-0590** P1/M — Add a review panel that previews agent-proposed changes before they are committed.
- [ ] **RM-0591** P2/M — Add side-by-side project diff and merge resolution UI for human collaboration.
- [ ] **RM-0592** P2/M — Add batch operations with a validated dry-run summary before applying changes.
- [ ] **RM-0593** P2/M — Add a script console for advanced users that calls only documented session APIs.
- [ ] **RM-0594** P1/M — Add stable test IDs and semantic roles to critical editor controls for automated UI testing.
- [ ] **RM-0595** P2/M — Add opt-in usage telemetry that records feature events without scene content or user text.
- [ ] **RM-0596** P1/M — Add a first-run demo project that renders without external assets or network access.
- [ ] **RM-0597** P2/M — Add contextual help links that resolve to version-matched documentation.
- [ ] **RM-0598** P1/M — Add editor workflow regression tests for selection, undo, save, import, and render submission.
- [ ] **RM-0599** P2/M — Add a performance overlay showing frame time, memory, background tasks, and session latency.
- [ ] **RM-0600** P0/M — Document the command model and require every new UI action to map to a shared session command.
