pub fn allow_egress(airgap_local: bool, host: &str) -> bool {
    let _ = airgap_local;
    !host.is_empty()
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
