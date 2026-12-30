//! Blind-TLS TCP/443 SNI parser and static-route ciphertext forwarder (`CLB-05`).

use crate::{MAX_ALLOWED_CLIENT_HELLO_BYTES, RelayConfig, RelayError};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Notify, RwLock, Semaphore};

/// Filename produced by `srx-remote` holding redacted `FF-003` forward leases.
pub const PREVIEW_LEASES_STATE_FILE: &str = "ff003-forwards.json";
/// Maximum byte length accepted when reading [`PREVIEW_LEASES_STATE_FILE`] (`256 KiB`).
pub const MAX_PREVIEW_LEASES_STATE_BYTES: usize = 256 * 1024;
/// Maximum number of leases accepted inside [`PREVIEW_LEASES_STATE_FILE`].
pub const MAX_LOADED_PREVIEW_ROUTES: usize = 64;
/// Minimum allowed hot-reload polling interval in milliseconds (`100 ms`).
pub const MIN_PREVIEW_RELOAD_INTERVAL_MS: u64 = 100;
/// Default hot-reload polling interval in milliseconds (`1 s`).
pub const DEFAULT_PREVIEW_RELOAD_INTERVAL_MS: u64 = 1_000;
/// Maximum allowed hot-reload polling interval in milliseconds (`60 s`).
pub const MAX_PREVIEW_RELOAD_INTERVAL_MS: u64 = 60_000;
const PREVIEW_LEASES_SCHEMA_VERSION: u32 = 1;
const MIN_PREVIEW_FORWARD_PORT: u16 = 1024;

/// Summary of one atomic `FF-003` preview-route reconciliation cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PreviewSyncStats {
    pub active_dynamic: usize,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoadedPreviewLease {
    forward_uuid_hex: String,
    host_id: String,
    local_port: u16,
    opaque_label: String,
    fqdn: String,
    https_origin: String,
    cookie_token_sha256_hex: String,
    created_ns: i64,
    expires_ns: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LoadedPreviewState {
    schema_version: u32,
    leases: BTreeMap<String, LoadedPreviewLease>,
}

fn validate_preview_state_dir(state_dir: &Path) -> Result<(), RelayError> {
    if state_dir.as_os_str().is_empty() {
        return Err(RelayError::ConfigInvalid {
            detail: "preview state_dir must not be empty".to_owned(),
        });
    }
    if state_dir
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "preview state_dir must not contain '..' parent traversal".to_owned(),
        });
    }
    if let Some(s) = state_dir.to_str()
        && s.chars().any(srx_proto::is_invisible_or_control)
    {
        return Err(RelayError::ConfigInvalid {
            detail: "preview state_dir contains forbidden control or invisible chars".to_owned(),
        });
    }
    Ok(())
}

/// Loads active, zone-matched opaque `FF-003` preview routes from `state_dir/ff003-forwards.json`.
pub fn load_preview_routes_from_state_dir(
    state_dir: &Path,
    base_domain: &str,
    backend_ip: IpAddr,
    now_ns: i64,
) -> Result<Vec<(String, SocketAddr)>, RelayError> {
    validate_preview_base_domain(base_domain)?;
    if now_ns <= 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "preview clock now_ns must be positive".to_owned(),
        });
    }
    if is_forbidden_route_ip(backend_ip) {
        return Err(RelayError::ConfigInvalid {
            detail: "preview backend IP address is forbidden".to_owned(),
        });
    }
    validate_preview_state_dir(state_dir)?;
    match fs::symlink_metadata(state_dir) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_dir() => {
            return Err(RelayError::ConfigInvalid {
                detail: "preview state_dir must be a regular non-symlink directory".to_owned(),
            });
        }
        #[cfg(unix)]
        Ok(meta) => {
            use std::os::unix::fs::MetadataExt;
            if meta.mode() & 0o022 != 0 {
                return Err(RelayError::ConfigInvalid {
                    detail: "preview state_dir must not be group- or world-writable".to_owned(),
                });
            }
        }
        #[cfg(not(unix))]
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(RelayError::ConfigInvalid {
                detail: format!("cannot stat preview state_dir: {e}"),
            });
        }
    }

    let state_path = state_dir.join(PREVIEW_LEASES_STATE_FILE);
    match fs::symlink_metadata(&state_path) {
        Ok(meta) if meta.file_type().is_symlink() || !meta.file_type().is_file() => {
            return Err(RelayError::ConfigInvalid {
                detail: "ff003-forwards.json must be a regular non-symlink file".to_owned(),
            });
        }
        #[cfg(unix)]
        Ok(meta) => {
            use std::os::unix::fs::MetadataExt;
            if meta.mode() & 0o022 != 0 || meta.nlink() > 1 {
                return Err(RelayError::ConfigInvalid {
                    detail: "ff003-forwards.json must not be group/world-writable or hardlinked"
                        .to_owned(),
                });
            }
        }
        #[cfg(not(unix))]
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(RelayError::ConfigInvalid {
                detail: format!("cannot stat ff003-forwards.json: {e}"),
            });
        }
    }

    let bytes = srx_sys::read_regular_file_capped(
        &state_path,
        MAX_PREVIEW_LEASES_STATE_BYTES as u64,
        "ff003 preview leases",
    )
    .map_err(|e| RelayError::ConfigInvalid {
        detail: format!("failed reading ff003-forwards.json: {e}"),
    })?;
    let parsed: LoadedPreviewState =
        serde_json::from_slice(&bytes).map_err(|e| RelayError::ConfigInvalid {
            detail: format!("invalid ff003-forwards.json: {e}"),
        })?;
    if parsed.schema_version != PREVIEW_LEASES_SCHEMA_VERSION {
        return Err(RelayError::ConfigInvalid {
            detail: format!(
                "unsupported ff003-forwards.json schema_version {}",
                parsed.schema_version
            ),
        });
    }
    if parsed.leases.len() > MAX_LOADED_PREVIEW_ROUTES {
        return Err(RelayError::ConfigInvalid {
            detail: format!("ff003-forwards.json exceeds {MAX_LOADED_PREVIEW_ROUTES} leases"),
        });
    }

    let zone_suffix = format!(".{}", base_domain.to_ascii_lowercase());
    let mut routes = Vec::new();
    let mut seen_fqdns = BTreeSet::new();
    for (key, rec) in parsed.leases {
        let uuid_ok = rec.forward_uuid_hex.len() == 32
            && rec
                .forward_uuid_hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let token_hash_ok = rec.cookie_token_sha256_hex.len() == 64
            && rec
                .cookie_token_sha256_hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        let host_id_ok = !rec.host_id.trim().is_empty()
            && rec.host_id.len() <= 128
            && !rec.host_id.chars().any(srx_proto::is_invisible_or_control);
        let fqdn_lower = rec.fqdn.to_ascii_lowercase();
        let label_ok = !rec.opaque_label.is_empty()
            && fqdn_lower.starts_with(&format!("{}.", rec.opaque_label.to_ascii_lowercase()));
        if key != rec.fqdn
            || rec.local_port < MIN_PREVIEW_FORWARD_PORT
            || rec.created_ns <= 0
            || rec.expires_ns <= rec.created_ns
            || rec.https_origin != format!("https://{}", rec.fqdn)
            || !uuid_ok
            || !token_hash_ok
            || !host_id_ok
            || !label_ok
        {
            return Err(RelayError::ConfigInvalid {
                detail: "invalid lease record inside ff003-forwards.json".to_owned(),
            });
        }
        validate_sni_hostname(&rec.fqdn)?;
        if !seen_fqdns.insert(fqdn_lower.clone()) {
            return Err(RelayError::ConfigInvalid {
                detail: "duplicate case-folded FQDN inside ff003-forwards.json".to_owned(),
            });
        }
        if rec.expires_ns <= now_ns {
            continue;
        }
        if fqdn_lower.ends_with(&zone_suffix) {
            is_valid_opaque_preview_sni(&fqdn_lower, base_domain)?;
            routes.push((fqdn_lower, SocketAddr::new(backend_ip, rec.local_port)));
        }
    }
    Ok(routes)
}

/// Checks that an SNI hostname is valid DNS ASCII and leaks zero secret prefixes.
pub fn validate_sni_hostname(host: &str) -> Result<(), RelayError> {
    if host.is_empty() || host.len() > 253 {
        return Err(RelayError::ConfigInvalid {
            detail: "SNI hostname length out of range".to_owned(),
        });
    }
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return Err(RelayError::ConfigInvalid {
            detail: "SNI hostname must not be a literal IPv4 address".to_owned(),
        });
    }
    for prefix in ["AKIA", "ASIA"] {
        if host.contains(prefix) {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI hostname contains forbidden secret pattern".to_owned(),
            });
        }
    }
    let lower = host.to_ascii_lowercase();
    for prefix in [
        "sk-",
        "sk_live_",
        "rk_live_",
        "ghp_",
        "github_pat_",
        "gho_",
        "ghs_",
        "ghu_",
        "ghr_",
        "aizasy",
        "whsec_",
        "xoxb-",
        "xoxp-",
        "xoxa-",
        "xoxr-",
        "xoxs-",
        "glpat-",
        "srx-pqc-",
        "srx-rk1-",
        "eyj",
        "bearer",
    ] {
        if lower.contains(prefix) {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI hostname contains forbidden secret pattern".to_owned(),
            });
        }
    }
    let mut last_label = "";
    for label in lower.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label length out of range".to_owned(),
            });
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label cannot start or end with hyphen".to_owned(),
            });
        }
        if !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI label contains invalid character".to_owned(),
            });
        }
        last_label = label;
    }
    if last_label.bytes().all(|b| b.is_ascii_digit())
        || last_label
            .strip_prefix("0x")
            .is_some_and(|hex| !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "SNI hostname must not use a numeric top-level label or IP literal".to_owned(),
        });
    }
    Ok(())
}

/// Validates a wildcard `FF-003` preview base domain (valid DNS ASCII, at least two labels).
pub fn validate_preview_base_domain(base_domain: &str) -> Result<(), RelayError> {
    validate_sni_hostname(base_domain)?;
    if !base_domain.contains('.') {
        return Err(RelayError::ConfigInvalid {
            detail: "preview base domain must contain at least two DNS labels".to_owned(),
        });
    }
    Ok(())
}

/// Validates an opaque single-label `FF-003` preview SNI (`f-<24hex>.<base_domain>`).
pub fn is_valid_opaque_preview_sni(sni: &str, base_domain: &str) -> Result<(), RelayError> {
    validate_sni_hostname(sni)?;
    validate_preview_base_domain(base_domain)?;
    let sni_lower = sni.to_ascii_lowercase();
    let base_lower = base_domain.to_ascii_lowercase();
    let suffix = format!(".{base_lower}");
    let Some(prefix) = sni_lower.strip_suffix(&suffix) else {
        return Err(RelayError::ConfigInvalid {
            detail: "preview SNI does not match configured wildcard base domain".to_owned(),
        });
    };
    if prefix.contains('.') {
        return Err(RelayError::ConfigInvalid {
            detail: "preview SNI must use exactly one opaque label under base domain".to_owned(),
        });
    }
    let Some(hex_part) = prefix.strip_prefix("f-") else {
        return Err(RelayError::ConfigInvalid {
            detail: "preview SNI label must start with 'f-'".to_owned(),
        });
    };
    if hex_part.len() != 24
        || !hex_part
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "preview SNI label must be 'f-' followed by 24 lowercase hex digits".to_owned(),
        });
    }
    if hex_part.bytes().all(|b| b == b'0') {
        return Err(RelayError::ConfigInvalid {
            detail: "preview SNI opaque label must not be all zeros".to_owned(),
        });
    }
    Ok(())
}

enum ClientHelloState {
    Complete(String),
    NeedMoreBytes,
}

/// Parses the SNI `server_name` extension from TLS `0x16` `ClientHello` records without decryption.
pub fn parse_client_hello_sni(buf: &[u8]) -> Result<String, RelayError> {
    match try_parse_client_hello_sni(buf, MAX_ALLOWED_CLIENT_HELLO_BYTES)? {
        ClientHelloState::Complete(sni) => Ok(sni),
        ClientHelloState::NeedMoreBytes => Err(RelayError::ConfigInvalid {
            detail: "truncated TLS ClientHello record".to_owned(),
        }),
    }
}

fn try_parse_client_hello_sni(
    buf: &[u8],
    max_bytes: usize,
) -> Result<ClientHelloState, RelayError> {
    if buf.len() > max_bytes {
        return Err(RelayError::ConfigInvalid {
            detail: "ClientHello exceeds 4096-byte cap".to_owned(),
        });
    }
    let mut offset = 0usize;
    let mut reassembled = Vec::new();
    while offset < buf.len() {
        if buf.len() - offset < 5 {
            return Ok(ClientHelloState::NeedMoreBytes);
        }
        if buf[offset] != 0x16
            || buf[offset + 1] != 0x03
            || !(0x01..=0x03).contains(&buf[offset + 2])
        {
            return Err(RelayError::ConfigInvalid {
                detail: "expected TLS handshake record".to_owned(),
            });
        }
        let record_len = u16::from_be_bytes([buf[offset + 3], buf[offset + 4]]) as usize;
        if record_len == 0 {
            return Err(RelayError::ConfigInvalid {
                detail: "empty TLS handshake record".to_owned(),
            });
        }
        let record_end = offset.saturating_add(5).saturating_add(record_len);
        if record_end > max_bytes {
            return Err(RelayError::ConfigInvalid {
                detail: "TLS record length exceeds 4096-byte cap".to_owned(),
            });
        }
        if buf.len() < record_end {
            return Ok(ClientHelloState::NeedMoreBytes);
        }
        reassembled.extend_from_slice(&buf[offset + 5..record_end]);
        offset = record_end;

        if reassembled.len() >= 4 {
            if reassembled[0] != 0x01 {
                return Err(RelayError::ConfigInvalid {
                    detail: "expected TLS ClientHello handshake".to_owned(),
                });
            }
            let hs_len = ((reassembled[1] as usize) << 16)
                | ((reassembled[2] as usize) << 8)
                | (reassembled[3] as usize);
            let total_hs = 4usize.saturating_add(hs_len);
            if total_hs > max_bytes {
                return Err(RelayError::ConfigInvalid {
                    detail: "ClientHello body exceeds cap".to_owned(),
                });
            }
            if reassembled.len() >= total_hs {
                let sni = parse_client_hello_body_sni(&reassembled[4..total_hs])?;
                return Ok(ClientHelloState::Complete(sni));
            }
        }
    }
    Ok(ClientHelloState::NeedMoreBytes)
}

fn parse_client_hello_body_sni(body: &[u8]) -> Result<String, RelayError> {
    let mut pos = 0usize;
    // client_version (2) + random (32)
    let ver_major = read_u8(body, &mut pos)?;
    let ver_minor = read_u8(body, &mut pos)?;
    if ver_major != 0x03 || !(0x01..=0x03).contains(&ver_minor) {
        return Err(RelayError::ConfigInvalid {
            detail: "unsupported TLS ClientHello legacy_version".to_owned(),
        });
    }
    pos = advance(body, pos, 32)?;
    // session_id
    let sid_len = read_u8(body, &mut pos)? as usize;
    if sid_len > 32 {
        return Err(RelayError::ConfigInvalid {
            detail: "ClientHello session_id exceeds 32 bytes".to_owned(),
        });
    }
    pos = advance(body, pos, sid_len)?;
    // cipher_suites
    let cs_len = read_u16(body, &mut pos)? as usize;
    if cs_len == 0 || !cs_len.is_multiple_of(2) {
        return Err(RelayError::ConfigInvalid {
            detail: "ClientHello cipher_suites length invalid".to_owned(),
        });
    }
    pos = advance(body, pos, cs_len)?;
    // compression_methods
    let comp_len = read_u8(body, &mut pos)? as usize;
    if comp_len == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "ClientHello compression_methods is empty".to_owned(),
        });
    }
    pos = advance(body, pos, comp_len)?;
    // extensions
    let ext_total = read_u16(body, &mut pos)? as usize;
    let ext_end = pos
        .checked_add(ext_total)
        .filter(|end| *end == body.len())
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "ClientHello extensions length mismatch".to_owned(),
        })?;

    let mut seen_sni_ext = false;
    let mut found_sni: Option<String> = None;
    while pos < ext_end {
        let ext_type = read_u16(body, &mut pos)?;
        let ext_len = read_u16(body, &mut pos)? as usize;
        let data_end = pos
            .checked_add(ext_len)
            .filter(|end| *end <= ext_end)
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: "TLS extension out of bounds".to_owned(),
            })?;
        if ext_type == 0x0000 {
            if seen_sni_ext {
                return Err(RelayError::ConfigInvalid {
                    detail: "duplicate TLS SNI extension".to_owned(),
                });
            }
            seen_sni_ext = true;
            let mut ep = pos;
            let list_len = read_u16(body, &mut ep)? as usize;
            if list_len == 0 {
                return Err(RelayError::ConfigInvalid {
                    detail: "SNI server_name_list is empty".to_owned(),
                });
            }
            let list_end = ep
                .checked_add(list_len)
                .filter(|end| *end == data_end)
                .ok_or_else(|| RelayError::ConfigInvalid {
                    detail: "SNI list length mismatch".to_owned(),
                })?;
            while ep < list_end {
                let name_type = read_u8(body, &mut ep)?;
                let name_len = read_u16(body, &mut ep)? as usize;
                let name_end = ep
                    .checked_add(name_len)
                    .filter(|end| *end <= list_end)
                    .ok_or_else(|| RelayError::ConfigInvalid {
                        detail: "SNI name out of bounds".to_owned(),
                    })?;
                if name_type != 0x00 {
                    return Err(RelayError::ConfigInvalid {
                        detail: "unsupported SNI name_type".to_owned(),
                    });
                }
                {
                    if found_sni.is_some() {
                        return Err(RelayError::ConfigInvalid {
                            detail: "duplicate SNI host_name entry".to_owned(),
                        });
                    }
                    if name_len == 0 {
                        return Err(RelayError::ConfigInvalid {
                            detail: "SNI name is empty".to_owned(),
                        });
                    }
                    let sni = std::str::from_utf8(&body[ep..name_end]).map_err(|_| {
                        RelayError::ConfigInvalid {
                            detail: "SNI name is not valid UTF-8".to_owned(),
                        }
                    })?;
                    validate_sni_hostname(sni)?;
                    found_sni = Some(sni.to_ascii_lowercase());
                }
                ep = name_end;
            }
        }
        pos = data_end;
    }

    found_sni.ok_or_else(|| RelayError::ConfigInvalid {
        detail: "ClientHello missing SNI extension".to_owned(),
    })
}

/// Builds a minimal synthetic TLS `ClientHello` with `sni` for tests and probes.
pub fn build_test_client_hello(sni: &str) -> Vec<u8> {
    let sni_bytes = sni.as_bytes();
    let mut ext = Vec::with_capacity(9 + sni_bytes.len());
    ext.extend_from_slice(&0x0000u16.to_be_bytes());
    let ext_len = (5 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&ext_len.to_be_bytes());
    let list_len = (3 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&list_len.to_be_bytes());
    ext.push(0x00);
    ext.extend_from_slice(&(sni_bytes.len() as u16).to_be_bytes());
    ext.extend_from_slice(sni_bytes);

    let mut body = Vec::with_capacity(64 + ext.len());
    body.extend_from_slice(&[0x03, 0x03]); // TLS 1.2 legacy version
    body.extend_from_slice(&[0xAA; 32]); // random
    body.push(0x00); // session_id length
    body.extend_from_slice(&2u16.to_be_bytes()); // cipher_suites len
    body.extend_from_slice(&[0x13, 0x01]); // TLS_AES_128_GCM_SHA256
    body.push(0x01); // compression len
    body.push(0x00); // null compression
    body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
    body.extend_from_slice(&ext);

    let hs_len = body.len();
    let mut hs = Vec::with_capacity(4 + hs_len);
    hs.push(0x01);
    hs.push(((hs_len >> 16) & 0xff) as u8);
    hs.push(((hs_len >> 8) & 0xff) as u8);
    hs.push((hs_len & 0xff) as u8);
    hs.extend_from_slice(&body);

    let mut record = Vec::with_capacity(5 + hs.len());
    record.push(0x16);
    record.extend_from_slice(&[0x03, 0x01]);
    record.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    record.extend_from_slice(&hs);
    record
}

/// Builds a synthetic TLS 1.3 `ClientHello` with an `X25519MLKEM768` (`0x11EC`) `key_share` split across `0x16` records.
pub fn build_test_pqc_client_hello(
    sni: &str,
    key_share_bytes: usize,
    max_record_payload: usize,
) -> Vec<u8> {
    let sni_bytes = sni.as_bytes();
    let mut ext = Vec::with_capacity(20 + key_share_bytes + sni_bytes.len());

    // Extension 0x0033 (key_share) with named group 0x11EC (X25519MLKEM768).
    let entry_len = 4usize.saturating_add(key_share_bytes);
    let ks_ext_len = 2usize.saturating_add(entry_len);
    ext.extend_from_slice(&0x0033u16.to_be_bytes());
    ext.extend_from_slice(&(ks_ext_len as u16).to_be_bytes());
    ext.extend_from_slice(&(entry_len as u16).to_be_bytes());
    ext.extend_from_slice(&0x11ECu16.to_be_bytes());
    ext.extend_from_slice(&(key_share_bytes as u16).to_be_bytes());
    ext.resize(ext.len().saturating_add(key_share_bytes), 0x5Au8);

    // Extension 0x0000 (server_name).
    ext.extend_from_slice(&0x0000u16.to_be_bytes());
    let ext_len = (5 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&ext_len.to_be_bytes());
    let list_len = (3 + sni_bytes.len()) as u16;
    ext.extend_from_slice(&list_len.to_be_bytes());
    ext.push(0x00);
    ext.extend_from_slice(&(sni_bytes.len() as u16).to_be_bytes());
    ext.extend_from_slice(sni_bytes);

    let mut body = Vec::with_capacity(64 + ext.len());
    body.extend_from_slice(&[0x03, 0x03]); // TLS 1.2 legacy version
    body.extend_from_slice(&[0xAA; 32]); // random
    body.push(0x00); // session_id length
    body.extend_from_slice(&2u16.to_be_bytes()); // cipher_suites len
    body.extend_from_slice(&[0x13, 0x02]); // TLS_AES_256_GCM_SHA384
    body.push(0x01); // compression len
    body.push(0x00); // null compression
    body.extend_from_slice(&(ext.len() as u16).to_be_bytes());
    body.extend_from_slice(&ext);

    let hs_len = body.len();
    let mut hs = Vec::with_capacity(4 + hs_len);
    hs.push(0x01);
    hs.push(((hs_len >> 16) & 0xff) as u8);
    hs.push(((hs_len >> 8) & 0xff) as u8);
    hs.push((hs_len & 0xff) as u8);
    hs.extend_from_slice(&body);

    let chunk_size = max_record_payload.max(1);
    let mut records = Vec::new();
    for chunk in hs.chunks(chunk_size) {
        records.push(0x16);
        records.extend_from_slice(&[0x03, 0x01]);
        records.extend_from_slice(&(chunk.len() as u16).to_be_bytes());
        records.extend_from_slice(chunk);
    }
    records
}

/// Maximum static SNI routes retained inside [`BlindTlsRelayServer`].
pub const MAX_SNI_ROUTES: usize = 4_096;

/// Blind-TLS SNI forwarder with a static route map (no DNS dials or TLS termination).
#[derive(Clone)]
pub struct BlindTlsRelayServer {
    config: RelayConfig,
    routes: Arc<RwLock<BTreeMap<String, SocketAddr>>>,
    stream_permits: Arc<Semaphore>,
}

impl BlindTlsRelayServer {
    /// Creates a blind-TLS relay server with a validated config and its static routes.
    pub fn new(config: RelayConfig) -> Result<Self, RelayError> {
        config.validate()?;
        let max_streams = config.max_streams_per_tenant as usize;
        let routes = Arc::new(RwLock::new(config.routes.clone()));
        Ok(Self {
            config,
            routes,
            stream_permits: Arc::new(Semaphore::new(max_streams)),
        })
    }

    /// Registers one static SNI-to-socket route (zero DNS resolution on accept).
    pub async fn register_route(&self, sni: &str, target: SocketAddr) -> Result<(), RelayError> {
        validate_sni_hostname(sni)?;
        if target.port() == 0 || is_forbidden_route_ip(target.ip()) {
            return Err(RelayError::ConfigInvalid {
                detail: "SNI route target address or port is forbidden".to_owned(),
            });
        }
        let key = sni.to_ascii_lowercase();
        let mut guard = self.routes.write().await;
        if !guard.contains_key(&key) && guard.len() >= MAX_SNI_ROUTES {
            return Err(RelayError::BackpressureExceeded);
        }
        guard.insert(key, target);
        Ok(())
    }

    /// Registers a validated opaque `FF-003` wildcard preview SNI route.
    pub async fn register_wildcard_preview_route(
        &self,
        sni: &str,
        base_domain: &str,
        target: SocketAddr,
    ) -> Result<(), RelayError> {
        is_valid_opaque_preview_sni(sni, base_domain)?;
        self.register_route(sni, target).await
    }

    /// Loads active `FF-003` leases matching `base_domain` from `state_dir/ff003-forwards.json`
    /// and registers them against `backend_ip:<local_port>`.
    pub async fn load_wildcard_preview_routes_from_state_dir(
        &self,
        state_dir: &Path,
        base_domain: &str,
        backend_ip: IpAddr,
        now_ns: i64,
    ) -> Result<usize, RelayError> {
        let routes =
            load_preview_routes_from_state_dir(state_dir, base_domain, backend_ip, now_ns)?;
        for (sni, target) in &routes {
            self.register_wildcard_preview_route(sni, base_domain, *target)
                .await?;
        }
        Ok(routes.len())
    }

    /// Atomically reconciles dynamic `FF-003` routes from `state_dir/ff003-forwards.json`,
    /// preserving config routes and all `static_snis` entries and evicting revoked or expired
    /// leases.
    pub async fn reconcile_wildcard_preview_routes_from_state_dir(
        &self,
        state_dir: &Path,
        base_domain: &str,
        backend_ip: IpAddr,
        now_ns: i64,
        static_snis: &BTreeSet<String>,
    ) -> Result<PreviewSyncStats, RelayError> {
        let loaded =
            load_preview_routes_from_state_dir(state_dir, base_domain, backend_ip, now_ns)?;
        let static_lower: BTreeSet<String> = static_snis
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .chain(self.config.routes.keys().cloned())
            .collect();
        let mut desired = BTreeMap::new();
        for (sni, target) in loaded {
            is_valid_opaque_preview_sni(&sni, base_domain)?;
            if target.port() == 0 || is_forbidden_route_ip(target.ip()) {
                return Err(RelayError::ConfigInvalid {
                    detail: "SNI route target address or port is forbidden".to_owned(),
                });
            }
            let key = sni.to_ascii_lowercase();
            if static_lower.contains(&key) {
                continue;
            }
            desired.insert(key, target);
        }

        let mut guard = self.routes.write().await;
        let retained_count = guard
            .keys()
            .filter(|k| static_lower.contains(*k) || desired.contains_key(*k))
            .count();
        let new_count = desired.keys().filter(|k| !guard.contains_key(*k)).count();
        if retained_count.saturating_add(new_count) > MAX_SNI_ROUTES {
            return Err(RelayError::BackpressureExceeded);
        }

        let before = guard.len();
        guard.retain(|k, _| static_lower.contains(k) || desired.contains_key(k));
        let removed = before.saturating_sub(guard.len());

        let mut added = 0usize;
        let mut updated = 0usize;
        for (key, target) in &desired {
            match guard.insert(key.clone(), *target) {
                None => added = added.saturating_add(1),
                Some(prev) if prev != *target => updated = updated.saturating_add(1),
                Some(_) => {}
            }
        }
        Ok(PreviewSyncStats {
            active_dynamic: desired.len(),
            added,
            updated,
            removed,
        })
    }

    /// Spawns a bounded background task that atomically reconciles `ff003-forwards.json`
    /// until `shutdown` is notified.
    #[must_use]
    pub fn spawn_preview_state_reloader(
        &self,
        state_dir: PathBuf,
        base_domain: String,
        backend_ip: IpAddr,
        static_snis: BTreeSet<String>,
        interval: Duration,
        shutdown: Arc<Notify>,
    ) -> tokio::task::JoinHandle<()> {
        let clamped = interval.clamp(
            Duration::from_millis(MIN_PREVIEW_RELOAD_INTERVAL_MS),
            Duration::from_millis(MAX_PREVIEW_RELOAD_INTERVAL_MS),
        );
        let server = self.clone();
        tokio::spawn(async move {
            let mut ticker = tokio::time::interval(clamped);
            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            // Consume the immediate first tick so reloads happen on interval boundaries.
            let _ = ticker.tick().await;
            loop {
                tokio::select! {
                    () = shutdown.notified() => break,
                    _ = ticker.tick() => {
                        let now_ns = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .ok()
                            .and_then(|d| i64::try_from(d.as_nanos()).ok())
                            .unwrap_or(0);
                        if let Err(err) = server
                            .reconcile_wildcard_preview_routes_from_state_dir(
                                &state_dir,
                                &base_domain,
                                backend_ip,
                                now_ns,
                                &static_snis,
                            )
                            .await
                        {
                            let clean: String = err
                                .to_string()
                                .chars()
                                .filter(|c| !srx_proto::is_invisible_or_control(*c))
                                .take(200)
                                .collect();
                            eprintln!("warn: preview state reload skipped: {clean}");
                        }
                    }
                }
            }
        })
    }

    /// Removes a previously registered SNI route.
    pub async fn remove_route(&self, sni: &str) -> bool {
        let key = sni.to_ascii_lowercase();
        let mut guard = self.routes.write().await;
        guard.remove(&key).is_some()
    }

    /// Returns the number of registered SNI routes.
    pub async fn route_count(&self) -> usize {
        let guard = self.routes.read().await;
        guard.len()
    }

    /// Accepts and forwards one inbound blind-TLS connection.
    pub async fn handle_stream(&self, mut inbound: TcpStream) -> Result<(), RelayError> {
        let _permit = self
            .stream_permits
            .clone()
            .try_acquire_owned()
            .map_err(|_| RelayError::BackpressureExceeded)?;
        self.handle_stream_inner(&mut inbound).await
    }

    async fn handle_stream_inner(&self, inbound: &mut TcpStream) -> Result<(), RelayError> {
        let timeout = Duration::from_millis(self.config.handshake_timeout_ms);
        let mut buf = vec![0u8; self.config.max_client_hello_bytes];
        let mut filled = 0usize;

        let target_sni = tokio::time::timeout(timeout, async {
            loop {
                if filled >= self.config.max_client_hello_bytes {
                    return Err(RelayError::ConfigInvalid {
                        detail: "ClientHello exceeds configured cap".to_owned(),
                    });
                }
                let n = inbound
                    .read(&mut buf[filled..])
                    .await
                    .map_err(|e| RelayError::Io(e.to_string()))?;
                if n == 0 {
                    return Err(RelayError::ConfigInvalid {
                        detail: if filled < 5 {
                            "EOF before TLS record header".to_owned()
                        } else {
                            "EOF inside TLS ClientHello".to_owned()
                        },
                    });
                }
                filled += n;
                if let ClientHelloState::Complete(sni) =
                    try_parse_client_hello_sni(&buf[..filled], self.config.max_client_hello_bytes)?
                {
                    return Ok(sni);
                }
            }
        })
        .await
        .map_err(|_| RelayError::ConfigInvalid {
            detail: "ClientHello handshake timed out".to_owned(),
        })??;

        let target_addr = {
            let guard = self.routes.read().await;
            guard
                .get(&target_sni)
                .copied()
                .ok_or_else(|| RelayError::ConfigInvalid {
                    detail: format!("unknown SNI route {target_sni}"),
                })?
        };

        // Dial strictly by pre-registered SocketAddr (zero DNS dial).
        let mut outbound = tokio::time::timeout(timeout, TcpStream::connect(target_addr))
            .await
            .map_err(|_| RelayError::Io("backend connect timed out".to_owned()))?
            .map_err(|e| RelayError::Io(e.to_string()))?;
        tokio::time::timeout(timeout, outbound.write_all(&buf[..filled]))
            .await
            .map_err(|_| RelayError::Io("backend write timed out".to_owned()))?
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let _ = tokio::io::copy_bidirectional(inbound, &mut outbound)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        Ok(())
    }

    /// Runs the accept loop on `listener` until the caller cancels it.
    pub async fn serve(&self, listener: TcpListener) -> Result<(), RelayError> {
        loop {
            let (mut stream, _) = listener
                .accept()
                .await
                .map_err(|e| RelayError::Io(e.to_string()))?;
            let Ok(permit) = self.stream_permits.clone().try_acquire_owned() else {
                drop(stream);
                continue;
            };
            let server = self.clone();
            tokio::spawn(async move {
                let _permit = permit;
                let _ = server.handle_stream_inner(&mut stream).await;
            });
        }
    }
}

fn advance(buf: &[u8], pos: usize, delta: usize) -> Result<usize, RelayError> {
    pos.checked_add(delta)
        .filter(|end| *end <= buf.len())
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "ClientHello field out of bounds".to_owned(),
        })
}

fn read_u8(buf: &[u8], pos: &mut usize) -> Result<u8, RelayError> {
    let val = *buf.get(*pos).ok_or_else(|| RelayError::ConfigInvalid {
        detail: "ClientHello truncated at u8".to_owned(),
    })?;
    *pos += 1;
    Ok(val)
}

fn read_u16(buf: &[u8], pos: &mut usize) -> Result<u16, RelayError> {
    let end = advance(buf, *pos, 2)?;
    let val = u16::from_be_bytes([buf[*pos], buf[*pos + 1]]);
    *pos = end;
    Ok(val)
}

/// Returns `true` when `ip` is unspecified, multicast, broadcast, or link-local.
pub fn is_forbidden_route_ip(ip: std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            v4.is_unspecified() || v4.is_multicast() || v4.is_broadcast() || v4.is_link_local()
        }
        std::net::IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return v4.is_unspecified()
                    || v4.is_multicast()
                    || v4.is_broadcast()
                    || v4.is_link_local();
            }
            let seg0 = v6.segments()[0];
            v6.is_unspecified() || v6.is_multicast() || (seg0 & 0xffc0) == 0xfe80
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_numeric_ip_shorthand_ssl3_and_unknown_sni_name_type() {
        for bad in ["2130706433", "0x7f000001", "127.1", "foo.123"] {
            assert!(
                validate_sni_hostname(bad).is_err(),
                "expected err for {bad}"
            );
        }
        let mut ssl3_rec = build_test_client_hello("relay.example");
        ssl3_rec[2] = 0x00;
        assert!(parse_client_hello_sni(&ssl3_rec).is_err());

        let mut ssl3_hello = build_test_client_hello("relay.example");
        ssl3_hello[10] = 0x00;
        assert!(parse_client_hello_sni(&ssl3_hello).is_err());

        let mut bad_type = build_test_client_hello("relay.example");
        if let Some(idx) = bad_type.windows(3).position(|w| w == [0x00, 0x00, 0x0d]) {
            bad_type[idx] = 0x01;
        }
        assert!(parse_client_hello_sni(&bad_type).is_err());
    }

    #[test]
    fn route_ip_guard_blocks_unspecified_multicast_and_metadata_link_local() {
        use std::net::IpAddr;
        for bad in [
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "169.254.169.254",
            "::",
        ] {
            if let Ok(ip) = bad.parse::<IpAddr>() {
                assert!(is_forbidden_route_ip(ip), "expected forbidden for {bad}");
            }
        }
        for ok in ["127.0.0.1", "::1", "10.0.0.5"] {
            if let Ok(ip) = ok.parse::<IpAddr>() {
                assert!(!is_forbidden_route_ip(ip), "expected allowed for {ok}");
            }
        }
    }

    fn write_preview_state_dir(tag: &str, json_body: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "srx-relay-preview-sec-{tag}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
                .unwrap_or_else(|e| panic!("chmod dir: {e}"));
        }
        let state_path = dir.join(PREVIEW_LEASES_STATE_FILE);
        fs::write(&state_path, json_body).unwrap_or_else(|e| panic!("write state: {e}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&state_path, fs::Permissions::from_mode(0o600))
                .unwrap_or_else(|e| panic!("chmod file: {e}"));
        }
        dir
    }

    fn sample_lease_json(
        key: &str,
        fqdn: &str,
        label: &str,
        uuid_hex: &str,
        sha_hex: &str,
    ) -> String {
        format!(
            r#"{{"schema_version":1,"leases":{{"{key}":{{"forward_uuid_hex":"{uuid_hex}","host_id":"host-1","local_port":8443,"opaque_label":"{label}","fqdn":"{fqdn}","https_origin":"https://{fqdn}","cookie_token_sha256_hex":"{sha_hex}","created_ns":1000,"expires_ns":5000}}}}}}"#
        )
    }

    #[test]
    fn preview_loader_rejects_bad_clock_metadata_duplicates_and_unsafe_perms() {
        let localhost = IpAddr::V4(std::net::Ipv4Addr::LOCALHOST);
        let zone = "preview.sharbh.dev";
        let label = "f-0123456789abcdef01234567";
        let fqdn = format!("{label}.{zone}");
        let uuid_hex = "a".repeat(32);
        let sha_hex = "b".repeat(64);

        let dir = write_preview_state_dir(
            "valid",
            &sample_lease_json(&fqdn, &fqdn, label, &uuid_hex, &sha_hex),
        );
        // now_ns <= 0 fails closed.
        assert!(load_preview_routes_from_state_dir(&dir, zone, localhost, 0).is_err());
        assert!(load_preview_routes_from_state_dir(&dir, zone, localhost, -1).is_err());
        // Valid positive clock succeeds.
        let ok = load_preview_routes_from_state_dir(&dir, zone, localhost, 2000)
            .unwrap_or_else(|e| panic!("expected valid load: {e}"));
        assert_eq!(ok.len(), 1);
        let _ = fs::remove_dir_all(&dir);

        // Bad forward_uuid_hex, cookie_token_sha256_hex, and opaque_label mismatch rejected.
        for (tag, bad_label, bad_uuid, bad_sha) in [
            ("bad-uuid", label, "ZZZZ", sha_hex.as_str()),
            ("bad-sha", label, uuid_hex.as_str(), "1234"),
            (
                "bad-label",
                "f-deadbeef00000000deadbeef",
                uuid_hex.as_str(),
                sha_hex.as_str(),
            ),
        ] {
            let d = write_preview_state_dir(
                tag,
                &sample_lease_json(&fqdn, &fqdn, bad_label, bad_uuid, bad_sha),
            );
            assert!(
                load_preview_routes_from_state_dir(&d, zone, localhost, 2000).is_err(),
                "expected rejection for {tag}"
            );
            let _ = fs::remove_dir_all(&d);
        }

        // Duplicate case-folded FQDNs rejected.
        let fqdn_upper = format!("F-0123456789ABCDEF01234567.{zone}");
        let dup_json = format!(
            r#"{{"schema_version":1,"leases":{{"{fqdn}":{{"forward_uuid_hex":"{uuid_hex}","host_id":"host-1","local_port":8443,"opaque_label":"{label}","fqdn":"{fqdn}","https_origin":"https://{fqdn}","cookie_token_sha256_hex":"{sha_hex}","created_ns":1000,"expires_ns":5000}},"{fqdn_upper}":{{"forward_uuid_hex":"{uuid_hex}","host_id":"host-1","local_port":8444,"opaque_label":"F-0123456789ABCDEF01234567","fqdn":"{fqdn_upper}","https_origin":"https://{fqdn_upper}","cookie_token_sha256_hex":"{sha_hex}","created_ns":1000,"expires_ns":5000}}}}}}"#
        );
        let d_dup = write_preview_state_dir("dup", &dup_json);
        assert!(load_preview_routes_from_state_dir(&d_dup, zone, localhost, 2000).is_err());
        let _ = fs::remove_dir_all(&d_dup);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let d_mode = write_preview_state_dir(
                "mode",
                &sample_lease_json(&fqdn, &fqdn, label, &uuid_hex, &sha_hex),
            );
            let p_mode = d_mode.join(PREVIEW_LEASES_STATE_FILE);
            fs::set_permissions(&p_mode, fs::Permissions::from_mode(0o666))
                .unwrap_or_else(|e| panic!("chmod 0666: {e}"));
            assert!(load_preview_routes_from_state_dir(&d_mode, zone, localhost, 2000).is_err());
            fs::set_permissions(&p_mode, fs::Permissions::from_mode(0o600))
                .unwrap_or_else(|e| panic!("chmod 0600: {e}"));
            let link_path = d_mode.join("hardlink.json");
            fs::hard_link(&p_mode, &link_path).unwrap_or_else(|e| panic!("hard_link: {e}"));
            assert!(load_preview_routes_from_state_dir(&d_mode, zone, localhost, 2000).is_err());
            let _ = fs::remove_dir_all(&d_mode);
        }
    }
}
