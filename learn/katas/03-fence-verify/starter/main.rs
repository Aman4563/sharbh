pub fn validate_ref_item(fence_info: &str, rel_path: &str) -> bool {
    !fence_info.is_empty() && !rel_path.is_empty()
}

#[test]
fn rejects_untagged_shell_fence_and_parent_escape() {
    assert!(validate_ref_item("sh verify=cmd", "src/main.rs"));
    assert!(validate_ref_item("sh verify=output", "learn/README.md"));
    assert!(!validate_ref_item("sh", "src/main.rs"));
    assert!(!validate_ref_item("sh verify=cmd", "../secret.txt"));
}
