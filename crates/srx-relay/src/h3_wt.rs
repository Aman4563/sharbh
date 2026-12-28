//! Pure-Rust HTTP/3 (RFC 9114) frame codec, QUIC varint codec (RFC 9000),
//! and WebTransport (`draft-ietf-webtrans-http3`) handshake, capsule, and datagram framing.
//!
//! Zero external QUIC crates and zero `unsafe` code. Default policy fails closed under `AirgapLocal`.

use crate::RelayError;
use std::collections::BTreeSet;

/// ALPN identifier negotiated for HTTP/3 and WebTransport over HTTP/3.
pub const H3_ALPN: &str = "h3";
/// Maximum RFC 9000 62-bit variable-length integer value.
pub const MAX_QUIC_VARINT: u64 = (1u64 << 62) - 1;
/// Hard ceiling for one decoded or encoded HTTP/3 frame payload (`1 MiB`).
pub const MAX_H3_FRAME_BYTES: usize = 1024 * 1024;
/// Maximum number of entries in one HTTP/3 `SETTINGS` frame.
pub const MAX_H3_SETTINGS_ENTRIES: usize = 64;
/// Conservative QUIC datagram MTU ceiling (`1,200` bytes).
pub const MAX_WT_DATAGRAM_BYTES: usize = 1_200;
/// Maximum UTF-8 byte length for a `CLOSE_WEBTRANSPORT_SESSION` reason string.
pub const MAX_WT_CLOSE_REASON_BYTES: usize = 1_024;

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

fn has_unsafe_text(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_control() || crate::is_invisible_format(c))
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
    for &(id, _value) in entries {
        if is_forbidden_h2_setting(id) {
            return Err(RelayError::ConfigInvalid {
                detail: format!("forbidden HTTP/2 setting ID {id:#x} in HTTP/3 SETTINGS"),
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
            payload.extend_from_slice(data);
            H3_FRAME_DATA
        }
        H3Frame::Headers(hdrs) => {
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
    if policy.max_sessions == 0 {
        return Err(RelayError::ConfigInvalid {
            detail: "webtransport max_sessions must be positive".to_owned(),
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
        if has_unsafe_text(field) {
            return Err(RelayError::ConfigInvalid {
                detail: "webtransport handshake contains control or invisible characters"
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
    if req.authority.is_empty()
        || req
            .authority
            .chars()
            .any(|c| c.is_whitespace() || c == '/' || c == '\\')
    {
        return Err(RelayError::ConfigInvalid {
            detail: "invalid WebTransport authority".to_owned(),
        });
    }
    if !req.path.starts_with('/') {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport path must start with '/'".to_owned(),
        });
    }
    if !req.origin.starts_with("https://") {
        return Err(RelayError::ConfigInvalid {
            detail: "WebTransport origin must use https://".to_owned(),
        });
    }
    let allowed = policy
        .allowed_origins
        .iter()
        .any(|o| !has_unsafe_text(o) && o.eq_ignore_ascii_case(&req.origin));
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
    Ok(WebTransportDatagram {
        quarter_stream_id,
        payload: input[used..].to_vec(),
    })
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
}
