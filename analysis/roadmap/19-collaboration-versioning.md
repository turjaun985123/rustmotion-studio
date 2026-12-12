# 19 — Collaboration & Versioning

Scope: support review, feedback, history, branching, and safe multi-user or multi-agent work without confusing project state with published output.

Legend: see `analysis/07-upgrade-roadmap-index.md` for priority and effort definitions.

- [ ] **RM-0901** P0/H — Add project comments anchored to entities, frames, timeline ranges, and asset records with stable IDs.
- [ ] **RM-0902** P1/H — Add frame-accurate review annotations with camera, timecode, and optional region coordinates.
- [ ] **RM-0903** P1/M — Add comment threads with replies, resolution state, mentions, and assignment.
- [ ] **RM-0904** P1/M — Add a review mode that locks creative controls while allowing navigation, comments, and approval actions.
- [ ] **RM-0905** P1/H — Add approval states for shots, sequences, and final exports with approver identity and timestamp.
- [ ] **RM-0906** P1/M — Add requested-change states so approvals are not inferred from silence.
- [ ] **RM-0907** P2/M — Add notifications for mentions, assignments, approvals, and failed renders.
- [ ] **RM-0908** P2/M — Add presence indicators for active humans and agents with current selection and task context.
- [ ] **RM-0909** P2/M — Add live cursors or playhead indicators for collaborative editing sessions.
- [ ] **RM-0910** P1/H — Add a project history timeline of commits, commands, renders, and approvals.
- [ ] **RM-0911** P1/H — Add immutable snapshots with hashes and human-readable labels.
- [ ] **RM-0912** P1/H — Implement semantic project diffing for entities, properties, references, and timing.
- [ ] **RM-0913** P1/M — Add a visual diff that highlights scene, timeline, and parameter changes.
- [ ] **RM-0914** P2/H — Add three-way merge assistance using stable IDs and explicit conflict markers.
- [ ] **RM-0915** P2/M — Add conflict resolution for transform, animation, text, and asset-reference edits.
- [ ] **RM-0916** P2/M — Add project branches with checkout, compare, and merge operations.
- [ ] **RM-0917** P2/M — Add restore-to-snapshot with a preview of affected entities before applying.
- [ ] **RM-0918** P2/M — Add selective restore of a scene, component, asset reference, or parameter group.
- [ ] **RM-0919** P2/M — Add tags, releases, and baselines for milestone and client-delivery workflows.
- [ ] **RM-0920** P2/M — Add cherry-pick of individual changes between branches.
- [ ] **RM-0921** P1/M — Add optimistic concurrency checks so stale agent or editor commands fail with a resolvable conflict.
- [ ] **RM-0922** P2/M — Add advisory edit locks for entities during complex operations.
- [ ] **RM-0923** P1/M — Add an activity feed that distinguishes human, agent, system, and render-worker actions.
- [ ] **RM-0924** P2/M — Add role-based permissions for viewer, commenter, editor, approver, and administrator.
- [ ] **RM-0925** P1/H — Add auditable action records for approvals, destructive edits, exports, and permission changes.
- [ ] **RM-0926** P2/M — Add share links for review builds with expiry, access scope, and revocation.
- [ ] **RM-0927** P2/M — Add redaction and watermark options for sensitive client review copies.
- [ ] **RM-0928** P2/M — Add review export packages with video, subtitles, notes, and manifest.
- [ ] **RM-0929** P1/M — Add comparison playback between two snapshots or render versions.
- [ ] **RM-0930** P2/M — Add a change-summary generator for release notes and client updates.
- [ ] **RM-0931** P2/M — Add task assignment tied to scenes, shots, assets, and review comments.
- [ ] **RM-0932** P2/M — Add due dates and status fields without turning the core editor into a full project-management system.
- [ ] **RM-0933** P2/M — Add offline editing support with a later reconciliation report.
- [ ] **RM-0934** P2/H — Add synchronization primitives for command journals in collaborative sessions.
- [ ] **RM-0935** P2/M — Add conflict-safe ordering for concurrent agent commands on the same entity.
- [ ] **RM-0936** P2/M — Add presence-aware command approval so two agents cannot unknowingly overwrite each other.
- [ ] **RM-0937** P1/M — Add agent-facing tools to read comments, create review notes, and request approval.
- [ ] **RM-0938** P2/M — Add notifications or webhooks when review state changes.
- [ ] **RM-0939** P2/M — Add configurable history retention and archival policies.
- [ ] **RM-0940** P2/M — Add repository-backed project storage as an optional collaboration backend.
- [ ] **RM-0941** P2/M — Add large-file handling that keeps binary assets out of inefficient text diffs.
- [ ] **RM-0942** P2/M — Add project-level merge policy for generated files and lockfiles.
- [ ] **RM-0943** P2/M — Add rollback guidance when a merge or migration produces invalid state.
- [ ] **RM-0944** P1/M — Add tests for diffing, stale commands, restore, and conflict detection.
- [ ] **RM-0945** P2/M — Add tests for permissions and review-state transitions.
- [ ] **RM-0946** P2/M — Add documentation for solo, team, and agent-assisted collaboration modes.
- [ ] **RM-0947** P2/L — Add a client-review template with comments, approvals, and downloadable delivery notes.
- [ ] **RM-0948** P2/M — Add an audit-friendly approval manifest to final render outputs.
- [ ] **RM-0949** P2/M — Add metrics for review turnaround, rework, and render acceptance without exposing content.
- [ ] **RM-0950** P0/M — Document the difference between autosave, snapshot, commit, release, and published artifact.
