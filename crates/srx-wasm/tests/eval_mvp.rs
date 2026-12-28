use srx_wasm::{EVAL_V1_ABI_NAME, EvalV1Backend, WASM_MAGIC, WasmError, asm_fixture, run_eval_v1};
use srx_wit::ExtensionLimits;

#[test]
fn eval_v1_executes_valid_header_check_module() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(EVAL_V1_ABI_NAME, "srx_eval_v1");
    let wasm = asm_fixture::eval_v1_header_check_module();
    let limits = ExtensionLimits::default();

    let ok = run_eval_v1(&wasm, b"OK\0\0payload", &limits)?;
    assert!(ok.passed);
    assert_eq!(ok.status_code, 0);
    assert!(ok.fuel_used > 0);
    assert!(ok.memory_pages >= 1);
    #[cfg(feature = "aot-wasmtime")]
    assert_eq!(ok.backend, EvalV1Backend::WasmtimeAot);
    #[cfg(not(feature = "aot-wasmtime"))]
    assert_eq!(ok.backend, EvalV1Backend::PureRustInterpreter);

    let fail = run_eval_v1(&wasm, b"NOPE", &limits)?;
    assert!(!fail.passed);
    assert_eq!(fail.status_code, 1);

    let short = run_eval_v1(&wasm, b"OK", &limits)?;
    assert!(!short.passed);
    assert_eq!(short.status_code, 2);
    Ok(())
}

#[test]
fn eval_v1_enforces_fuel_and_linear_memory_limits() {
    let spin = asm_fixture::eval_v1_spin_module();
    let spin_limits = ExtensionLimits {
        fuel_budget: 200,
        ..ExtensionLimits::default()
    };
    assert_eq!(
        run_eval_v1(&spin, b"OK\0\0", &spin_limits),
        Err(WasmError::FuelExhausted)
    );

    let oom = asm_fixture::eval_v1_oom_module();
    let mem_limits = ExtensionLimits {
        max_linear_memory_bytes: 65_536,
        ..ExtensionLimits::default()
    };
    assert_eq!(
        run_eval_v1(&oom, b"OK\0\0", &mem_limits),
        Err(WasmError::MemoryLimitExceeded)
    );
}

#[test]
fn eval_v1_rejects_imports_missing_memory_and_missing_realloc() {
    let limits = ExtensionLimits::default();

    // Module declaring host import is rejected before instantiation.
    let imported = asm_fixture::import_blob_write_module();
    assert!(matches!(
        run_eval_v1(&imported, b"OK\0\0", &limits),
        Err(WasmError::UndeclaredCapability(_))
    ));

    // Module without exported linear memory is rejected.
    let no_mem = asm_fixture::add_module();
    assert!(matches!(
        run_eval_v1(&no_mem, b"OK\0\0", &limits),
        Err(WasmError::InvalidModule(_))
    ));

    // Module exporting linear memory but missing cabi_realloc is rejected.
    let mut mem_only = WASM_MAGIC.to_vec();
    mem_only.extend_from_slice(&[5, 3, 1, 0x00, 1]);
    mem_only.extend_from_slice(&[7, 10, 1, 6, b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0]);
    assert!(matches!(
        run_eval_v1(&mem_only, b"OK\0\0", &limits),
        Err(WasmError::InvalidModule(_))
    ));
}
