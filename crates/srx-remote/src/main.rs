#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Lazy pure-Rust `srx-remote` worker binary (`0 MB` idle RSS) exposing
//! `env-sync` and `FF-003` `forward-check` validation.

use sha2::{Digest, Sha256};
use srx_proto::EgressTier;
use srx_remote::{
    ForwardLeaseStore, MAX_SYNC_ENV_VARS, MAX_WILDCARD_FORWARDS, RemoteForwardPolicy,
    RemoteForwardRegistry, RemoteForwardRequest, SshEnvSnapshot, SshEnvSyncPlan, SshEnvSyncPolicy,
    TransactionalSshEnvSyncer, WildcardHttpsZone,
};
use std::collections::BTreeMap;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

fn print_help() {
    println!("srx-remote - SSH environment sync and FF-003 wildcard HTTPS forward worker");
    println!();
    println!("USAGE:");
    println!(
        "  srx-remote env-sync --target <id> --allow <KEY>... [--set KEY=VAL]... [--allow-remove] [--apply] [--state-dir <path>] [--json]"
    );
    println!("  srx-remote env-list --state-dir <path> [--target <id>] [--json]");
    println!("  srx-remote env-clear --state-dir <path> --target <id> [--json]");
    println!(
        "  srx-remote forward-check --host-id <id> --zone <base_domain> --cert-san <*.base_domain> --cert-sha256 <hex64> --cert-not-after-ns <i64> --port <u16> [--ttl-secs <u64>] [--egress airgap|lan|internet] [--state-dir <path>] [--json]"
    );
    println!("  srx-remote forward-list --state-dir <path> [--json]");
    println!("  srx-remote forward-revoke --state-dir <path> --id <uuid_hex|fqdn> [--json]");
    println!("  srx-remote --help");
    println!("  srx-remote --version");
}

fn next_flag<'a>(args: &'a [String], i: &mut usize, flag: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

fn set_once<T>(slot: &mut Option<T>, val: T, flag: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate flag {flag}"));
    }
    *slot = Some(val);
    Ok(())
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn parse_hex_32(raw: &str, label: &str) -> Result<[u8; 32], String> {
    let bytes = raw.as_bytes();
    if bytes.len() != 64 || !bytes.iter().all(u8::is_ascii_hexdigit) {
        return Err(format!("invalid {label}: expected 64 ASCII hex characters"));
    }
    let mut out = [0u8; 32];
    for (idx, chunk) in bytes.as_chunks::<2>().0.iter().enumerate() {
        let s = std::str::from_utf8(chunk)
            .map_err(|_| format!("invalid {label}: expected 64 ASCII hex characters"))?;
        out[idx] = u8::from_str_radix(s, 16)
            .map_err(|_| format!("invalid {label}: expected 64 ASCII hex characters"))?;
    }
    Ok(out)
}

fn now_unix_ns() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_nanos()).ok())
        .unwrap_or(1)
        .max(1)
}

fn cmd_env_sync(args: &[String]) -> Result<ExitCode, String> {
    let mut target: Option<String> = None;
    let mut allowed: Vec<String> = Vec::new();
    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    let mut allow_remove = false;
    let mut apply = false;
    let mut as_json = false;
    let mut state_dir: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => set_once(
                &mut target,
                next_flag(args, &mut i, "--target")?.to_owned(),
                "--target",
            )?,
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                if raw.trim().is_empty()
                    || raw != raw.trim()
                    || raw.starts_with('-')
                    || raw.chars().any(srx_proto::is_invisible_or_control)
                {
                    return Err(format!("invalid --state-dir '{raw}'"));
                }
                set_once(&mut state_dir, PathBuf::from(raw), "--state-dir")?;
            }
            "--allow" => {
                if allowed.len() >= MAX_SYNC_ENV_VARS {
                    return Err(format!(
                        "too many --allow entries (max {MAX_SYNC_ENV_VARS})"
                    ));
                }
                allowed.push(next_flag(args, &mut i, "--allow")?.to_owned());
            }
            "--set" => {
                let raw = next_flag(args, &mut i, "--set")?;
                let Some((k, v)) = raw.split_once('=') else {
                    return Err(format!("invalid --set '{raw}': expected KEY=VALUE"));
                };
                if k.is_empty() {
                    return Err(format!("invalid --set '{raw}': key must be non-empty"));
                }
                if entries.contains_key(k) {
                    return Err(format!("duplicate --set key '{k}'"));
                }
                entries.insert(k.to_owned(), v.to_owned());
            }
            "--allow-remove" => allow_remove = true,
            "--apply" => apply = true,
            "--json" => as_json = true,
            other => return Err(format!("unknown env-sync option: {other}")),
        }
        i += 1;
    }

    let target_id = target.ok_or_else(|| "missing required --target <id>".to_owned())?;
    let policy =
        SshEnvSyncPolicy::with_allowed_keys(allowed, allow_remove).map_err(|e| e.to_string())?;
    let (syncer, current, active_epoch) = if let Some(ref dir) = state_dir {
        let loaded = TransactionalSshEnvSyncer::load_state_dir(dir).map_err(|e| e.to_string())?;
        let (snap, epoch) = loaded
            .active_snapshot(&target_id)
            .map_err(|e| e.to_string())?;
        (loaded, snap, epoch)
    } else {
        (TransactionalSshEnvSyncer::new(), SshEnvSnapshot::empty(), 0)
    };
    let desired = SshEnvSnapshot::from_entries(entries, &policy).map_err(|e| e.to_string())?;
    if active_epoch == i64::MAX {
        return Err("env sync epoch exhausted".to_owned());
    }
    let epoch_ns = now_unix_ns().max(active_epoch + 1);
    let plan = SshEnvSyncPlan::build(&target_id, &current, &desired, &policy, epoch_ns)
        .map_err(|e| e.to_string())?;
    let posix_exports = plan.render_posix_exports().map_err(|e| e.to_string())?;
    let persisted = apply && state_dir.is_some();
    if apply {
        let _ = syncer
            .apply_with_rollback(&plan, &policy)
            .map_err(|e| e.to_string())?;
        if let Some(ref dir) = state_dir {
            syncer.save_state_dir(dir).map_err(|e| e.to_string())?;
        }
    }

    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "target_id": plan.target_id,
                "applied": apply,
                "persisted": persisted,
                "epoch_ns": plan.epoch_ns,
                "base_digest_hex": hex_encode(&plan.base_digest),
                "target_digest_hex": hex_encode(&plan.target_digest),
                "added": plan.diff.added.len(),
                "updated": plan.diff.updated.len(),
                "removed": plan.diff.removed.len(),
                "unchanged": plan.diff.unchanged,
                "posix_exports": posix_exports,
            })
        );
    } else {
        println!(
            "srx-remote env-sync: target={} applied={} persisted={} added={} updated={} removed={} unchanged={}",
            plan.target_id,
            apply,
            persisted,
            plan.diff.added.len(),
            plan.diff.updated.len(),
            plan.diff.removed.len(),
            plan.diff.unchanged
        );
        if !posix_exports.is_empty() {
            println!("{posix_exports}");
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn parse_state_dir_flag(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty()
        || raw != raw.trim()
        || raw.starts_with('-')
        || raw.chars().any(srx_proto::is_invisible_or_control)
    {
        return Err(format!("invalid --state-dir '{raw}'"));
    }
    Ok(PathBuf::from(raw))
}

fn cmd_forward_check(args: &[String]) -> Result<ExitCode, String> {
    let mut host_id: Option<String> = None;
    let mut zone_domain: Option<String> = None;
    let mut cert_san: Option<String> = None;
    let mut cert_sha256_raw: Option<String> = None;
    let mut cert_not_after_ns: Option<i64> = None;
    let mut port: Option<u16> = None;
    let mut ttl_secs: Option<u64> = None;
    let mut egress: Option<EgressTier> = None;
    let mut state_dir: Option<PathBuf> = None;
    let mut as_json = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--host-id" => set_once(
                &mut host_id,
                next_flag(args, &mut i, "--host-id")?.to_owned(),
                "--host-id",
            )?,
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                set_once(&mut state_dir, parse_state_dir_flag(raw)?, "--state-dir")?;
            }
            "--zone" => set_once(
                &mut zone_domain,
                next_flag(args, &mut i, "--zone")?.to_owned(),
                "--zone",
            )?,
            "--cert-san" => set_once(
                &mut cert_san,
                next_flag(args, &mut i, "--cert-san")?.to_owned(),
                "--cert-san",
            )?,
            "--cert-sha256" => set_once(
                &mut cert_sha256_raw,
                next_flag(args, &mut i, "--cert-sha256")?.to_owned(),
                "--cert-sha256",
            )?,
            "--cert-not-after-ns" => {
                let raw = next_flag(args, &mut i, "--cert-not-after-ns")?;
                let parsed = raw
                    .parse::<i64>()
                    .map_err(|_| format!("invalid --cert-not-after-ns value: {raw}"))?;
                set_once(&mut cert_not_after_ns, parsed, "--cert-not-after-ns")?;
            }
            "--port" => {
                let raw = next_flag(args, &mut i, "--port")?;
                let parsed = raw
                    .parse::<u16>()
                    .map_err(|_| format!("invalid --port value: {raw}"))?;
                set_once(&mut port, parsed, "--port")?;
            }
            "--ttl-secs" => {
                let raw = next_flag(args, &mut i, "--ttl-secs")?;
                let parsed = raw
                    .parse::<u64>()
                    .map_err(|_| format!("invalid --ttl-secs value: {raw}"))?;
                set_once(&mut ttl_secs, parsed, "--ttl-secs")?;
            }
            "--egress" => {
                let raw = next_flag(args, &mut i, "--egress")?;
                let tier = match raw {
                    "airgap" => EgressTier::AirgapLocal,
                    "lan" => EgressTier::LanVpnMesh,
                    "internet" => EgressTier::InternetRelay,
                    other => {
                        return Err(format!(
                            "invalid --egress '{other}'; expected airgap, lan, or internet"
                        ));
                    }
                };
                set_once(&mut egress, tier, "--egress")?;
            }
            "--json" => as_json = true,
            other => return Err(format!("unknown forward-check option: {other}")),
        }
        i += 1;
    }

    let host_id = host_id.ok_or_else(|| "missing required --host-id <id>".to_owned())?;
    let base_domain =
        zone_domain.ok_or_else(|| "missing required --zone <base_domain>".to_owned())?;
    let wildcard_cert_san =
        cert_san.ok_or_else(|| "missing required --cert-san <*.base_domain>".to_owned())?;
    let cert_sha256_str =
        cert_sha256_raw.ok_or_else(|| "missing required --cert-sha256 <hex64>".to_owned())?;
    let cert_sha256 = parse_hex_32(&cert_sha256_str, "--cert-sha256")?;
    let cert_not_after_ns =
        cert_not_after_ns.ok_or_else(|| "missing required --cert-not-after-ns <i64>".to_owned())?;
    let local_port = port.ok_or_else(|| "missing required --port <u16>".to_owned())?;
    let egress_tier = egress.unwrap_or(EgressTier::AirgapLocal);
    let now_ns = now_unix_ns();

    let mut hasher = Sha256::new();
    hasher.update(Uuid::now_v7().as_bytes());
    hasher.update(now_ns.to_le_bytes());
    let mut secret_key: [u8; 32] = hasher.finalize().into();
    if secret_key == [0u8; 32] {
        secret_key[0] = 1;
    }

    let policy = RemoteForwardPolicy {
        egress_tier,
        wildcard_zone: Some(WildcardHttpsZone {
            base_domain,
            wildcard_cert_san,
            cert_sha256,
            cert_not_after_ns,
        }),
        max_forwards: MAX_WILDCARD_FORWARDS,
        default_ttl_secs: ttl_secs.unwrap_or(900),
    };
    let mut registry =
        RemoteForwardRegistry::try_new(policy, secret_key).map_err(|e| e.to_string())?;
    let lease = registry
        .issue_lease(
            &RemoteForwardRequest {
                host_id: host_id.clone(),
                local_port,
                ttl_secs,
                forward_uuid: *Uuid::now_v7().as_bytes(),
            },
            now_ns,
        )
        .map_err(|e| e.to_string())?;
    RemoteForwardRegistry::validate_no_metadata_leak(&lease.fqdn, &[host_id.as_str()])
        .map_err(|e| e.to_string())?;

    let forward_uuid_hex = hex_encode(&lease.forward_uuid);
    let persisted = state_dir.is_some();
    let active_count = if let Some(ref dir) = state_dir {
        let mut store = ForwardLeaseStore::load_state_dir(dir).map_err(|e| e.to_string())?;
        let _ = store
            .record_lease(&lease, now_ns)
            .map_err(|e| e.to_string())?;
        store.save_state_dir(dir).map_err(|e| e.to_string())?;
        store.active_count(now_ns)
    } else {
        1
    };

    if as_json {
        // Never print `cookie_token_hex` on stdout.
        println!(
            "{}",
            serde_json::json!({
                "forward_uuid_hex": forward_uuid_hex,
                "host_id": lease.host_id,
                "local_port": lease.local_port,
                "opaque_label": lease.opaque_label,
                "fqdn": lease.fqdn,
                "https_origin": lease.https_origin,
                "expires_ns": lease.expires_ns,
                "persisted": persisted,
                "active_count": active_count,
            })
        );
    } else {
        println!(
            "srx-remote forward-check: id={} host={} port={} origin={} expires_ns={} persisted={} active={}",
            forward_uuid_hex,
            lease.host_id,
            lease.local_port,
            lease.https_origin,
            lease.expires_ns,
            persisted,
            active_count
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_forward_list(args: &[String]) -> Result<ExitCode, String> {
    let mut state_dir: Option<PathBuf> = None;
    let mut as_json = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                set_once(&mut state_dir, parse_state_dir_flag(raw)?, "--state-dir")?;
            }
            "--json" => as_json = true,
            other => return Err(format!("unknown forward-list option: {other}")),
        }
        i += 1;
    }
    let dir = state_dir.ok_or_else(|| "missing required --state-dir <path>".to_owned())?;
    let store = ForwardLeaseStore::load_state_dir(&dir).map_err(|e| e.to_string())?;
    let (active, expired_count) = store.active_leases(now_unix_ns());
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "active_count": active.len(),
                "expired_count": expired_count,
                "leases": active,
            })
        );
    } else {
        println!(
            "srx-remote forward-list: active={} expired={}",
            active.len(),
            expired_count
        );
        for lease in &active {
            println!(
                "  {} {} -> {}:{} (expires_ns={})",
                lease.forward_uuid_hex,
                lease.https_origin,
                lease.host_id,
                lease.local_port,
                lease.expires_ns
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_forward_revoke(args: &[String]) -> Result<ExitCode, String> {
    let mut state_dir: Option<PathBuf> = None;
    let mut lease_id: Option<String> = None;
    let mut as_json = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                set_once(&mut state_dir, parse_state_dir_flag(raw)?, "--state-dir")?;
            }
            "--id" => set_once(
                &mut lease_id,
                next_flag(args, &mut i, "--id")?.to_owned(),
                "--id",
            )?,
            "--json" => as_json = true,
            other => return Err(format!("unknown forward-revoke option: {other}")),
        }
        i += 1;
    }
    let dir = state_dir.ok_or_else(|| "missing required --state-dir <path>".to_owned())?;
    let id = lease_id.ok_or_else(|| "missing required --id <uuid_hex|fqdn>".to_owned())?;
    let mut store = ForwardLeaseStore::load_state_dir(&dir).map_err(|e| e.to_string())?;
    let Some(removed) = store.revoke(&id).map_err(|e| e.to_string())? else {
        return Err(format!("forward lease not found: '{id}'"));
    };
    store.save_state_dir(&dir).map_err(|e| e.to_string())?;
    let remaining_count = store.active_count(now_unix_ns());
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "revoked": true,
                "forward_uuid_hex": removed.forward_uuid_hex,
                "fqdn": removed.fqdn,
                "remaining_count": remaining_count,
            })
        );
    } else {
        println!(
            "srx-remote forward-revoke: revoked={} fqdn={} remaining={}",
            removed.forward_uuid_hex, removed.fqdn, remaining_count
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_env_list(args: &[String]) -> Result<ExitCode, String> {
    let mut state_dir: Option<PathBuf> = None;
    let mut target_filter: Option<String> = None;
    let mut as_json = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                set_once(&mut state_dir, parse_state_dir_flag(raw)?, "--state-dir")?;
            }
            "--target" => {
                let raw = next_flag(args, &mut i, "--target")?;
                if raw.trim().is_empty()
                    || raw != raw.trim()
                    || raw.starts_with('-')
                    || raw.chars().any(srx_proto::is_invisible_or_control)
                {
                    return Err(format!("invalid --target '{raw}'"));
                }
                set_once(&mut target_filter, raw.to_owned(), "--target")?;
            }
            "--json" => as_json = true,
            other => return Err(format!("unknown env-list option: {other}")),
        }
        i += 1;
    }
    let dir = state_dir.ok_or_else(|| "missing required --state-dir <path>".to_owned())?;
    let syncer = TransactionalSshEnvSyncer::load_state_dir(&dir).map_err(|e| e.to_string())?;
    let all = syncer.list_targets().map_err(|e| e.to_string())?;
    let filtered: Vec<_> = all
        .into_iter()
        .filter(|(id, _, _)| target_filter.as_deref().is_none_or(|want| id == want))
        .collect();
    if as_json {
        let targets: Vec<serde_json::Value> = filtered
            .iter()
            .map(|(id, snap, epoch_ns)| {
                let keys: Vec<&str> = snap.entries.keys().map(String::as_str).collect();
                serde_json::json!({
                    "target_id": id,
                    "epoch_ns": epoch_ns,
                    "digest_sha256_hex": hex_encode(&snap.digest_sha256),
                    "var_count": snap.entries.len(),
                    "keys": keys,
                })
            })
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "target_count": targets.len(),
                "targets": targets,
            })
        );
    } else {
        println!("srx-remote env-list: targets={}", filtered.len());
        for (id, snap, epoch_ns) in &filtered {
            let keys: Vec<&str> = snap.entries.keys().map(String::as_str).collect();
            println!(
                "  {} vars={} epoch_ns={} digest={} keys={}",
                id,
                snap.entries.len(),
                epoch_ns,
                hex_encode(&snap.digest_sha256),
                keys.join(",")
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_env_clear(args: &[String]) -> Result<ExitCode, String> {
    let mut state_dir: Option<PathBuf> = None;
    let mut target: Option<String> = None;
    let mut as_json = false;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--state-dir" => {
                let raw = next_flag(args, &mut i, "--state-dir")?;
                set_once(&mut state_dir, parse_state_dir_flag(raw)?, "--state-dir")?;
            }
            "--target" => set_once(
                &mut target,
                next_flag(args, &mut i, "--target")?.to_owned(),
                "--target",
            )?,
            "--json" => as_json = true,
            other => return Err(format!("unknown env-clear option: {other}")),
        }
        i += 1;
    }
    let dir = state_dir.ok_or_else(|| "missing required --state-dir <path>".to_owned())?;
    let target_id = target.ok_or_else(|| "missing required --target <id>".to_owned())?;
    let syncer = TransactionalSshEnvSyncer::load_state_dir(&dir).map_err(|e| e.to_string())?;
    if !syncer.clear_target(&target_id).map_err(|e| e.to_string())? {
        return Err(format!("env-sync target not found: '{target_id}'"));
    }
    syncer.save_state_dir(&dir).map_err(|e| e.to_string())?;
    let remaining_targets = syncer.list_targets().map_err(|e| e.to_string())?.len();
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "cleared": true,
                "target_id": target_id,
                "remaining_targets": remaining_targets,
            })
        );
    } else {
        println!(
            "srx-remote env-clear: cleared={target_id} remaining_targets={remaining_targets}"
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let res = match args.first().map(String::as_str) {
        None | Some("--help" | "-h") => {
            print_help();
            Ok(ExitCode::SUCCESS)
        }
        Some("--version" | "-V") => {
            println!("srx-remote {}", env!("CARGO_PKG_VERSION"));
            Ok(ExitCode::SUCCESS)
        }
        Some("env-sync") => cmd_env_sync(&args[1..]),
        Some("env-list") => cmd_env_list(&args[1..]),
        Some("env-clear") => cmd_env_clear(&args[1..]),
        Some("forward-check") => cmd_forward_check(&args[1..]),
        Some("forward-list") => cmd_forward_list(&args[1..]),
        Some("forward-revoke") => cmd_forward_revoke(&args[1..]),
        Some(other) => Err(format!(
            "unknown subcommand '{other}'; expected env-sync, env-list, env-clear, forward-check, forward-list, or forward-revoke"
        )),
    };
    match res {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
