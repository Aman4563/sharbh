pub fn allow_ricochet_step(bounces: u8, max_bounces: u8, ttl_ms: u32) -> bool {
    let _ = (bounces, max_bounces, ttl_ms);
    true
}

#[test]
fn caps_ricochet_bounces_and_shell_ttl() {
    assert!(allow_ricochet_step(0, 3, 4500));
    assert!(allow_ricochet_step(3, 3, 1));
    assert!(!allow_ricochet_step(4, 3, 1200));
    assert!(!allow_ricochet_step(1, 3, 0));
}
