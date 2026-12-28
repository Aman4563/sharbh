//! Clean-room `AF_UNIX` wire client for `Mandrh` `Tier B` viewports (`0x0DA0..=0x0DA5`, `ADR-0037`).
//!
//! Keeps zero Cargo dependency on `./mandrh/`. Exchanges canonical little-endian
//! `VIEWPORT_RANGE` frames and validated 45-byte `EXT_TAG_MANDRH_ATTEST` (`0x0007`) TLVs.

use crate::DaemonError;
use srx_proto::{
    CMD_VIEWPORT_FRAME_PULL, CMD_VIEWPORT_INPUT_SEND, CMD_VIEWPORT_SESSION_CLOSE,
    CMD_VIEWPORT_SESSION_OPEN, CMD_VIEWPORT_TAKEOVER_REQUEST, CMD_VIEWPORT_TAKEOVER_RESUME,
    EXT_TAG_MANDRH_ATTEST,
};
use std::path::{Component, Path};

/// Fixed byte width of an encoded `ADR-0037` viewport RPC frame header.
pub const MANDRH_VIEWPORT_HDR_BYTES: usize = 12;

/// Maximum permitted binary payload size for one `Mandrh` viewport RPC frame.
pub const MAX_MANDRH_RPC_PAYLOAD_BYTES: usize = 64 * 1024;

/// Fixed byte width of a validated `EXT_TAG_MANDRH_ATTEST` (`0x0007`) TLV frame (`5 + 40`).
pub const MANDRH_ATTEST_TLV_BYTES: usize = 45;

const MANDRH_ATTEST_PAYLOAD_BYTES: usize = 40;

/// Validated frame summary returned by remote `Mandrh` `FramePull` (`0x0DA1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandrhFrameSummary {
    pub dirty_rect_count: usize,
    pub total_bytes: u64,
    pub frame_seq: u64,
}

/// Validated teardown receipt returned by remote `Mandrh` `SessionClose` (`0x0DA5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandrhCloseReceipt {
    pub session_id: String,
    pub disposable_rootfs_wiped: bool,
    pub zeroed_buffer_bytes: u64,
    pub vsock_rst_sent: bool,
}

/// Validates a local `AF_UNIX` socket path before connecting to `mn viewport-serve`.
pub fn validate_mandrh_socket_path(path: &Path) -> Result<(), DaemonError> {
    if path.as_os_str().is_empty() {
        return Err(DaemonError::BadRequest(
            "Mandrh viewport socket path must not be empty".to_owned(),
        ));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(DaemonError::BadRequest(
            "Mandrh viewport socket path must not contain '..'".to_owned(),
        ));
    }
    if let Some(s) = path.to_str()
        && s.bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return Err(DaemonError::BadRequest(
            "Mandrh viewport socket path must not contain control or whitespace bytes".to_owned(),
        ));
    }
    Ok(())
}

/// Validates a 45-byte non-critical `EXT_TAG_MANDRH_ATTEST` (`0x0007`) TLV frame.
pub fn validate_mandrh_attest_tlv(frame: &[u8; MANDRH_ATTEST_TLV_BYTES]) -> Result<(), DaemonError> {
    let tag = u16::from_le_bytes([frame[0], frame[1]]);
    let flags = frame[2];
    let len = u16::from_le_bytes([frame[3], frame[4]]);
    if tag != EXT_TAG_MANDRH_ATTEST || flags != 0 || usize::from(len) != MANDRH_ATTEST_PAYLOAD_BYTES
    {
        return Err(DaemonError::Policy(
            "invalid EXT_TAG_MANDRH_ATTEST TLV header".to_owned(),
        ));
    }
    if frame[5..37].iter().all(|&b| b == 0) {
        return Err(DaemonError::Policy(
            "EXT_TAG_MANDRH_ATTEST report digest must be non-zero".to_owned(),
        ));
    }
    if !(1..=2).contains(&frame[37]) {
        return Err(DaemonError::Policy(
            "EXT_TAG_MANDRH_ATTEST tier must be MeasuredBoot (1) or ConfidentialRam (2)".to_owned(),
        ));
    }
    if frame[38] > 2 {
        return Err(DaemonError::Policy(
            "EXT_TAG_MANDRH_ATTEST mem_safety byte out of range".to_owned(),
        ));
    }
    if frame[39] != 1 {
        return Err(DaemonError::Policy(
            "EXT_TAG_MANDRH_ATTEST schema_version must be 1".to_owned(),
        ));
    }
    if frame[40..45].iter().any(|&b| b != 0) {
        return Err(DaemonError::Policy(
            "EXT_TAG_MANDRH_ATTEST reserved tail bytes must be zero".to_owned(),
        ));
    }
    Ok(())
}

/// Parses a 90-character hex string into a validated 45-byte `EXT_TAG_MANDRH_ATTEST` TLV.
pub fn parse_attest_tlv_hex(raw: &str) -> Result<[u8; MANDRH_ATTEST_TLV_BYTES], DaemonError> {
    let trimmed = raw.trim();
    if trimmed.len() != MANDRH_ATTEST_TLV_BYTES * 2 {
        return Err(DaemonError::BadRequest(
            "SRX_MANDRH_ATTEST_TLV_HEX must be 90 hex characters".to_owned(),
        ));
    }
    let bytes = trimmed.as_bytes();
    let mut out = [0u8; MANDRH_ATTEST_TLV_BYTES];
    for idx in 0..MANDRH_ATTEST_TLV_BYTES {
        let hi = decode_hex_nibble(bytes[idx * 2])?;
        let lo = decode_hex_nibble(bytes[idx * 2 + 1])?;
        out[idx] = (hi << 4) | lo;
    }
    validate_mandrh_attest_tlv(&out)?;
    Ok(out)
}

fn decode_hex_nibble(b: u8) -> Result<u8, DaemonError> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(10 + (b - b'a')),
        b'A'..=b'F' => Ok(10 + (b - b'A')),
        _ => Err(DaemonError::BadRequest(
            "SRX_MANDRH_ATTEST_TLV_HEX contains non-hex characters".to_owned(),
        )),
    }
}

fn push_len_str(out: &mut Vec<u8>, s: &str) -> Result<(), DaemonError> {
    let len = u16::try_from(s.len())
        .map_err(|_| DaemonError::BadRequest("Mandrh viewport string exceeds u16".to_owned()))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

struct WireReader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> WireReader<'a> {
    const fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], DaemonError> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| DaemonError::Io("Mandrh viewport reply overflow".to_owned()))?;
        let slice = self
            .buf
            .get(self.pos..end)
            .ok_or_else(|| DaemonError::Io("Mandrh viewport reply truncated".to_owned()))?;
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, DaemonError> {
        Ok(self.take(1)?[0])
    }

    fn read_bool(&mut self) -> Result<bool, DaemonError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DaemonError::Io("Mandrh viewport reply bad bool".to_owned())),
        }
    }

    fn read_u16(&mut self) -> Result<u16, DaemonError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn read_u32(&mut self) -> Result<u32, DaemonError> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_u64(&mut self) -> Result<u64, DaemonError> {
        let b = self.take(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_len_str(&mut self) -> Result<String, DaemonError> {
        let len = usize::from(self.read_u16()?);
        let bytes = self.take(len)?;
        String::from_utf8(bytes.to_vec())
            .map_err(|_| DaemonError::Io("Mandrh viewport reply invalid UTF-8".to_owned()))
    }

    fn skip_session_summary(&mut self) -> Result<(), DaemonError> {
        let _sid = self.read_len_str()?;
        let _origin = self.read_len_str()?;
        let _width = self.read_u16()?;
        let _height = self.read_u16()?;
        let _fps = self.read_u8()?;
        let _frame_seq = self.read_u64()?;
        let state_tag = self.read_u8()?;
        match state_tag {
            0 | 2 | 3 => {}
            1 => {
                let _requested_ns = self.read_u64()?;
                let _expires_ns = self.read_u64()?;
            }
            _ => {
                return Err(DaemonError::Io(
                    "Mandrh viewport reply unknown takeover state".to_owned(),
                ));
            }
        }
        let _attest_tier = self.read_u8()?;
        Ok(())
    }

    fn finish(&self) -> Result<(), DaemonError> {
        if self.pos == self.buf.len() {
            Ok(())
        } else {
            Err(DaemonError::Io(
                "Mandrh viewport reply has trailing bytes".to_owned(),
            ))
        }
    }
}

/// Maps an `srxd` viewport input kind string to the canonical `Mandrh` wire label.
pub fn map_input_kind_for_mandrh(kind: &str) -> &'static str {
    match kind {
        "click" => "click",
        "move" => "move",
        "scroll" | "pinch" => "scroll",
        "key" => "key",
        "type" | "text" => "text",
        "navigate" => "navigate",
        _ => "click",
    }
}

/// Encodes a `SessionOpen` (`0x0DA0`) request payload.
#[allow(clippy::too_many_arguments)]
pub fn encode_open_payload(
    session_id: &str,
    guest_port: u32,
    url: &str,
    width: u16,
    height: u16,
    target_fps: u8,
    now_ns: u64,
    attest_tlv: &[u8; MANDRH_ATTEST_TLV_BYTES],
) -> Result<Vec<u8>, DaemonError> {
    validate_mandrh_attest_tlv(attest_tlv)?;
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    out.extend_from_slice(&guest_port.to_le_bytes());
    push_len_str(&mut out, url)?;
    out.extend_from_slice(&width.to_le_bytes());
    out.extend_from_slice(&height.to_le_bytes());
    out.push(target_fps);
    out.extend_from_slice(&now_ns.to_le_bytes());
    out.extend_from_slice(attest_tlv);
    Ok(out)
}

/// Encodes a `FramePull` (`0x0DA1`) request payload.
pub fn encode_pull_payload(session_id: &str, now_ns: u64) -> Result<Vec<u8>, DaemonError> {
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    out.extend_from_slice(&now_ns.to_le_bytes());
    Ok(out)
}

/// Decodes a `FramePull` (`0x0DA1`) reply payload.
pub fn decode_pull_reply(payload: &[u8]) -> Result<MandrhFrameSummary, DaemonError> {
    let mut r = WireReader::new(payload);
    r.skip_session_summary()?;
    let _frame_sid = r.read_len_str()?;
    let frame_seq = r.read_u64()?;
    let dirty_rect_count = r.read_u32()? as usize;
    let total_bytes = r.read_u64()?;
    let _vsock_chunks = r.read_u32()?;
    r.finish()?;
    Ok(MandrhFrameSummary {
        dirty_rect_count,
        total_bytes,
        frame_seq,
    })
}

/// Encodes an `InputSend` (`0x0DA2`) request payload.
pub fn encode_input_payload(
    session_id: &str,
    human_actor: bool,
    kind: &str,
    input_payload: &str,
    now_ns: u64,
) -> Result<Vec<u8>, DaemonError> {
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    out.push(u8::from(human_actor));
    push_len_str(&mut out, map_input_kind_for_mandrh(kind))?;
    push_len_str(&mut out, input_payload)?;
    out.extend_from_slice(&now_ns.to_le_bytes());
    Ok(out)
}

/// Encodes a `TakeoverRequest` (`0x0DA3`) request payload.
pub fn encode_takeover_payload(
    session_id: &str,
    accept: bool,
    now_ns: u64,
) -> Result<Vec<u8>, DaemonError> {
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    out.push(u8::from(accept));
    out.extend_from_slice(&now_ns.to_le_bytes());
    Ok(out)
}

/// Encodes a `TakeoverResume` (`0x0DA4`) request payload.
pub fn encode_resume_payload(session_id: &str, now_ns: u64) -> Result<Vec<u8>, DaemonError> {
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    out.extend_from_slice(&now_ns.to_le_bytes());
    Ok(out)
}

/// Encodes a `SessionClose` (`0x0DA5`) request payload.
pub fn encode_close_payload(session_id: &str) -> Result<Vec<u8>, DaemonError> {
    let mut out = Vec::new();
    push_len_str(&mut out, session_id)?;
    Ok(out)
}

/// Decodes a `SessionClose` (`0x0DA5`) reply payload.
pub fn decode_close_reply(payload: &[u8]) -> Result<MandrhCloseReceipt, DaemonError> {
    let mut r = WireReader::new(payload);
    let session_id = r.read_len_str()?;
    let disposable_rootfs_wiped = r.read_bool()?;
    let zeroed_buffer_bytes = r.read_u64()?;
    let vsock_rst_sent = r.read_bool()?;
    r.finish()?;
    Ok(MandrhCloseReceipt {
        session_id,
        disposable_rootfs_wiped,
        zeroed_buffer_bytes,
        vsock_rst_sent,
    })
}

/// Sends one framed `ADR-0037` viewport RPC request to `mn viewport-serve` over `AF_UNIX`.
#[cfg(unix)]
pub fn call_mandrh_viewport_unix(
    socket_path: &Path,
    seq: u32,
    op: u16,
    payload: &[u8],
) -> Result<Vec<u8>, DaemonError> {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::time::Duration;

    validate_mandrh_socket_path(socket_path)?;
    if payload.len() > MAX_MANDRH_RPC_PAYLOAD_BYTES {
        return Err(DaemonError::BadRequest(
            "Mandrh viewport request payload exceeds 64 KiB".to_owned(),
        ));
    }
    let payload_len = u32::try_from(payload.len())
        .map_err(|_| DaemonError::BadRequest("Mandrh payload length overflow".to_owned()))?;
    let mut stream = UnixStream::connect(socket_path)
        .map_err(|e| DaemonError::Io(format!("connect Mandrh viewport socket failed: {e}")))?;
    let timeout = Some(Duration::from_secs(5));
    stream
        .set_read_timeout(timeout)
        .map_err(|e| DaemonError::Io(format!("set Mandrh read timeout failed: {e}")))?;
    stream
        .set_write_timeout(timeout)
        .map_err(|e| DaemonError::Io(format!("set Mandrh write timeout failed: {e}")))?;

    let mut hdr = [0u8; MANDRH_VIEWPORT_HDR_BYTES];
    hdr[0..2].copy_from_slice(&op.to_le_bytes());
    hdr[2..4].copy_from_slice(&0u16.to_le_bytes());
    hdr[4..8].copy_from_slice(&seq.to_le_bytes());
    hdr[8..12].copy_from_slice(&payload_len.to_le_bytes());
    stream
        .write_all(&hdr)
        .map_err(|e| DaemonError::Io(format!("write Mandrh viewport header failed: {e}")))?;
    stream
        .write_all(payload)
        .map_err(|e| DaemonError::Io(format!("write Mandrh viewport payload failed: {e}")))?;
    stream
        .flush()
        .map_err(|e| DaemonError::Io(format!("flush Mandrh viewport stream failed: {e}")))?;

    let mut reply_hdr = [0u8; MANDRH_VIEWPORT_HDR_BYTES];
    stream
        .read_exact(&mut reply_hdr)
        .map_err(|e| DaemonError::Io(format!("read Mandrh viewport reply header failed: {e}")))?;
    let reply_op = u16::from_le_bytes([reply_hdr[0], reply_hdr[1]]);
    let reply_flags = u16::from_le_bytes([reply_hdr[2], reply_hdr[3]]);
    let reply_seq = u32::from_le_bytes([reply_hdr[4], reply_hdr[5], reply_hdr[6], reply_hdr[7]]);
    let reply_len = u32::from_le_bytes([reply_hdr[8], reply_hdr[9], reply_hdr[10], reply_hdr[11]]);
    if reply_flags != 0 || reply_op != op || reply_seq != seq {
        return Err(DaemonError::Io(
            "Mandrh viewport reply header mismatch".to_owned(),
        ));
    }
    if reply_len as usize > MAX_MANDRH_RPC_PAYLOAD_BYTES {
        return Err(DaemonError::Io(
            "Mandrh viewport reply payload exceeds 64 KiB".to_owned(),
        ));
    }
    let mut reply_payload = vec![0u8; reply_len as usize];
    stream
        .read_exact(&mut reply_payload)
        .map_err(|e| DaemonError::Io(format!("read Mandrh viewport reply payload failed: {e}")))?;
    Ok(reply_payload)
}

/// Non-Unix stub failing closed.
#[cfg(not(unix))]
pub fn call_mandrh_viewport_unix(
    _socket_path: &Path,
    _seq: u32,
    _op: u16,
    _payload: &[u8],
) -> Result<Vec<u8>, DaemonError> {
    Err(DaemonError::Io(
        "Mandrh AF_UNIX Tier B viewport transport unavailable on this platform".to_owned(),
    ))
}

/// Returns the opcode constants used by `srxd` when forwarding Tier B viewport RPCs.
pub const fn tier_b_opcodes() -> [u16; 6] {
    [
        CMD_VIEWPORT_SESSION_OPEN,
        CMD_VIEWPORT_FRAME_PULL,
        CMD_VIEWPORT_INPUT_SEND,
        CMD_VIEWPORT_TAKEOVER_REQUEST,
        CMD_VIEWPORT_TAKEOVER_RESUME,
        CMD_VIEWPORT_SESSION_CLOSE,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tlv() -> [u8; MANDRH_ATTEST_TLV_BYTES] {
        let mut tlv = [0u8; MANDRH_ATTEST_TLV_BYTES];
        tlv[0..2].copy_from_slice(&EXT_TAG_MANDRH_ATTEST.to_le_bytes());
        tlv[2] = 0;
        tlv[3..5].copy_from_slice(&(MANDRH_ATTEST_PAYLOAD_BYTES as u16).to_le_bytes());
        tlv[5..37].fill(0x5A);
        tlv[37] = 1;
        tlv[38] = 2;
        tlv[39] = 1;
        tlv
    }

    #[test]
    fn validates_attest_tlv_and_hex_fail_closed() {
        let good = sample_tlv();
        assert!(validate_mandrh_attest_tlv(&good).is_ok());

        let mut hex = String::with_capacity(90);
        for b in good {
            hex.push_str(&format!("{b:02x}"));
        }
        assert_eq!(parse_attest_tlv_hex(&hex).ok(), Some(good));
        assert!(parse_attest_tlv_hex("deadbeef").is_err());

        let mut zero_digest = good;
        zero_digest[5..37].fill(0);
        assert!(validate_mandrh_attest_tlv(&zero_digest).is_err());

        let mut none_tier = good;
        none_tier[37] = 0;
        assert!(validate_mandrh_attest_tlv(&none_tier).is_err());

        let mut bad_tail = good;
        bad_tail[44] = 1;
        assert!(validate_mandrh_attest_tlv(&bad_tail).is_err());

        assert!(validate_mandrh_socket_path(Path::new("/tmp/../bad.sock")).is_err());
        assert_eq!(tier_b_opcodes().len(), 6);
    }
}
