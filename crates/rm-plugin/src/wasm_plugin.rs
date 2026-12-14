//! WASM plugins as the default portable extension format
//! (RM-1909).
//!
//! What executes where, exactly:
//! - This module (native Rust) is the authority for the
//!   format: manifest defaulting to `kind: "wasm"`, package
//!   validation, and structural validation of the `.wasm`
//!   module itself (magic/version, section bounds, import
//!   confinement allowlist, required exports, memory limits,
//!   checksum). It does not execute plugin code natively —
//!   no wasmtime/wasmer dependency is smuggled in.
//! - Execution is real in the JS host
//!   (`web/src/wasm-plugin-host.js`): the browser/Node
//!   `WebAssembly` engine instantiates the validated module
//!   with only the granted imports and a memory maximum, and
//!   calls its `run` export. That is the portable runtime
//!   the format targets; a native executor can be added
//!   behind the same manifest/validation contract later.
//!
//! Plugin ABI v1: the module exports `run: (i32) -> i32`
//! (input word -> output word) and may import only
//! `env.log: (i32) -> ()`, `env.host_call: (i32, i32) -> i32`
//! and `env.memory`. Anything else is refused at validation,
//! before any host sees the module.

use serde::{Deserialize, Serialize};

use crate::manifest::{EntryPoint, Manifest, PluginKind, DEFAULT_WASM_MODULE};
use crate::version::{CompatDecl, SemVer};
use crate::{PluginError, PluginResult};

/// The default portable extension format.
pub const DEFAULT_PLUGIN_KIND: PluginKind = PluginKind::Wasm;
/// Required entry export of a WASM plugin (ABI v1).
pub const PLUGIN_RUN_EXPORT: &str = "run";
/// Import allowlist: `(module, name)` pairs, nothing else.
pub const ALLOWED_IMPORTS: [(&str, &str); 3] =
    [("env", "log"), ("env", "host_call"), ("env", "memory")];
/// Linear-memory ceiling for a plugin module, in pages
/// (64 MiB). Hosts may enforce tighter; never looser.
pub const MAX_PLUGIN_MEMORY_PAGES: u32 = 1024;
/// Module size ceiling (16 MiB) checked before parsing.
pub const MAX_PLUGIN_MODULE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasmImport {
    pub module: String,
    pub name: String,
    /// 0 func, 1 table, 2 memory, 3 global.
    pub kind: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasmExport {
    pub name: String,
    pub kind: u8,
    pub index: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasmModuleInfo {
    pub byte_len: usize,
    pub imports: Vec<WasmImport>,
    pub exports: Vec<WasmExport>,
    /// Declared memory (initial, maximum) pages, if the
    /// module defines its own memory.
    pub memory_pages: Option<(u32, Option<u32>)>,
    pub function_count: u32,
    pub sha256: String,
}

fn invalid(message: impl Into<String>) -> PluginError {
    PluginError::InvalidManifest(message.into())
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, pos: 0 }
    }
    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }
    fn byte(&mut self) -> PluginResult<u8> {
        let byte = *self
            .bytes
            .get(self.pos)
            .ok_or_else(|| invalid("wasm module is truncated"))?;
        self.pos += 1;
        Ok(byte)
    }
    fn take(&mut self, len: usize) -> PluginResult<&'a [u8]> {
        if self.remaining() < len {
            return Err(invalid("wasm module is truncated"));
        }
        let slice = &self.bytes[self.pos..self.pos + len];
        self.pos += len;
        Ok(slice)
    }
    /// Unsigned LEB128, at most 5 bytes (u32 range).
    fn u32_leb(&mut self) -> PluginResult<u32> {
        let mut value: u64 = 0;
        let mut shift = 0;
        loop {
            let byte = self.byte()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift >= 35 {
                return Err(invalid("wasm LEB128 value is too long"));
            }
        }
        u32::try_from(value).map_err(|_| invalid("wasm LEB128 value overflows u32"))
    }
    fn name(&mut self) -> PluginResult<String> {
        let len = self.u32_leb()? as usize;
        let bytes = self.take(len)?;
        String::from_utf8(bytes.to_vec()).map_err(|_| invalid("wasm name is not valid UTF-8"))
    }
    fn limits(&mut self) -> PluginResult<(u32, Option<u32>)> {
        let flags = self.u32_leb()?;
        let initial = self.u32_leb()?;
        let maximum = if flags & 1 == 1 {
            Some(self.u32_leb()?)
        } else {
            None
        };
        Ok((initial, maximum))
    }
}

/// Structurally validate a WASM plugin module. This is a
/// bounds-checked section walk, not a full type checker:
/// the executing engine (browser/Node WebAssembly) remains
/// the type-safety authority, while confinement (imports),
/// the ABI surface (exports) and resource ceilings are
/// decided here, before execution anywhere.
pub fn validate_wasm_module(bytes: &[u8]) -> PluginResult<WasmModuleInfo> {
    if bytes.len() > MAX_PLUGIN_MODULE_BYTES {
        return Err(invalid(format!(
            "wasm module is {} bytes; limit is {MAX_PLUGIN_MODULE_BYTES}",
            bytes.len()
        )));
    }
    let mut reader = Reader::new(bytes);
    if !matches!(reader.take(4)?, b"\0asm") {
        return Err(invalid("not a wasm module (bad magic)"));
    }
    if !matches!(reader.take(4)?, [1, 0, 0, 0]) {
        return Err(invalid("unsupported wasm binary version"));
    }

    let mut imports = Vec::new();
    let mut exports = Vec::new();
    let mut memory_pages = None;
    let mut function_count = 0u32;
    let mut last_section = 0u8;

    while reader.remaining() > 0 {
        let section = reader.byte()?;
        let len = reader.u32_leb()? as usize;
        if len > reader.remaining() {
            return Err(invalid(format!(
                "wasm section {section} overruns the module"
            )));
        }
        let mut body = Reader::new(reader.take(len)?);
        // Custom sections (0) may appear anywhere; the rest
        // must be in spec order, each at most once.
        if section != 0 {
            if section <= last_section || section > 13 {
                return Err(invalid(format!(
                    "wasm section {section} is out of order or unknown"
                )));
            }
            last_section = section;
        }
        match section {
            2 => {
                // Import section.
                let count = body.u32_leb()?;
                for _ in 0..count {
                    let module = body.name()?;
                    let name = body.name()?;
                    let kind = body.byte()?;
                    match kind {
                        0 => {
                            body.u32_leb()?;
                        }
                        1 => {
                            body.byte()?; // element type
                            body.limits()?;
                        }
                        2 => {
                            let limits = body.limits()?;
                            check_memory_limits(limits)?;
                        }
                        3 => {
                            body.byte()?; // value type
                            body.byte()?; // mutability
                        }
                        other => {
                            return Err(invalid(format!("unknown wasm import kind {other}")));
                        }
                    }
                    if !ALLOWED_IMPORTS.contains(&(module.as_str(), name.as_str())) {
                        return Err(PluginError::SandboxDenied(format!(
                            "wasm plugin import '{module}.{name}' is not in the allowlist"
                        )));
                    }
                    imports.push(WasmImport { module, name, kind });
                }
            }
            3 => {
                function_count = body.u32_leb()?;
            }
            5 => {
                // Memory section.
                let count = body.u32_leb()?;
                if count > 1 {
                    return Err(invalid("wasm plugin may define at most one memory"));
                }
                if count == 1 {
                    let limits = body.limits()?;
                    check_memory_limits(limits)?;
                    memory_pages = Some(limits);
                }
            }
            7 => {
                let count = body.u32_leb()?;
                for _ in 0..count {
                    let name = body.name()?;
                    let kind = body.byte()?;
                    let index = body.u32_leb()?;
                    exports.push(WasmExport { name, kind, index });
                }
            }
            _ => {}
        }
    }

    let run = exports
        .iter()
        .find(|export| export.name == PLUGIN_RUN_EXPORT)
        .ok_or_else(|| {
            invalid(format!(
                "wasm plugin must export '{PLUGIN_RUN_EXPORT}' (ABI v1)"
            ))
        })?;
    if run.kind != 0 {
        return Err(invalid(format!(
            "wasm plugin export '{PLUGIN_RUN_EXPORT}' must be a function"
        )));
    }

    Ok(WasmModuleInfo {
        byte_len: bytes.len(),
        imports,
        exports,
        memory_pages,
        function_count,
        sha256: crate::trust::sha256_hex(bytes),
    })
}

fn check_memory_limits((initial, maximum): (u32, Option<u32>)) -> PluginResult<()> {
    if initial > MAX_PLUGIN_MEMORY_PAGES
        || maximum.is_some_and(|max| max > MAX_PLUGIN_MEMORY_PAGES || max < initial)
    {
        return Err(PluginError::SandboxDenied(format!(
            "wasm plugin memory ({initial}..{maximum:?} pages) exceeds the \
             {MAX_PLUGIN_MEMORY_PAGES}-page ceiling"
        )));
    }
    Ok(())
}

/// A new manifest in the default portable format: WASM kind,
/// `plugin.wasm` entry, current plugin API. Authors override
/// fields after construction; the default is never a native
/// or subprocess plugin.
pub fn default_wasm_manifest(id: &str, name: &str, version: SemVer) -> Manifest {
    Manifest {
        schema_version: crate::MANIFEST_SCHEMA_VERSION,
        id: id.to_string(),
        name: name.to_string(),
        version,
        description: String::new(),
        kind: DEFAULT_PLUGIN_KIND,
        entry: EntryPoint::Wasm {
            module: DEFAULT_WASM_MODULE.to_string(),
        },
        compat: CompatDecl {
            api_version: crate::PLUGIN_API_VERSION,
            ..CompatDecl::default()
        },
        capabilities: Default::default(),
        contributions: Default::default(),
        dependencies: Vec::new(),
        license: Default::default(),
        publisher: None,
        categories: Vec::new(),
        keywords: Vec::new(),
        extra: Default::default(),
    }
}

/// Validate a whole WASM plugin package: manifest semantics,
/// kind/entry agreement with the default format, module
/// structure/confinement, and checksum when the package
/// declares one.
pub fn validate_wasm_package(
    manifest: &Manifest,
    module_bytes: &[u8],
    expected_sha256: Option<&str>,
) -> PluginResult<WasmModuleInfo> {
    if manifest.kind != PluginKind::Wasm {
        return Err(invalid(format!(
            "plugin '{}' kind is '{}', not the default portable 'wasm' format",
            manifest.id,
            manifest.kind.as_str()
        )));
    }
    if !matches!(manifest.entry, EntryPoint::Wasm { .. }) {
        return Err(invalid(format!(
            "plugin '{}' entry point is not a wasm module",
            manifest.id
        )));
    }
    let diagnostics = manifest.validate();
    if !crate::diagnostics_ok(&diagnostics) {
        let first = diagnostics
            .iter()
            .find(|d| d.severity == crate::Severity::Error)
            .map(|d| format!("{}: {}", d.code, d.message))
            .unwrap_or_else(|| "invalid manifest".to_string());
        return Err(invalid(first));
    }
    let info = validate_wasm_module(module_bytes)?;
    if let Some(expected) = expected_sha256 {
        if !info.sha256.eq_ignore_ascii_case(expected) {
            return Err(PluginError::Trust(format!(
                "wasm module checksum mismatch for '{}': expected {expected}, got {}",
                manifest.id, info.sha256
            )));
        }
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hand-built fixture: `(module (func (export "run")
    /// (param i32) (result i32) local.get 0 i32.const 1
    /// i32.add))`. The JS host test executes these exact
    /// bytes through WebAssembly.
    const RUN_MODULE: &[u8] = &[
        0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // magic + version
        0x01, 0x05, 0x01, 0x60, 0x01, 0x7f, 0x01, 0x7f, // type (i32)->i32
        0x03, 0x02, 0x01, 0x00, // one function, type 0
        0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x00, // export run
        0x0a, 0x09, 0x01, 0x07, 0x00, 0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b, // code
    ];

    /// Fixture importing `env.log`, calling it from `run`.
    const LOG_MODULE: &[u8] = &[
        0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, //
        0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x00, 0x60, 0x01, 0x7f, 0x01, 0x7f, //
        0x02, 0x0b, 0x01, 0x03, b'e', b'n', b'v', 0x03, b'l', b'o', b'g', 0x00, 0x00, //
        0x03, 0x02, 0x01, 0x01, //
        0x07, 0x07, 0x01, 0x03, b'r', b'u', b'n', 0x00, 0x01, //
        0x0a, 0x0a, 0x01, 0x08, 0x00, 0x20, 0x00, 0x10, 0x00, 0x20, 0x00, 0x0b,
    ];

    #[test]
    fn default_manifest_is_wasm_format() {
        let manifest = default_wasm_manifest(
            "acme.lint",
            "Lint",
            SemVer::parse("1.0.0").expect("version"),
        );
        assert_eq!(manifest.kind, PluginKind::Wasm);
        assert_eq!(
            manifest.entry,
            EntryPoint::Wasm {
                module: "plugin.wasm".to_string()
            }
        );
        assert!(manifest.is_valid(), "{:?}", manifest.validate());
    }

    #[test]
    fn manifest_without_kind_defaults_to_wasm() {
        let manifest = Manifest::from_json(
            r#"{"schema_version":2,"id":"acme.lint","name":"Lint",
                "version":"1.0.0","compat":{"api_version":2}}"#,
        )
        .expect("manifest");
        assert_eq!(manifest.kind, PluginKind::Wasm);
        assert_eq!(
            manifest.entry,
            EntryPoint::Wasm {
                module: DEFAULT_WASM_MODULE.to_string()
            }
        );
    }

    #[test]
    fn validates_hand_built_run_module() {
        let info = validate_wasm_module(RUN_MODULE).expect("valid module");
        assert_eq!(info.function_count, 1);
        assert!(info.imports.is_empty());
        assert_eq!(info.exports.len(), 1);
        assert_eq!(info.exports[0].name, "run");
        assert_eq!(info.sha256.len(), 64);
    }

    #[test]
    fn allowlisted_import_passes_disallowed_import_refused() {
        let info = validate_wasm_module(LOG_MODULE).expect("env.log is allowlisted");
        assert_eq!(info.imports.len(), 1);
        assert_eq!(info.imports[0].name, "log");
        // Same module with the import renamed to env.evil
        // (same length, so section sizes still parse).
        let mut evil = LOG_MODULE.to_vec();
        let pos = evil
            .windows(3)
            .position(|window| window == b"log")
            .expect("log name");
        evil[pos..pos + 3].copy_from_slice(b"evl");
        let error = validate_wasm_module(&evil).expect_err("env.evl must be refused");
        assert_eq!(error.code(), "plugin_sandbox_denied");
    }

    #[test]
    fn rejects_bad_magic_truncation_and_missing_run() {
        assert!(validate_wasm_module(b"not wasm at all").is_err());
        assert!(validate_wasm_module(&RUN_MODULE[..10]).is_err());
        let mut renamed = RUN_MODULE.to_vec();
        let pos = renamed
            .windows(3)
            .position(|window| window == b"run")
            .expect("run name");
        renamed[pos..pos + 3].copy_from_slice(b"rnx");
        let error = validate_wasm_module(&renamed).expect_err("missing run export");
        assert!(error.to_string().contains("must export 'run'"), "{error}");
    }

    #[test]
    fn package_validation_ties_manifest_module_and_checksum() {
        let manifest = default_wasm_manifest(
            "acme.lint",
            "Lint",
            SemVer::parse("1.0.0").expect("version"),
        );
        let info = validate_wasm_package(&manifest, RUN_MODULE, None).expect("package");
        validate_wasm_package(&manifest, RUN_MODULE, Some(&info.sha256)).expect("checksum matches");
        let error = validate_wasm_package(&manifest, RUN_MODULE, Some("00"))
            .expect_err("checksum mismatch");
        assert_eq!(error.code(), "plugin_trust_failed");

        let mut native = manifest.clone();
        native.kind = PluginKind::Native;
        assert!(validate_wasm_package(&native, RUN_MODULE, None).is_err());
    }
}
