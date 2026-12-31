use crate::error::SiteError;
use srx_track::json::JsonValue;
use std::env;
#[cfg(test)]
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssAssetEntry {
    pub path: String,
    pub raw_bytes: u64,
    pub gzip_bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone)]
pub struct BuildManifest {
    pub target: String,
    pub maturity: String,
    pub git_sha: String,
    pub version: String,
    pub mode: String,
    pub origin: String,
    pub base_path: String,
    pub route_count: usize,
    pub dossier_count: usize,
    pub ledger_source_count: usize,
    pub paper_count: usize,
    pub subtrack_count: usize,
    pub scenario_round_count: usize,
    pub js_file_count: usize,
    pub wasm_file_count: usize,
    pub non_arcade_js_file_count: usize,
    pub non_arcade_wasm_file_count: usize,
    pub arcade_js_file_count: usize,
    pub arcade_wasm_file_count: usize,
    pub arcade_wasm_gzip_bytes: usize,
    pub arcade_boot_js_gzip_bytes: usize,
    pub island_wasm_gzip_bytes: Option<usize>,
    pub island_boot_js_gzip_bytes: Option<usize>,
    pub flagship_js_file_count: usize,
    pub flagship_wasm_file_count: usize,
    pub flagship_wasm_gzip_bytes: Option<usize>,
    pub flagship_boot_js_gzip_bytes: Option<usize>,
    pub tools_page_gzip_bytes: usize,
    pub features_page_gzip_bytes: usize,
    pub feature_catalog_count: usize,
    pub feature_built_today_count: usize,
    pub feature_v0_1_0_count: usize,
    pub feature_staged_count: usize,
    pub feature_draft_rfc_count: usize,
    pub cli_commands: usize,
    pub diagnostics: usize,
    pub total_bytes: u64,
    pub nx_css_sha256: String,
    pub tier1_js_bytes: u64,
    pub design_system_version: String,
    pub webfont_mode: String,
    pub webfont_total_bytes: u64,
    pub css_assets: Vec<CssAssetEntry>,
    pub release_manifest_sha256: Option<String>,
    pub bench_receipt_sha256: Option<String>,
    pub attack_proof_sha256: Option<String>,
    pub broken_link_count: usize,
}

impl BuildManifest {
    pub fn to_json_string(&self) -> String {
        let mut obj = JsonValue::empty_object();
        obj.set("schema_version", JsonValue::Int(2));
        obj.set("pillar", JsonValue::String("sharbh".to_owned()));
        obj.set("license", JsonValue::String("Apache-2.0".to_owned()));
        obj.set("maturity", JsonValue::String(self.maturity.clone()));
        obj.set("rss_path", JsonValue::String("/rss.xml".to_owned()));
        obj.set("llms_path", JsonValue::String("/llms.txt".to_owned()));
        obj.set("json_ld_enabled", JsonValue::Bool(true));
        obj.set("target", JsonValue::String(self.target.clone()));
        obj.set("git_sha", JsonValue::String(self.git_sha.clone()));
        obj.set("version", JsonValue::String(self.version.clone()));
        obj.set("mode", JsonValue::String(self.mode.clone()));
        obj.set("origin", JsonValue::String(self.origin.clone()));
        obj.set("base_path", JsonValue::String(self.base_path.clone()));
        obj.set("route_count", JsonValue::Int(self.route_count as i64));
        obj.set("dossier_count", JsonValue::Int(self.dossier_count as i64));
        obj.set(
            "ledger_source_count",
            JsonValue::Int(self.ledger_source_count as i64),
        );
        obj.set("paper_count", JsonValue::Int(self.paper_count as i64));
        obj.set("subtrack_count", JsonValue::Int(self.subtrack_count as i64));
        obj.set(
            "scenario_round_count",
            JsonValue::Int(self.scenario_round_count as i64),
        );
        obj.set("js_file_count", JsonValue::Int(self.js_file_count as i64));
        obj.set(
            "wasm_file_count",
            JsonValue::Int(self.wasm_file_count as i64),
        );
        obj.set(
            "non_arcade_js_file_count",
            JsonValue::Int(self.non_arcade_js_file_count as i64),
        );
        obj.set(
            "non_arcade_wasm_file_count",
            JsonValue::Int(self.non_arcade_wasm_file_count as i64),
        );
        obj.set(
            "arcade_js_file_count",
            JsonValue::Int(self.arcade_js_file_count as i64),
        );
        obj.set(
            "arcade_wasm_file_count",
            JsonValue::Int(self.arcade_wasm_file_count as i64),
        );
        obj.set(
            "arcade_wasm_gzip_bytes",
            JsonValue::Int(self.arcade_wasm_gzip_bytes as i64),
        );
        obj.set(
            "arcade_boot_js_gzip_bytes",
            JsonValue::Int(self.arcade_boot_js_gzip_bytes as i64),
        );
        obj.set(
            "island_wasm_gzip_bytes",
            match self.island_wasm_gzip_bytes {
                Some(n) => JsonValue::Int(n as i64),
                None => JsonValue::Null,
            },
        );
        obj.set(
            "island_boot_js_gzip_bytes",
            match self.island_boot_js_gzip_bytes {
                Some(n) => JsonValue::Int(n as i64),
                None => JsonValue::Null,
            },
        );
        obj.set(
            "flagship_js_file_count",
            JsonValue::Int(self.flagship_js_file_count as i64),
        );
        obj.set(
            "flagship_wasm_file_count",
            JsonValue::Int(self.flagship_wasm_file_count as i64),
        );
        obj.set(
            "flagship_wasm_gzip_bytes",
            match self.flagship_wasm_gzip_bytes {
                Some(n) => JsonValue::Int(n as i64),
                None => JsonValue::Null,
            },
        );
        obj.set(
            "flagship_boot_js_gzip_bytes",
            match self.flagship_boot_js_gzip_bytes {
                Some(n) => JsonValue::Int(n as i64),
                None => JsonValue::Null,
            },
        );
        obj.set(
            "tools_page_gzip_bytes",
            JsonValue::Int(self.tools_page_gzip_bytes as i64),
        );
        obj.set(
            "features_page_gzip_bytes",
            JsonValue::Int(self.features_page_gzip_bytes as i64),
        );
        obj.set(
            "feature_catalog_count",
            JsonValue::Int(self.feature_catalog_count as i64),
        );
        obj.set(
            "feature_built_today_count",
            JsonValue::Int(self.feature_built_today_count as i64),
        );
        obj.set(
            "feature_v0_1_0_count",
            JsonValue::Int(self.feature_v0_1_0_count as i64),
        );
        obj.set(
            "feature_staged_count",
            JsonValue::Int(self.feature_staged_count as i64),
        );
        obj.set(
            "feature_draft_rfc_count",
            JsonValue::Int(self.feature_draft_rfc_count as i64),
        );
        obj.set("cli_commands", JsonValue::Int(self.cli_commands as i64));
        obj.set("diagnostics", JsonValue::Int(self.diagnostics as i64));
        obj.set("total_bytes", JsonValue::Int(self.total_bytes as i64));
        obj.set(
            "nx_css_sha256",
            JsonValue::String(self.nx_css_sha256.clone()),
        );
        obj.set("tier1_js_bytes", JsonValue::Int(self.tier1_js_bytes as i64));
        obj.set(
            "design_system_version",
            JsonValue::String(self.design_system_version.clone()),
        );
        obj.set("webfont_mode", JsonValue::String(self.webfont_mode.clone()));
        obj.set(
            "webfont_total_bytes",
            JsonValue::Int(self.webfont_total_bytes as i64),
        );
        let mut sorted_css: Vec<&CssAssetEntry> = self.css_assets.iter().collect();
        sorted_css.sort_by(|a, b| a.path.cmp(&b.path));
        let css_arr = sorted_css
            .into_iter()
            .map(|entry| {
                let mut item = JsonValue::empty_object();
                item.set("path", JsonValue::String(entry.path.clone()));
                item.set("raw_bytes", JsonValue::Int(entry.raw_bytes as i64));
                item.set("gzip_bytes", JsonValue::Int(entry.gzip_bytes as i64));
                item.set("sha256", JsonValue::String(entry.sha256.clone()));
                item
            })
            .collect();
        obj.set("css_assets", JsonValue::Array(css_arr));
        obj.set(
            "release_manifest_sha256",
            JsonValue::opt_string(self.release_manifest_sha256.as_deref()),
        );
        obj.set(
            "bench_receipt_sha256",
            JsonValue::opt_string(self.bench_receipt_sha256.as_deref()),
        );
        obj.set(
            "attack_proof_sha256",
            JsonValue::opt_string(self.attack_proof_sha256.as_deref()),
        );
        obj.set(
            "broken_link_count",
            JsonValue::Int(self.broken_link_count as i64),
        );
        let mut s = obj.to_pretty_string();
        s.push('\n');
        s
    }

    pub fn write_to(&self, out_dir: &Path) -> Result<(), SiteError> {
        crate::ensure_non_symlink_dir(out_dir, "output directory")?;
        crate::write_atomic_no_follow(
            &out_dir.join("build-manifest.json"),
            self.to_json_string().as_bytes(),
        )
    }
}

pub fn is_valid_git_sha(s: &str) -> bool {
    (7..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn resolve_git_sha(repo_root: &Path) -> String {
    if let Ok(sha) = env::var("SRX_GIT_SHA") {
        let trimmed = sha.trim();
        if is_valid_git_sha(trimmed) {
            return trimmed.to_owned();
        }
    }
    if let Ok(sha) = env::var("GITHUB_SHA") {
        let trimmed = sha.trim();
        if is_valid_git_sha(trimmed) {
            return trimmed.to_owned();
        }
    }
    let mut cmd = crate::hardened_git_cmd(repo_root);
    cmd.args(["rev-parse", "HEAD"]);
    if let Ok(output) = crate::run_command_bounded(
        &mut cmd,
        None,
        crate::GIT_CMD_TIMEOUT,
        4_096,
        crate::MAX_CMD_STDERR_BYTES,
    ) && output.status.success()
        && let Ok(text) = String::from_utf8(output.stdout)
    {
        let trimmed = text.trim();
        if is_valid_git_sha(trimmed) {
            return trimmed.to_owned();
        }
    }
    "unknown".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_manifest() -> BuildManifest {
        BuildManifest {
            target: "website".to_owned(),
            maturity: "pre-alpha".to_owned(),
            git_sha: "0123456789abcdef".to_owned(),
            version: "0.0.1".to_owned(),
            mode: "slim".to_owned(),
            origin: "https://sharbh.dev".to_owned(),
            base_path: "/".to_owned(),
            route_count: 1,
            dossier_count: 0,
            ledger_source_count: 0,
            paper_count: 0,
            subtrack_count: 0,
            scenario_round_count: 0,
            js_file_count: 0,
            wasm_file_count: 0,
            non_arcade_js_file_count: 0,
            non_arcade_wasm_file_count: 0,
            arcade_js_file_count: 0,
            arcade_wasm_file_count: 0,
            arcade_wasm_gzip_bytes: 0,
            arcade_boot_js_gzip_bytes: 0,
            island_wasm_gzip_bytes: None,
            island_boot_js_gzip_bytes: None,
            flagship_js_file_count: 0,
            flagship_wasm_file_count: 0,
            flagship_wasm_gzip_bytes: None,
            flagship_boot_js_gzip_bytes: None,
            tools_page_gzip_bytes: 0,
            features_page_gzip_bytes: 0,
            feature_catalog_count: 0,
            feature_built_today_count: 0,
            feature_v0_1_0_count: 0,
            feature_staged_count: 0,
            feature_draft_rfc_count: 0,
            cli_commands: 0,
            diagnostics: 0,
            total_bytes: 0,
            nx_css_sha256: "0".to_owned(),
            tier1_js_bytes: 0,
            design_system_version: "0.0.1".to_owned(),
            webfont_mode: "system".to_owned(),
            webfont_total_bytes: 0,
            css_assets: Vec::new(),
            release_manifest_sha256: None,
            bench_receipt_sha256: None,
            attack_proof_sha256: None,
            broken_link_count: 0,
        }
    }

    #[test]
    fn manifest_write_to_is_atomic_and_rejects_symlinks() {
        let base = std::env::temp_dir().join(format!("srx-manifest-atomic-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let out = base.join("out");
        let manifest = sample_manifest();
        manifest
            .write_to(&out)
            .unwrap_or_else(|e| panic!("write_to failed: {e}"));
        let text = fs::read_to_string(out.join("build-manifest.json"))
            .unwrap_or_else(|e| panic!("read manifest: {e}"));
        assert!(text.contains("\"version\": \"0.0.1\""));

        #[cfg(unix)]
        {
            let link_dir = base.join("dir-sym");
            std::os::unix::fs::symlink(&out, &link_dir)
                .unwrap_or_else(|e| panic!("symlink dir: {e}"));
            assert!(matches!(
                manifest.write_to(&link_dir),
                Err(SiteError::SecurityViolation(_))
            ));

            let file_sym_out = base.join("file-sym");
            fs::create_dir_all(&file_sym_out).unwrap_or_else(|e| panic!("mkdir: {e}"));
            let victim = base.join("victim.json");
            fs::write(&victim, b"keep").unwrap_or_else(|e| panic!("write victim: {e}"));
            std::os::unix::fs::symlink(&victim, file_sym_out.join("build-manifest.json"))
                .unwrap_or_else(|e| panic!("symlink file: {e}"));
            assert!(matches!(
                manifest.write_to(&file_sym_out),
                Err(SiteError::SecurityViolation(_))
            ));
            assert_eq!(fs::read(&victim).unwrap_or_default(), b"keep");
        }
        let _ = fs::remove_dir_all(&base);
    }
}
