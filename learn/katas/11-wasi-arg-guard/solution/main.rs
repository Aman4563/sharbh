pub fn valid_wasi_arg(arg: &str) -> bool {
    !arg.is_empty() && !arg.chars().any(char::is_control) && !arg.contains("..")
}

#[test]
fn rejects_empty_or_control_wasi_plugin_args() {
    assert!(valid_wasi_arg("--mode=check"));
    assert!(valid_wasi_arg("plugins/echo.wasm"));
    assert!(!valid_wasi_arg(""));
    assert!(!valid_wasi_arg("bad\0arg"));
    assert!(!valid_wasi_arg("bad\narg"));
    assert!(!valid_wasi_arg("../escape.wasm"));
}
