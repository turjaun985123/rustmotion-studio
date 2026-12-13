//! Path canonicalization, root allowlists, archive-entry and
//! temp-directory safety (Phase A write-all).
//!
//! Roadmap: RM-1865 (canonicalization, root allowlists,
//! symlink-escape denial), RM-1882 (archive traversal, bombs,
//! device files), RM-1884 (secure temp dirs + cleanup
//! verification), RM-1889 (path/archive regression cases).
//! Plan 3: H01 x D14/D24.
//!
//! Pure lexical logic. The fix phase pairs this with real
//! `std::fs::canonicalize` results: [`check_resolved_within`]
//! takes the already-resolved path, so symlink handling is
//! testable without touching a filesystem.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PathProblem {
    Empty,
    Absolute,
    WindowsDrive,
    UncPath,
    ParentEscape,
    NulByte,
    /// Reserved device name (CON, NUL, COM1, ...) — Windows
    /// treats these specially in any directory.
    DeviceName(String),
    /// Trailing dot/space segment, stripped by Windows APIs.
    TrailingDotOrSpace(String),
}

const DEVICE_NAMES: &[&str] = &[
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Lexically normalize a workspace-relative path to `/`
/// separators with `.` and empty segments removed. `..` that
/// would escape the root is an error, never silently clamped;
/// interior `a/../b` collapses to `b`.
pub fn normalize_relative(path: &str) -> Result<String, PathProblem> {
    if path.is_empty() {
        return Err(PathProblem::Empty);
    }
    if path.contains('\0') {
        return Err(PathProblem::NulByte);
    }
    if path.starts_with("\\\\") {
        return Err(PathProblem::UncPath);
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Err(PathProblem::Absolute);
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(PathProblem::WindowsDrive);
    }
    let mut parts: Vec<&str> = Vec::new();
    for segment in path.split(['/', '\\']) {
        match segment {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(PathProblem::ParentEscape);
                }
            }
            other => {
                if other.ends_with('.') || other.ends_with(' ') {
                    return Err(PathProblem::TrailingDotOrSpace(other.to_string()));
                }
                let stem = other
                    .split('.')
                    .next()
                    .unwrap_or(other)
                    .to_ascii_lowercase();
                if DEVICE_NAMES.contains(&stem.as_str()) {
                    return Err(PathProblem::DeviceName(other.to_string()));
                }
                parts.push(other);
            }
        }
    }
    if parts.is_empty() {
        return Err(PathProblem::Empty);
    }
    Ok(parts.join("/"))
}

/// Is a normalized relative path inside an allowlisted prefix
/// (also normalized, `""` = the whole root)?
pub fn is_within_allowlist(normalized: &str, allowlist: &[&str]) -> bool {
    allowlist.iter().any(|prefix| {
        prefix.is_empty()
            || normalized == *prefix
            || normalized
                .strip_prefix(prefix)
                .is_some_and(|rest| rest.starts_with('/'))
    })
}

/// Symlink-escape check (RM-1865): after the OS resolves
/// symlinks, the real path must still be inside the real root.
/// Both inputs are absolute, `/`-separated, already resolved by
/// the caller. A sibling sharing a name prefix (`/root-evil`)
/// is not inside `/root`.
pub fn check_resolved_within(root: &str, resolved: &str) -> Result<(), PathProblem> {
    let root = root.trim_end_matches('/');
    if resolved == root
        || resolved
            .strip_prefix(root)
            .is_some_and(|rest| rest.starts_with('/'))
    {
        Ok(())
    } else {
        Err(PathProblem::ParentEscape)
    }
}

/// One archive member as declared by its header (tar/zip).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveEntry {
    pub name: String,
    pub declared_size: u64,
    pub is_symlink: bool,
    pub is_device: bool,
    pub is_hardlink: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveLimits {
    pub max_entries: usize,
    pub max_entry_bytes: u64,
    pub max_total_bytes: u64,
    /// Max declared-size / compressed-size ratio (bomb guard).
    pub max_ratio: u64,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        ArchiveLimits {
            max_entries: 10_000,
            max_entry_bytes: 512 * 1024 * 1024,
            max_total_bytes: 2 * 1024 * 1024 * 1024,
            max_ratio: 100,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArchiveProblem {
    BadName(String, PathProblem),
    Symlink(String),
    Hardlink(String),
    DeviceFile(String),
    TooManyEntries(usize),
    EntryTooLarge(String, u64),
    TotalTooLarge(u64),
    RatioTooHigh(u64),
    DuplicateName(String),
}

/// Validate a whole archive manifest before extracting a single
/// byte (RM-1882). Returns every problem; empty = safe to
/// extract under the destination root with per-entry
/// [`normalize_relative`] applied again at write time.
pub fn validate_archive(
    entries: &[ArchiveEntry],
    compressed_bytes: u64,
    limits: &ArchiveLimits,
) -> Vec<ArchiveProblem> {
    let mut problems = Vec::new();
    if entries.len() > limits.max_entries {
        problems.push(ArchiveProblem::TooManyEntries(entries.len()));
    }
    let mut total: u64 = 0;
    let mut seen: Vec<String> = Vec::new();
    for entry in entries {
        match normalize_relative(&entry.name) {
            Ok(normalized) => {
                if seen.contains(&normalized) {
                    problems.push(ArchiveProblem::DuplicateName(normalized.clone()));
                }
                seen.push(normalized);
            }
            Err(problem) => problems.push(ArchiveProblem::BadName(entry.name.clone(), problem)),
        }
        if entry.is_symlink {
            problems.push(ArchiveProblem::Symlink(entry.name.clone()));
        }
        if entry.is_hardlink {
            problems.push(ArchiveProblem::Hardlink(entry.name.clone()));
        }
        if entry.is_device {
            problems.push(ArchiveProblem::DeviceFile(entry.name.clone()));
        }
        if entry.declared_size > limits.max_entry_bytes {
            problems.push(ArchiveProblem::EntryTooLarge(
                entry.name.clone(),
                entry.declared_size,
            ));
        }
        total = total.saturating_add(entry.declared_size);
    }
    if total > limits.max_total_bytes {
        problems.push(ArchiveProblem::TotalTooLarge(total));
    }
    if compressed_bytes > 0 {
        let ratio = total / compressed_bytes.max(1);
        if ratio > limits.max_ratio {
            problems.push(ArchiveProblem::RatioTooHigh(ratio));
        }
    }
    problems
}

/// RM-1884: temp directory names must be unpredictable and
/// owned: caller supplies entropy hex; this validates shape so
/// a predictable or attacker-chosen name cannot slip through,
/// and cleanup verification refuses paths outside the temp root.
pub fn temp_dir_name(prefix: &str, entropy_hex: &str) -> Result<String, PathProblem> {
    let entropy_ok = entropy_hex.len() >= 16
        && entropy_hex
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase());
    let prefix_ok = !prefix.is_empty()
        && prefix
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    if !entropy_ok || !prefix_ok {
        return Err(PathProblem::Empty);
    }
    Ok(format!("{prefix}-{entropy_hex}"))
}

pub fn check_cleanup_target(temp_root: &str, target: &str) -> Result<(), PathProblem> {
    // Cleanup must never delete the root itself or anything
    // outside it, however the path was constructed.
    if target.trim_end_matches('/') == temp_root.trim_end_matches('/') {
        return Err(PathProblem::ParentEscape);
    }
    check_resolved_within(temp_root, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalization_collapses_and_rejects_escapes() {
        assert_eq!(normalize_relative("a/./b//c.png").unwrap(), "a/b/c.png");
        assert_eq!(normalize_relative("a/../b").unwrap(), "b");
        assert_eq!(
            normalize_relative("../evil"),
            Err(PathProblem::ParentEscape)
        );
        assert_eq!(
            normalize_relative("a/../../evil"),
            Err(PathProblem::ParentEscape)
        );
        assert_eq!(
            normalize_relative("/etc/passwd"),
            Err(PathProblem::Absolute)
        );
        assert_eq!(
            normalize_relative("C:\\windows"),
            Err(PathProblem::WindowsDrive)
        );
        assert_eq!(
            normalize_relative("\\\\server\\share"),
            Err(PathProblem::UncPath)
        );
        assert_eq!(normalize_relative("a\\b\\c"), Ok("a/b/c".to_string()));
        assert!(matches!(
            normalize_relative("assets/CON.png"),
            Err(PathProblem::DeviceName(_))
        ));
        assert!(matches!(
            normalize_relative("assets/name. /x"),
            Err(PathProblem::TrailingDotOrSpace(_))
        ));
    }

    #[test]
    fn allowlist_and_symlink_escape() {
        assert!(is_within_allowlist("exports/a.mp4", &["exports", "assets"]));
        assert!(!is_within_allowlist("exports-evil/a.mp4", &["exports"]));
        assert!(check_resolved_within("/work/root", "/work/root/a/b").is_ok());
        assert!(check_resolved_within("/work/root", "/work/root-evil/b").is_err());
        assert!(check_resolved_within("/work/root", "/etc/passwd").is_err());
    }

    fn entry(name: &str, size: u64) -> ArchiveEntry {
        ArchiveEntry {
            name: name.into(),
            declared_size: size,
            is_symlink: false,
            is_device: false,
            is_hardlink: false,
        }
    }

    #[test]
    fn archive_validation_catches_traversal_bomb_and_links() {
        let limits = ArchiveLimits::default();
        let good = vec![
            entry("scene/project.ron", 100),
            entry("assets/fox.glb", 200),
        ];
        assert!(validate_archive(&good, 300, &limits).is_empty());

        let mut link = entry("assets/link", 0);
        link.is_symlink = true;
        let bad = vec![entry("../escape", 10), link, entry("big.bin", u64::MAX / 2)];
        let problems = validate_archive(&bad, 10, &limits);
        assert!(problems
            .iter()
            .any(|p| matches!(p, ArchiveProblem::BadName(..))));
        assert!(problems
            .iter()
            .any(|p| matches!(p, ArchiveProblem::Symlink(_))));
        assert!(problems
            .iter()
            .any(|p| matches!(p, ArchiveProblem::RatioTooHigh(_))));
    }

    #[test]
    fn temp_names_and_cleanup_are_guarded() {
        assert_eq!(
            temp_dir_name("rustmotion", "0123456789abcdef").unwrap(),
            "rustmotion-0123456789abcdef"
        );
        assert!(temp_dir_name("rustmotion", "predictable").is_err());
        assert!(check_cleanup_target("/tmp/rm", "/tmp/rm/job-1").is_ok());
        assert!(check_cleanup_target("/tmp/rm", "/tmp/rm").is_err());
        assert!(check_cleanup_target("/tmp/rm", "/home/user").is_err());
    }
}
