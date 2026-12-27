pub fn is_suspicious_filename(name: &str) -> bool {
    name.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{061C}'
                    | '\u{200B}'..='\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
                    | '\u{E0000}'..='\u{E007F}'
            )
    })
}

#[test]
fn flags_invisible_format_and_bidi_override_chars() {
    assert!(!is_suspicious_filename("policy.cedar"));
    assert!(is_suspicious_filename("safe\u{202E}gpj.rs"));
    assert!(is_suspicious_filename("zero\u{200B}width.md"));
    assert!(is_suspicious_filename("tag\u{E0001}.toml"));
    assert!(is_suspicious_filename("ctrl\x07.txt"));
}
