//! Frozen linear-memory MVP verifier ABI (`srx_eval_v1`) (`ADR-0040`).
//!
//! Modules must declare zero ambient host or WASI imports, export linear `"memory"`,
//! export `cabi_realloc(old_ptr: i32, old_size: i32, align: i32, new_size: i32) -> i32`,
//! and export `eval_check(ptr: i32, len: i32) -> i32` (`0` = pass, non-zero = fail code).

use crate::error::WasmError;
use crate::module::ParsedWasmModule;
use serde::{Deserialize, Serialize};
use srx_wit::ExtensionLimits;

/// Canonical ABI identifier for the linear-memory MVP eval verifier contract.
pub const EVAL_V1_ABI_NAME: &str = "srx_eval_v1";
/// Maximum input payload bytes passed into an `srx_eval_v1` module (`256 KiB`).
pub const MAX_EVAL_V1_PAYLOAD_BYTES: usize = 256 * 1024;

/// Backend engine that executed one `srx_eval_v1` check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvalV1Backend {
    WasmtimeAot,
    PureRustInterpreter,
}

/// Deterministic result emitted by [`run_eval_v1`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvalV1Outcome {
    pub status_code: u32,
    pub passed: bool,
    pub fuel_used: u64,
    pub memory_pages: u32,
    pub backend: EvalV1Backend,
}

/// Validates that a parsed `.wasm` module satisfies the zero-import `srx_eval_v1` MVP ABI.
pub fn validate_eval_v1_module(parsed: &ParsedWasmModule) -> Result<(), WasmError> {
    if !parsed.imports().is_empty() {
        return Err(WasmError::UndeclaredCapability(
            "srx_eval_v1 modules must declare zero host or WASI imports".to_owned(),
        ));
    }
    if !parsed.has_exported_memory() {
        return Err(WasmError::InvalidModule(
            "srx_eval_v1 module must export linear memory 'memory'".to_owned(),
        ));
    }
    let realloc_sig = parsed.export_signature("cabi_realloc").map_err(|_| {
        WasmError::InvalidModule("srx_eval_v1 module missing export 'cabi_realloc'".to_owned())
    })?;
    if realloc_sig.param_count != 4 || realloc_sig.result_count != 1 {
        return Err(WasmError::InvalidModule(
            "srx_eval_v1 'cabi_realloc' must have signature (i32, i32, i32, i32) -> i32".to_owned(),
        ));
    }
    let eval_sig = parsed.export_signature("eval_check").map_err(|_| {
        WasmError::InvalidModule("srx_eval_v1 module missing export 'eval_check'".to_owned())
    })?;
    if eval_sig.param_count != 2 || eval_sig.result_count != 1 {
        return Err(WasmError::InvalidModule(
            "srx_eval_v1 'eval_check' must have signature (i32, i32) -> i32".to_owned(),
        ));
    }
    Ok(())
}

/// Executes an `srx_eval_v1` verifier module under strict fuel and linear-memory limits.
///
/// Uses `WasmtimeAotHost` when compiled with `--features aot-wasmtime` and falls back to the
/// pure-Rust [`ParsedWasmModule`] interpreter otherwise.
pub fn run_eval_v1(
    wasm_bytes: &[u8],
    payload: &[u8],
    limits: &ExtensionLimits,
) -> Result<EvalV1Outcome, WasmError> {
    #[cfg(feature = "aot-wasmtime")]
    {
        let host = crate::aot::WasmtimeAotHost::new()?;
        host.execute_eval_v1(wasm_bytes, payload, limits)
    }
    #[cfg(not(feature = "aot-wasmtime"))]
    {
        let parsed = ParsedWasmModule::parse(wasm_bytes)?;
        parsed.execute_eval_v1(payload, limits)
    }
}
