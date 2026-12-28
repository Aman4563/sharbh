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

/// Validated QOI-encoded dirty rectangle streamed over `AF_UNIX` (`ADR-0037`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandrhDirtyTile {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub qoi_bytes: Vec<u8>,
}

impl Drop for MandrhDirtyTile {
    fn drop(&mut self) {
        self.qoi_bytes.fill(0);
    }
}

/// Validated frame summary returned by remote `Mandrh` `FramePull` (`0x0DA1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MandrhFrameSummary {
    pub dirty_rect_count: usize,
    pub total_bytes: u64,
    pub frame_seq: u64,
    pub tiles: Vec<MandrhDirtyTile>,
}

/// Maximum dirty rectangles accepted in one `FramePull` reply (`ADR-0037`).
pub const MAX_DIRTY_RECTS_PER_FRAME: usize = 64;
/// Maximum QOI tile width (`1280 px`).
pub const MAX_QOI_TILE_WIDTH: u16 = 1_280;
/// Maximum QOI tile height (`720 px`).
pub const MAX_QOI_TILE_HEIGHT: u16 = 720;
const QOI_HEADER_BYTES: usize = 14;
const QOI_END_MARKER: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];

fn validate_qoi_op_stream(body: &[u8], max_pixels: u64) -> Result<(), DaemonError> {
    if body.is_empty() {
        return Err(DaemonError::Io(
            "Mandrh QOI tile op stream is empty".to_owned(),
        ));
    }
    let mut i = 0usize;
    let mut pixels = 0u64;
    while i < body.len() {
        let op = body[i];
        let (step, add_pixels) = match op {
            0xFE => (4usize, 1u64),
            0xFF => (5usize, 1u64),
            0xC0..=0xFD => (1usize, u64::from((op & 0x3F) + 1)),
            0x80..=0xBF => (2usize, 1u64),
            0x00..=0x7F => (1usize, 1u64),
        };
        let next_i = i
            .checked_add(step)
            .ok_or_else(|| DaemonError::Io("Mandrh QOI op offset overflow".to_owned()))?;
        if next_i > body.len() {
            return Err(DaemonError::Io(
                "Mandrh QOI tile contains truncated op".to_owned(),
            ));
        }
        pixels = pixels
            .checked_add(add_pixels)
            .ok_or_else(|| DaemonError::Io("Mandrh QOI pixel count overflow".to_owned()))?;
        if pixels > max_pixels {
            return Err(DaemonError::Io(
                "Mandrh QOI tile decoded pixels exceed rect dimensions".to_owned(),
            ));
        }
        i = next_i;
    }
    if pixels == 0 {
        return Err(DaemonError::Io(
            "Mandrh QOI tile encodes zero pixels".to_owned(),
        ));
    }
    Ok(())
}

/// Validates QOI magic, big-endian dimensions, channels, end marker, op stream, and viewport bounds.
pub fn validate_qoi_tile_frame(
    tile: &MandrhDirtyTile,
    viewport_w: u32,
    viewport_h: u32,
) -> Result<(), DaemonError> {
    if viewport_w == 0 || viewport_h == 0 {
        return Err(DaemonError::Io(
            "Mandrh QOI viewport dimensions must be positive".to_owned(),
        ));
    }
    if tile.width == 0
        || tile.height == 0
        || tile.width > MAX_QOI_TILE_WIDTH
        || tile.height > MAX_QOI_TILE_HEIGHT
    {
        return Err(DaemonError::Io(
            "Mandrh QOI tile dimensions out of bounds".to_owned(),
        ));
    }
    let end_x = u32::from(tile.x).saturating_add(u32::from(tile.width));
    let end_y = u32::from(tile.y).saturating_add(u32::from(tile.height));
    if end_x > viewport_w || end_y > viewport_h {
        return Err(DaemonError::Io(
            "Mandrh QOI tile rect exceeds viewport bounds".to_owned(),
        ));
    }
    let qoi = &tile.qoi_bytes;
    if qoi.len() > MAX_MANDRH_RPC_PAYLOAD_BYTES {
        return Err(DaemonError::Io(
            "Mandrh QOI tile payload exceeds 64 KiB".to_owned(),
        ));
    }
    if qoi.len() < QOI_HEADER_BYTES + 1 + QOI_END_MARKER.len() {
        return Err(DaemonError::Io(
            "Mandrh QOI tile buffer truncated".to_owned(),
        ));
    }
    if &qoi[0..4] != b"qoif" {
        return Err(DaemonError::Io("Mandrh QOI tile invalid magic".to_owned()));
    }
    let qw = u32::from_be_bytes([qoi[4], qoi[5], qoi[6], qoi[7]]);
    let qh = u32::from_be_bytes([qoi[8], qoi[9], qoi[10], qoi[11]]);
    if qw != u32::from(tile.width) || qh != u32::from(tile.height) {
        return Err(DaemonError::Io(
            "Mandrh QOI header dimensions do not match rect".to_owned(),
        ));
    }
    if !(3..=4).contains(&qoi[12]) || qoi[13] > 1 {
        return Err(DaemonError::Io(
            "Mandrh QOI tile header channels or colorspace invalid".to_owned(),
        ));
    }
    if !qoi.ends_with(&QOI_END_MARKER) {
        return Err(DaemonError::Io(
            "Mandrh QOI tile missing end marker".to_owned(),
        ));
    }
    let body = &qoi[QOI_HEADER_BYTES..qoi.len() - QOI_END_MARKER.len()];
    let max_pixels = u64::from(tile.width) * u64::from(tile.height);
    validate_qoi_op_stream(body, max_pixels)?;
    Ok(())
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
pub fn validate_mandrh_attest_tlv(
    frame: &[u8; MANDRH_ATTEST_TLV_BYTES],
) -> Result<(), DaemonError> {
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

    fn read_session_summary_sid(&mut self) -> Result<String, DaemonError> {
        let sid = self.read_len_str()?;
        if sid.is_empty() || sid.len() > 64 || sid.chars().any(srx_proto::is_invisible_or_control) {
            return Err(DaemonError::Io(
                "Mandrh viewport reply invalid session_id".to_owned(),
            ));
        }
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
        Ok(sid)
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

/// Decodes and validates a `FramePull` (`0x0DA1`) reply payload including QOI dirty-rect tiles.
pub fn decode_pull_reply(
    payload: &[u8],
    viewport_w: u32,
    viewport_h: u32,
) -> Result<MandrhFrameSummary, DaemonError> {
    decode_pull_reply_for_session(payload, None, viewport_w, viewport_h)
}

/// Decodes and validates a `FramePull` (`0x0DA1`) reply payload and binds session IDs.
pub fn decode_pull_reply_for_session(
    payload: &[u8],
    expected_session_id: Option<&str>,
    viewport_w: u32,
    viewport_h: u32,
) -> Result<MandrhFrameSummary, DaemonError> {
    let mut r = WireReader::new(payload);
    let summary_sid = r.read_session_summary_sid()?;
    let frame_sid = r.read_len_str()?;
    if summary_sid != frame_sid {
        return Err(DaemonError::Io(
            "Mandrh FramePull summary and frame session_id mismatch".to_owned(),
        ));
    }
    if let Some(expected) = expected_session_id
        && summary_sid != expected
    {
        return Err(DaemonError::Io(
            "Mandrh FramePull session_id does not match requested session".to_owned(),
        ));
    }
    let frame_seq = r.read_u64()?;
    let dirty_rect_count = usize::try_from(r.read_u32()?)
        .map_err(|_| DaemonError::Io("Mandrh FramePull dirty_rect_count overflow".to_owned()))?;
    let total_bytes = r.read_u64()?;
    let _vsock_chunks = r.read_u32()?;
    let tile_count = usize::from(r.read_u16()?);
    if tile_count > MAX_DIRTY_RECTS_PER_FRAME || tile_count != dirty_rect_count {
        return Err(DaemonError::Io(
            "Mandrh FramePull tile_count invalid or mismatches dirty_rect_count".to_owned(),
        ));
    }
    let mut tiles = Vec::with_capacity(tile_count);
    let mut sum_bytes = 0u64;
    for _ in 0..tile_count {
        let x = r.read_u16()?;
        let y = r.read_u16()?;
        let width = r.read_u16()?;
        let height = r.read_u16()?;
        let qoi_len = usize::try_from(r.read_u32()?)
            .map_err(|_| DaemonError::Io("Mandrh QOI tile length overflow".to_owned()))?;
        if qoi_len > MAX_MANDRH_RPC_PAYLOAD_BYTES {
            return Err(DaemonError::Io(
                "Mandrh QOI tile payload exceeds 64 KiB".to_owned(),
            ));
        }
        let qoi_bytes = r.take(qoi_len)?.to_vec();
        let tile = MandrhDirtyTile {
            x,
            y,
            width,
            height,
            qoi_bytes,
        };
        validate_qoi_tile_frame(&tile, viewport_w, viewport_h)?;
        sum_bytes = sum_bytes
            .checked_add(tile.qoi_bytes.len() as u64)
            .ok_or_else(|| DaemonError::Io("Mandrh FramePull byte sum overflow".to_owned()))?;
        if sum_bytes > MAX_MANDRH_RPC_PAYLOAD_BYTES as u64 {
            return Err(DaemonError::Io(
                "Mandrh FramePull cumulative tile bytes exceed 64 KiB".to_owned(),
            ));
        }
        tiles.push(tile);
    }
    if sum_bytes != total_bytes {
        return Err(DaemonError::Io(
            "Mandrh FramePull tile byte sum mismatches total_bytes".to_owned(),
        ));
    }
    r.finish()?;
    Ok(MandrhFrameSummary {
        dirty_rect_count,
        total_bytes,
        frame_seq,
        tiles,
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

    fn minimal_qoi(width: u16, height: u16) -> Vec<u8> {
        let mut out = Vec::with_capacity(23);
        out.extend_from_slice(b"qoif");
        out.extend_from_slice(&u32::from(width).to_be_bytes());
        out.extend_from_slice(&u32::from(height).to_be_bytes());
        out.push(4);
        out.push(0);
        out.push(0xC0); // QOI_OP_RUN length 1
        out.extend_from_slice(&QOI_END_MARKER);
        out
    }

    fn build_pull_reply_payload(tile: &MandrhDirtyTile, claimed_total: u64) -> Vec<u8> {
        let mut out = Vec::new();
        // session summary
        push_len_str(&mut out, "vp-1").unwrap_or_else(|e| panic!("sid: {e}"));
        push_len_str(&mut out, "https://x.invalid").unwrap_or_else(|e| panic!("orig: {e}"));
        out.extend_from_slice(&1280u16.to_le_bytes());
        out.extend_from_slice(&720u16.to_le_bytes());
        out.push(15);
        out.extend_from_slice(&1u64.to_le_bytes());
        out.push(0); // AgentActive
        out.push(1); // MeasuredBoot
        // frame summary
        push_len_str(&mut out, "vp-1").unwrap_or_else(|e| panic!("fsid: {e}"));
        out.extend_from_slice(&1u64.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&claimed_total.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
        // tiles
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&tile.x.to_le_bytes());
        out.extend_from_slice(&tile.y.to_le_bytes());
        out.extend_from_slice(&tile.width.to_le_bytes());
        out.extend_from_slice(&tile.height.to_le_bytes());
        out.extend_from_slice(&(tile.qoi_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&tile.qoi_bytes);
        out
    }

    #[test]
    fn validates_and_decodes_qoi_dirty_rect_tiles_fail_closed() {
        let good = MandrhDirtyTile {
            x: 0,
            y: 0,
            width: 16,
            height: 16,
            qoi_bytes: minimal_qoi(16, 16),
        };
        let payload = build_pull_reply_payload(&good, good.qoi_bytes.len() as u64);
        let decoded = decode_pull_reply(&payload, 1280, 720)
            .unwrap_or_else(|e| panic!("decode valid tile: {e}"));
        assert_eq!(decoded.dirty_rect_count, 1);
        assert_eq!(decoded.tiles.len(), 1);
        assert_eq!(decoded.total_bytes, good.qoi_bytes.len() as u64);

        // Reject bad magic.
        let mut bad_magic = good.clone();
        bad_magic.qoi_bytes[0] = b'X';
        assert!(validate_qoi_tile_frame(&bad_magic, 1280, 720).is_err());

        // Reject missing end marker.
        let mut bad_end = good.clone();
        if let Some(last) = bad_end.qoi_bytes.last_mut() {
            *last = 9;
        }
        assert!(validate_qoi_tile_frame(&bad_end, 1280, 720).is_err());

        // Reject header dimension mismatch.
        let mut bad_dim = good.clone();
        bad_dim.qoi_bytes[4..8].copy_from_slice(&32u32.to_be_bytes());
        assert!(validate_qoi_tile_frame(&bad_dim, 1280, 720).is_err());

        // Reject out-of-bounds rect.
        let mut oob = good.clone();
        oob.x = 1270;
        assert!(validate_qoi_tile_frame(&oob, 1280, 720).is_err());

        // Reject total_bytes mismatch.
        let bad_sum = build_pull_reply_payload(&good, (good.qoi_bytes.len() + 1) as u64);
        assert!(decode_pull_reply(&bad_sum, 1280, 720).is_err());

        // Reject empty QOI op stream.
        let mut empty_qoi = Vec::with_capacity(22);
        empty_qoi.extend_from_slice(b"qoif");
        empty_qoi.extend_from_slice(&2u32.to_be_bytes());
        empty_qoi.extend_from_slice(&2u32.to_be_bytes());
        empty_qoi.push(4);
        empty_qoi.push(0);
        empty_qoi.extend_from_slice(&QOI_END_MARKER);
        let empty_tile = MandrhDirtyTile {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
            qoi_bytes: empty_qoi,
        };
        assert!(validate_qoi_tile_frame(&empty_tile, 1280, 720).is_err());

        // Reject truncated QOI_OP_RGB and QOI_OP_LUMA ops.
        let make_2x2 = |ops: &[u8]| {
            let mut out = Vec::new();
            out.extend_from_slice(b"qoif");
            out.extend_from_slice(&2u32.to_be_bytes());
            out.extend_from_slice(&2u32.to_be_bytes());
            out.push(4);
            out.push(0);
            out.extend_from_slice(ops);
            out.extend_from_slice(&QOI_END_MARKER);
            MandrhDirtyTile {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                qoi_bytes: out,
            }
        };
        assert!(validate_qoi_tile_frame(&make_2x2(&[0xFE, 1, 2]), 1280, 720).is_err());
        assert!(validate_qoi_tile_frame(&make_2x2(&[0x80]), 1280, 720).is_err());

        // Reject QOI decompression bomb (run of 62 pixels in 2x2 = 4-pixel tile).
        assert!(validate_qoi_tile_frame(&make_2x2(&[0xFD]), 1280, 720).is_err());

        // Reject oversized tile passed directly to validate_qoi_tile_frame.
        let mut huge = good.clone();
        huge.qoi_bytes = vec![0u8; MAX_MANDRH_RPC_PAYLOAD_BYTES + 1];
        assert!(validate_qoi_tile_frame(&huge, 1280, 720).is_err());

        // Reject cross-session expected_session_id and internal summary/frame mismatch.
        assert!(decode_pull_reply_for_session(&payload, Some("vp-other"), 1280, 720).is_err());
        assert!(decode_pull_reply_for_session(&payload, Some("vp-1"), 1280, 720).is_ok());

        let mut mismatch = Vec::new();
        push_len_str(&mut mismatch, "vp-1").unwrap_or_else(|e| panic!("sid: {e}"));
        push_len_str(&mut mismatch, "https://x.invalid").unwrap_or_else(|e| panic!("orig: {e}"));
        mismatch.extend_from_slice(&1280u16.to_le_bytes());
        mismatch.extend_from_slice(&720u16.to_le_bytes());
        mismatch.push(15);
        mismatch.extend_from_slice(&1u64.to_le_bytes());
        mismatch.push(0);
        mismatch.push(1);
        push_len_str(&mut mismatch, "vp-2").unwrap_or_else(|e| panic!("fsid: {e}"));
        mismatch.extend_from_slice(&1u64.to_le_bytes());
        mismatch.extend_from_slice(&0u32.to_le_bytes());
        mismatch.extend_from_slice(&0u64.to_le_bytes());
        mismatch.extend_from_slice(&0u32.to_le_bytes());
        mismatch.extend_from_slice(&0u16.to_le_bytes());
        assert!(decode_pull_reply_for_session(&mismatch, Some("vp-1"), 1280, 720).is_err());
    }
}
