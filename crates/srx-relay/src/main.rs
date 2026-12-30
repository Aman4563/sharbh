#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-relay` CLI binary for `serve`, lazy `bridge`, and `--config`.

use srx_proto::EgressTier;
use srx_relay::{
    BlindTlsRelayServer, BridgeConfig, DEFAULT_PREVIEW_RELOAD_INTERVAL_MS, GatewayConfig, H3_ALPN,
    MAX_PREVIEW_RELOAD_INTERVAL_MS, MAX_WT_DATAGRAM_BYTES, MIN_PREVIEW_RELOAD_INTERVAL_MS,
    RelayConfig, RelayError, UpstreamProxy, WebTransportCapsule, WebTransportConnectRequest,
    WebTransportDatagram, WebTransportPolicy, WebTransportSessionTable, WebTransportUdpConfig,
    bind_webtransport_udp, decode_h3_frame, decode_wt_capsule, decode_wt_datagram,
    default_webtransport_h3_settings, encode_h3_frame, encode_wt_capsule, encode_wt_datagram,
    parse_host_port, recv_webtransport_udp_datagram, serve_bridge, serve_gateway,
    validate_preview_base_domain, validate_webtransport_handshake,
};
use std::collections::BTreeSet;
use std::env;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Component, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio::sync::Notify;

const MAX_CLI_PREVIEW_ROUTES: usize = 64;

fn sanitize_cli_err_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| !srx_proto::is_invisible_or_control(*c))
        .take(64)
        .collect()
}

fn print_help() {
    println!("srx-relay - Blind-TLS SNI relay, push-box hub, and mobile/web client gateway");
    println!();
    println!("USAGE:");
    println!(
        "  srx-relay serve [--config <path>] [--preview-zone <base_domain>] [--preview-route <sni>=<host:port>]... [--preview-state-dir <path>] [--preview-backend-ip <ip>] [--preview-reload-ms <u64>] [--dry-run]"
    );
    println!(
        "  srx-relay bridge [--egress airgap|lan|relay] [--listen 127.0.0.1:7841] [--allow-lan] [--state-dir <path>] [--relay-upstream <host:port>] [--http-proxy <addr> | --socks5-proxy <addr>] [--dry-run]"
    );
    println!(
        "  srx-relay gateway --state-dir <path> [--listen 127.0.0.1:7840] [--token <tok>] [--allowed-origin <origin>] [--allow-lan] [--dry-run]"
    );
    println!("  srx-relay --config <path>");
    println!("  srx-relay h3-check [--json]");
    println!("  srx-relay --help");
    println!("  srx-relay --version");
}

fn next_flag_value(args: &[String], idx: &mut usize, flag: &str) -> Result<String, String> {
    let Some(val) = args.get(*idx + 1) else {
        return Err(format!("missing value for {flag}"));
    };
    *idx += 1;
    Ok(val.clone())
}

#[derive(Debug)]
enum RelayCommand {
    Help,
    Version,
    Gateway {
        cfg: GatewayConfig,
        dry_run: bool,
    },
    Bridge {
        cfg: BridgeConfig,
        egress_label: String,
        dry_run: bool,
    },
    Serve {
        config_path: Option<PathBuf>,
        preview_zone: Option<String>,
        preview_routes: Vec<(String, SocketAddr)>,
        preview_state_dir: Option<PathBuf>,
        preview_backend_ip: IpAddr,
        preview_reload_ms: u64,
        dry_run: bool,
    },
    H3Check {
        as_json: bool,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct CliParseError {
    message: String,
    show_help: bool,
}

impl CliParseError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            show_help: false,
        }
    }

    fn with_help(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            show_help: true,
        }
    }
}

fn parse_cli_args(args: &[String]) -> Result<RelayCommand, CliParseError> {
    let (mode, rest) = match args.first().map(String::as_str) {
        Some("--help") | Some("-h") => return Ok(RelayCommand::Help),
        Some("--version") | Some("-V") => return Ok(RelayCommand::Version),
        Some("bridge") => ("bridge", &args[1..]),
        Some("gateway") => ("gateway", &args[1..]),
        Some("serve") => ("serve", &args[1..]),
        Some("h3-check") => {
            let mut as_json = false;
            for arg in &args[1..] {
                match arg.as_str() {
                    "--json" => as_json = true,
                    "--help" | "-h" => return Ok(RelayCommand::Help),
                    other => {
                        return Err(CliParseError::new(format!(
                            "unknown h3-check option '{other}'"
                        )));
                    }
                }
            }
            return Ok(RelayCommand::H3Check { as_json });
        }
        Some("--config") | Some("--dry-run") | None => ("serve", args),
        Some(other) => {
            return Err(CliParseError::with_help(format!(
                "unknown command '{other}'"
            )));
        }
    };

    if mode == "gateway" {
        let mut state_dir = PathBuf::from(".srx/daemon");
        let mut listen_addr = "127.0.0.1:7840".to_owned();
        let mut bearer_token = None;
        let mut allowed_origin = None;
        let mut allow_lan = false;
        let mut dry_run = false;
        let mut i = 0usize;
        while i < rest.len() {
            match rest[i].as_str() {
                "--help" | "-h" => return Ok(RelayCommand::Help),
                "--version" | "-V" => return Ok(RelayCommand::Version),
                "--state-dir" => {
                    state_dir = PathBuf::from(
                        next_flag_value(rest, &mut i, "--state-dir").map_err(CliParseError::new)?,
                    );
                }
                "--listen" => {
                    listen_addr =
                        next_flag_value(rest, &mut i, "--listen").map_err(CliParseError::new)?;
                }
                "--token" => {
                    bearer_token =
                        Some(next_flag_value(rest, &mut i, "--token").map_err(CliParseError::new)?);
                }
                "--allowed-origin" => {
                    allowed_origin = Some(
                        next_flag_value(rest, &mut i, "--allowed-origin")
                            .map_err(CliParseError::new)?,
                    );
                }
                "--allow-lan" => allow_lan = true,
                "--dry-run" => dry_run = true,
                other => {
                    return Err(CliParseError::new(format!(
                        "unknown gateway option '{other}'"
                    )));
                }
            }
            i += 1;
        }
        return Ok(RelayCommand::Gateway {
            cfg: GatewayConfig {
                listen_addr,
                state_dir,
                bearer_token,
                allow_lan,
                allowed_origin,
            },
            dry_run,
        });
    }

    if mode == "bridge" {
        let mut egress = "airgap".to_owned();
        let mut listen_addr = "127.0.0.1:7841".to_owned();
        let mut allow_lan = false;
        let mut state_dir: Option<PathBuf> = None;
        let mut relay_upstream: Option<(String, u16)> = None;
        let mut upstream_proxy: Option<UpstreamProxy> = None;
        let mut dry_run = false;
        let mut i = 0usize;
        while i < rest.len() {
            match rest[i].as_str() {
                "--help" | "-h" => return Ok(RelayCommand::Help),
                "--version" | "-V" => return Ok(RelayCommand::Version),
                "--egress" => {
                    egress =
                        next_flag_value(rest, &mut i, "--egress").map_err(CliParseError::new)?;
                }
                "--listen" => {
                    listen_addr =
                        next_flag_value(rest, &mut i, "--listen").map_err(CliParseError::new)?;
                }
                "--allow-lan" => allow_lan = true,
                "--state-dir" => {
                    state_dir = Some(PathBuf::from(
                        next_flag_value(rest, &mut i, "--state-dir").map_err(CliParseError::new)?,
                    ));
                }
                "--relay-upstream" => {
                    let v = next_flag_value(rest, &mut i, "--relay-upstream")
                        .map_err(CliParseError::new)?;
                    let hp = parse_host_port(&v).map_err(|e| CliParseError::new(e.to_string()))?;
                    relay_upstream = Some(hp);
                }
                "--http-proxy" => {
                    if upstream_proxy.is_some() {
                        return Err(CliParseError::new(
                            "cannot specify multiple upstream proxy flags (--http-proxy / --socks5-proxy)",
                        ));
                    }
                    let v = next_flag_value(rest, &mut i, "--http-proxy")
                        .map_err(CliParseError::new)?;
                    let addr = v.parse::<SocketAddr>().map_err(|_| {
                        CliParseError::new(format!("invalid --http-proxy socket address '{v}'"))
                    })?;
                    upstream_proxy = Some(UpstreamProxy::HttpConnect(addr));
                }
                "--socks5-proxy" => {
                    if upstream_proxy.is_some() {
                        return Err(CliParseError::new(
                            "cannot specify multiple upstream proxy flags (--http-proxy / --socks5-proxy)",
                        ));
                    }
                    let v = next_flag_value(rest, &mut i, "--socks5-proxy")
                        .map_err(CliParseError::new)?;
                    let addr = v.parse::<SocketAddr>().map_err(|_| {
                        CliParseError::new(format!("invalid --socks5-proxy socket address '{v}'"))
                    })?;
                    upstream_proxy = Some(UpstreamProxy::Socks5(addr));
                }
                "--dry-run" => dry_run = true,
                other => {
                    return Err(CliParseError::new(format!(
                        "unknown bridge option '{other}'"
                    )));
                }
            }
            i += 1;
        }
        let egress_tier = match egress.as_str() {
            "airgap" => EgressTier::AirgapLocal,
            "lan" => EgressTier::LanVpnMesh,
            "relay" => EgressTier::InternetRelay,
            other => {
                return Err(CliParseError::new(format!(
                    "invalid --egress value '{other}' (expected airgap, lan, or relay)"
                )));
            }
        };
        return Ok(RelayCommand::Bridge {
            cfg: BridgeConfig {
                egress: egress_tier,
                listen_addr,
                allow_lan,
                state_dir,
                relay_upstream,
                upstream_proxy: upstream_proxy.unwrap_or(UpstreamProxy::Direct),
                host_node_id: None,
            },
            egress_label: egress,
            dry_run,
        });
    }

    let mut config_path = None;
    let mut preview_zone: Option<String> = None;
    let mut preview_routes: Vec<(String, SocketAddr)> = Vec::new();
    let mut preview_state_dir: Option<PathBuf> = None;
    let mut preview_backend_ip: Option<IpAddr> = None;
    let mut preview_reload_ms: Option<u64> = None;
    let mut dry_run = false;
    let mut i = 0usize;
    while i < rest.len() {
        match rest[i].as_str() {
            "--help" | "-h" => return Ok(RelayCommand::Help),
            "--version" | "-V" => return Ok(RelayCommand::Version),
            "--config" => {
                config_path = Some(PathBuf::from(
                    next_flag_value(rest, &mut i, "--config").map_err(CliParseError::new)?,
                ));
            }
            "--preview-zone" => {
                if preview_zone.is_some() {
                    return Err(CliParseError::new("duplicate flag --preview-zone"));
                }
                let raw =
                    next_flag_value(rest, &mut i, "--preview-zone").map_err(CliParseError::new)?;
                if raw.is_empty()
                    || raw != raw.trim()
                    || raw.starts_with('-')
                    || raw
                        .chars()
                        .any(|c| c.is_whitespace() || srx_proto::is_invisible_or_control(c))
                {
                    return Err(CliParseError::new(format!(
                        "invalid --preview-zone '{}'",
                        sanitize_cli_err_token(&raw)
                    )));
                }
                validate_preview_base_domain(&raw)
                    .map_err(|e| CliParseError::new(format!("invalid --preview-zone: {e}")))?;
                preview_zone = Some(raw.to_ascii_lowercase());
            }
            "--preview-route" => {
                if preview_routes.len() >= MAX_CLI_PREVIEW_ROUTES {
                    return Err(CliParseError::new(format!(
                        "too many --preview-route entries (max {MAX_CLI_PREVIEW_ROUTES})"
                    )));
                }
                let raw =
                    next_flag_value(rest, &mut i, "--preview-route").map_err(CliParseError::new)?;
                if raw.is_empty()
                    || raw != raw.trim()
                    || raw.starts_with('-')
                    || raw
                        .chars()
                        .any(|c| c.is_whitespace() || srx_proto::is_invisible_or_control(c))
                {
                    return Err(CliParseError::new(format!(
                        "invalid --preview-route '{}': expected <sni>=<host:port>",
                        sanitize_cli_err_token(&raw)
                    )));
                }
                let Some((sni, target_str)) = raw.split_once('=') else {
                    return Err(CliParseError::new(format!(
                        "invalid --preview-route '{}': expected <sni>=<host:port>",
                        sanitize_cli_err_token(&raw)
                    )));
                };
                if sni.is_empty() || sni != sni.trim() {
                    return Err(CliParseError::new(format!(
                        "invalid --preview-route SNI '{}'",
                        sanitize_cli_err_token(sni)
                    )));
                }
                let target = target_str.parse::<SocketAddr>().map_err(|_| {
                    CliParseError::new(format!(
                        "invalid --preview-route target socket address '{}'",
                        sanitize_cli_err_token(target_str)
                    ))
                })?;
                if target.port() == 0 {
                    return Err(CliParseError::new(
                        "invalid --preview-route target port: must be non-zero",
                    ));
                }
                let sni_lower = sni.to_ascii_lowercase();
                if preview_routes
                    .iter()
                    .any(|(existing, _)| existing == &sni_lower)
                {
                    return Err(CliParseError::new(format!(
                        "duplicate --preview-route SNI '{}'",
                        sanitize_cli_err_token(&sni_lower)
                    )));
                }
                preview_routes.push((sni_lower, target));
            }
            "--preview-state-dir" => {
                if preview_state_dir.is_some() {
                    return Err(CliParseError::new("duplicate flag --preview-state-dir"));
                }
                let raw = next_flag_value(rest, &mut i, "--preview-state-dir")
                    .map_err(CliParseError::new)?;
                let path = PathBuf::from(&raw);
                if raw.is_empty()
                    || raw != raw.trim()
                    || raw.starts_with('-')
                    || path.components().any(|c| matches!(c, Component::ParentDir))
                    || raw.chars().any(srx_proto::is_invisible_or_control)
                {
                    return Err(CliParseError::new("invalid --preview-state-dir path"));
                }
                preview_state_dir = Some(path);
            }
            "--preview-backend-ip" => {
                if preview_backend_ip.is_some() {
                    return Err(CliParseError::new("duplicate flag --preview-backend-ip"));
                }
                let raw = next_flag_value(rest, &mut i, "--preview-backend-ip")
                    .map_err(CliParseError::new)?;
                let ip = raw.parse::<IpAddr>().map_err(|_| {
                    CliParseError::new(format!(
                        "invalid --preview-backend-ip '{}'",
                        sanitize_cli_err_token(&raw)
                    ))
                })?;
                if srx_relay::sni::is_forbidden_route_ip(ip) {
                    return Err(CliParseError::new(format!(
                        "forbidden --preview-backend-ip '{}'",
                        sanitize_cli_err_token(&raw)
                    )));
                }
                preview_backend_ip = Some(ip);
            }
            "--preview-reload-ms" => {
                if preview_reload_ms.is_some() {
                    return Err(CliParseError::new("duplicate flag --preview-reload-ms"));
                }
                let raw = next_flag_value(rest, &mut i, "--preview-reload-ms")
                    .map_err(CliParseError::new)?;
                let ms = raw.parse::<u64>().map_err(|_| {
                    CliParseError::new(format!(
                        "invalid --preview-reload-ms '{}'",
                        sanitize_cli_err_token(&raw)
                    ))
                })?;
                if !(MIN_PREVIEW_RELOAD_INTERVAL_MS..=MAX_PREVIEW_RELOAD_INTERVAL_MS).contains(&ms)
                {
                    return Err(CliParseError::new(format!(
                        "--preview-reload-ms must be in {MIN_PREVIEW_RELOAD_INTERVAL_MS}..={MAX_PREVIEW_RELOAD_INTERVAL_MS}"
                    )));
                }
                preview_reload_ms = Some(ms);
            }
            "--dry-run" => dry_run = true,
            other => {
                return Err(CliParseError::new(format!(
                    "unknown serve option '{other}'"
                )));
            }
        }
        i += 1;
    }

    if preview_reload_ms.is_some() && preview_state_dir.is_none() {
        return Err(CliParseError::new(
            "--preview-reload-ms requires --preview-state-dir <path>",
        ));
    }

    if (!preview_routes.is_empty() || preview_state_dir.is_some() || preview_backend_ip.is_some())
        && preview_zone.is_none()
    {
        return Err(CliParseError::new(
            "--preview-route, --preview-state-dir, and --preview-backend-ip require --preview-zone <base_domain>",
        ));
    }

    Ok(RelayCommand::Serve {
        config_path,
        preview_zone,
        preview_routes,
        preview_state_dir,
        preview_backend_ip: preview_backend_ip.unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST)),
        preview_reload_ms: preview_reload_ms.unwrap_or(DEFAULT_PREVIEW_RELOAD_INTERVAL_MS),
        dry_run,
    })
}

async fn run_h3_check(as_json: bool) -> Result<(), String> {
    let settings = default_webtransport_h3_settings(8);
    let wire = encode_h3_frame(&settings).map_err(|e| e.to_string())?;
    let (decoded, used) = decode_h3_frame(&wire).map_err(|e| e.to_string())?;
    if used != wire.len() || decoded != settings {
        return Err("HTTP/3 SETTINGS round-trip mismatch".to_owned());
    }

    let req = WebTransportConnectRequest {
        alpn: H3_ALPN.to_owned(),
        method: "CONNECT".to_owned(),
        protocol: "webtransport".to_owned(),
        scheme: "https".to_owned(),
        authority: "relay.example:443".to_owned(),
        path: "/wt".to_owned(),
        origin: "https://app.sharbh.dev".to_owned(),
    };
    if validate_webtransport_handshake(&req, &WebTransportPolicy::default())
        != Err(RelayError::AirgapBlocked)
    {
        return Err("WebTransport default policy did not block AirgapLocal".to_owned());
    }
    let allow = WebTransportPolicy {
        airgap_local: false,
        allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
        max_sessions: 8,
        max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
    };
    validate_webtransport_handshake(&req, &allow).map_err(|e| e.to_string())?;

    let cap_wire =
        encode_wt_capsule(&WebTransportCapsule::DrainSession).map_err(|e| e.to_string())?;
    let (cap_dec, cap_used) = decode_wt_capsule(&cap_wire).map_err(|e| e.to_string())?;
    if cap_used != cap_wire.len() || cap_dec != WebTransportCapsule::DrainSession {
        return Err("WebTransport capsule round-trip mismatch".to_owned());
    }

    let dg = WebTransportDatagram {
        quarter_stream_id: 1,
        payload: b"ok".to_vec(),
    };
    let dg_wire = encode_wt_datagram(&dg, MAX_WT_DATAGRAM_BYTES).map_err(|e| e.to_string())?;
    let dg_dec = decode_wt_datagram(&dg_wire, MAX_WT_DATAGRAM_BYTES).map_err(|e| e.to_string())?;
    if dg_dec != dg {
        return Err("WebTransport datagram round-trip mismatch".to_owned());
    }

    let udp_cfg = WebTransportUdpConfig {
        listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
        policy: allow.clone(),
    };
    let server = bind_webtransport_udp(&udp_cfg)
        .await
        .map_err(|e| e.to_string())?;
    let server_addr = server.local_addr().map_err(|e| e.to_string())?;
    let client = tokio::net::UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
        .await
        .map_err(|e| e.to_string())?;
    let mut table = WebTransportSessionTable::new(4).map_err(|e| e.to_string())?;
    table
        .open_session(&req, &allow, 1)
        .map_err(|e| e.to_string())?;
    client
        .send_to(&dg_wire, server_addr)
        .await
        .map_err(|e| e.to_string())?;
    let (recv_dg, _peer) = recv_webtransport_udp_datagram(&server, &udp_cfg, &table)
        .await
        .map_err(|e| e.to_string())?;
    if recv_dg != dg {
        return Err("WebTransport loopback UDP round-trip mismatch".to_owned());
    }
    table
        .apply_capsule(1, &WebTransportCapsule::DrainSession)
        .map_err(|e| e.to_string())?;
    table
        .apply_capsule(
            1,
            &WebTransportCapsule::CloseSession {
                error_code: 0,
                reason: "check-done".to_owned(),
            },
        )
        .map_err(|e| e.to_string())?;
    if !table.is_empty() {
        return Err("WebTransport session table did not empty after CloseSession".to_owned());
    }

    let quic_quinn = cfg!(feature = "quic-quinn");
    if as_json {
        println!(
            "{}",
            serde_json::json!({
                "status": "ok",
                "alpn": H3_ALPN,
                "h3_settings": "pass",
                "wt_airgap": "blocked",
                "wt_capsule": "pass",
                "wt_datagram": "pass",
                "wt_udp_loopback": "pass",
                "quic_quinn": quic_quinn,
            })
        );
    } else {
        let quic_label = if quic_quinn { "enabled" } else { "disabled" };
        println!(
            "srx-relay h3-check OK: alpn={H3_ALPN} h3_settings=pass wt_airgap=blocked wt_capsule=pass wt_datagram=pass wt_udp_loopback=pass quic_quinn={quic_label}"
        );
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = match parse_cli_args(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {}", err.message);
            if err.show_help {
                print_help();
            }
            return ExitCode::FAILURE;
        }
    };

    match cmd {
        RelayCommand::Help => {
            print_help();
            ExitCode::SUCCESS
        }
        RelayCommand::Version => {
            println!("srx-relay {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        RelayCommand::H3Check { as_json } => match run_h3_check(as_json).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        RelayCommand::Gateway { cfg, dry_run } => {
            if let Err(e) = cfg.validate() {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            if dry_run {
                println!(
                    "srx-relay gateway dry-run OK: listen={} allow_lan={}",
                    cfg.listen_addr, cfg.allow_lan
                );
                return ExitCode::SUCCESS;
            }
            let listener = match TcpListener::bind(&cfg.listen_addr).await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("error: bind failed on {}: {e}", cfg.listen_addr);
                    return ExitCode::FAILURE;
                }
            };
            let shutdown = Arc::new(Notify::new());
            match serve_gateway(cfg, listener, shutdown).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        RelayCommand::Bridge {
            cfg,
            egress_label,
            dry_run,
        } => {
            if let Err(e) = cfg.validate() {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            if dry_run {
                // Exact prefix checked by `srxd` relay probe.
                println!("srx-relay bridge ready (egress={egress_label}, dry_run=true)");
                return ExitCode::SUCCESS;
            }
            if cfg.egress == EgressTier::AirgapLocal {
                eprintln!("error: bridge sockets stay closed in airgap mode");
                return ExitCode::FAILURE;
            }
            let listener = match TcpListener::bind(&cfg.listen_addr).await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("error: bind failed on {}: {e}", cfg.listen_addr);
                    return ExitCode::FAILURE;
                }
            };
            println!(
                "srx-relay bridge ready (egress={egress_label}, listen={})",
                cfg.listen_addr
            );
            let shutdown = Arc::new(Notify::new());
            match serve_bridge(cfg, listener, shutdown).await {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        RelayCommand::Serve {
            config_path,
            preview_zone,
            preview_routes,
            preview_state_dir,
            preview_backend_ip,
            preview_reload_ms,
            dry_run,
        } => {
            let config = match config_path {
                Some(path) => match RelayConfig::load_file(&path) {
                    Ok(c) => c,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                },
                None => RelayConfig::default(),
            };

            let server = match BlindTlsRelayServer::new(config.clone()) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let static_snis: BTreeSet<String> = preview_routes
                .iter()
                .map(|(sni, _)| sni.to_ascii_lowercase())
                .collect();
            if let Some(zone) = preview_zone.as_deref() {
                for (sni, target) in &preview_routes {
                    if let Err(e) = server
                        .register_wildcard_preview_route(sni, zone, *target)
                        .await
                    {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
                if let Some(ref dir) = preview_state_dir {
                    let now_ns = match SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .ok()
                        .and_then(|d| i64::try_from(d.as_nanos()).ok())
                        .filter(|&ns| ns > 0)
                    {
                        Some(ns) => ns,
                        None => {
                            eprintln!(
                                "error: system clock unavailable or invalid for preview leases"
                            );
                            return ExitCode::FAILURE;
                        }
                    };
                    if let Err(e) = server
                        .reconcile_wildcard_preview_routes_from_state_dir(
                            dir,
                            zone,
                            preview_backend_ip,
                            now_ns,
                            &static_snis,
                        )
                        .await
                    {
                        eprintln!("error: {e}");
                        return ExitCode::FAILURE;
                    }
                }
            }

            if dry_run {
                // Config routes are reported apart from preview routes.
                let static_count = config.routes.len();
                let route_count = server.route_count().await.saturating_sub(static_count);
                if preview_state_dir.is_some() {
                    println!(
                        "srx-relay serve dry-run OK: listen={} max_client_hello={} timeout_ms={} preview_routes={} static_routes={static_count} reload_ms={preview_reload_ms}",
                        config.listen_addr,
                        config.max_client_hello_bytes,
                        config.handshake_timeout_ms,
                        route_count
                    );
                } else {
                    println!(
                        "srx-relay serve dry-run OK: listen={} max_client_hello={} timeout_ms={} preview_routes={} static_routes={static_count}",
                        config.listen_addr,
                        config.max_client_hello_bytes,
                        config.handshake_timeout_ms,
                        route_count
                    );
                }
                return ExitCode::SUCCESS;
            }
            let listener = match TcpListener::bind(&config.listen_addr).await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("error: bind failed on {}: {e}", config.listen_addr);
                    return ExitCode::FAILURE;
                }
            };
            let reload_guard = match (preview_state_dir, preview_zone) {
                (Some(dir), Some(zone)) => {
                    let shutdown = Arc::new(Notify::new());
                    let handle = server.spawn_preview_state_reloader(
                        dir,
                        zone,
                        preview_backend_ip,
                        static_snis,
                        Duration::from_millis(preview_reload_ms),
                        Arc::clone(&shutdown),
                    );
                    Some((shutdown, handle))
                }
                _ => None,
            };
            let res = server.serve(listener).await;
            if let Some((shutdown, handle)) = reload_guard {
                shutdown.notify_one();
                handle.abort();
                let _ = handle.await;
            }
            match res {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn flag_values_matching_help_or_version_are_not_hijacked() {
        match parse_cli_args(&args(&["gateway", "--token", "--help", "--dry-run"])) {
            Ok(RelayCommand::Gateway { cfg, dry_run }) => {
                assert_eq!(cfg.bearer_token.as_deref(), Some("--help"));
                assert!(dry_run);
            }
            other => panic!("expected Gateway command, got {other:?}"),
        }

        match parse_cli_args(&args(&["gateway", "--token", "-V"])) {
            Ok(RelayCommand::Gateway { cfg, dry_run }) => {
                assert_eq!(cfg.bearer_token.as_deref(), Some("-V"));
                assert!(!dry_run);
            }
            other => panic!("expected Gateway command, got {other:?}"),
        }

        match parse_cli_args(&args(&["serve", "--config", "--version", "--dry-run"])) {
            Ok(RelayCommand::Serve {
                config_path,
                dry_run,
                ..
            }) => {
                assert_eq!(config_path, Some(PathBuf::from("--version")));
                assert!(dry_run);
            }
            other => panic!("expected Serve command, got {other:?}"),
        }
    }

    #[test]
    fn bridge_rejects_conflicting_or_duplicate_proxy_flags() {
        let both = parse_cli_args(&args(&[
            "bridge",
            "--http-proxy",
            "127.0.0.1:8080",
            "--socks5-proxy",
            "127.0.0.1:1080",
        ]));
        assert!(
            both.is_err(),
            "expected error when both proxy flags are set"
        );

        let dup_http = parse_cli_args(&args(&[
            "bridge",
            "--http-proxy",
            "127.0.0.1:8080",
            "--http-proxy",
            "127.0.0.1:8081",
        ]));
        assert!(
            dup_http.is_err(),
            "expected error on duplicate --http-proxy"
        );

        let dup_socks = parse_cli_args(&args(&[
            "bridge",
            "--socks5-proxy",
            "127.0.0.1:1080",
            "--socks5-proxy",
            "127.0.0.1:1081",
        ]));
        assert!(
            dup_socks.is_err(),
            "expected error on duplicate --socks5-proxy"
        );

        match parse_cli_args(&args(&[
            "bridge",
            "--socks5-proxy",
            "127.0.0.1:1080",
            "--dry-run",
        ])) {
            Ok(RelayCommand::Bridge { cfg, dry_run, .. }) => {
                assert!(dry_run);
                assert!(matches!(cfg.upstream_proxy, UpstreamProxy::Socks5(_)));
            }
            other => panic!("expected Bridge command, got {other:?}"),
        }
    }

    #[test]
    fn unknown_command_with_help_still_errors_and_valid_help_flags_succeed() {
        let bad = parse_cli_args(&args(&["bogus", "--help"]));
        assert!(bad.is_err());

        assert!(matches!(
            parse_cli_args(&args(&["--help"])),
            Ok(RelayCommand::Help)
        ));
        assert!(matches!(
            parse_cli_args(&args(&["-V"])),
            Ok(RelayCommand::Version)
        ));
        assert!(matches!(
            parse_cli_args(&args(&["bridge", "--help"])),
            Ok(RelayCommand::Help)
        ));
        assert!(matches!(
            parse_cli_args(&args(&["gateway", "-h"])),
            Ok(RelayCommand::Help)
        ));
        assert!(matches!(
            parse_cli_args(&args(&["serve", "--help"])),
            Ok(RelayCommand::Help)
        ));
        assert!(matches!(
            parse_cli_args(&args(&["h3-check", "--json"])),
            Ok(RelayCommand::H3Check { as_json: true })
        ));
        assert!(matches!(
            parse_cli_args(&args(&["h3-check", "--help"])),
            Ok(RelayCommand::Help)
        ));
        assert!(parse_cli_args(&args(&["h3-check", "--bogus"])).is_err());
    }

    #[tokio::test]
    async fn h3_check_passes_with_live_udp_loopback() {
        assert!(run_h3_check(true).await.is_ok());
    }
}
