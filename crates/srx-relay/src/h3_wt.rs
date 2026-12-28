//! Pure-Rust HTTP/3 (RFC 9114) frame codec, QUIC varint codec (RFC 9000),
//! and WebTransport (`draft-ietf-webtrans-http3`) handshake, capsule, and datagram framing.
//!
//! Zero external QUIC crates and zero `unsafe` code. Default policy fails closed under `AirgapLocal`.

use crate::RelayError;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::net::SocketAddr;
use tokio::net::UdpSocket;

/// ALPN identifier negotiated for HTTP/3 and WebTransport over HTTP/3.
pub const H3_ALPN: &str = "h3";
/// Maximum RFC 9000 62-bit variable-length integer value.
pub const MAX_QUIC_VARINT: u64 = (1u64 << 62) - 1;
/// Maximum WebTransport quarter-stream ID (`quarter_stream_id * 4` fits in 62 bits, RFC 9297 §3.2).
pub const MAX_WT_QUARTER_STREAM_ID: u64 = MAX_QUIC_VARINT / 4;
/// Hard ceiling for one decoded or encoded HTTP/3 frame payload (`1 MiB`).
pub const MAX_H3_FRAME_BYTES: usize = 1024 * 1024;
/// Maximum number of entries in one HTTP/3 `SETTINGS` frame.
pub const MAX_H3_SETTINGS_ENTRIES: usize = 64;
/// Conservative QUIC datagram MTU ceiling (`1,200` bytes).
pub const MAX_WT_DATAGRAM_BYTES: usize = 1_200;
/// Maximum UTF-8 byte length for a `CLOSE_WEBTRANSPORT_SESSION` reason string.
pub const MAX_WT_CLOSE_REASON_BYTES: usize = 1_024;
/// Hard ceiling for concurrent sessions held in one [`WebTransportSessionTable`].
pub const MAX_WT_TABLE_SESSIONS: usize = 1_024;
const MAX_WT_CLOSED_HISTORY: usize = 4_096;
const MAX_WT_HANDSHAKE_FIELD_BYTES: usize = 2_048;

/// RFC 9114 HTTP/3 frame types.
pub const H3_FRAME_DATA: u64 = 0x00;
pub const H3_FRAME_HEADERS: u64 = 0x01;
pub const H3_FRAME_CANCEL_PUSH: u64 = 0x03;
pub const H3_FRAME_SETTINGS: u64 = 0x04;
pub const H3_FRAME_GOAWAY: u64 = 0x07;
pub const H3_FRAME_MAX_PUSH_ID: u64 = 0x0d;

/// RFC 9114 / RFC 9220 / RFC 9297 / WebTransport HTTP/3 setting identifiers.
pub const H3_SETTING_QPACK_MAX_TABLE_CAPACITY: u64 = 0x01;
pub const H3_SETTING_MAX_FIELD_SECTION_SIZE: u64 = 0x06;
pub const H3_SETTING_QPACK_BLOCKED_STREAMS: u64 = 0x07;
pub const H3_SETTING_ENABLE_CONNECT_PROTOCOL: u64 = 0x08;
pub const H3_SETTING_H3_DATAGRAM: u64 = 0x33;
pub const H3_SETTING_WEBTRANSPORT_MAX_SESSIONS: u64 = 0xc671_706a;

/// WebTransport capsule types (`draft-ietf-webtrans-http3`).
pub const CAPSULE_CLOSE_WEBTRANSPORT_SESSION: u64 = 0x2843;
pub const CAPSULE_DRAIN_WEBTRANSPORT_SESSION: u64 = 0x78ae;

fn is_forbidden_h2_frame(frame_type: u64) -> bool {
    matches!(frame_type, 0x02 | 0x06 | 0x08 | 0x09)
}

fn is_forbidden_h2_setting(setting_id: u64) -> bool {
    matches!(setting_id, 0x02..=0x05)
}

fn is_known_h3_frame(frame_type: u64) -> bool {
    matches!(
        frame_type,
        H3_FRAME_DATA
            | H3_FRAME_HEADERS
            | H3_FRAME_CANCEL_PUSH
            | H3_FRAME_SETTINGS
            | H3_FRAME_GOAWAY
            | H3_FRAME_MAX_PUSH_ID
    )
}

fn has_unsafe_text(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
}

fn validate_port(port_str: &str) -> Result<(), RelayError> {
    if port_str.is_empty() || !port_str.bytes().all(|b| b.is_ascii_digit()) {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid port in WebTransport authority or origin".to_owned(),
        });
    }
    let port: u16 = port_str.parse().map_err(|_| RelayError::ConfigInvalid {
        detail: "port out of range in WebTransport authority or origin".to_owned(),
    })?;
    if port == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "port must be non-zero in WebTransport authority or origin".to_owned(),
        });
    }
    Ok(())
}

fn validate_authority_host_port(authority: &str) -> Result<(), RelayError> {
    if authority.is_empty()
        || has_unsafe_text(authority)
        || authority
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '@' | '/' | '\\' | '?' | '#' | '%'))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid WebTransport authority".to_owned(),
        });
    }
    if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6_lit, rest)) = after_open.split_once(']') else {
            return Err(RelayError::ConfigInvalid {
                detail: "unterminated IPv6 literal in WebTransport authority".to_owned(),
            });
        };
        ipv6_lit
            .parse::<std::net::Ipv6Addr>()
            .map_err(|_| RelayError::ConfigInvalid {
                detail: "invalid IPv6 literal in WebTransport authority".to_owned(),
            })?;
        if let Some(port_str) = rest.strip_prefix(':') {
            validate_port(port_str)?;
        } else if !rest.is_empty() {
            return Err(RelayError::ConfigInvalid {
                detail: "unexpected suffix after IPv6 literal in WebTransport authority".to_owned(),
            });
        }
        return Ok(());
    }
    let (host, port_opt) = match authority.split_once(':') {
        Some((h, p)) => {
            if p.contains(':') {
                return Err(RelayError::ConfigInvalid {
                    detail: "multiple colons in non-bracketed WebTransport authority".to_owned(),
                });
            }
            (h, Some(p))
        }
        None => (authority, None),
    };
    if let Some(port_str) = port_opt {
        validate_port(port_str)?;
    }
    if host.is_empty()
        || host.len() > 253
        || host.starts_with('.')
        || host.ends_with('.')
        || host.contains("..")
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid host in WebTransport authority".to_owned(),
        });
    }
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(RelayError::ConfigInvalid {
                detail: "invalid DNS label in WebTransport authority".to_owned(),
            });
        }
    }
    Ok(())
}

fn validate_https_origin(origin: &str) -> Result<(), RelayError> {
    if origin.len() > MAX_WT_HANDSHAKE_FIELD_BYTES || has_unsafe_text(origin) {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid WebTransport origin".to_owned(),
        });
    }
    let Some(authority) = origin.strip_prefix("https://") else {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport origin must use https://".to_owned(),
        });
    };
    validate_authority_host_port(authority)
}

fn validate_wt_path(path: &str) -> Result<(), RelayError> {
    if !path.starts_with('/')
        || path.starts_with("//")
        || path
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '\\' | '#'))
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid WebTransport path".to_owned(),
        });
    }
    let path_only = path.split_once('?').map_or(path, |(p, _)| p);
    let lower = path_only.to_ascii_lowercase();
    if lower.contains("%2e")
        || lower.contains("%2f")
        || lower.contains("%5c")
        || lower.contains("%00")
    {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport path contains forbidden percent-encoded token".to_owned(),
        });
    }
    if path_only.split('/').any(|seg| seg == "." || seg == "..") {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport path contains dot-segment traversal".to_owned(),
        });
    }
    Ok(())
}

/// Encodes a 62-bit integer using RFC 9000 variable-length integer encoding.
pub fn encode_quic_varint(value: u64, out: &mut Vec<u8>) -> Result<(), RelayError> {
    if value <= 63 {
        out.push(value as u8);
    } else if value <= 16_383 {
        let enc = (value as u16) | 0x4000;
        out.extend_from_slice(&enc.to_be_bytes());
    } else if value <= 1_073_741_823 {
        let enc = (value as u32) | 0x8000_0000;
        out.extend_from_slice(&enc.to_be_bytes());
    } else if value <= MAX_QUIC_VARINT {
        let enc = value | 0xc000_0000_0000_0000;
        out.extend_from_slice(&enc.to_be_bytes());
    } else {
        return Err(RelayError::ConfigInvalid {
            detail: format!("QUIC varint exceeds 62-bit maximum: {value}"),
        });
    }
    Ok(())
}

/// Decodes an RFC 9000 variable-length integer and returns `(value, bytes_consumed)`.
pub fn decode_quic_varint(input: &[u8]) -> Result<(u64, usize), RelayError> {
    let Some(&first) = input.first() else {
        return Err(RelayError::ConfigInvalid {
            detail: "empty QUIC varint buffer".to_owned(),
        });
    };
    let len = 1usize << (first >> 6);
    if input.len() < len {
        return Err(RelayError::ConfigInvalid {
            detail: "truncated QUIC varint".to_owned(),
        });
    }
    let mut val = u64::from(first & 0x3f);
    for &b in &input[1..len] {
        val = (val << 8) | u64::from(b);
    }
    Ok((val, len))
}

/// Decoded RFC 9114 HTTP/3 frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum H3Frame {
    Data(Vec<u8>),
    Headers(Vec<u8>),
    CancelPush(u64),
    Settings(Vec<(u64, u64)>),
    Goaway(u64),
    MaxPushId(u64),
    Unknown { frame_type: u64, payload: Vec<u8> },
}

/// Builds a default HTTP/3 `SETTINGS` frame advertising Extended CONNECT, H3 Datagrams,
/// and WebTransport session concurrency.
pub fn default_webtransport_h3_settings(max_sessions: u64) -> H3Frame {
    H3Frame::Settings(vec![
        (H3_SETTING_ENABLE_CONNECT_PROTOCOL, 1),
        (H3_SETTING_H3_DATAGRAM, 1),
        (H3_SETTING_WEBTRANSPORT_MAX_SESSIONS, max_sessions),
    ])
}

fn validate_settings(entries: &[(u64, u64)]) -> Result<(), RelayError> {
    if entries.len() > MAX_H3_SETTINGS_ENTRIES {
        return Err(RelayError::ConfigInvalid {
            detail: format!("HTTP/3 SETTINGS exceeds {MAX_H3_SETTINGS_ENTRIES} entries"),
        });
    }
    let mut seen = BTreeSet::new();
    for &(id, value) in entries {
        if id > MAX_QUIC_VARINT || value > MAX_QUIC_VARINT {
            return Err(RelayError::ConfigInvalid {
                detail: "HTTP/3 setting ID or value exceeds 62-bit QUIC varint".to_owned(),
            });
        }
        if is_forbidden_h2_setting(id) {
            return Err(RelayError::ConfigInvalid {
                detail: format!("forbidden HTTP/2 setting ID {id:#x} in HTTP/3 SETTINGS"),
            });
        }
        if matches!(
            id,
            H3_SETTING_ENABLE_CONNECT_PROTOCOL | H3_SETTING_H3_DATAGRAM
        ) && value > 1
        {
            return Err(RelayError::ConfigInvalid {
                detail: format!("HTTP/3 boolean setting {id:#x} must be 0 or 1"),
            });
        }
        if !seen.insert(id) {
            return Err(RelayError::ConfigInvalid {
                detail: format!("duplicate HTTP/3 setting ID {id:#x}"),
            });
        }
    }
    Ok(())
}

/// Encodes one HTTP/3 frame into bytes with RFC 9114 bounds and forbidden-frame checks.
pub fn encode_h3_frame(frame: &H3Frame) -> Result<Vec<u8>, RelayError> {
    let mut payload = Vec::new();
    let frame_type = match frame {
        H3Frame::Data(data) => {
            if data.len() > MAX_H3_FRAME_BYTES {
                return Err(RelayError::ConfigInvalid {
                    detail: format!("HTTP/3 frame payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
                });
            }
            payload.extend_from_slice(data);
            H3_FRAME_DATA
        }
        H3Frame::Headers(hdrs) => {
            if hdrs.len() > MAX_H3_FRAME_BYTES {
                return Err(RelayError::ConfigInvalid {
                    detail: format!("HTTP/3 frame payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
                });
            }
            payload.extend_from_slice(hdrs);
            H3_FRAME_HEADERS
        }
        H3Frame::CancelPush(id) => {
            encode_quic_varint(*id, &mut payload)?;
            H3_FRAME_CANCEL_PUSH
        }
        H3Frame::Settings(entries) => {
            validate_settings(entries)?;
            for &(id, val) in entries {
                encode_quic_varint(id, &mut payload)?;
                encode_quic_varint(val, &mut payload)?;
            }
            H3_FRAME_SETTINGS
        }
        H3Frame::Goaway(id) => {
            encode_quic_varint(*id, &mut payload)?;
            H3_FRAME_GOAWAY
        }
        H3Frame::MaxPushId(id) => {
            encode_quic_varint(*id, &mut payload)?;
            H3_FRAME_MAX_PUSH_ID
        }
        H3Frame::Unknown {
            frame_type,
            payload: raw,
        } => {
            if is_forbidden_h2_frame(*frame_type) {
                return Err(RelayError::ConfigInvalid {
                    detail: format!("forbidden HTTP/2 frame type {frame_type:#x} in HTTP/3"),
                });
            }
            if is_known_h3_frame(*frame_type) {
                return Err(RelayError::ConfigInvalid {
                    detail: format!(
                        "known HTTP/3 frame type {frame_type:#x} must use typed variant"
                    ),
                });
            }
            if raw.len() > MAX_H3_FRAME_BYTES {
                return Err(RelayError::ConfigInvalid {
                    detail: format!("HTTP/3 frame payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
                });
            }
            payload.extend_from_slice(raw);
            *frame_type
        }
    };

    if payload.len() > MAX_H3_FRAME_BYTES {
        return Err(RelayError::ConfigInvalid {
            detail: format!("HTTP/3 frame payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
        });
    }

    let mut out = Vec::with_capacity(16 + payload.len());
    encode_quic_varint(frame_type, &mut out)?;
    encode_quic_varint(payload.len() as u64, &mut out)?;
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Decodes one HTTP/3 frame from `input` and returns `(frame, bytes_consumed)`.
pub fn decode_h3_frame(input: &[u8]) -> Result<(H3Frame, usize), RelayError> {
    let (frame_type, t_len) = decode_quic_varint(input)?;
    if is_forbidden_h2_frame(frame_type) {
        return Err(RelayError::ConfigInvalid {
            detail: format!("forbidden HTTP/2 frame type {frame_type:#x} in HTTP/3"),
        });
    }
    let (payload_len_u64, l_len) = decode_quic_varint(&input[t_len..])?;
    let payload_len = usize::try_from(payload_len_u64).map_err(|_| RelayError::ConfigInvalid {
        detail: "HTTP/3 frame length overflow".to_owned(),
    })?;
    if payload_len > MAX_H3_FRAME_BYTES {
        return Err(RelayError::ConfigInvalid {
            detail: format!("HTTP/3 frame payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
        });
    }
    let header_len = t_len + l_len;
    let total_len =
        header_len
            .checked_add(payload_len)
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: "HTTP/3 frame total length overflow".to_owned(),
            })?;
    let payload = input
        .get(header_len..total_len)
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "truncated HTTP/3 frame payload".to_owned(),
        })?;

    let frame = match frame_type {
        H3_FRAME_DATA => H3Frame::Data(payload.to_vec()),
        H3_FRAME_HEADERS => H3Frame::Headers(payload.to_vec()),
        H3_FRAME_CANCEL_PUSH => {
            let (id, used) = decode_quic_varint(payload)?;
            if used != payload.len() {
                return Err(RelayError::ConfigInvalid {
                    detail: "trailing bytes in HTTP/3 CANCEL_PUSH".to_owned(),
                });
            }
            H3Frame::CancelPush(id)
        }
        H3_FRAME_SETTINGS => {
            let mut entries = Vec::new();
            let mut pos = 0usize;
            while pos < payload.len() {
                if entries.len() >= MAX_H3_SETTINGS_ENTRIES {
                    return Err(RelayError::ConfigInvalid {
                        detail: format!(
                            "HTTP/3 SETTINGS exceeds {MAX_H3_SETTINGS_ENTRIES} entries"
                        ),
                    });
                }
                let (id, id_len) = decode_quic_varint(&payload[pos..])?;
                pos += id_len;
                let (val, val_len) = decode_quic_varint(&payload[pos..])?;
                pos += val_len;
                entries.push((id, val));
            }
            validate_settings(&entries)?;
            H3Frame::Settings(entries)
        }
        H3_FRAME_GOAWAY => {
            let (id, used) = decode_quic_varint(payload)?;
            if used != payload.len() {
                return Err(RelayError::ConfigInvalid {
                    detail: "trailing bytes in HTTP/3 GOAWAY".to_owned(),
                });
            }
            H3Frame::Goaway(id)
        }
        H3_FRAME_MAX_PUSH_ID => {
            let (id, used) = decode_quic_varint(payload)?;
            if used != payload.len() {
                return Err(RelayError::ConfigInvalid {
                    detail: "trailing bytes in HTTP/3 MAX_PUSH_ID".to_owned(),
                });
            }
            H3Frame::MaxPushId(id)
        }
        other => H3Frame::Unknown {
            frame_type: other,
            payload: payload.to_vec(),
        },
    };
    Ok((frame, total_len))
}

/// Fail-closed policy governing WebTransport sessions over HTTP/3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportPolicy {
    pub airgap_local: bool,
    pub allowed_origins: Vec<String>,
    pub max_sessions: u32,
    pub max_datagram_bytes: usize,
}

impl Default for WebTransportPolicy {
    fn default() -> Self {
        Self {
            airgap_local: true,
            allowed_origins: Vec::new(),
            max_sessions: 16,
            max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
        }
    }
}

/// Parsed Extended CONNECT handshake headers for a WebTransport session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportConnectRequest {
    pub alpn: String,
    pub method: String,
    pub protocol: String,
    pub scheme: String,
    pub authority: String,
    pub path: String,
    pub origin: String,
}

/// Validates a WebTransport HTTP/3 handshake request against `policy`.
pub fn validate_webtransport_handshake(
    req: &WebTransportConnectRequest,
    policy: &WebTransportPolicy,
) -> Result<(), RelayError> {
    if policy.airgap_local {
        return Err(RelayError::AirgapBlocked);
    }
    if policy.max_sessions == 0 || policy.max_datagram_bytes == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "webtransport max_sessions and max_datagram_bytes must be positive".to_owned(),
        });
    }
    for field in [
        &req.alpn,
        &req.method,
        &req.protocol,
        &req.scheme,
        &req.authority,
        &req.path,
        &req.origin,
    ] {
        if field.len() > MAX_WT_HANDSHAKE_FIELD_BYTES || has_unsafe_text(field) {
            return Err(RelayError::ConfigInvalid {
                detail:
                    "webtransport handshake field exceeds limit or contains control or invisible characters"
                        .to_owned(),
            });
        }
    }
    if req.alpn != H3_ALPN
        || req.method != "CONNECT"
        || req.protocol != "webtransport"
        || req.scheme != "https"
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid WebTransport ALPN, method, protocol, or scheme".to_owned(),
        });
    }
    validate_authority_host_port(&req.authority)?;
    validate_wt_path(&req.path)?;
    validate_https_origin(&req.origin)?;
    let allowed = policy
        .allowed_origins
        .iter()
        .any(|o| validate_https_origin(o).is_ok() && o.eq_ignore_ascii_case(&req.origin));
    if !allowed {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport origin is not on allowlist".to_owned(),
        });
    }
    Ok(())
}

/// WebTransport HTTP/3 capsule message (`draft-ietf-webtrans-http3`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebTransportCapsule {
    CloseSession { error_code: u32, reason: String },
    DrainSession,
}

/// Encodes a WebTransport capsule with type and length varints.
pub fn encode_wt_capsule(capsule: &WebTransportCapsule) -> Result<Vec<u8>, RelayError> {
    let mut out = Vec::new();
    match capsule {
        WebTransportCapsule::CloseSession { error_code, reason } => {
            if reason.len() > MAX_WT_CLOSE_REASON_BYTES || has_unsafe_text(reason) {
                return Err(RelayError::ConfigInvalid {
                    detail: "invalid WebTransport close reason".to_owned(),
                });
            }
            encode_quic_varint(CAPSULE_CLOSE_WEBTRANSPORT_SESSION, &mut out)?;
            encode_quic_varint((4 + reason.len()) as u64, &mut out)?;
            out.extend_from_slice(&error_code.to_be_bytes());
            out.extend_from_slice(reason.as_bytes());
        }
        WebTransportCapsule::DrainSession => {
            encode_quic_varint(CAPSULE_DRAIN_WEBTRANSPORT_SESSION, &mut out)?;
            encode_quic_varint(0, &mut out)?;
        }
    }
    Ok(out)
}

/// Decodes one WebTransport capsule and returns `(capsule, bytes_consumed)`.
pub fn decode_wt_capsule(input: &[u8]) -> Result<(WebTransportCapsule, usize), RelayError> {
    let (ctype, t_len) = decode_quic_varint(input)?;
    let (clen_u64, l_len) = decode_quic_varint(&input[t_len..])?;
    let clen = usize::try_from(clen_u64).map_err(|_| RelayError::ConfigInvalid {
        detail: "WebTransport capsule length overflow".to_owned(),
    })?;
    if clen > MAX_H3_FRAME_BYTES {
        return Err(RelayError::ConfigInvalid {
            detail: format!("WebTransport capsule payload exceeds {MAX_H3_FRAME_BYTES} bytes"),
        });
    }
    let header_len = t_len + l_len;
    let total = header_len
        .checked_add(clen)
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "WebTransport capsule total length overflow".to_owned(),
        })?;
    let payload = input
        .get(header_len..total)
        .ok_or_else(|| RelayError::ConfigInvalid {
            detail: "truncated WebTransport capsule".to_owned(),
        })?;

    let capsule = match ctype {
        CAPSULE_CLOSE_WEBTRANSPORT_SESSION => {
            if payload.len() < 4 || payload.len() > 4 + MAX_WT_CLOSE_REASON_BYTES {
                return Err(RelayError::ConfigInvalid {
                    detail: "invalid CLOSE_WEBTRANSPORT_SESSION payload length".to_owned(),
                });
            }
            let code_bytes: [u8; 4] =
                payload[..4]
                    .try_into()
                    .map_err(|_| RelayError::ConfigInvalid {
                        detail: "truncated CLOSE_WEBTRANSPORT_SESSION error code".to_owned(),
                    })?;
            let reason = std::str::from_utf8(&payload[4..])
                .map_err(|_| RelayError::ConfigInvalid {
                    detail: "WebTransport close reason is not valid UTF-8".to_owned(),
                })?
                .to_owned();
            if has_unsafe_text(&reason) {
                return Err(RelayError::ConfigInvalid {
                    detail: "WebTransport close reason contains control or invisible characters"
                        .to_owned(),
                });
            }
            WebTransportCapsule::CloseSession {
                error_code: u32::from_be_bytes(code_bytes),
                reason,
            }
        }
        CAPSULE_DRAIN_WEBTRANSPORT_SESSION => {
            if !payload.is_empty() {
                return Err(RelayError::ConfigInvalid {
                    detail: "DRAIN_WEBTRANSPORT_SESSION capsule must have empty payload".to_owned(),
                });
            }
            WebTransportCapsule::DrainSession
        }
        other => {
            return Err(RelayError::ConfigInvalid {
                detail: format!("unsupported WebTransport capsule type {other:#x}"),
            });
        }
    };
    Ok((capsule, total))
}

/// HTTP/3 datagram carrying a WebTransport quarter-stream ID (RFC 9297).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportDatagram {
    pub quarter_stream_id: u64,
    pub payload: Vec<u8>,
}

/// Encodes a WebTransport datagram bounded by `min(max_datagram_bytes, MAX_WT_DATAGRAM_BYTES)`.
pub fn encode_wt_datagram(
    dgram: &WebTransportDatagram,
    max_datagram_bytes: usize,
) -> Result<Vec<u8>, RelayError> {
    if dgram.quarter_stream_id > MAX_WT_QUARTER_STREAM_ID {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport quarter_stream_id exceeds RFC 9297 60-bit limit".to_owned(),
        });
    }
    let limit = max_datagram_bytes.min(MAX_WT_DATAGRAM_BYTES);
    let mut out = Vec::new();
    encode_quic_varint(dgram.quarter_stream_id, &mut out)?;
    let total =
        out.len()
            .checked_add(dgram.payload.len())
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: "WebTransport datagram length overflow".to_owned(),
            })?;
    if total > limit {
        return Err(RelayError::ConfigInvalid {
            detail: format!("WebTransport datagram exceeds {limit}-byte MTU limit"),
        });
    }
    out.extend_from_slice(&dgram.payload);
    Ok(out)
}

/// Decodes a WebTransport datagram bounded by `min(max_datagram_bytes, MAX_WT_DATAGRAM_BYTES)`.
pub fn decode_wt_datagram(
    input: &[u8],
    max_datagram_bytes: usize,
) -> Result<WebTransportDatagram, RelayError> {
    let limit = max_datagram_bytes.min(MAX_WT_DATAGRAM_BYTES);
    if input.len() > limit {
        return Err(RelayError::ConfigInvalid {
            detail: format!("WebTransport datagram exceeds {limit}-byte MTU limit"),
        });
    }
    let (quarter_stream_id, used) = decode_quic_varint(input)?;
    if quarter_stream_id > MAX_WT_QUARTER_STREAM_ID {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport quarter_stream_id exceeds RFC 9297 60-bit limit".to_owned(),
        });
    }
    Ok(WebTransportDatagram {
        quarter_stream_id,
        payload: input[used..].to_vec(),
    })
}

/// Lifecycle state for an active WebTransport session entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WebTransportSessionState {
    Active,
    Draining,
}

/// Metadata tracked for one validated WebTransport session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportSessionEntry {
    pub quarter_stream_id: u64,
    pub origin: String,
    pub state: WebTransportSessionState,
}

/// Bounded session registry enforcing handshake policy, capsule transitions, and datagram checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportSessionTable {
    max_sessions: usize,
    sessions: BTreeMap<u64, WebTransportSessionEntry>,
    closed_ids: BTreeSet<u64>,
    closed_order: VecDeque<u64>,
}

impl WebTransportSessionTable {
    /// Creates a bounded session table capped to `1..=MAX_WT_TABLE_SESSIONS`.
    pub fn new(max_sessions: usize) -> Result<Self, RelayError> {
        if max_sessions == 0 || max_sessions > MAX_WT_TABLE_SESSIONS {
            return Err(RelayError::ConfigInvalid {
                detail: format!("WebTransport session cap must be in 1..={MAX_WT_TABLE_SESSIONS}"),
            });
        }
        Ok(Self {
            max_sessions,
            sessions: BTreeMap::new(),
            closed_ids: BTreeSet::new(),
            closed_order: VecDeque::new(),
        })
    }

    /// Validates an Extended CONNECT handshake and registers a new session by quarter-stream ID.
    pub fn open_session(
        &mut self,
        req: &WebTransportConnectRequest,
        policy: &WebTransportPolicy,
        quarter_stream_id: u64,
    ) -> Result<&WebTransportSessionEntry, RelayError> {
        validate_webtransport_handshake(req, policy)?;
        if quarter_stream_id > MAX_WT_QUARTER_STREAM_ID {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport quarter_stream_id exceeds RFC 9297 ceiling".to_owned(),
            });
        }
        if self.closed_ids.contains(&quarter_stream_id) {
            return Err(RelayError::ConfigInvalid {
                detail: "closed WebTransport quarter_stream_id cannot be reused".to_owned(),
            });
        }
        let effective_cap = self.max_sessions.min(policy.max_sessions as usize);
        if self.sessions.len() >= effective_cap {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport session table capacity exceeded".to_owned(),
            });
        }
        if self.sessions.contains_key(&quarter_stream_id) {
            return Err(RelayError::ConfigInvalid {
                detail: format!("duplicate WebTransport quarter_stream_id {quarter_stream_id}"),
            });
        }
        self.sessions.insert(
            quarter_stream_id,
            WebTransportSessionEntry {
                quarter_stream_id,
                origin: req.origin.clone(),
                state: WebTransportSessionState::Active,
            },
        );
        self.sessions
            .get(&quarter_stream_id)
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: "failed to retrieve inserted WebTransport session".to_owned(),
            })
    }

    /// Applies a `DRAIN_WEBTRANSPORT_SESSION` or `CLOSE_WEBTRANSPORT_SESSION` capsule.
    pub fn apply_capsule(
        &mut self,
        quarter_stream_id: u64,
        capsule: &WebTransportCapsule,
    ) -> Result<(), RelayError> {
        match capsule {
            WebTransportCapsule::DrainSession => {
                let Some(entry) = self.sessions.get_mut(&quarter_stream_id) else {
                    return Err(RelayError::ConfigInvalid {
                        detail: format!("unknown WebTransport session {quarter_stream_id}"),
                    });
                };
                entry.state = WebTransportSessionState::Draining;
                Ok(())
            }
            WebTransportCapsule::CloseSession { reason, .. } => {
                if reason.len() > MAX_WT_CLOSE_REASON_BYTES || has_unsafe_text(reason) {
                    return Err(RelayError::ConfigInvalid {
                        detail: "invalid CLOSE_WEBTRANSPORT_SESSION reason".to_owned(),
                    });
                }
                if self.sessions.remove(&quarter_stream_id).is_none() {
                    return Err(RelayError::ConfigInvalid {
                        detail: format!("unknown WebTransport session {quarter_stream_id}"),
                    });
                }
                if self.closed_order.len() >= MAX_WT_CLOSED_HISTORY
                    && let Some(oldest) = self.closed_order.pop_front()
                {
                    self.closed_ids.remove(&oldest);
                }
                if self.closed_ids.insert(quarter_stream_id) {
                    self.closed_order.push_back(quarter_stream_id);
                }
                Ok(())
            }
        }
    }

    /// Checks that an incoming datagram belongs to a registered session.
    pub fn accept_datagram(
        &self,
        dgram: &WebTransportDatagram,
    ) -> Result<&WebTransportSessionEntry, RelayError> {
        if dgram.quarter_stream_id > MAX_WT_QUARTER_STREAM_ID {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport quarter_stream_id exceeds RFC 9297 ceiling".to_owned(),
            });
        }
        if dgram.payload.len() > MAX_WT_DATAGRAM_BYTES {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport datagram payload exceeds MTU limit".to_owned(),
            });
        }
        self.sessions
            .get(&dgram.quarter_stream_id)
            .ok_or_else(|| RelayError::ConfigInvalid {
                detail: format!(
                    "datagram rejected for unregistered WebTransport session {}",
                    dgram.quarter_stream_id
                ),
            })
    }

    /// Looks up a registered session by quarter-stream ID.
    #[must_use]
    pub fn get(&self, quarter_stream_id: u64) -> Option<&WebTransportSessionEntry> {
        self.sessions.get(&quarter_stream_id)
    }

    /// Returns the number of currently registered sessions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    /// Returns `true` if no sessions are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }
}

/// Fail-closed configuration for a loopback-only WebTransport UDP socket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebTransportUdpConfig {
    pub listen_addr: SocketAddr,
    pub policy: WebTransportPolicy,
}

impl WebTransportUdpConfig {
    /// Rejects `AirgapLocal`, non-loopback addresses, zero limits, and oversized MTU caps.
    pub fn validate(&self) -> Result<(), RelayError> {
        if self.policy.airgap_local {
            return Err(RelayError::AirgapBlocked);
        }
        if !self.listen_addr.ip().is_loopback() {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport UDP listener requires loopback address".to_owned(),
            });
        }
        if self.policy.max_sessions == 0
            || (self.policy.max_sessions as usize) > MAX_WT_TABLE_SESSIONS
            || self.policy.max_datagram_bytes == 0
            || self.policy.max_datagram_bytes > MAX_WT_DATAGRAM_BYTES
        {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport UDP policy limits out of range".to_owned(),
            });
        }
        if self.policy.allowed_origins.is_empty() {
            return Err(RelayError::ConfigInvalid {
                detail: "WebTransport UDP policy requires at least one allowed origin".to_owned(),
            });
        }
        for origin in &self.policy.allowed_origins {
            validate_https_origin(origin)?;
        }
        Ok(())
    }
}

/// Validates `cfg` and binds a loopback-only UDP socket for WebTransport datagrams.
pub async fn bind_webtransport_udp(cfg: &WebTransportUdpConfig) -> Result<UdpSocket, RelayError> {
    cfg.validate()?;
    UdpSocket::bind(cfg.listen_addr)
        .await
        .map_err(|e| RelayError::Io(e.to_string()))
}

/// Receives, bounds-checks, decodes, and session-validates one WebTransport UDP datagram.
pub async fn recv_webtransport_udp_datagram(
    socket: &UdpSocket,
    cfg: &WebTransportUdpConfig,
    sessions: &WebTransportSessionTable,
) -> Result<(WebTransportDatagram, SocketAddr), RelayError> {
    cfg.validate()?;
    let mut buf = [0u8; MAX_WT_DATAGRAM_BYTES + 1];
    let (n, peer) = socket
        .recv_from(&mut buf)
        .await
        .map_err(|e| RelayError::Io(e.to_string()))?;
    if !peer.ip().is_loopback() || peer.port() == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport UDP datagram rejected from non-loopback or port-0 peer"
                .to_owned(),
        });
    }
    let limit = cfg.policy.max_datagram_bytes.min(MAX_WT_DATAGRAM_BYTES);
    if n > limit {
        return Err(RelayError::ConfigInvalid {
            detail: format!("WebTransport UDP datagram exceeds {limit}-byte MTU limit"),
        });
    }
    let dgram = decode_wt_datagram(&buf[..n], cfg.policy.max_datagram_bytes)?;
    sessions.accept_datagram(&dgram)?;
    Ok((dgram, peer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_quic_varints_and_rejects_overflow() -> Result<(), RelayError> {
        let cases = [
            (0u64, 1usize),
            (63, 1),
            (64, 2),
            (16_383, 2),
            (16_384, 4),
            (1_073_741_823, 4),
            (1_073_741_824, 8),
            (MAX_QUIC_VARINT, 8),
        ];
        for (val, expected_len) in cases {
            let mut buf = Vec::new();
            encode_quic_varint(val, &mut buf)?;
            assert_eq!(buf.len(), expected_len);
            let (decoded, used) = decode_quic_varint(&buf)?;
            assert_eq!(decoded, val);
            assert_eq!(used, expected_len);
        }
        let mut overflow = Vec::new();
        assert!(encode_quic_varint(MAX_QUIC_VARINT + 1, &mut overflow).is_err());
        assert!(decode_quic_varint(&[]).is_err());
        assert!(decode_quic_varint(&[0x40]).is_err());
        Ok(())
    }

    #[test]
    fn round_trips_h3_frames_and_rejects_forbidden_h2_types() -> Result<(), RelayError> {
        let frames = [
            default_webtransport_h3_settings(8),
            H3Frame::Data(b"hello h3".to_vec()),
            H3Frame::Headers(vec![0x00, 0x00]),
            H3Frame::Goaway(4),
            H3Frame::CancelPush(2),
            H3Frame::MaxPushId(9),
        ];
        for frame in frames {
            let wire = encode_h3_frame(&frame)?;
            let (decoded, used) = decode_h3_frame(&wire)?;
            assert_eq!(used, wire.len());
            assert_eq!(decoded, frame);
        }

        for bad_type in [0x02u64, 0x06, 0x08, 0x09] {
            let bad = H3Frame::Unknown {
                frame_type: bad_type,
                payload: Vec::new(),
            };
            assert!(encode_h3_frame(&bad).is_err());
            let mut wire = Vec::new();
            encode_quic_varint(bad_type, &mut wire)?;
            encode_quic_varint(0, &mut wire)?;
            assert!(decode_h3_frame(&wire).is_err());
        }

        assert!(encode_h3_frame(&H3Frame::Settings(vec![(0x02, 1)])).is_err());
        assert!(
            encode_h3_frame(&H3Frame::Settings(vec![
                (H3_SETTING_H3_DATAGRAM, 1),
                (H3_SETTING_H3_DATAGRAM, 1),
            ]))
            .is_err()
        );
        assert!(encode_h3_frame(&H3Frame::Data(vec![0u8; MAX_H3_FRAME_BYTES + 1])).is_err());
        Ok(())
    }

    #[test]
    fn enforces_webtransport_airgap_and_origin_policy() -> Result<(), RelayError> {
        let req = WebTransportConnectRequest {
            alpn: "h3".to_owned(),
            method: "CONNECT".to_owned(),
            protocol: "webtransport".to_owned(),
            scheme: "https".to_owned(),
            authority: "relay.example:443".to_owned(),
            path: "/wt".to_owned(),
            origin: "https://app.sharbh.dev".to_owned(),
        };
        assert_eq!(
            validate_webtransport_handshake(&req, &WebTransportPolicy::default()),
            Err(RelayError::AirgapBlocked)
        );

        let policy = WebTransportPolicy {
            airgap_local: false,
            allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
            max_sessions: 4,
            max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
        };
        validate_webtransport_handshake(&req, &policy)?;

        let mut bad_alpn = req.clone();
        bad_alpn.alpn = "h2".to_owned();
        assert!(validate_webtransport_handshake(&bad_alpn, &policy).is_err());

        let mut bad_origin = req.clone();
        bad_origin.origin = "https://evil.example".to_owned();
        assert!(validate_webtransport_handshake(&bad_origin, &policy).is_err());

        let mut bidi_path = req;
        bidi_path.path = "/wt\u{202e}".to_owned();
        assert!(validate_webtransport_handshake(&bidi_path, &policy).is_err());
        Ok(())
    }

    #[test]
    fn round_trips_wt_capsules_and_datagrams() -> Result<(), RelayError> {
        let close = WebTransportCapsule::CloseSession {
            error_code: 42,
            reason: "normal shutdown".to_owned(),
        };
        let wire_close = encode_wt_capsule(&close)?;
        let (decoded_close, used) = decode_wt_capsule(&wire_close)?;
        assert_eq!(used, wire_close.len());
        assert_eq!(decoded_close, close);

        let drain_wire = encode_wt_capsule(&WebTransportCapsule::DrainSession)?;
        let (decoded_drain, d_used) = decode_wt_capsule(&drain_wire)?;
        assert_eq!(d_used, drain_wire.len());
        assert_eq!(decoded_drain, WebTransportCapsule::DrainSession);

        let dgram = WebTransportDatagram {
            quarter_stream_id: 3,
            payload: b"ping".to_vec(),
        };
        let wire_dg = encode_wt_datagram(&dgram, MAX_WT_DATAGRAM_BYTES)?;
        assert_eq!(decode_wt_datagram(&wire_dg, MAX_WT_DATAGRAM_BYTES)?, dgram);

        let oversized = WebTransportDatagram {
            quarter_stream_id: 0,
            payload: vec![0u8; MAX_WT_DATAGRAM_BYTES],
        };
        assert!(encode_wt_datagram(&oversized, MAX_WT_DATAGRAM_BYTES).is_err());
        Ok(())
    }

    #[test]
    fn rejects_invalid_h3_boolean_settings_known_unknown_and_wt_fields() -> Result<(), RelayError> {
        // Boolean SETTINGS values outside 0..=1 rejected on encode and decode.
        for sid in [H3_SETTING_ENABLE_CONNECT_PROTOCOL, H3_SETTING_H3_DATAGRAM] {
            let bad = H3Frame::Settings(vec![(sid, 2)]);
            assert!(encode_h3_frame(&bad).is_err());
            let mut payload = Vec::new();
            encode_quic_varint(sid, &mut payload)?;
            encode_quic_varint(2, &mut payload)?;
            let mut wire = Vec::new();
            encode_quic_varint(H3_FRAME_SETTINGS, &mut wire)?;
            encode_quic_varint(payload.len() as u64, &mut wire)?;
            wire.extend_from_slice(&payload);
            assert!(decode_h3_frame(&wire).is_err());
        }

        // Known frame type stuffed into H3Frame::Unknown rejected on encode.
        assert!(
            encode_h3_frame(&H3Frame::Unknown {
                frame_type: H3_FRAME_SETTINGS,
                payload: Vec::new(),
            })
            .is_err()
        );

        let base = WebTransportConnectRequest {
            alpn: "h3".to_owned(),
            method: "CONNECT".to_owned(),
            protocol: "webtransport".to_owned(),
            scheme: "https".to_owned(),
            authority: "relay.example:443".to_owned(),
            path: "/wt".to_owned(),
            origin: "https://app.sharbh.dev".to_owned(),
        };
        let policy = WebTransportPolicy {
            airgap_local: false,
            allowed_origins: vec![
                "https://app.sharbh.dev".to_owned(),
                "https://[::1]:443".to_owned(),
            ],
            max_sessions: 4,
            max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
        };

        // Valid IPv6 authority and origin accepted.
        let mut ipv6_ok = base.clone();
        ipv6_ok.authority = "[::1]:443".to_owned();
        ipv6_ok.origin = "https://[::1]:443".to_owned();
        validate_webtransport_handshake(&ipv6_ok, &policy)?;

        // Invalid authorities rejected.
        for bad_auth in [
            "user@relay.example:443",
            "relay.example:0",
            "relay.example:99999",
            "[fe80::1%25eth0]:443",
        ] {
            let mut r = base.clone();
            r.authority = bad_auth.to_owned();
            assert!(
                validate_webtransport_handshake(&r, &policy).is_err(),
                "expected rejection for authority {bad_auth}"
            );
        }

        // Invalid origins rejected.
        for bad_origin in [
            "https://",
            "https://app.sharbh.dev/x",
            "https://user@app.sharbh.dev",
        ] {
            let mut r = base.clone();
            r.origin = bad_origin.to_owned();
            let mut p = policy.clone();
            p.allowed_origins.push(bad_origin.to_owned());
            assert!(
                validate_webtransport_handshake(&r, &p).is_err(),
                "expected rejection for origin {bad_origin}"
            );
        }

        // Invalid paths rejected.
        for bad_path in ["//evil", "/../admin", "/wt#frag", "/wt space", "/%2e%2e/x"] {
            let mut r = base.clone();
            r.path = bad_path.to_owned();
            assert!(
                validate_webtransport_handshake(&r, &policy).is_err(),
                "expected rejection for path {bad_path}"
            );
        }

        // Zero max_datagram_bytes rejected.
        let mut zero_dg = policy.clone();
        zero_dg.max_datagram_bytes = 0;
        assert!(validate_webtransport_handshake(&base, &zero_dg).is_err());

        // quarter_stream_id > MAX_WT_QUARTER_STREAM_ID rejected on encode and decode.
        let bad_qsid = MAX_WT_QUARTER_STREAM_ID + 1;
        assert!(
            encode_wt_datagram(
                &WebTransportDatagram {
                    quarter_stream_id: bad_qsid,
                    payload: b"x".to_vec(),
                },
                MAX_WT_DATAGRAM_BYTES
            )
            .is_err()
        );
        let mut raw_dg = Vec::new();
        encode_quic_varint(bad_qsid, &mut raw_dg)?;
        raw_dg.push(b'x');
        assert!(decode_wt_datagram(&raw_dg, MAX_WT_DATAGRAM_BYTES).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn udp_bind_blocks_airgap_and_non_loopback() -> Result<(), RelayError> {
        let airgap = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            policy: WebTransportPolicy::default(),
        };
        assert_eq!(
            bind_webtransport_udp(&airgap).await.err(),
            Some(RelayError::AirgapBlocked)
        );

        let public = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([0, 0, 0, 0], 0)),
            policy: WebTransportPolicy {
                airgap_local: false,
                allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
                max_sessions: 4,
                max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
            },
        };
        assert!(bind_webtransport_udp(&public).await.is_err());
        Ok(())
    }

    #[tokio::test]
    async fn udp_loopback_roundtrip_enforces_session_table_and_capsule_lifecycle()
    -> Result<(), RelayError> {
        let policy = WebTransportPolicy {
            airgap_local: false,
            allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
            max_sessions: 2,
            max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
        };
        let cfg = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            policy: policy.clone(),
        };
        let server = bind_webtransport_udp(&cfg).await?;
        let server_addr = server
            .local_addr()
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let client = UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;

        let req = WebTransportConnectRequest {
            alpn: "h3".to_owned(),
            method: "CONNECT".to_owned(),
            protocol: "webtransport".to_owned(),
            scheme: "https".to_owned(),
            authority: "relay.example:443".to_owned(),
            path: "/wt".to_owned(),
            origin: "https://app.sharbh.dev".to_owned(),
        };
        let mut table = WebTransportSessionTable::new(4)?;
        assert!(table.is_empty());
        table.open_session(&req, &policy, 7)?;
        assert_eq!(table.len(), 1);

        let dgram = WebTransportDatagram {
            quarter_stream_id: 7,
            payload: b"wt-loopback".to_vec(),
        };
        let wire = encode_wt_datagram(&dgram, MAX_WT_DATAGRAM_BYTES)?;
        client
            .send_to(&wire, server_addr)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;

        let (received, _peer) = recv_webtransport_udp_datagram(&server, &cfg, &table).await?;
        assert_eq!(received, dgram);

        table.apply_capsule(7, &WebTransportCapsule::DrainSession)?;
        assert_eq!(
            table.get(7).map(|e| e.state),
            Some(WebTransportSessionState::Draining)
        );

        table.apply_capsule(
            7,
            &WebTransportCapsule::CloseSession {
                error_code: 0,
                reason: "done".to_owned(),
            },
        )?;
        assert!(table.is_empty());

        client
            .send_to(&wire, server_addr)
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        assert!(
            recv_webtransport_udp_datagram(&server, &cfg, &table)
                .await
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn rejects_udp_bad_origins_session_cap_closed_reuse_and_bad_close_reason()
    -> Result<(), RelayError> {
        let base_cfg = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            policy: WebTransportPolicy {
                airgap_local: false,
                allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
                max_sessions: 4,
                max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
            },
        };
        base_cfg.validate()?;

        let mut empty_origins = base_cfg.clone();
        empty_origins.policy.allowed_origins.clear();
        assert!(empty_origins.validate().is_err());

        for bad_origin in ["http://evil.example", "https://user@app.sharbh.dev"] {
            let mut bad = base_cfg.clone();
            bad.policy.allowed_origins = vec![bad_origin.to_owned()];
            assert!(bad.validate().is_err());
        }

        let mut too_many = base_cfg.clone();
        too_many.policy.max_sessions = (MAX_WT_TABLE_SESSIONS + 1) as u32;
        assert!(too_many.validate().is_err());

        let req = WebTransportConnectRequest {
            alpn: "h3".to_owned(),
            method: "CONNECT".to_owned(),
            protocol: "webtransport".to_owned(),
            scheme: "https".to_owned(),
            authority: "relay.example:443".to_owned(),
            path: "/wt".to_owned(),
            origin: "https://app.sharbh.dev".to_owned(),
        };
        let mut table = WebTransportSessionTable::new(4)?;
        table.open_session(&req, &base_cfg.policy, 11)?;

        // Invalid close reasons fail without removing the session.
        for bad_reason in [
            "bad\u{202E}reason".to_owned(),
            "ctrl\nreason".to_owned(),
            "x".repeat(MAX_WT_CLOSE_REASON_BYTES + 1),
        ] {
            assert!(
                table
                    .apply_capsule(
                        11,
                        &WebTransportCapsule::CloseSession {
                            error_code: 1,
                            reason: bad_reason,
                        },
                    )
                    .is_err()
            );
        }
        assert!(table.get(11).is_some());

        // Direct accept_datagram rejects out-of-range quarter_stream_id and oversized payload.
        assert!(
            table
                .accept_datagram(&WebTransportDatagram {
                    quarter_stream_id: MAX_WT_QUARTER_STREAM_ID + 1,
                    payload: b"ok".to_vec(),
                })
                .is_err()
        );
        assert!(
            table
                .accept_datagram(&WebTransportDatagram {
                    quarter_stream_id: 11,
                    payload: vec![0u8; MAX_WT_DATAGRAM_BYTES + 1],
                })
                .is_err()
        );

        // Closed quarter_stream_id cannot be reused.
        table.apply_capsule(
            11,
            &WebTransportCapsule::CloseSession {
                error_code: 0,
                reason: "done".to_owned(),
            },
        )?;
        assert!(table.open_session(&req, &base_cfg.policy, 11).is_err());
        Ok(())
    }
}

/// Optional `quinn` + `rustls` (`ring`) QUIC/TLS 1.3 ALPN `"h3"` transport helpers.
#[cfg(feature = "quic-quinn")]
pub mod quic {
    use super::{
        H3_ALPN, MAX_WT_DATAGRAM_BYTES, WebTransportDatagram, WebTransportSessionTable,
        WebTransportUdpConfig, decode_wt_datagram, encode_wt_datagram,
    };
    use crate::RelayError;
    use rustls_pki_types::{CertificateDer, PrivateKeyDer};
    use std::sync::Arc;

    const QUIC_DATAGRAM_RECV_BUFFER_BYTES: usize = 65_536;
    const QUIC_DATAGRAM_SEND_BUFFER_BYTES: usize = 65_536;

    fn quic_transport_config() -> quinn::TransportConfig {
        let mut transport = quinn::TransportConfig::default();
        transport.datagram_receive_buffer_size(Some(QUIC_DATAGRAM_RECV_BUFFER_BYTES));
        transport.datagram_send_buffer_size(QUIC_DATAGRAM_SEND_BUFFER_BYTES);
        transport
    }

    /// Builds a `quinn::ServerConfig` using explicit `rustls` `ring` crypto and ALPN `"h3"`.
    pub fn build_quic_h3_server_config(
        cert_chain: Vec<CertificateDer<'static>>,
        key_der: PrivateKeyDer<'static>,
    ) -> Result<quinn::ServerConfig, RelayError> {
        // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| RelayError::ConfigInvalid {
                detail: format!("QUIC TLS server protocol version error: {e}"),
            })?
            .with_no_client_auth()
            .with_single_cert(cert_chain, key_der)
            .map_err(|e| RelayError::ConfigInvalid {
                detail: format!("QUIC TLS server certificate error: {e}"),
            })?;
        tls.alpn_protocols = vec![H3_ALPN.as_bytes().to_vec()];
        let quic_crypto = quinn::crypto::rustls::QuicServerConfig::try_from(tls).map_err(|e| {
            RelayError::ConfigInvalid {
                detail: format!("QUIC server crypto config error: {e}"),
            }
        })?;
        let mut server = quinn::ServerConfig::with_crypto(Arc::new(quic_crypto));
        server.transport_config(Arc::new(quic_transport_config()));
        Ok(server)
    }

    /// Builds a `quinn::ClientConfig` using explicit `rustls` `ring` crypto and ALPN `"h3"`.
    pub fn build_quic_h3_client_config(
        root_cert: CertificateDer<'static>,
    ) -> Result<quinn::ClientConfig, RelayError> {
        let mut roots = rustls::RootCertStore::empty();
        roots
            .add(root_cert)
            .map_err(|e| RelayError::ConfigInvalid {
                detail: format!("QUIC TLS root certificate error: {e}"),
            })?;
        // `deny.toml` pins `ring` over `aws-lc-rs` in default builds.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|e| RelayError::ConfigInvalid {
                detail: format!("QUIC TLS client protocol version error: {e}"),
            })?
            .with_root_certificates(roots)
            .with_no_client_auth();
        tls.alpn_protocols = vec![H3_ALPN.as_bytes().to_vec()];
        let quic_crypto = quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(|e| {
            RelayError::ConfigInvalid {
                detail: format!("QUIC client crypto config error: {e}"),
            }
        })?;
        let mut client = quinn::ClientConfig::new(Arc::new(quic_crypto));
        client.transport_config(Arc::new(quic_transport_config()));
        Ok(client)
    }

    /// Validates fail-closed `AirgapLocal` and loopback policy before binding a QUIC endpoint.
    pub fn bind_quic_h3_endpoint(
        cfg: &WebTransportUdpConfig,
        server_config: quinn::ServerConfig,
    ) -> Result<quinn::Endpoint, RelayError> {
        cfg.validate()?;
        quinn::Endpoint::server(server_config, cfg.listen_addr)
            .map_err(|e| RelayError::Io(e.to_string()))
    }

    /// Encodes and sends one WebTransport datagram over a live QUIC connection.
    pub async fn send_quic_wt_datagram(
        conn: &quinn::Connection,
        dgram: &WebTransportDatagram,
        max_bytes: usize,
    ) -> Result<(), RelayError> {
        let limit = max_bytes.min(MAX_WT_DATAGRAM_BYTES);
        let wire = encode_wt_datagram(dgram, limit)?;
        conn.send_datagram(wire.into())
            .map_err(|e| RelayError::Io(e.to_string()))
    }

    /// Receives, validates policy, decodes, and checks session membership for one QUIC datagram.
    pub async fn recv_quic_wt_datagram(
        conn: &quinn::Connection,
        cfg: &WebTransportUdpConfig,
        table: &WebTransportSessionTable,
    ) -> Result<WebTransportDatagram, RelayError> {
        cfg.validate()?;
        let raw = conn
            .read_datagram()
            .await
            .map_err(|e| RelayError::Io(e.to_string()))?;
        let dgram = decode_wt_datagram(&raw, cfg.policy.max_datagram_bytes)?;
        table.accept_datagram(&dgram)?;
        Ok(dgram)
    }
}

#[cfg(feature = "quic-quinn")]
pub use quic::{
    bind_quic_h3_endpoint, build_quic_h3_client_config, build_quic_h3_server_config,
    recv_quic_wt_datagram, send_quic_wt_datagram,
};

#[cfg(all(test, feature = "quic-quinn"))]
mod quic_tests {
    use super::*;
    use std::net::SocketAddr;
    use std::time::Duration;

    fn test_self_signed_cert() -> Result<
        (
            rustls_pki_types::CertificateDer<'static>,
            rustls_pki_types::PrivateKeyDer<'static>,
        ),
        RelayError,
    > {
        let cert =
            rcgen::generate_simple_self_signed(vec!["localhost".to_owned()]).map_err(|e| {
                RelayError::ConfigInvalid {
                    detail: format!("rcgen failed: {e}"),
                }
            })?;
        let cert_der = cert.cert.der().clone();
        let key_der = rustls_pki_types::PrivateKeyDer::Pkcs8(
            rustls_pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der()),
        );
        Ok((cert_der, key_der))
    }

    fn test_policy() -> WebTransportPolicy {
        WebTransportPolicy {
            airgap_local: false,
            allowed_origins: vec!["https://app.sharbh.dev".to_owned()],
            max_sessions: 4,
            max_datagram_bytes: MAX_WT_DATAGRAM_BYTES,
        }
    }

    #[tokio::test]
    async fn quic_h3_bind_blocks_airgap_and_non_loopback() -> Result<(), RelayError> {
        let (cert_der, key_der) = test_self_signed_cert()?;
        let server_cfg = build_quic_h3_server_config(vec![cert_der], key_der)?;
        let airgap = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            policy: WebTransportPolicy::default(),
        };
        assert_eq!(
            bind_quic_h3_endpoint(&airgap, server_cfg.clone()).err(),
            Some(RelayError::AirgapBlocked)
        );
        let public = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([198, 51, 100, 1], 4433)),
            policy: test_policy(),
        };
        assert!(bind_quic_h3_endpoint(&public, server_cfg).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn quic_h3_loopback_tls13_alpn_and_wt_datagram_roundtrip() -> Result<(), RelayError> {
        let (cert_der, key_der) = test_self_signed_cert()?;
        let server_cfg = build_quic_h3_server_config(vec![cert_der.clone()], key_der)?;
        let client_cfg = build_quic_h3_client_config(cert_der)?;

        let cfg = WebTransportUdpConfig {
            listen_addr: SocketAddr::from(([127, 0, 0, 1], 0)),
            policy: test_policy(),
        };
        let server_ep = bind_quic_h3_endpoint(&cfg, server_cfg)?;
        let server_addr = server_ep
            .local_addr()
            .map_err(|e| RelayError::Io(e.to_string()))?;

        let mut client_ep = quinn::Endpoint::client(SocketAddr::from(([127, 0, 0, 1], 0)))
            .map_err(|e| RelayError::Io(e.to_string()))?;
        client_ep.set_default_client_config(client_cfg);

        let connect_fut = async {
            client_ep
                .connect(server_addr, "localhost")
                .map_err(|e| RelayError::Io(e.to_string()))?
                .await
                .map_err(|e| RelayError::Io(e.to_string()))
        };
        let accept_fut = async {
            server_ep
                .accept()
                .await
                .ok_or_else(|| RelayError::Io("missing incoming QUIC connection".to_owned()))?
                .await
                .map_err(|e| RelayError::Io(e.to_string()))
        };
        let (client_conn, server_conn) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::try_join!(connect_fut, accept_fut)
        })
        .await
        .map_err(|_| RelayError::Io("QUIC handshake timed out".to_owned()))??;

        let negotiated_alpn = client_conn
            .handshake_data()
            .and_then(|d| d.downcast::<quinn::crypto::rustls::HandshakeData>().ok())
            .and_then(|hd| hd.protocol);
        assert_eq!(negotiated_alpn.as_deref(), Some(b"h3".as_slice()));

        let req = WebTransportConnectRequest {
            alpn: H3_ALPN.to_owned(),
            method: "CONNECT".to_owned(),
            protocol: "webtransport".to_owned(),
            scheme: "https".to_owned(),
            authority: "localhost:443".to_owned(),
            path: "/wt".to_owned(),
            origin: "https://app.sharbh.dev".to_owned(),
        };
        let mut table = WebTransportSessionTable::new(4)?;
        table.open_session(&req, &cfg.policy, 9)?;

        let dgram = WebTransportDatagram {
            quarter_stream_id: 9,
            payload: b"quic-wt-live".to_vec(),
        };
        send_quic_wt_datagram(&client_conn, &dgram, MAX_WT_DATAGRAM_BYTES).await?;
        let received = tokio::time::timeout(
            Duration::from_secs(5),
            recv_quic_wt_datagram(&server_conn, &cfg, &table),
        )
        .await
        .map_err(|_| RelayError::Io("QUIC datagram receive timed out".to_owned()))??;
        assert_eq!(received, dgram);

        table.apply_capsule(9, &WebTransportCapsule::DrainSession)?;
        assert_eq!(
            table.get(9).map(|e| e.state),
            Some(WebTransportSessionState::Draining)
        );
        table.apply_capsule(
            9,
            &WebTransportCapsule::CloseSession {
                error_code: 0,
                reason: "done".to_owned(),
            },
        )?;
        assert!(table.is_empty());

        send_quic_wt_datagram(&client_conn, &dgram, MAX_WT_DATAGRAM_BYTES).await?;
        let closed_err = tokio::time::timeout(
            Duration::from_secs(5),
            recv_quic_wt_datagram(&server_conn, &cfg, &table),
        )
        .await
        .map_err(|_| RelayError::Io("QUIC closed datagram receive timed out".to_owned()))?;
        assert!(closed_err.is_err());

        client_conn.close(0u32.into(), b"done");
        server_conn.close(0u32.into(), b"done");
        client_ep.wait_idle().await;
        server_ep.wait_idle().await;
        Ok(())
    }
}
