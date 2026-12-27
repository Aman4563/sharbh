pub fn valid_dco_message(msg: &str) -> bool {
    msg.contains("Signed-off-by:")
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
