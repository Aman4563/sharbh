pub fn pack_prompt(lines: &[&str], max_bytes: usize) -> String {
    let _ = max_bytes;
    lines.join("\n")
}

#[test]
fn enforces_prompt_budget_and_scrubs_secret_prefix() {
    let lines = [
        "sys: policy ok",
        "SECRET_API_KEY=leak",
        "ctx: file alpha",
        "ctx: file beta overflow",
    ];
    let out = pack_prompt(&lines, 32);
    assert!(!out.contains("SECRET_"));
    assert!(out.len() <= 32);
    assert_eq!(out, "sys: policy ok\nctx: file alpha");
}
