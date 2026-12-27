pub fn is_suspicious_filename(name: &str) -> bool {
    name.contains("..")
}

#[test]
fn flags_invisible_format_and_bidi_override_chars() {
    assert!(!is_suspicious_filename("policy.cedar"));
    assert!(is_suspicious_filename("safe\u{202E}gpj.rs"));
    assert!(is_suspicious_filename("zero\u{200B}width.md"));
    assert!(is_suspicious_filename("tag\u{E0001}.toml"));
    assert!(is_suspicious_filename("ctrl\x07.txt"));
}
