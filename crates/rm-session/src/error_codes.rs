//! Stable error-code registry (Wave 6; roadmap RM-0111 stable
//! validation/error codes, RM-0576 structured error panels).
//!
//! Every [`StructuredError`](crate::StructuredError) code this
//! crate can emit is listed here exactly once, sorted by code:
//! codes constructed directly in `lib.rs` / `collab.rs`, codes
//! produced by the `From<EditorError>` mapping, and the codes
//! forwarded from `rm_collab::CollabError::code()` by
//! `collab.rs`. `docs/ERROR_CODES.md` mirrors this table; an
//! integration test fails if the two drift apart.
//!
//! `retryable` means: retrying the *same* request unchanged may
//! succeed once transient or session state changes (a project is
//! opened, a job is re-run, a disk/ffmpeg hiccup clears).
//! `retryable: false` means the request, the project data, or
//! the server configuration must change first — the error's
//! `hint`/`message` says what.

/// One stable error code: its spelling, what it means, and
/// whether an unchanged retry can succeed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCodeInfo {
    pub code: &'static str,
    pub meaning: &'static str,
    pub retryable: bool,
}

const fn info(code: &'static str, meaning: &'static str, retryable: bool) -> ErrorCodeInfo {
    ErrorCodeInfo {
        code,
        meaning,
        retryable,
    }
}

/// All structured error codes emitted by `rm-session`, sorted
/// alphabetically by `code`. Add new codes here and in
/// `docs/ERROR_CODES.md` in the same change.
pub const ERROR_CODES: &[ErrorCodeInfo] = &[
    info(
        "approval_required",
        "The operation would discard unsaved changes or overwrite an existing output; retry with the confirm flag named in the hint.",
        false,
    ),
    info(
        "asset_error",
        "A referenced asset (model, image, font, audio) could not be loaded or decoded.",
        true,
    ),
    info(
        "audit_log_unwritable",
        "The configured audit log cannot be created or opened for appending; startup fails closed.",
        false,
    ),
    info(
        "capability_denied",
        "The server was not granted the capability scope (read, write or export) this command needs.",
        false,
    ),
    info(
        "collab_error",
        "A collaboration operation failed in the editor bridge; the message carries the underlying detail.",
        false,
    ),
    info(
        "conflict",
        "The collaboration sidecar state conflicts with the request (for example a duplicate or stale review record).",
        true,
    ),
    info(
        "export_failed",
        "Rendering to an artifact, encoding, subtitle export or audio mixing failed.",
        true,
    ),
    info(
        "invalid_argument",
        "A command argument is missing, has the wrong type, or does not parse as the expected shape.",
        false,
    ),
    info(
        "io_error",
        "A filesystem operation failed (read, write, copy, create directory).",
        true,
    ),
    info(
        "job_already_finished",
        "The named job already completed, failed or was cancelled, so it cannot be cancelled.",
        false,
    ),
    info(
        "job_cancelled",
        "The job was cancelled cooperatively before it finished.",
        true,
    ),
    info(
        "journal_corrupt",
        "A crash-recovery journal line does not parse, or its sequence number is not strictly increasing; replay stops at that line.",
        false,
    ),
    info(
        "journal_log_unwritable",
        "The configured crash-recovery journal cannot be created or appended to; startup fails closed, and a mid-run append failure reports mutation_applied in details.",
        false,
    ),
    info(
        "journal_unreadable",
        "The crash-recovery journal cannot be read (missing, unreadable, or not valid UTF-8).",
        false,
    ),
    info(
        "no_project_open",
        "The session has no open project; call project_open or project_create first.",
        true,
    ),
    info(
        "not_found",
        "The named session, job, entity, plugin or resource does not exist.",
        false,
    ),
    info(
        "parse_error",
        "A collaboration sidecar, template or plugin manifest file does not parse.",
        false,
    ),
    info(
        "path_outside_workspace",
        "The supplied path resolves outside the approved workspace root and was rejected.",
        false,
    ),
    info(
        "plugin_error",
        "A plugin failed to start, crashed, or returned an invalid result.",
        true,
    ),
    info(
        "project_error",
        "The project file cannot be loaded, parsed, migrated or validated.",
        false,
    ),
    info(
        "render_graph_cycle",
        "The render graph has a cyclic or forward pass dependency.",
        false,
    ),
    info(
        "render_graph_draw_bound_exceeded",
        "A render pass encoded more draw calls than its declared bound.",
        false,
    ),
    info(
        "render_graph_duplicate_pass",
        "The render graph declares two passes with the same name.",
        false,
    ),
    info(
        "render_graph_duplicate_resource",
        "The render graph declares two resources with the same name.",
        false,
    ),
    info(
        "render_graph_feedback",
        "A render pass both reads and writes the same resource.",
        false,
    ),
    info(
        "render_graph_unbounded_pass",
        "A render pass declares no draw-call bound.",
        false,
    ),
    info(
        "render_graph_unknown_dependency",
        "A render pass depends on a pass that does not exist.",
        false,
    ),
    info(
        "render_graph_unknown_pass",
        "A draw-bound check named a pass that does not exist.",
        false,
    ),
    info(
        "render_graph_unknown_resource",
        "A render pass references a resource that does not exist.",
        false,
    ),
    info(
        "renderer_duplicate_post_effect",
        "The renderer contract lists a post effect twice.",
        false,
    ),
    info(
        "renderer_invalid_cascades",
        "Shadow cascade count is outside 1..=4.",
        false,
    ),
    info(
        "renderer_invalid_msaa",
        "MSAA sample count is not 1, 2, 4, or 8.",
        false,
    ),
    info(
        "renderer_invalid_resolution",
        "Render resolution is outside the supported range.",
        false,
    ),
    info(
        "renderer_unsupported_combination",
        "The requested renderer combination is not supported on the selected backend tier; the message names the fix.",
        false,
    ),
    info(
        "render_failed",
        "A preview or render frame could not be produced (adapter, compositor or PNG encode failure).",
        true,
    ),
    info(
        "script_error",
        "An RMScript program failed to lex, parse, or run; the message carries the line/column span and source snippet.",
        false,
    ),
    info(
        "serialize_failed",
        "A response value could not be serialized to JSON or RON; this indicates a bug, not bad input.",
        false,
    ),
    info(
        "timeout",
        "A plugin or other bounded operation exceeded its time limit.",
        true,
    ),
    info(
        "unknown_tool",
        "The command name is not part of the session command set.",
        false,
    ),
    info(
        "validation_failed",
        "The edit or value was understood but rejected by project validation or a range check; the session is unchanged.",
        false,
    ),
    info(
        "workspace_root_invalid",
        "The configured workspace root cannot be resolved to an existing directory.",
        false,
    ),
    info(
        "world_broken_reference",
        "A scene-graph reference does not resolve: unknown parent, prefab, scene, or override target.",
        false,
    ),
    info(
        "world_cycle",
        "The scene graph contains a parent cycle or a prefab dependency cycle.",
        false,
    ),
    info(
        "world_duplicate_uid",
        "Two scene-graph nodes or prefabs share a stable UID, or node names collide within a scene.",
        false,
    ),
    info(
        "world_invalid_transform",
        "A node transform is not finite, has a zero or out-of-range scale, or a matrix cannot decompose within tolerance.",
        false,
    ),
    info(
        "world_invalid_value",
        "A scene-graph value is out of range: kind payload, component, layer, tag, bounds, or picking ray.",
        false,
    ),
    info(
        "world_orphan",
        "A node parent reference points at a node that does not exist in the same scene or prefab template.",
        false,
    ),
];

/// Look up a code in the registry. Returns `None` for codes this
/// crate never emits (a bug, or a code from another layer).
pub fn error_code_info(code: &str) -> Option<&'static ErrorCodeInfo> {
    ERROR_CODES.iter().find(|entry| entry.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_codes_are_unique_sorted_and_well_formed() {
        let mut seen = HashSet::new();
        let mut previous: Option<&str> = None;
        for entry in ERROR_CODES {
            assert!(seen.insert(entry.code), "duplicate code {}", entry.code);
            assert!(
                entry
                    .code
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_'),
                "code {} is not snake_case",
                entry.code
            );
            assert!(
                !entry.meaning.trim().is_empty(),
                "code {} has no meaning",
                entry.code
            );
            assert!(
                !entry.meaning.contains('|'),
                "meaning for {} contains a table-breaking '|'",
                entry.code
            );
            if let Some(prev) = previous {
                assert!(
                    prev < entry.code,
                    "registry not sorted: {prev} before {}",
                    entry.code
                );
            }
            previous = Some(entry.code);
            assert_eq!(error_code_info(entry.code), Some(entry));
        }
        assert_eq!(error_code_info("not_a_real_code"), None);
    }
}
