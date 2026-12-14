//! Phase F host binding: server-config grant enforcer
//! (Plan 3 G12 secrets/sandbox, H01 security architecture,
//! H06 plugin SDK).
//!
//! Phase E `bind_grant_enforcement` drives an injected
//! `GrantEnforcer` and left "the real server-config host"
//! unwritten. This module is that host, at the layer this
//! workspace can honestly own: a versioned, deny-by-default
//! server-config document persisted atomically through an
//! injected [`ConfigStore`]. The production store
//! ([`FileConfigStore`]) writes a sibling temp file and
//! renames it over the config, so a crash mid-write leaves
//! either the old or the new config, never a torn one.
//!
//! Enforcement semantics:
//!
//! - Absence is denial. [`ServerConfig::allows_security`]
//!   / `allows_plugin` / `allows_script` answer from the
//!   persisted document alone, so enforcement survives a
//!   restart and a grant that was never pushed allows
//!   nothing — the check side Phase E defined, now backed
//!   by durable state instead of session memory.
//! - Every push is merge + revision: re-enforcing an
//!   identical grant is idempotent (same revision, no
//!   write), a changed grant bumps `revision` by one and
//!   the receipt id carries the revision and a digest of
//!   the canonical config bytes.
//! - A corrupt or unknown-version existing config is
//!   refused and left byte-identical: enforcement must
//!   never "repair" a config it cannot parse by dropping
//!   the grants it held.
//! - Revocation is explicit ([`ServerConfigEnforcer::
//!   revoke_security`] and friends): a config that can
//!   only grow is not an enforcement surface.
//! - Defense in depth: revoked/uninstalled plugin grants
//!   are refused here too, even though the Phase E pass
//!   already skips them; security capabilities are limited
//!   to `read|write|export` and path prefixes must
//!   normalize workspace-relative.
//!
//! Honesty boundary: this writes the config a server
//! would enforce from; it is not itself a running server,
//! an OS sandbox, or a WASM runtime. Subprocess plugins
//! remain `ApiGateOnly`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::actuator_common::SecurityGrantState;
use crate::bind_grant_enforcement::{EnforcementReceipt, GrantEnforcer};
use crate::security_paths::{is_within_allowlist, normalize_relative};

pub const SERVER_CONFIG_VERSION: u32 = 1;
const SECURITY_CAPABILITIES: &[&str] = &["read", "write", "export"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityRule {
    pub capability: String,
    pub path_prefix: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginRule {
    pub lifecycle: Option<String>,
    pub grants: BTreeSet<String>,
}

/// The persisted server-config document. Sorted maps/sets
/// everywhere: canonical bytes, stable digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerConfig {
    pub version: u32,
    pub revision: u64,
    pub security: Vec<SecurityRule>,
    pub plugins: BTreeMap<String, PluginRule>,
    pub scripts: BTreeMap<String, BTreeSet<String>>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            version: SERVER_CONFIG_VERSION,
            revision: 0,
            security: Vec::new(),
            plugins: BTreeMap::new(),
            scripts: BTreeMap::new(),
        }
    }
}

impl ServerConfig {
    /// Canonical bytes (sorted, compact JSON). The receipt
    /// digest is taken over exactly these bytes.
    pub fn canonical_bytes(&self) -> Result<Vec<u8>, String> {
        let mut sorted = self.clone();
        sorted
            .security
            .sort_by(|a, b| (&a.capability, &a.path_prefix).cmp(&(&b.capability, &b.path_prefix)));
        sorted.security.dedup();
        serde_json::to_vec(&sorted).map_err(|e| format!("server config encode: {e}"))
    }

    pub fn digest_hex(&self) -> Result<String, String> {
        let bytes = self.canonical_bytes()?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        Ok(hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect())
    }

    fn receipt(&self) -> Result<EnforcementReceipt, String> {
        let digest = self.digest_hex()?;
        Ok(EnforcementReceipt {
            receipt_id: format!("server-config-r{}-{}", self.revision, &digest[..12]),
        })
    }

    /// Deny-by-default check against the persisted rules.
    /// Segment-boundary prefixes, exactly as Phase E.
    pub fn allows_security(&self, capability: &str, path: &str) -> bool {
        if !SECURITY_CAPABILITIES.contains(&capability) {
            return false;
        }
        let Ok(normalized) = normalize_relative(path) else {
            return false;
        };
        let prefixes: Vec<&str> = self
            .security
            .iter()
            .filter(|rule| rule.capability == capability)
            .map(|rule| rule.path_prefix.as_str())
            .collect();
        is_within_allowlist(&normalized, &prefixes)
    }

    /// Plugin grants allow only while the recorded
    /// lifecycle is `enabled`.
    pub fn allows_plugin(&self, plugin_id: &str, capability: &str) -> bool {
        match self.plugins.get(plugin_id) {
            Some(rule) => {
                rule.lifecycle.as_deref() == Some("enabled") && rule.grants.contains(capability)
            }
            None => false,
        }
    }

    pub fn allows_script(&self, package_id: &str, capability: &str) -> bool {
        self.scripts
            .get(package_id)
            .is_some_and(|caps| caps.contains(capability))
    }

    fn validate(&self) -> Result<(), String> {
        if self.version != SERVER_CONFIG_VERSION {
            return Err(format!(
                "server config version {} != {SERVER_CONFIG_VERSION}; refusing to overwrite",
                self.version
            ));
        }
        for rule in &self.security {
            validate_security_rule(&rule.capability, &rule.path_prefix)?;
        }
        for plugin_id in self.plugins.keys() {
            validate_subject_id("plugin", plugin_id)?;
        }
        for package_id in self.scripts.keys() {
            validate_subject_id("script package", package_id)?;
        }
        Ok(())
    }
}

fn validate_security_rule(capability: &str, path_prefix: &str) -> Result<String, String> {
    if !SECURITY_CAPABILITIES.contains(&capability) {
        return Err(format!(
            "security capability '{capability}' is not read|write|export"
        ));
    }
    normalize_relative(path_prefix)
        .map_err(|e| format!("security path_prefix '{path_prefix}' invalid: {e:?}"))
}

fn validate_subject_id(kind: &str, id: &str) -> Result<(), String> {
    if id.trim().is_empty()
        || id.contains('/')
        || id.contains('\\')
        || id.chars().any(|c| c.is_control())
    {
        return Err(format!("invalid {kind} id '{id}'"));
    }
    Ok(())
}

/// Injected config persistence. `read` returns `Ok(None)`
/// for "no config yet"; `write` must be atomic from the
/// reader's point of view (the file store renames).
pub trait ConfigStore {
    fn read_config(&mut self) -> Result<Option<Vec<u8>>, String>;
    fn write_config(&mut self, bytes: &[u8]) -> Result<(), String>;
}

/// Production store: sibling temp file + rename, parent
/// directory created on first write.
#[derive(Debug, Clone)]
pub struct FileConfigStore {
    path: PathBuf,
}

impl FileConfigStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl ConfigStore for FileConfigStore {
    fn read_config(&mut self) -> Result<Option<Vec<u8>>, String> {
        match std::fs::read(&self.path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!(
                "read server config {}: {error}",
                self.path.display()
            )),
        }
    }

    fn write_config(&mut self, bytes: &[u8]) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create server config dir {}: {e}", parent.display()))?;
            }
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, bytes)
            .map_err(|e| format!("write server config temp {}: {e}", tmp.display()))?;
        std::fs::rename(&tmp, &self.path).map_err(|e| {
            format!(
                "rename server config {} -> {}: {e}",
                tmp.display(),
                self.path.display()
            )
        })
    }
}

/// The enforcing host over an injected store.
pub struct ServerConfigEnforcer<S>
where
    S: ConfigStore,
{
    store: S,
}

impl<S> ServerConfigEnforcer<S>
where
    S: ConfigStore,
{
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn store(&self) -> &S {
        &self.store
    }

    /// Load and validate the current config. Missing =
    /// empty deny-all at revision 0; corrupt/unknown =
    /// error, never a silent reset.
    pub fn load(&mut self) -> Result<ServerConfig, String> {
        match self.store.read_config()? {
            None => Ok(ServerConfig::default()),
            Some(bytes) => {
                let config: ServerConfig = serde_json::from_slice(&bytes)
                    .map_err(|e| format!("server config corrupt, refusing: {e}"))?;
                config.validate()?;
                Ok(config)
            }
        }
    }

    /// Apply one mutation; write + bump revision only when
    /// the document actually changes.
    fn mutate(
        &mut self,
        apply: impl FnOnce(&mut ServerConfig) -> Result<bool, String>,
    ) -> Result<EnforcementReceipt, String> {
        let mut config = self.load()?;
        let changed = apply(&mut config)?;
        if !changed {
            return config.receipt();
        }
        config.revision = config.revision.saturating_add(1);
        config.validate()?;
        let bytes = config.canonical_bytes()?;
        self.store.write_config(&bytes)?;
        config.receipt()
    }

    pub fn revoke_security(
        &mut self,
        capability: &str,
        path_prefix: &str,
    ) -> Result<EnforcementReceipt, String> {
        let normalized = validate_security_rule(capability, path_prefix)?;
        self.mutate(|config| {
            let before = config.security.len();
            config
                .security
                .retain(|rule| !(rule.capability == capability && rule.path_prefix == normalized));
            Ok(config.security.len() != before)
        })
    }

    pub fn revoke_plugin(&mut self, plugin_id: &str) -> Result<EnforcementReceipt, String> {
        validate_subject_id("plugin", plugin_id)?;
        self.mutate(|config| Ok(config.plugins.remove(plugin_id).is_some()))
    }

    pub fn revoke_script(&mut self, package_id: &str) -> Result<EnforcementReceipt, String> {
        validate_subject_id("script package", package_id)?;
        self.mutate(|config| Ok(config.scripts.remove(package_id).is_some()))
    }
}

impl<S> GrantEnforcer for ServerConfigEnforcer<S>
where
    S: ConfigStore,
{
    fn enforce_security_grant(
        &mut self,
        grant: &SecurityGrantState,
    ) -> Result<EnforcementReceipt, String> {
        let normalized = validate_security_rule(&grant.capability, &grant.path_prefix)?;
        let rule = SecurityRule {
            capability: grant.capability.clone(),
            path_prefix: normalized,
        };
        self.mutate(|config| {
            if config.security.contains(&rule) {
                Ok(false)
            } else {
                config.security.push(rule);
                Ok(true)
            }
        })
    }

    fn enforce_plugin_grants(
        &mut self,
        plugin_id: &str,
        lifecycle: Option<&str>,
        grants: &BTreeSet<String>,
    ) -> Result<EnforcementReceipt, String> {
        validate_subject_id("plugin", plugin_id)?;
        if matches!(lifecycle, Some("revoked" | "uninstalled")) {
            return Err(format!(
                "plugin '{plugin_id}' lifecycle {} grants are never enforced",
                lifecycle.unwrap_or_default()
            ));
        }
        if grants.is_empty() {
            return Err(format!("plugin '{plugin_id}' has no grants to enforce"));
        }
        let rule = PluginRule {
            lifecycle: lifecycle.map(str::to_string),
            grants: grants.clone(),
        };
        self.mutate(|config| {
            if config.plugins.get(plugin_id) == Some(&rule) {
                Ok(false)
            } else {
                config.plugins.insert(plugin_id.to_string(), rule);
                Ok(true)
            }
        })
    }

    fn enforce_script_grants(
        &mut self,
        package_id: &str,
        capabilities: &BTreeSet<String>,
    ) -> Result<EnforcementReceipt, String> {
        validate_subject_id("script package", package_id)?;
        if capabilities.is_empty() {
            return Err(format!(
                "script package '{package_id}' has no capabilities to enforce"
            ));
        }
        let caps = capabilities.clone();
        self.mutate(|config| {
            if config.scripts.get(package_id) == Some(&caps) {
                Ok(false)
            } else {
                config.scripts.insert(package_id.to_string(), caps);
                Ok(true)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actuator_common::{PackState, PluginState, ScriptGrantState};
    use crate::bind_grant_enforcement::enforce_pending;

    #[derive(Default)]
    struct MemoryStore {
        bytes: Option<Vec<u8>>,
        writes: usize,
        fail_write: bool,
    }

    impl ConfigStore for MemoryStore {
        fn read_config(&mut self) -> Result<Option<Vec<u8>>, String> {
            Ok(self.bytes.clone())
        }
        fn write_config(&mut self, bytes: &[u8]) -> Result<(), String> {
            if self.fail_write {
                return Err("disk full (injected)".to_string());
            }
            self.writes += 1;
            self.bytes = Some(bytes.to_vec());
            Ok(())
        }
    }

    fn grant(capability: &str, path_prefix: &str) -> SecurityGrantState {
        SecurityGrantState {
            capability: capability.to_string(),
            path_prefix: path_prefix.to_string(),
            enforcement: "pending_server_config".to_string(),
        }
    }

    #[test]
    fn enforce_persists_and_check_side_denies_by_default() {
        let mut enforcer = ServerConfigEnforcer::new(MemoryStore::default());
        // Nothing enforced yet: deny all.
        assert!(!enforcer
            .load()
            .unwrap()
            .allows_security("read", "projects/a"));
        let receipt = enforcer
            .enforce_security_grant(&grant("read", "projects/a"))
            .unwrap();
        assert!(receipt.receipt_id.starts_with("server-config-r1-"));
        let config = enforcer.load().unwrap();
        assert!(config.allows_security("read", "projects/a/scene.json"));
        assert!(!config.allows_security("read", "projects/ab/scene.json"));
        assert!(!config.allows_security("write", "projects/a/scene.json"));
        assert!(!config.allows_security("read", "../projects/a"));
    }

    #[test]
    fn reenforce_is_idempotent_and_change_bumps_revision() {
        let mut enforcer = ServerConfigEnforcer::new(MemoryStore::default());
        let first = enforcer
            .enforce_security_grant(&grant("read", "projects/a"))
            .unwrap();
        let again = enforcer
            .enforce_security_grant(&grant("read", "projects/a"))
            .unwrap();
        assert_eq!(first, again);
        assert_eq!(enforcer.store().writes, 1);
        let second = enforcer
            .enforce_security_grant(&grant("write", "projects/a"))
            .unwrap();
        assert!(second.receipt_id.starts_with("server-config-r2-"));
        assert_eq!(enforcer.store().writes, 2);
    }

    #[test]
    fn corrupt_or_unknown_config_is_refused_untouched() {
        for bytes in [b"{not json".to_vec(), {
            let config = ServerConfig {
                version: 99,
                ..ServerConfig::default()
            };
            config.canonical_bytes().unwrap()
        }] {
            let mut enforcer = ServerConfigEnforcer::new(MemoryStore {
                bytes: Some(bytes.clone()),
                ..MemoryStore::default()
            });
            assert!(enforcer
                .enforce_security_grant(&grant("read", "projects/a"))
                .is_err());
            assert_eq!(enforcer.store().bytes.as_deref(), Some(bytes.as_slice()));
            assert_eq!(enforcer.store().writes, 0);
        }
    }

    #[test]
    fn plugin_and_script_rules_and_revocation() {
        let mut enforcer = ServerConfigEnforcer::new(MemoryStore::default());
        let grants: BTreeSet<String> = ["read.scene".to_string()].into_iter().collect();
        enforcer
            .enforce_plugin_grants("acme.lint", Some("enabled"), &grants)
            .unwrap();
        enforcer
            .enforce_script_grants("pkg", &["write.scene".to_string()].into_iter().collect())
            .unwrap();
        let config = enforcer.load().unwrap();
        assert!(config.allows_plugin("acme.lint", "read.scene"));
        assert!(config.allows_script("pkg", "write.scene"));
        assert!(!config.allows_script("pkg", "network"));
        // Revoked lifecycle is refused at the enforcer too.
        assert!(enforcer
            .enforce_plugin_grants("acme.lint", Some("revoked"), &grants)
            .is_err());
        enforcer.revoke_plugin("acme.lint").unwrap();
        enforcer.revoke_script("pkg").unwrap();
        let config = enforcer.load().unwrap();
        assert!(!config.allows_plugin("acme.lint", "read.scene"));
        assert!(!config.allows_script("pkg", "write.scene"));
    }

    #[test]
    fn enforce_pending_flips_only_on_persisted_receipt() {
        let mut state = PackState {
            security_grants: vec![grant("read", "projects/a")],
            plugins: [(
                "acme.lint".to_string(),
                PluginState {
                    lifecycle: Some("enabled".to_string()),
                    grants: ["read.scene".to_string()].into_iter().collect(),
                },
            )]
            .into_iter()
            .collect(),
            script_grants: [(
                "pkg".to_string(),
                ScriptGrantState {
                    capabilities: ["write.scene".to_string()].into_iter().collect(),
                    write_capable: true,
                },
            )]
            .into_iter()
            .collect(),
            ..PackState::default()
        };
        // Failing store: grant stays pending, pass reports it.
        let mut failing = ServerConfigEnforcer::new(MemoryStore {
            fail_write: true,
            ..MemoryStore::default()
        });
        let report = enforce_pending(&mut state, &mut failing);
        assert!(!report.fully_enforced);
        assert_eq!(
            state.security_grants[0].enforcement,
            "pending_server_config"
        );
        // Working store: flips to enforced, config allows.
        let mut enforcer = ServerConfigEnforcer::new(MemoryStore::default());
        let report = enforce_pending(&mut state, &mut enforcer);
        assert!(report.fully_enforced);
        assert_eq!(state.security_grants[0].enforcement, "enforced");
        assert!(enforcer
            .load()
            .unwrap()
            .allows_security("read", "projects/a/x"));
    }

    #[test]
    fn invalid_grants_are_refused_before_any_write() {
        let mut enforcer = ServerConfigEnforcer::new(MemoryStore::default());
        assert!(enforcer
            .enforce_security_grant(&grant("admin", "projects/a"))
            .is_err());
        assert!(enforcer
            .enforce_security_grant(&grant("read", "../escape"))
            .is_err());
        assert!(enforcer
            .enforce_plugin_grants(
                "a/b",
                Some("enabled"),
                &["x".to_string()].into_iter().collect()
            )
            .is_err());
        assert_eq!(enforcer.store().writes, 0);
    }
}
