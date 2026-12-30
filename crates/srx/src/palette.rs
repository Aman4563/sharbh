//! `srx palette`, `srx open-link -- <uri>`, and read-only protocol-handler diagnostics (`0x00F4..=0x00F6`).

use srx_proto::{
    CMD_DEEP_LINK_DISPATCH, CMD_PALETTE_QUERY, CMD_PALETTE_SUMMON, DeepLinkDispatchReq,
    DeepLinkDispatchResp, DeepLinkSource, LinkActionMode, MAX_DEEP_LINK_RAW_URI_BYTES,
    MAX_PALETTE_QUERY_LIMIT, MAX_PALETTE_SUMMON_QUERY_BYTES, PaletteQueryReq, PaletteQueryResp,
    PaletteSummonReq, PaletteSummonResp, SocketPlane, is_invisible_format,
};
use std::path::Path;

/// Read-only status of OS deep-link protocol handler registration for `srx doctor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolHandlerDoctorStatus {
    pub schemes: [&'static str; 2],
    pub status: &'static str,
    pub bridge_command: &'static str,
}

/// Pure-Rust read-only check reporting expected schemes and flag-safe bridge command.
pub fn probe_protocol_handler_status() -> ProtocolHandlerDoctorStatus {
    let status = if srx_sys::resolve_helper_bin("srx-ui").is_some() {
        "ui-binary-present"
    } else {
        "cli-only"
    };
    ProtocolHandlerDoctorStatus {
        schemes: ["sharbh://v1/", "srx://"],
        status,
        bridge_command: "srx open-link -- <uri>",
    }
}

fn validate_query_text(raw: &str) -> Result<(), String> {
    if raw.len() > MAX_PALETTE_SUMMON_QUERY_BYTES {
        return Err(format!(
            "query exceeds {MAX_PALETTE_SUMMON_QUERY_BYTES}-byte limit"
        ));
    }
    if raw
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err("query contains control or BiDi characters".to_owned());
    }
    Ok(())
}

fn validate_raw_uri(raw: &str) -> Result<(), &'static str> {
    if raw.is_empty() {
        return Err("empty deep link URI");
    }
    if raw.len() > MAX_DEEP_LINK_RAW_URI_BYTES {
        return Err("deep link exceeds 2048 B cap");
    }
    if raw
        .chars()
        .any(|c| c == '\0' || c.is_control() || is_invisible_format(c))
    {
        return Err("deep link contains control or BiDi characters");
    }
    Ok(())
}

/// Implements `srx palette [--query <text>] [--json] [--limit <n>] [--cursor <c>]`.
pub fn cmd_palette(
    state_dir: &Path,
    workspace_root: &Path,
    safe_mode: bool,
    query: Option<String>,
    json: bool,
    limit: u16,
    cursor: Option<String>,
) -> Result<i32, String> {
    if let Some(q) = query.as_deref() {
        validate_query_text(q)?;
    }
    crate::client::ensure_daemon_running_with_options(state_dir, workspace_root, safe_mode)?;

    if json {
        let req = PaletteQueryReq {
            query: query.unwrap_or_default(),
            cursor,
            limit: limit.clamp(1, MAX_PALETTE_QUERY_LIMIT),
        };
        let resp: PaletteQueryResp =
            crate::client::rpc_call(state_dir, SocketPlane::Client, CMD_PALETTE_QUERY, &req)?;
        let encoded = serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())?;
        println!("{encoded}");
        return Ok(0);
    }

    let req = PaletteSummonReq { query };
    let resp: PaletteSummonResp =
        crate::client::rpc_call(state_dir, SocketPlane::Client, CMD_PALETTE_SUMMON, &req)?;
    if resp.delivered {
        println!("Command Palette summoned.");
    } else {
        println!("Command Palette summon buffered (no active UI subscriber).");
    }
    Ok(0)
}

/// Implements flag-safe `srx open-link [--state-dir <dir>] [--json] [--no-spawn-ui] -- <uri>`.
pub fn cmd_open_link(
    state_dir: &Path,
    workspace_root: &Path,
    safe_mode: bool,
    raw_uris: &[String],
    json: bool,
    no_spawn_ui: bool,
) -> Result<i32, String> {
    if raw_uris.len() != 1 {
        return Err("srx open-link accepts exactly one URI after `--`".to_owned());
    }
    let uri = &raw_uris[0];
    if let Err(reason) = validate_raw_uri(uri) {
        let deny = DeepLinkDispatchResp {
            mode: LinkActionMode::Deny,
            action: None,
            approval_id: None,
            challenge_blake3: None,
            deny_reason: Some(reason.to_owned()),
        };
        if json {
            let encoded = serde_json::to_string_pretty(&deny).map_err(|e| e.to_string())?;
            println!("{encoded}");
        } else {
            eprintln!("Deep link denied: {reason}");
        }
        return Ok(2);
    }

    crate::client::ensure_daemon_running_with_options(state_dir, workspace_root, safe_mode)?;
    let req = DeepLinkDispatchReq {
        raw_uri: uri.clone(),
        source: DeepLinkSource::OsHandler,
    };
    let resp: DeepLinkDispatchResp =
        crate::client::rpc_call(state_dir, SocketPlane::Client, CMD_DEEP_LINK_DISPATCH, &req)?;

    if json {
        let encoded = serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())?;
        println!("{encoded}");
    } else {
        match resp.mode {
            LinkActionMode::Deny => {
                let reason = resp
                    .deny_reason
                    .as_deref()
                    .unwrap_or("rejected by daemon policy");
                eprintln!("Deep link denied: {reason}");
            }
            mode => {
                println!("Deep link dispatched (mode={}).", mode.as_cedar_str());
            }
        }
    }

    if resp.mode == LinkActionMode::Deny {
        return Ok(2);
    }

    if !no_spawn_ui
        && std::env::var("SRX_OPEN_LINK_SPAWN_UI").ok().as_deref() == Some("1")
        && let Some(ui_bin) = srx_sys::resolve_helper_bin("srx-ui")
    {
        let _ = std::process::Command::new(ui_bin)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    Ok(0)
}
