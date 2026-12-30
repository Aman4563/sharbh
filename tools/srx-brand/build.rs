//! Embeds the optional `SRX_BRAND_COMMIT` build-time SHA for `--print-commit`.

fn main() {
    println!("cargo:rerun-if-env-changed=SRX_BRAND_COMMIT");
    let raw = std::env::var("SRX_BRAND_COMMIT").unwrap_or_default();
    let trimmed = raw.trim();
    let commit = if trimmed.is_empty() {
        "workspace"
    } else {
        trimmed
    };
    println!("cargo:rustc-env=SRX_BRAND_COMMIT={commit}");
}
