//! Semantic versions, version requirements, and the
//! compatibility matrix (RM-1920, RM-1921, RM-1947; Plan 3
//! H13 overlap).
//!
//! Requirement syntax is a deliberate subset of Cargo's:
//! comma-separated comparators are ANDed; each comparator is
//! `^x.y.z`, `~x.y.z`, `>=`, `<=`, `>`, `<`, `=`, a bare
//! `x.y.z` (caret semantics), or `*`. Pre-release versions
//! only match when a comparator names a pre-release with the
//! same `x.y.z` core, mirroring Cargo, so `^1.0` never pulls
//! `2.0.0-beta` into a plugin install.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{PluginError, PluginResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Dot-separated pre-release identifiers, empty = release.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub pre: String,
}

impl SemVer {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        SemVer {
            major,
            minor,
            patch,
            pre: String::new(),
        }
    }

    pub fn parse(text: &str) -> PluginResult<SemVer> {
        let text = text.trim();
        // Build metadata (+...) is accepted and ignored for
        // ordering, per semver.
        let core = text.split('+').next().unwrap_or("");
        let (core, pre, had_dash) = match core.split_once('-') {
            Some((c, p)) => (c, p.to_string(), true),
            None => (core, String::new(), false),
        };
        if had_dash && pre.is_empty() {
            return Err(PluginError::InvalidVersion(format!(
                "'{text}' has an empty pre-release"
            )));
        }
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(PluginError::InvalidVersion(format!(
                "'{text}' is not major.minor.patch"
            )));
        }
        let mut nums = [0u64; 3];
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty()
                || !part.bytes().all(|b| b.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return Err(PluginError::InvalidVersion(format!(
                    "'{text}' has a non-numeric or leading-zero component"
                )));
            }
            nums[i] = part.parse().map_err(|_| {
                PluginError::InvalidVersion(format!("'{text}' component out of range"))
            })?;
        }
        if !pre.is_empty()
            && !pre.split('.').all(|id| {
                !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return Err(PluginError::InvalidVersion(format!(
                "'{text}' has an invalid pre-release"
            )));
        }
        Ok(SemVer {
            major: nums[0],
            minor: nums[1],
            patch: nums[2],
            pre,
        })
    }

    pub fn is_prerelease(&self) -> bool {
        !self.pre.is_empty()
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", self.pre)?;
        }
        Ok(())
    }
}

fn cmp_pre(a: &str, b: &str) -> Ordering {
    // A release outranks any pre-release of the same core.
    match (a.is_empty(), b.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let mut ai = a.split('.');
            let mut bi = b.split('.');
            loop {
                match (ai.next(), bi.next()) {
                    (None, None) => return Ordering::Equal,
                    (None, Some(_)) => return Ordering::Less,
                    (Some(_), None) => return Ordering::Greater,
                    (Some(x), Some(y)) => {
                        let ord = match (x.parse::<u64>(), y.parse::<u64>()) {
                            (Ok(xn), Ok(yn)) => xn.cmp(&yn),
                            // Numeric identifiers rank below alphanumeric.
                            (Ok(_), Err(_)) => Ordering::Less,
                            (Err(_), Ok(_)) => Ordering::Greater,
                            (Err(_), Err(_)) => x.cmp(y),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                }
            }
        }
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| cmp_pre(&self.pre, &other.pre))
    }
}
impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Caret,
    Tilde,
    Gt,
    Ge,
    Lt,
    Le,
    Eq,
    Any,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Comparator {
    op: Op,
    version: SemVer,
    /// How many core components the author wrote (1..=3);
    /// caret/tilde upper bounds depend on it.
    precision: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct VersionReq(pub String);

impl VersionReq {
    pub fn parse(text: &str) -> PluginResult<VersionReq> {
        let req = VersionReq(text.trim().to_string());
        req.comparators()?; // validate eagerly
        Ok(req)
    }

    pub fn any() -> VersionReq {
        VersionReq("*".to_string())
    }

    fn comparators(&self) -> PluginResult<Vec<Comparator>> {
        let mut out = Vec::new();
        for raw in self.0.split(',') {
            let raw = raw.trim();
            if raw.is_empty() {
                return Err(PluginError::InvalidVersion(format!(
                    "empty comparator in requirement '{}'",
                    self.0
                )));
            }
            if raw == "*" {
                out.push(Comparator {
                    op: Op::Any,
                    version: SemVer::new(0, 0, 0),
                    precision: 0,
                });
                continue;
            }
            let (op, rest) = if let Some(r) = raw.strip_prefix(">=") {
                (Op::Ge, r)
            } else if let Some(r) = raw.strip_prefix("<=") {
                (Op::Le, r)
            } else if let Some(r) = raw.strip_prefix('^') {
                (Op::Caret, r)
            } else if let Some(r) = raw.strip_prefix('~') {
                (Op::Tilde, r)
            } else if let Some(r) = raw.strip_prefix('>') {
                (Op::Gt, r)
            } else if let Some(r) = raw.strip_prefix('<') {
                (Op::Lt, r)
            } else if let Some(r) = raw.strip_prefix('=') {
                (Op::Eq, r)
            } else {
                (Op::Caret, raw)
            };
            let rest = rest.trim();
            let core = rest.split(['-', '+']).next().unwrap_or("");
            let precision = core.split('.').count();
            if !(1..=3).contains(&precision) {
                return Err(PluginError::InvalidVersion(format!(
                    "comparator '{raw}' must have 1-3 components"
                )));
            }
            // Pad partial versions: ^1.2 == ^1.2.0, keeping
            // any pre-release/build suffix after the core.
            let (core_part, suffix) = match rest.find(['-', '+']) {
                Some(i) => (&rest[..i], &rest[i..]),
                None => (rest, ""),
            };
            let padded = match precision {
                1 => format!("{core_part}.0.0{suffix}"),
                2 => format!("{core_part}.0{suffix}"),
                _ => rest.to_string(),
            };
            out.push(Comparator {
                op,
                version: SemVer::parse(&padded)?,
                precision,
            });
        }
        Ok(out)
    }

    pub fn matches(&self, version: &SemVer) -> bool {
        let Ok(comparators) = self.comparators() else {
            return false;
        };
        if version.is_prerelease() {
            // Cargo rule: pre-releases only match when some
            // comparator names a pre-release of the same core.
            let named = comparators.iter().any(|c| {
                c.version.is_prerelease()
                    && (c.version.major, c.version.minor, c.version.patch)
                        == (version.major, version.minor, version.patch)
            });
            if !named {
                return false;
            }
        }
        comparators.iter().all(|c| comparator_matches(c, version))
    }
}

fn comparator_matches(c: &Comparator, v: &SemVer) -> bool {
    let base = &c.version;
    match c.op {
        Op::Any => true,
        Op::Eq => v == base,
        Op::Gt => v > base,
        Op::Ge => v >= base,
        Op::Lt => v < base,
        Op::Le => v <= base,
        Op::Tilde => {
            let upper = if c.precision <= 1 {
                SemVer::new(base.major + 1, 0, 0)
            } else {
                SemVer::new(base.major, base.minor + 1, 0)
            };
            v >= base && v < &upper
        }
        Op::Caret => {
            // Left-most non-zero component is the compatibility
            // boundary; precision caps how far right it can sit.
            let upper = if base.major > 0 || c.precision == 1 {
                SemVer::new(base.major + 1, 0, 0)
            } else if base.minor > 0 || c.precision == 2 {
                SemVer::new(0, base.minor + 1, 0)
            } else {
                SemVer::new(0, 0, base.patch + 1)
            };
            v >= base && v < &upper
        }
    }
}

/// The versions a plugin declares compatibility against
/// (RM-1920). Every field is a requirement; absent = the
/// plugin does not touch that surface.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatDecl {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<VersionReq>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_format: Option<VersionReq>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<VersionReq>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mcp: Option<VersionReq>,
    /// Plugin API version the plugin was built against.
    pub api_version: u32,
}

/// What the running host actually is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostVersions {
    pub engine: SemVer,
    pub scene_format: SemVer,
    pub script: SemVer,
    pub mcp: SemVer,
    pub api: ApiWindow,
}

/// Plugin-API deprecation window (RM-1921): `current` is what
/// new plugins target, `min_supported` is the oldest still
/// loaded (with a deprecation warning), anything older is
/// refused with migration guidance (RM-1947) instead of a
/// bare failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiWindow {
    pub current: u32,
    pub min_supported: u32,
}

impl Default for ApiWindow {
    fn default() -> Self {
        ApiWindow {
            current: crate::PLUGIN_API_VERSION,
            min_supported: crate::PLUGIN_API_MIN_SUPPORTED,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompatVerdict {
    Compatible,
    /// Loads, but on a deprecated API; author should migrate.
    CompatibleDeprecated,
    Incompatible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatReport {
    pub verdict: CompatVerdict,
    /// One line per checked surface, pass or fail, so the
    /// editor/CLI can render the whole matrix (H13).
    pub checks: Vec<String>,
    pub failures: Vec<String>,
}

impl CompatReport {
    pub fn is_loadable(&self) -> bool {
        self.verdict != CompatVerdict::Incompatible
    }
}

pub fn check_compat(decl: &CompatDecl, host: &HostVersions) -> CompatReport {
    let mut checks = Vec::new();
    let mut failures = Vec::new();
    let mut deprecated = false;
    for (surface, req, actual) in [
        ("engine", &decl.engine, &host.engine),
        ("scene_format", &decl.scene_format, &host.scene_format),
        ("script", &decl.script, &host.script),
        ("mcp", &decl.mcp, &host.mcp),
    ] {
        match req {
            None => checks.push(format!("{surface}: not declared (surface untouched)")),
            Some(req) if req.matches(actual) => {
                checks.push(format!("{surface}: host {actual} satisfies '{}'", req.0))
            }
            Some(req) => {
                let line = format!("{surface}: host {actual} does not satisfy '{}'", req.0);
                checks.push(line.clone());
                failures.push(line);
            }
        }
    }
    if decl.api_version > host.api.current {
        let line = format!(
            "plugin api {} is newer than host api {}; upgrade RustMotion",
            decl.api_version, host.api.current
        );
        checks.push(line.clone());
        failures.push(line);
    } else if decl.api_version < host.api.min_supported {
        let line = format!(
            "plugin api {} was removed (min supported {}); migrate per docs/mega/plugin-cells.md RM-1947",
            decl.api_version, host.api.min_supported
        );
        checks.push(line.clone());
        failures.push(line);
    } else if decl.api_version < host.api.current {
        deprecated = true;
        checks.push(format!(
            "plugin api {} is deprecated (current {}); still loads during the deprecation window",
            decl.api_version, host.api.current
        ));
    } else {
        checks.push(format!("plugin api {} is current", decl.api_version));
    }
    let verdict = if !failures.is_empty() {
        CompatVerdict::Incompatible
    } else if deprecated {
        CompatVerdict::CompatibleDeprecated
    } else {
        CompatVerdict::Compatible
    };
    CompatReport {
        verdict,
        checks,
        failures,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> SemVer {
        SemVer::parse(s).unwrap()
    }
    fn req(s: &str) -> VersionReq {
        VersionReq::parse(s).unwrap()
    }

    #[test]
    fn semver_parse_and_order() {
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert!(v("1.0.0-alpha.1") < v("1.0.0-alpha.beta"));
        assert!(v("1.0.0-beta") < v("1.0.0"));
        assert!(v("2.1.1") > v("2.1.0"));
        assert_eq!(v("1.2.3+build.5").to_string(), "1.2.3");
        for bad in ["1.2", "01.2.3", "1.2.x", "", "1.2.3-"] {
            assert!(SemVer::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn caret_tilde_and_ranges() {
        assert!(req("^1.2.3").matches(&v("1.9.0")));
        assert!(!req("^1.2.3").matches(&v("2.0.0")));
        assert!(!req("^1.2.3").matches(&v("1.2.2")));
        assert!(req("^0.2.3").matches(&v("0.2.9")));
        assert!(!req("^0.2.3").matches(&v("0.3.0")));
        assert!(req("^0.0.3").matches(&v("0.0.3")));
        assert!(!req("^0.0.3").matches(&v("0.0.4")));
        assert!(req("~1.2").matches(&v("1.2.9")));
        assert!(!req("~1.2").matches(&v("1.3.0")));
        assert!(req(">=1.0, <2.0").matches(&v("1.5.0")));
        assert!(!req(">=1.0, <2.0").matches(&v("2.0.0")));
        assert!(req("*").matches(&v("9.9.9")));
        assert!(req("=1.2.3").matches(&v("1.2.3")));
    }

    #[test]
    fn prereleases_need_explicit_opt_in() {
        assert!(!req("^1.0").matches(&v("1.5.0-beta")));
        assert!(req(">=1.5.0-beta, <2.0").matches(&v("1.5.0-beta.2")));
        assert!(!req(">=1.5.0-beta, <2.0").matches(&v("1.6.0-beta")));
    }

    #[test]
    fn compat_matrix_reports_every_surface() {
        let host = HostVersions {
            engine: v("0.3.0"),
            scene_format: v("4.0.0"),
            script: v("1.1.0"),
            mcp: v("1.0.0"),
            api: ApiWindow::default(),
        };
        let ok = CompatDecl {
            engine: Some(req("^0.3")),
            api_version: 2,
            ..Default::default()
        };
        let report = check_compat(&ok, &host);
        assert_eq!(report.verdict, CompatVerdict::Compatible);
        assert_eq!(report.checks.len(), 5);

        let old_api = CompatDecl {
            api_version: 1,
            ..Default::default()
        };
        assert_eq!(
            check_compat(&old_api, &host).verdict,
            CompatVerdict::CompatibleDeprecated
        );

        let future = CompatDecl {
            engine: Some(req("^9.0")),
            api_version: 99,
            ..Default::default()
        };
        let report = check_compat(&future, &host);
        assert_eq!(report.verdict, CompatVerdict::Incompatible);
        assert_eq!(report.failures.len(), 2);
        assert!(!report.is_loadable());
    }
}
