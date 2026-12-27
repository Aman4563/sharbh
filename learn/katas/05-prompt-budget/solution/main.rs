pub fn pack_prompt(lines: &[&str], max_bytes: usize) -> String {
    let mut out = String::new();
    for &line in lines {
        if line.starts_with("SECRET_") {
            continue;
        }
        let needed = if out.is_empty() {
            line.len()
        } else {
            line.len() + 1
        };
        if out.len().saturating_add(needed) > max_bytes {
            break;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(line);
    }
    out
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
