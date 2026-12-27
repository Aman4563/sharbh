pub fn has_contraction_in_prose(line: &str) -> bool {
    let mut prose = String::new();
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
            prose.push(' ');
        } else if !in_code {
            prose.push(ch);
        }
    }
    prose.contains("don't") || prose.contains("can't")
}

#[test]
fn flags_contraction_outside_code_spans() {
    assert!(has_contraction_in_prose("We don't allow ambient secrets."));
    assert!(!has_contraction_in_prose("Flag `don't` in STE-100 docs."));
    assert!(has_contraction_in_prose("`ok` and can't pass."));
}
