pub fn valid_dco_message(msg: &str) -> bool {
    if msg.chars().any(|c| {
        matches!(c, '\u{061C}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
            || (c.is_control() && c != '\n' && c != '\r' && c != '\t')
    }) {
        return false;
    }
    msg.lines().any(|line| {
        line.strip_prefix("Signed-off-by:")
            .is_some_and(|rest| {
                let t = rest.trim();
                !t.is_empty() && t.contains('<') && t.contains('>')
            })
    })
}

#[test]
fn requires_signed_off_by_without_invisible_bidi_chars() {
    assert!(valid_dco_message(
        "fix(core): tighten guard\n\nSigned-off-by: Dev <dev@example.com>"
    ));
    assert!(!valid_dco_message("fix(core): missing trailer"));
    assert!(!valid_dco_message(
        "fix(core): bidi\n\nSigned-off-by: Dev \u{202E}<dev@example.com>"
    ));
    assert!(!valid_dco_message("Signed-off-by:   "));
}
