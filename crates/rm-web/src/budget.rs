//! WASM memory limits + startup budgets (RM-1841).
//!
//! One budget definition shared by the Rust core (reported
//! through the `capabilities` command) and the JS host
//! (`web/src/wasm-budget.js`, which enforces it at
//! instantiation: module-size refusal before compile, a
//! `WebAssembly.Memory` maximum for import-memory modules
//! such as plugins, an allocation guard + post-instantiate
//! size check for define-memory modules such as rm_web
//! itself, and a measured instantiate-time budget with a
//! typed over-budget error).
//!
//! Defaults are ceilings, not measurements: the module cap
//! leaves headroom over the last measured rm_web.wasm
//! (4,670,652 bytes, Wave 19 CI at f10d77d; see
//! scripts/binary-size-budget.json), it does not claim a
//! current size.

use serde::{Deserialize, Serialize};

/// WebAssembly page size in bytes.
pub const WASM_PAGE_BYTES: u64 = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WasmBudget {
    /// Refuse modules larger than this before compiling.
    pub max_module_bytes: u64,
    /// Linear-memory ceiling enforced by the JS host.
    pub max_memory_bytes: u64,
    /// Instantiate (compile + instantiate) time budget.
    pub max_startup_ms: u64,
}

impl Default for WasmBudget {
    fn default() -> WasmBudget {
        WasmBudget {
            max_module_bytes: 8 * 1024 * 1024,
            max_memory_bytes: 256 * 1024 * 1024,
            max_startup_ms: 2_000,
        }
    }
}

/// Typed over-budget refusal; `code` spellings are the same
/// strings the JS host throws (`WasmBudgetError.code`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BudgetError {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for BudgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for BudgetError {}

impl WasmBudget {
    pub fn validate(&self) -> Result<(), BudgetError> {
        if self.max_module_bytes == 0 || self.max_memory_bytes == 0 || self.max_startup_ms == 0 {
            return Err(BudgetError {
                code: "WASM_BUDGET_INVALID",
                message: "budget ceilings must all be non-zero".into(),
            });
        }
        if self.max_memory_bytes < WASM_PAGE_BYTES {
            return Err(BudgetError {
                code: "WASM_BUDGET_INVALID",
                message: format!(
                    "max_memory_bytes {} is below one wasm page ({WASM_PAGE_BYTES})",
                    self.max_memory_bytes
                ),
            });
        }
        Ok(())
    }

    /// Whole pages needed to cover `bytes` (ceil).
    pub fn pages_for_bytes(bytes: u64) -> u64 {
        bytes.div_ceil(WASM_PAGE_BYTES)
    }

    /// `WebAssembly.Memory` maximum (pages) for this budget.
    pub fn max_memory_pages(&self) -> u64 {
        self.max_memory_bytes / WASM_PAGE_BYTES
    }

    pub fn check_module_bytes(&self, bytes: u64) -> Result<(), BudgetError> {
        if bytes > self.max_module_bytes {
            return Err(BudgetError {
                code: "WASM_MODULE_TOO_LARGE",
                message: format!(
                    "module is {bytes} bytes; budget is {} bytes",
                    self.max_module_bytes
                ),
            });
        }
        Ok(())
    }

    pub fn check_memory_bytes(&self, bytes: u64) -> Result<(), BudgetError> {
        if bytes > self.max_memory_bytes {
            return Err(BudgetError {
                code: "WASM_MEMORY_LIMIT_EXCEEDED",
                message: format!(
                    "linear memory is {bytes} bytes; budget is {} bytes",
                    self.max_memory_bytes
                ),
            });
        }
        Ok(())
    }

    pub fn check_startup_ms(&self, elapsed_ms: u64) -> Result<(), BudgetError> {
        if elapsed_ms > self.max_startup_ms {
            return Err(BudgetError {
                code: "WASM_STARTUP_BUDGET_EXCEEDED",
                message: format!(
                    "instantiate took {elapsed_ms} ms; budget is {} ms",
                    self.max_startup_ms
                ),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_budget_is_valid_and_page_aligned() {
        let budget = WasmBudget::default();
        budget.validate().expect("default budget");
        assert_eq!(budget.max_memory_pages(), 4096);
        assert_eq!(WasmBudget::pages_for_bytes(0), 0);
        assert_eq!(WasmBudget::pages_for_bytes(1), 1);
        assert_eq!(WasmBudget::pages_for_bytes(WASM_PAGE_BYTES), 1);
        assert_eq!(WasmBudget::pages_for_bytes(WASM_PAGE_BYTES + 1), 2);
    }

    #[test]
    fn over_budget_checks_are_typed() {
        let budget = WasmBudget::default();
        assert!(budget.check_module_bytes(budget.max_module_bytes).is_ok());
        assert_eq!(
            budget
                .check_module_bytes(budget.max_module_bytes + 1)
                .unwrap_err()
                .code,
            "WASM_MODULE_TOO_LARGE"
        );
        assert_eq!(
            budget
                .check_memory_bytes(budget.max_memory_bytes + 1)
                .unwrap_err()
                .code,
            "WASM_MEMORY_LIMIT_EXCEEDED"
        );
        assert!(budget.check_startup_ms(budget.max_startup_ms).is_ok());
        assert_eq!(
            budget
                .check_startup_ms(budget.max_startup_ms + 1)
                .unwrap_err()
                .code,
            "WASM_STARTUP_BUDGET_EXCEEDED"
        );
    }

    #[test]
    fn invalid_budgets_are_refused() {
        let zero = WasmBudget {
            max_module_bytes: 0,
            ..WasmBudget::default()
        };
        assert_eq!(zero.validate().unwrap_err().code, "WASM_BUDGET_INVALID");
        let tiny = WasmBudget {
            max_memory_bytes: 1024,
            ..WasmBudget::default()
        };
        assert_eq!(tiny.validate().unwrap_err().code, "WASM_BUDGET_INVALID");
    }
}
