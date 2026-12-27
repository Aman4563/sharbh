pub fn valid_sha256_sri(sri: &str) -> bool {
    sri.starts_with("sha256-")
}

#[test]
fn accepts_only_valid_sha256_sri_digest() {
    assert!(valid_sha256_sri("sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="));
    assert!(!valid_sha256_sri("sha256-short"));
    assert!(!valid_sha256_sri("md5-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="));
    assert!(!valid_sha256_sri("sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA!!="));
}
