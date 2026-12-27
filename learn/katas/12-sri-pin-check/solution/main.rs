pub fn valid_sha256_sri(sri: &str) -> bool {
    let Some(b64) = sri.strip_prefix("sha256-") else {
        return false;
    };
    b64.len() == 44
        && b64
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

#[test]
fn accepts_only_valid_sha256_sri_digest() {
    assert!(valid_sha256_sri("sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="));
    assert!(!valid_sha256_sri("sha256-short"));
    assert!(!valid_sha256_sri("md5-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="));
    assert!(!valid_sha256_sri("sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA!!="));
}
