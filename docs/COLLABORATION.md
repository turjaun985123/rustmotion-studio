# Collaboration: review comments, approvals, diff

Wave 5 of the 10,000-item program. Implementation:
`crates/rm-collab` (comments + diff), surfaced through the CLI,
`rm-session` commands / MCP tools, and the editor bridge.

## Review sidecar: `comments.json`

Review state lives in a `comments.json` sidecar inside the
project directory, **not** in `project.ron`: reviewers should
not touch the film file to leave a note, and deleting the
sidecar loses discussion, never the project. The file is
pretty-printed JSON with a `schema_version` (currently 1;
newer files are rejected with an upgrade error, never silently
mangled) so it diffs cleanly in git. Writes are atomic (temp
file + rename), matching the editor save path.

```json
{
  "schema_version": 1,
  "comments": [
    {
      "id": "rm-comment-…",
      "author": "reviewer-a",
      "created_at": 1700000000,
      "body": "Fox clip pops at the cut, @reviewer-b please check",
      "anchor": { "frame": 150, "entity_uid": "rm-character-…",
                  "range_start": 140, "range_end": 160 },
      "assignee": "reviewer-b",
      "mentions": ["reviewer-b"],
      "replies": [ { "author": "reviewer-b", "at": 1700000100,
                     "body": "Confirmed, fixing the blend" } ],
      "resolved": { "by": "reviewer-b", "at": 1700000200 }
    }
  ],
  "approvals": [
    { "scope": "project", "state": "approved",
      "author": "reviewer-b", "at": 1700000300 }
  ]
}
```

- A comment anchor combines an optional frame, entity UID, and
  frame range; an empty anchor is project-level. UIDs survive
  renames once the project is saved as format v4.
- `@name` mentions are parsed at write time (whitespace token
  starting with `@`; `a@b` email-like tokens do not count) and
  stored on the comment/reply.
- Resolve/reopen are idempotent; the first resolver keeps
  credit. Assign/unassign, reply, and filter by
  open/resolved/author/assignee are supported everywhere.
- **Approvals** are per scope (`project` or a scene id/UID)
  and per reviewer: the latest verdict per (scope, author)
  wins, different reviewers coexist, so a two-reviewer sign-off
  is representable. States: `approved`, `changes_requested`.
- The **review report** is deterministic markdown: approvals,
  then open comments, then resolved, with `HH:MM:SS:FF`
  timecodes from the project fps.

Concurrency honesty: atomic writes, but no locking or merge —
two writers racing on one sidecar are last-writer-wins. The
intended workflow is one writer per checkout, merged through
git like any other text file. There is no server, no accounts,
and no real-time presence; author names are self-asserted
strings.

## Surfaces

CLI:

```sh
rustmotion comment add <project> --author reviewer-a \
  --body "check the cut @reviewer-b" --frame 150 --assignee reviewer-b
rustmotion comment list <project> --status open
rustmotion comment reply <project> --id <id> --author reviewer-b --body "on it"
rustmotion comment resolve <project> --id <id> --author reviewer-b
rustmotion comment reopen|assign <project> --id <id> [--assignee name|--clear]
rustmotion comment report <project> [--output report.md]
rustmotion approve <project> --author reviewer-b [--scene forest] \
  [--request-changes] [--note "…"]
rustmotion approvals <project>
```

Session commands / MCP tools (same names): `comments_list`,
`comment_add`, `comment_reply`, `comment_resolve`,
`comment_reopen`, `comment_assign`, `review_report`,
`approval_set`, `approvals_list`. Reads need the `read`
capability scope, mutations `write`; every call is audit-logged
like all session commands.

Editor bridge (Tauri commands, camelCase argument keys):
`comments_list {status?, author?}`,
`comment_add {author, body, frame?, entityUid?, rangeStart?,
rangeEnd?, assignee?}`, `comment_reply {id, author, body}`,
`comment_resolve {id, author}`, `review_report {}`.

## Entity diff

`rustmotion diff <before> <after> [--format json|text]` and
the `project_diff` session/MCP command and editor bridge
command answer "what changed" at entity level — scenes,
objects, characters, tracks, actions, audio, dialogue, cues,
layers, transitions, groups, assets, markers, regions,
sequence transitions — not RON text lines.

- Entities match by stable UID when both sides carry one, else
  by a fallback key (id; `target:property` for tracks;
  `@start_frame` for dialogue/cues; duplicates disambiguated
  by occurrence).
- Field-level changes come from serializing each entity to
  JSON and diffing recursively (`transform.position.x: 0.0 ->
  1.5`). Output is capped (50 field changes per entity, 200
  listed entities per list, long values truncated); summary
  counts per kind are always exact and truncation is flagged.
- Top-level scalars (name, resolution, fps, duration, format
  version) report as project changes.
- Scene entities diff without their nested collections; nested
  entities are attributed to their scene.

Matching limits, stated plainly: an entity moved to another
scene reads as removed + added, and a UID-less dialogue line
whose start frame moves reads as removed + added. Saving as
format v4 (stable UIDs) removes both.

The session/bridge `project_diff` compares the open project
(in-memory, including unsaved edits) against `other_path`;
the session command also accepts `path_a` + `path_b` for two
on-disk projects. All paths stay inside the workspace root.

## Frame visual diff

`rustmotion diff … --frames-before <dir> --frames-after <dir>`
pairs PNGs by file name and compares 8×8 block-mean luminance
(the `frame-stats` block grid): changed block count per frame,
frames only on one side, mean absolute difference.
`--frame-stats-before/--frame-stats-after` compares two
`rustmotion frame-stats` JSON documents via block-hash hamming
distance and mean/stddev deltas. `--threshold` (default 8.0 on
a 0–255 scale) sets how far a block mean must move to count as
changed. This is a change detector, not a perceptual metric.
