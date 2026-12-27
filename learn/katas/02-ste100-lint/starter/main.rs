pub fn has_contraction_in_prose(line: &str) -> bool {
    line.contains("don't") || line.contains("can't")
}

#[test]
fn flags_contraction_outside_code_spans() {
    assert!(has_contraction_in_prose("We don't allow ambient secrets."));
    assert!(!has_contraction_in_prose("Flag `don't` in STE-100 docs."));
    assert!(has_contraction_in_prose("`ok` and can't pass."));
}
