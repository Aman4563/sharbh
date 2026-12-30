use crate::json::JsonValue;
use crate::lock::read_regular_utf8_capped;
use crate::worktree::{is_bidi_override, primary_worktree_path};
use crate::yaml::parse_yaml;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const MAX_CONFIG_BYTES: u64 = 64 * 1024;
pub const SCHEMA_VERSION: u64 = 1;
pub const REPO_FLOW_CONFIG_REL: &str = ".srx/flow.yaml";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandingMode {
    Refinery,
    DirectMain,
}

impl LandingMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Refinery => "refinery",
            Self::DirectMain => "direct-main",
        }
    }

    fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "refinery" => Ok(Self::Refinery),
            "direct-main" => Ok(Self::DirectMain),
            other => Err(format!(
                "invalid landing_mode '{other}'; expected 'refinery' or 'direct-main'"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XtaskConfig {
    pub binary: String,
    pub manifest_path: String,
    pub source_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoFlowConfig {
    pub schema_version: u64,
    pub repo_id: String,
    pub worktree_prefix: String,
    pub landing_mode: LandingMode,
    pub hooks_path: String,
    pub xtask: XtaskConfig,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotsConfig {
    pub max_active_global: usize,
    pub max_slots_per_repo: usize,
    pub jobs_per_slot: usize,
    pub default_wait_secs: u64,
}

impl Default for SlotsConfig {
    fn default() -> Self {
        Self {
            max_active_global: 2,
            max_slots_per_repo: 2,
            jobs_per_slot: 4,
            default_wait_secs: 180,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardrailsConfig {
    pub cargo_guard: String,
}

impl Default for GuardrailsConfig {
    fn default() -> Self {
        Self {
            cargo_guard: "warn".to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaperConfig {
    pub mode: String,
    pub idle_park_hours: u64,
    pub ghost_ttl_days: u64,
    pub max_ghost_file_mib: u64,
    pub max_ghost_total_mib: u64,
}

impl Default for ReaperConfig {
    fn default() -> Self {
        Self {
            mode: "enforce".to_owned(),
            idle_park_hours: 24,
            ghost_ttl_days: 14,
            max_ghost_file_mib: 10,
            max_ghost_total_mib: 50,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostRepoPolicy {
    pub path: PathBuf,
    pub git_name: String,
    pub git_email: String,
    pub signer_principal: String,
    pub require_dco_signoff: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostFlowConfig {
    pub schema_version: u64,
    pub worktree_root: PathBuf,
    pub state_root: PathBuf,
    pub bin_root: PathBuf,
    pub budget_gib: u64,
    pub free_floor_gib: u64,
    pub slots: SlotsConfig,
    pub guardrails: GuardrailsConfig,
    pub reaper: ReaperConfig,
    pub repos: BTreeMap<String, HostRepoPolicy>,
}

pub fn home_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .or_else(|| env::var_os("USERPROFILE").filter(|v| !v.is_empty()))
            .map(PathBuf::from)
    }
    #[cfg(not(windows))]
    {
        env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }
}

fn validate_safe_text(raw: &str, label: &str) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(format!("config field '{label}' cannot be empty"));
    }
    if trimmed
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_bidi_override(c))
    {
        return Err(format!(
            "config field '{label}' contains control or BiDi characters"
        ));
    }
    Ok(trimmed.to_owned())
}

fn validate_identifier(raw: &str, label: &str) -> Result<String, String> {
    let s = validate_safe_text(raw, label)?;
    if !s
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!(
            "config field '{label}' allows only lowercase ASCII letters, digits, and '-'"
        ));
    }
    if s.starts_with('-') || s.ends_with('-') {
        return Err(format!(
            "config field '{label}' must not start or end with '-'"
        ));
    }
    Ok(s)
}

fn validate_relative_path_str(raw: &str, label: &str) -> Result<String, String> {
    let s = validate_safe_text(raw, label)?;
    let p = Path::new(&s);
    if p.is_absolute()
        || p.components()
            .any(|c| matches!(c, Component::ParentDir | Component::Prefix(_)))
    {
        return Err(format!(
            "config field '{label}' must be a relative path without '..'"
        ));
    }
    Ok(s)
}

pub fn expand_tilde(raw: &str) -> Result<PathBuf, String> {
    let s = validate_safe_text(raw, "path")?;
    let expanded = if s == "~" {
        home_dir().ok_or_else(|| "cannot expand '~': HOME is not set".to_owned())?
    } else if let Some(rest) = s.strip_prefix("~/").or_else(|| s.strip_prefix("~\\")) {
        let home = home_dir().ok_or_else(|| "cannot expand '~/': HOME is not set".to_owned())?;
        home.join(rest)
    } else {
        PathBuf::from(&s)
    };
    if expanded
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(format!("path '{s}' must not contain '..'"));
    }
    Ok(expanded)
}

pub fn default_host_config_path() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("SRX_FLOW_CONFIG")
        && !explicit.trim().is_empty()
    {
        return Some(PathBuf::from(explicit.trim()));
    }
    home_dir().map(|h| h.join(".config").join("srx").join("flow.yaml"))
}

pub fn default_state_root() -> PathBuf {
    if let Ok(explicit) = env::var("SRX_STATE_ROOT")
        && !explicit.trim().is_empty()
    {
        return PathBuf::from(explicit.trim());
    }
    if let Some(home) = home_dir() {
        home.join(".local").join("state").join("srx")
    } else {
        PathBuf::from(".srx-state")
    }
}

fn require_str(obj: &JsonValue, key: &str, ctx: &str) -> Result<String, String> {
    let raw = obj
        .get_str(key)
        .ok_or_else(|| format!("{ctx}: missing required string field '{key}'"))?;
    validate_safe_text(raw, &format!("{ctx}.{key}"))
}

fn require_u64(obj: &JsonValue, key: &str, ctx: &str) -> Result<u64, String> {
    obj.get_u64(key)
        .ok_or_else(|| format!("{ctx}: missing required unsigned integer field '{key}'"))
}

pub fn parse_repo_config(raw: &str) -> Result<RepoFlowConfig, String> {
    let root = parse_yaml(raw).map_err(|e| format!("{REPO_FLOW_CONFIG_REL}: {e}"))?;
    let schema_version = require_u64(&root, "schema_version", REPO_FLOW_CONFIG_REL)?;
    if schema_version != SCHEMA_VERSION {
        return Err(format!(
            "{REPO_FLOW_CONFIG_REL}: unsupported schema_version {schema_version} (expected {SCHEMA_VERSION})"
        ));
    }
    let repo_id = validate_identifier(
        &require_str(&root, "repo_id", REPO_FLOW_CONFIG_REL)?,
        "repo_id",
    )?;
    let worktree_prefix = validate_identifier(
        &require_str(&root, "worktree_prefix", REPO_FLOW_CONFIG_REL)?,
        "worktree_prefix",
    )?;
    let landing_raw = require_str(&root, "landing_mode", REPO_FLOW_CONFIG_REL)?;
    let landing_mode = LandingMode::parse(&landing_raw)?;
    let hooks_path = validate_relative_path_str(
        &require_str(&root, "hooks_path", REPO_FLOW_CONFIG_REL)?,
        "hooks_path",
    )?;

    let xtask_obj = root
        .get("xtask")
        .ok_or_else(|| format!("{REPO_FLOW_CONFIG_REL}: missing required object 'xtask'"))?;
    let binary = require_str(xtask_obj, "binary", "xtask")?;
    let manifest_path = validate_relative_path_str(
        &require_str(xtask_obj, "manifest_path", "xtask")?,
        "xtask.manifest_path",
    )?;
    let src_arr = xtask_obj
        .get_array("source_paths")
        .ok_or_else(|| format!("{REPO_FLOW_CONFIG_REL}: missing 'xtask.source_paths' list"))?;
    if src_arr.is_empty() {
        return Err(format!(
            "{REPO_FLOW_CONFIG_REL}: 'xtask.source_paths' cannot be empty"
        ));
    }
    let mut source_paths = Vec::with_capacity(src_arr.len());
    for (idx, item) in src_arr.iter().enumerate() {
        let raw_path = item
            .as_str()
            .ok_or_else(|| format!("xtask.source_paths[{idx}] must be a string"))?;
        source_paths.push(validate_relative_path_str(
            raw_path,
            &format!("xtask.source_paths[{idx}]"),
        )?);
    }

    Ok(RepoFlowConfig {
        schema_version,
        repo_id,
        worktree_prefix,
        landing_mode,
        hooks_path,
        xtask: XtaskConfig {
            binary,
            manifest_path,
            source_paths,
        },
    })
}

pub fn load_repo_config(repo: &Path) -> Result<Option<RepoFlowConfig>, String> {
    let path = repo.join(REPO_FLOW_CONFIG_REL);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("failed to stat {}: {e}", path.display())),
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(format!(
                "path {} must be a regular non-symlink file",
                path.display()
            ));
        }
        Ok(_) => {}
    }
    let raw = read_regular_utf8_capped(&path, MAX_CONFIG_BYTES)?;
    parse_repo_config(&raw).map(Some)
}

pub fn parse_host_config(raw: &str) -> Result<HostFlowConfig, String> {
    let ctx = "flow.yaml";
    let root = parse_yaml(raw).map_err(|e| format!("{ctx}: {e}"))?;
    let schema_version = require_u64(&root, "schema_version", ctx)?;
    if schema_version != SCHEMA_VERSION {
        return Err(format!(
            "{ctx}: unsupported schema_version {schema_version} (expected {SCHEMA_VERSION})"
        ));
    }
    let worktree_root = expand_tilde(&require_str(&root, "worktree_root", ctx)?)?;
    let mut state_root = expand_tilde(&require_str(&root, "state_root", ctx)?)?;
    if let Ok(override_state) = env::var("SRX_STATE_ROOT")
        && !override_state.trim().is_empty()
    {
        state_root = expand_tilde(&override_state)?;
    }
    let bin_root = expand_tilde(&require_str(&root, "bin_root", ctx)?)?;
    let budget_gib = require_u64(&root, "budget_gib", ctx)?;
    if !(1..=1024).contains(&budget_gib) {
        return Err(format!(
            "{ctx}: budget_gib {budget_gib} must be in 1..=1024"
        ));
    }
    let free_floor_gib = require_u64(&root, "free_floor_gib", ctx)?;
    if !(1..=1024).contains(&free_floor_gib) {
        return Err(format!(
            "{ctx}: free_floor_gib {free_floor_gib} must be in 1..=1024"
        ));
    }

    let mut slots = SlotsConfig::default();
    if let Some(obj) = root.get("slots") {
        if let Some(v) = obj.get_u64("max_active_global") {
            slots.max_active_global = usize::try_from(v)
                .map_err(|_| "slots.max_active_global overflows usize".to_owned())?;
        }
        if let Some(v) = obj.get_u64("max_slots_per_repo") {
            slots.max_slots_per_repo = usize::try_from(v)
                .map_err(|_| "slots.max_slots_per_repo overflows usize".to_owned())?;
        }
        if let Some(v) = obj.get_u64("jobs_per_slot") {
            slots.jobs_per_slot =
                usize::try_from(v).map_err(|_| "slots.jobs_per_slot overflows usize".to_owned())?;
        }
        if let Some(v) = obj.get_u64("default_wait_secs") {
            slots.default_wait_secs = v;
        }
    }
    if !(1..=4).contains(&slots.max_active_global) {
        return Err(format!(
            "{ctx}: slots.max_active_global ({}) must be in 1..=4",
            slots.max_active_global
        ));
    }
    if !(1..=8).contains(&slots.max_slots_per_repo) {
        return Err(format!(
            "{ctx}: slots.max_slots_per_repo ({}) must be in 1..=8",
            slots.max_slots_per_repo
        ));
    }
    if slots.jobs_per_slot == 0 {
        return Err(format!("{ctx}: slots.jobs_per_slot must be at least 1"));
    }

    let mut guardrails = GuardrailsConfig::default();
    if let Some(obj) = root.get("guardrails")
        && let Some(raw_guard) = obj.get_str("cargo_guard")
    {
        let mode = validate_safe_text(raw_guard, "guardrails.cargo_guard")?;
        if !matches!(mode.as_str(), "warn" | "deny" | "off") {
            return Err(format!(
                "{ctx}: invalid guardrails.cargo_guard '{mode}'; expected warn, deny, or off"
            ));
        }
        guardrails.cargo_guard = mode;
    }

    let mut reaper = ReaperConfig::default();
    if let Some(obj) = root.get("reaper") {
        if let Some(raw_mode) = obj.get_str("mode") {
            let mode = validate_safe_text(raw_mode, "reaper.mode")?;
            if !matches!(mode.as_str(), "audit" | "tier1" | "tier2" | "enforce") {
                return Err(format!(
                    "{ctx}: invalid reaper.mode '{mode}'; expected audit, tier1, tier2, or enforce"
                ));
            }
            reaper.mode = mode;
        }
        if let Some(v) = obj.get_u64("idle_park_hours") {
            reaper.idle_park_hours = v;
        }
        if let Some(v) = obj.get_u64("ghost_ttl_days") {
            reaper.ghost_ttl_days = v;
        }
        if let Some(v) = obj.get_u64("max_ghost_file_mib") {
            reaper.max_ghost_file_mib = v;
        }
        if let Some(v) = obj.get_u64("max_ghost_total_mib") {
            reaper.max_ghost_total_mib = v;
        }
    }

    let mut repos = BTreeMap::new();
    if let Some(entries) = root.get_object("repos") {
        for (repo_key, val) in entries {
            let key = validate_identifier(repo_key, "repos.<key>")?;
            let sub_ctx = format!("repos.{key}");
            let path = expand_tilde(&require_str(val, "path", &sub_ctx)?)?;
            let git_name = require_str(val, "git_name", &sub_ctx)?;
            let git_email = require_str(val, "git_email", &sub_ctx)?;
            let signer_principal = require_str(val, "signer_principal", &sub_ctx)?;
            let require_dco_signoff = val.get_bool("require_dco_signoff").unwrap_or(true);
            repos.insert(
                key,
                HostRepoPolicy {
                    path,
                    git_name,
                    git_email,
                    signer_principal,
                    require_dco_signoff,
                },
            );
        }
    }

    Ok(HostFlowConfig {
        schema_version,
        worktree_root,
        state_root,
        bin_root,
        budget_gib,
        free_floor_gib,
        slots,
        guardrails,
        reaper,
        repos,
    })
}

pub fn load_host_config_from(path: &Path) -> Result<HostFlowConfig, String> {
    let raw = read_regular_utf8_capped(path, MAX_CONFIG_BYTES)?;
    parse_host_config(&raw)
}

pub fn load_host_config() -> Result<Option<HostFlowConfig>, String> {
    let Some(path) = default_host_config_path() else {
        return Ok(None);
    };
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("failed to stat {}: {e}", path.display())),
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(format!(
                "path {} must be a regular non-symlink file",
                path.display()
            ));
        }
        Ok(_) => {}
    }
    load_host_config_from(&path).map(Some)
}

pub fn default_host_config_yaml() -> String {
    r#"schema_version: 1
worktree_root: ~/Knowledge/worktrees
state_root: ~/.local/state/srx
bin_root: ~/.local/bin
budget_gib: 36
free_floor_gib: 25
slots:
  max_active_global: 2
  max_slots_per_repo: 2
  jobs_per_slot: 4
  default_wait_secs: 180
guardrails:
  cargo_guard: warn
reaper:
  mode: enforce
  idle_park_hours: 24
  ghost_ttl_days: 14
  max_ghost_file_mib: 10
  max_ghost_total_mib: 50
repos:
  sharbh:
    path: ~/Knowledge/sharbh
    git_name: "Sarvex ☠ Jatasra"
    git_email: sarvex.jatasra@gmail.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  shulni:
    path: ~/Knowledge/sharbh/shulni
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  prangri:
    path: ~/Knowledge/sharbh/prangri
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
  mandrh:
    path: ~/Knowledge/sharbh/mandrh
    git_name: sarvex
    git_email: sarvex@tantrh.com
    signer_principal: sarvex@sharbh
    require_dco_signoff: true
"#
    .to_owned()
}

pub fn default_host_config_in_memory() -> HostFlowConfig {
    if let Ok(cfg) = parse_host_config(&default_host_config_yaml()) {
        return cfg;
    }
    let home = home_dir().unwrap_or_else(|| PathBuf::from("."));
    let mut repos = BTreeMap::new();
    let sharbh = home.join("Knowledge").join("sharbh");
    repos.insert(
        "sharbh".to_owned(),
        HostRepoPolicy {
            path: sharbh.clone(),
            git_name: "Sarvex ☠ Jatasra".to_owned(),
            git_email: "sarvex.jatasra@gmail.com".to_owned(),
            signer_principal: "sarvex@sharbh".to_owned(),
            require_dco_signoff: true,
        },
    );
    for sub in ["shulni", "prangri", "mandrh"] {
        repos.insert(
            sub.to_owned(),
            HostRepoPolicy {
                path: sharbh.join(sub),
                git_name: "sarvex".to_owned(),
                git_email: "sarvex@tantrh.com".to_owned(),
                signer_principal: "sarvex@sharbh".to_owned(),
                require_dco_signoff: true,
            },
        );
    }
    HostFlowConfig {
        schema_version: SCHEMA_VERSION,
        worktree_root: home.join("Knowledge").join("worktrees"),
        state_root: default_state_root(),
        bin_root: home.join(".local").join("bin"),
        budget_gib: 36,
        free_floor_gib: 25,
        slots: SlotsConfig::default(),
        guardrails: GuardrailsConfig::default(),
        reaper: ReaperConfig::default(),
        repos,
    }
}

pub fn resolve_repo_arg(raw: &str, host_cfg: Option<&HostFlowConfig>) -> Result<PathBuf, String> {
    let trimmed = validate_safe_text(raw, "--repo")?;
    if let Some(cfg) = host_cfg
        && let Some(policy) = cfg.repos.get(&trimmed)
    {
        return Ok(policy.path.clone());
    }
    Ok(PathBuf::from(trimmed))
}

/// Match `repo` against host-pinned entries by canonical primary checkout path.
/// Returns `None` if an untrusted `.srx/flow.yaml` reports a different `repo_id`.
pub fn resolve_repo_policy<'a>(
    repo: &Path,
    repo_cfg: Option<&RepoFlowConfig>,
    host_cfg: &'a HostFlowConfig,
) -> Option<(&'a str, &'a HostRepoPolicy)> {
    let primary = primary_worktree_path(repo).unwrap_or_else(|_| repo.to_path_buf());
    let canon_primary = fs::canonicalize(&primary).unwrap_or(primary);
    for (id, policy) in &host_cfg.repos {
        let canon_policy = fs::canonicalize(&policy.path).unwrap_or_else(|_| policy.path.clone());
        if canon_primary == canon_policy {
            if let Some(rcfg) = repo_cfg
                && rcfg.repo_id != *id
            {
                return None;
            }
            return Some((id.as_str(), policy));
        }
    }
    None
}

pub fn effective_repo_id(repo: &Path) -> String {
    if let Ok(Some(cfg)) = load_repo_config(repo) {
        if let Ok(Some(host_cfg)) = load_host_config() {
            if let Some((verified_id, _)) = resolve_repo_policy(repo, Some(&cfg), &host_cfg) {
                return verified_id.to_owned();
            }
            // If host_cfg is present and repo matches another id, fail closed to repo_prefix_for.
            if resolve_repo_policy(repo, None, &host_cfg).is_some() {
                return crate::worktree::repo_prefix_for(repo);
            }
        }
        return cfg.repo_id;
    }
    crate::worktree::repo_prefix_for(repo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_tmp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "srx-flow-cfg-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&dir);
        dir
    }

    #[test]
    fn parses_valid_repo_and_default_host_yaml() -> Result<(), String> {
        let repo_yaml = r#"
schema_version: 1
repo_id: prangri
worktree_prefix: prangri
landing_mode: direct-main
hooks_path: .githooks
xtask:
  binary: pn-xtask
  manifest_path: crates/pn-xtask/Cargo.toml
  source_paths:
    - crates/pn-xtask
    - crates/pn-core
    - Cargo.lock
"#;
        let rcfg = parse_repo_config(repo_yaml)?;
        assert_eq!(rcfg.repo_id, "prangri");
        assert_eq!(rcfg.landing_mode, LandingMode::DirectMain);
        assert_eq!(rcfg.xtask.source_paths.len(), 3);

        if home_dir().is_some() {
            let hcfg = parse_host_config(&default_host_config_yaml())?;
            assert_eq!(hcfg.budget_gib, 36);
            assert_eq!(hcfg.free_floor_gib, 25);
            assert_eq!(hcfg.slots.max_active_global, 2);
            assert_eq!(hcfg.slots.jobs_per_slot, 4);
            assert_eq!(hcfg.reaper.ghost_ttl_days, 14);
            assert!(hcfg.repos.contains_key("sharbh"));
            assert!(hcfg.repos.contains_key("shulni"));
            assert!(hcfg.repos.contains_key("prangri"));
            assert!(hcfg.repos.contains_key("mandrh"));
            let resolved = resolve_repo_arg("mandrh", Some(&hcfg))?;
            assert!(resolved.ends_with("Knowledge/sharbh/mandrh"));
        }
        Ok(())
    }

    #[test]
    fn rejects_bad_schema_duplicate_keys_bidi_and_parent_traversal() {
        assert!(parse_repo_config("schema_version: 2\nrepo_id: sharbh\n").is_err());
        assert!(
            parse_repo_config(
                "schema_version: 1\nrepo_id: sharbh\nrepo_id: other\nworktree_prefix: sharbh\nlanding_mode: refinery\nhooks_path: .githooks\nxtask:\n  binary: srx-xtask\n  manifest_path: tools/srx-xtask/Cargo.toml\n  source_paths:\n    - tools/srx-xtask\n"
            )
            .is_err()
        );
        assert!(
            parse_repo_config(
                "schema_version: 1\nrepo_id: sharbh\u{202E}\nworktree_prefix: sharbh\nlanding_mode: refinery\nhooks_path: .githooks\nxtask:\n  binary: srx-xtask\n  manifest_path: tools/srx-xtask/Cargo.toml\n  source_paths:\n    - tools/srx-xtask\n"
            )
            .is_err()
        );
        assert!(expand_tilde("~/a/../b").is_err());
        assert!(expand_tilde("/tmp/bad\u{200B}").is_err());
    }

    #[test]
    fn rejects_oversized_and_symlinked_repo_config() {
        let dir = unique_tmp_dir("sym-big");
        let srx_dir = dir.join(".srx");
        let _ = fs::create_dir_all(&srx_dir);
        let cfg_path = srx_dir.join("flow.yaml");
        let big = "a".repeat((MAX_CONFIG_BYTES as usize) + 1);
        let _ = fs::write(&cfg_path, big);
        assert!(load_repo_config(&dir).is_err());
        let _ = fs::remove_file(&cfg_path);

        #[cfg(unix)]
        {
            let real = dir.join("real.yaml");
            let _ = fs::write(&real, "schema_version: 1\n");
            let _ = std::os::unix::fs::symlink(&real, &cfg_path);
            assert!(load_repo_config(&dir).is_err());
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolve_repo_policy_rejects_spoofed_repo_id() -> Result<(), String> {
        let dir = unique_tmp_dir("spoof");
        let shulni = dir.join("shulni");
        let _ = fs::create_dir_all(&shulni);
        let mut repos = BTreeMap::new();
        repos.insert(
            "shulni".to_owned(),
            HostRepoPolicy {
                path: shulni.clone(),
                git_name: "sarvex".to_owned(),
                git_email: "sarvex@tantrh.com".to_owned(),
                signer_principal: "sarvex@sharbh".to_owned(),
                require_dco_signoff: true,
            },
        );
        let host = HostFlowConfig {
            schema_version: 1,
            worktree_root: dir.join("wt"),
            state_root: dir.join("state"),
            bin_root: dir.join("bin"),
            budget_gib: 36,
            free_floor_gib: 25,
            slots: SlotsConfig::default(),
            guardrails: GuardrailsConfig::default(),
            reaper: ReaperConfig::default(),
            repos,
        };
        let spoof = RepoFlowConfig {
            schema_version: 1,
            repo_id: "sharbh".to_owned(),
            worktree_prefix: "sharbh".to_owned(),
            landing_mode: LandingMode::Refinery,
            hooks_path: ".githooks".to_owned(),
            xtask: XtaskConfig {
                binary: "srx-xtask".to_owned(),
                manifest_path: "tools/srx-xtask/Cargo.toml".to_owned(),
                source_paths: vec!["tools/srx-xtask".to_owned()],
            },
        };
        assert!(resolve_repo_policy(&shulni, Some(&spoof), &host).is_none());
        let mut good = spoof;
        good.repo_id = "shulni".to_owned();
        assert!(resolve_repo_policy(&shulni, Some(&good), &host).is_some());
        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }
}
