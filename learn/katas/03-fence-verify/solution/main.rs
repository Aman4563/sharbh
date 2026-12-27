use std::path::{Component, Path};

pub fn validate_ref_item(fence_info: &str, rel_path: &str) -> bool {
    let tagged = fence_info.contains("verify=cmd")
        || fence_info.contains("verify=external")
        || fence_info.contains("verify=output");
    let safe_path = !rel_path.is_empty()
        && Path::new(rel_path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    tagged && safe_path
}

#[test]
fn rejects_untagged_shell_fence_and_parent_escape() {
    assert!(validate_ref_item("sh verify=cmd", "src/main.rs"));
    assert!(validate_ref_item("sh verify=output", "learn/README.md"));
    assert!(!validate_ref_item("sh", "src/main.rs"));
    assert!(!validate_ref_item("sh verify=cmd", "../secret.txt"));
}
