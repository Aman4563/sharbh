pub fn allow_egress(airgap_local: bool, host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    if airgap_local {
        matches!(host, "127.0.0.1" | "localhost" | "::1")
    } else {
        true
    }
}

#[test]
fn blocks_egress_in_airgap_and_allows_local_loopback() {
    assert!(allow_egress(false, "api.example.com"));
    assert!(allow_egress(true, "127.0.0.1"));
    assert!(allow_egress(true, "localhost"));
    assert!(allow_egress(true, "::1"));
    assert!(!allow_egress(true, "api.example.com"));
    assert!(!allow_egress(true, ""));
}
