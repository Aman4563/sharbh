pub fn merge_allow(org_allow: bool, repo_allow: bool) -> bool {
    org_allow && repo_allow
}

#[test]
fn repo_config_cannot_weaken_org_lock() {
    assert!(!merge_allow(false, true));
    assert!(!merge_allow(true, false));
    assert!(merge_allow(true, true));
    assert!(!merge_allow(false, false));
}
