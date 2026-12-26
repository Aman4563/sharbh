#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Pure-Rust CLI commands for interactive Client-plane `Code Mode` (`srx ptc`).

use crate::{default_state_dir, print_or_json};
use clap::Subcommand;
use srx_proto::ptc::{
    CMD_PTC_CANCEL, CMD_PTC_READ_SPAN, CMD_PTC_RESUME, CMD_PTC_ROLLBACK, CMD_PTC_STATUS,
    PtcCancelReq, PtcReadSpanRep, PtcReadSpanReq, PtcResumeReq, PtcRollbackRep, PtcRollbackReq,
    PtcRunRep, PtcStatusRep, PtcStatusReq, TurnRollbackHandle,
};
use srx_proto::{SessionId, SocketPlane};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const MAX_ROLLBACK_HANDLE_FILE_BYTES: u64 = 256 * 1024;

/// CLI subcommands under `srx ptc`.
#[derive(Debug, Subcommand)]
pub enum PtcAction {
    /// Query live PTC worker count and resource meters via srxd.
    Status {
        #[arg(long)]
        exec_id: Option<u64>,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Cancel an active PTC execution via srxd.
    Cancel {
        exec_id: u64,
        /// 32-hex-character session ID.
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Resume (approve or deny) a suspended v0.2.0 PTC checkpoint via srxd.
    Resume {
        /// 32-hex-character checkpoint ID.
        #[arg(long)]
        checkpoint_id: String,
        /// 32-hex-character session ID.
        #[arg(long)]
        session_id: String,
        /// 64-hex-character single-use approval nonce.
        #[arg(long)]
        approval_nonce: String,
        /// Deny instead of approving the suspended call.
        #[arg(long)]
        deny: bool,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Roll back workspace edits recorded in a TurnRollbackHandle JSON payload or `@file`.
    Rollback {
        /// Inline TurnRollbackHandle JSON or `@path/to/handle.json`.
        #[arg(long)]
        handle_json: String,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Read a bounded, secret-scrubbed slice of a spilled PTC CAS output slot.
    ReadSpan {
        /// 32-hex-character session ID.
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        exec_id: u64,
        #[arg(long)]
        slot_id: u32,
        #[arg(long, default_value_t = 0)]
        offset: u64,
        #[arg(long, default_value_t = 2_048)]
        max_bytes: u32,
        #[arg(long)]
        state_dir: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
}

fn is_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn sanitize_terminal_text(raw: &str, preserve_newlines: bool) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' => match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']' | 'P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    while let Some(next) = chars.next() {
                        if next == '\x07' || next == '\u{009C}' {
                            break;
                        }
                        if next == '\x1b' && chars.peek() == Some(&'\\') {
                            let _ = chars.next();
                            break;
                        }
                    }
                }
                Some(_) => {
                    for next in chars.by_ref() {
                        if !('\x20'..='\x2F').contains(&next) {
                            break;
                        }
                    }
                }
                None => {}
            },
            '\u{009B}' => {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }
            '\u{0090}' | '\u{0098}' | '\u{009D}' | '\u{009E}' | '\u{009F}' => {
                while let Some(next) = chars.next() {
                    if next == '\x07' || next == '\u{009C}' {
                        break;
                    }
                    if next == '\x1b' && chars.peek() == Some(&'\\') {
                        let _ = chars.next();
                        break;
                    }
                }
            }
            '\n' | '\t' if preserve_newlines => out.push(ch),
            _ if ch.is_control() || is_invisible_or_bidi(ch) => {}
            _ => out.push(ch),
        }
    }
    out
}

fn decode_hex_n<const N: usize>(raw: &str, label: &str) -> Result<[u8; N], String> {
    if raw != raw.trim()
        || raw
            .chars()
            .any(|c| c.is_control() || is_invisible_or_bidi(c))
    {
        return Err(format!(
            "{label} must not contain whitespace, control, or invisible characters"
        ));
    }
    if raw.len() != N * 2 {
        return Err(format!("{label} must be exactly {} hex characters", N * 2));
    }
    let mut out = [0u8; N];
    let bytes = raw.as_bytes();
    for i in 0..N {
        let hi = hex_nibble(bytes[i * 2]).ok_or_else(|| format!("invalid hex in {label}"))?;
        let lo = hex_nibble(bytes[i * 2 + 1]).ok_or_else(|| format!("invalid hex in {label}"))?;
        out[i] = (hi << 4) | lo;
    }
    Ok(out)
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_hex_16(raw: &str, label: &str) -> Result<[u8; 16], String> {
    decode_hex_n::<16>(raw, label)
}

fn decode_hex_32(raw: &str, label: &str) -> Result<[u8; 32], String> {
    decode_hex_n::<32>(raw, label)
}

fn build_resume_req(
    checkpoint_id: &str,
    session_id: &str,
    approval_nonce: &str,
    deny: bool,
) -> Result<PtcResumeReq, String> {
    let req = PtcResumeReq {
        checkpoint_id: decode_hex_16(checkpoint_id, "checkpoint_id")?,
        session_id: SessionId(decode_hex_16(session_id, "session_id")?),
        approval_nonce: decode_hex_32(approval_nonce, "approval_nonce")?,
        approved: !deny,
        approval_receipt: None,
        declassification: None,
    };
    req.validate()?;
    Ok(req)
}

fn build_cancel_req(exec_id: u64, session_id: &str) -> Result<PtcCancelReq, String> {
    if exec_id == 0 {
        return Err("exec_id must be >= 1".to_owned());
    }
    let sid = decode_hex_16(session_id, "session_id")?;
    if sid == [0u8; 16] {
        return Err("session_id must not be all zeros".to_owned());
    }
    Ok(PtcCancelReq {
        exec_id,
        session_id: SessionId(sid),
    })
}

fn parse_rollback_handle_input(raw: &str) -> Result<PtcRollbackReq, String> {
    let json_text = if let Some(path_str) = raw.strip_prefix('@') {
        if path_str.is_empty()
            || path_str.trim() != path_str
            || path_str
                .chars()
                .any(|c| c == '\0' || c.is_control() || is_invisible_or_bidi(c))
            || Path::new(path_str)
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err("invalid rollback handle file path".to_owned());
        }
        let bytes = srx_sys::read_regular_file_capped(
            Path::new(path_str),
            MAX_ROLLBACK_HANDLE_FILE_BYTES,
            "ptc rollback handle",
        )
        .map_err(|e| format!("failed to read rollback handle file: {e}"))?;
        String::from_utf8(bytes)
            .map_err(|e| format!("rollback handle file must be valid UTF-8: {e}"))?
    } else {
        if (raw.len() as u64) > MAX_ROLLBACK_HANDLE_FILE_BYTES {
            return Err(format!(
                "inline rollback handle JSON exceeds {MAX_ROLLBACK_HANDLE_FILE_BYTES} bytes"
            ));
        }
        if raw.as_bytes().contains(&0) {
            return Err("inline rollback handle JSON must not contain NUL bytes".to_owned());
        }
        raw.to_owned()
    };
    let handle: TurnRollbackHandle = serde_json::from_str(&json_text)
        .map_err(|e| format!("invalid TurnRollbackHandle JSON: {e}"))?;
    let req = PtcRollbackReq { handle };
    req.validate()?;
    Ok(req)
}

fn build_read_span_req(
    session_id: &str,
    exec_id: u64,
    slot_id: u32,
    offset: u64,
    max_bytes: u32,
) -> Result<PtcReadSpanReq, String> {
    let req = PtcReadSpanReq {
        session_id: SessionId(decode_hex_16(session_id, "session_id")?),
        exec_id,
        slot_id,
        offset,
        max_bytes,
    };
    req.validate()?;
    Ok(req)
}

#[cfg(unix)]
fn call_postcard<Req, Resp>(
    state_dir: &Path,
    cmd: u16,
    req: &Req,
    label: &str,
) -> Result<Resp, String>
where
    Req: serde::Serialize,
    Resp: for<'de> serde::Deserialize<'de>,
{
    let body = postcard::to_allocvec(req).map_err(|e| format!("encode {label}: {e}"))?;
    let raw = crate::client::rpc_call_postcard_raw(state_dir, SocketPlane::Client, cmd, body)
        .map_err(|e| e.to_string())?;
    let (rep, rest): (Resp, &[u8]) =
        postcard::take_from_bytes(&raw).map_err(|e| format!("decode {label} reply: {e}"))?;
    if !rest.is_empty() {
        return Err(format!("trailing bytes in {label} reply"));
    }
    Ok(rep)
}

#[cfg(not(unix))]
fn call_postcard<Req, Resp>(
    _state_dir: &Path,
    _cmd: u16,
    _req: &Req,
    label: &str,
) -> Result<Resp, String> {
    Err(format!("srx ptc {label} requires Unix local RPC"))
}

fn emit_json_or_text<T: serde::Serialize>(val: &T, json: bool, human: &str) -> Result<(), String> {
    let value = serde_json::to_value(val).map_err(|e| e.to_string())?;
    print_or_json(&value, json, human)
}

/// Executes `srx ptc` subcommands over the `srxd` Client plane.
pub fn cmd_ptc(action: PtcAction) -> Result<ExitCode, String> {
    match action {
        PtcAction::Status {
            exec_id,
            state_dir,
            json,
        } => {
            if exec_id == Some(0) {
                return Err("exec_id must be >= 1".to_owned());
            }
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let rep: PtcStatusRep = call_postcard(
                &dir,
                CMD_PTC_STATUS,
                &PtcStatusReq { exec_id },
                "CMD_PTC_STATUS",
            )?;
            let human = format!(
                "srx ptc status: active={}/{} vm_ops={} host_calls={} peak_heap={}",
                rep.active_workers,
                rep.max_workers,
                rep.vm_ops_used,
                rep.host_calls_used,
                rep.peak_heap_bytes
            );
            emit_json_or_text(&rep, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        PtcAction::Cancel {
            exec_id,
            session_id,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_cancel_req(exec_id, &session_id)?;
            let cancelled: bool = call_postcard(&dir, CMD_PTC_CANCEL, &req, "CMD_PTC_CANCEL")?;
            let human = format!("srx ptc cancel: exec_id={exec_id} cancelled={cancelled}");
            emit_json_or_text(
                &serde_json::json!({ "exec_id": exec_id, "cancelled": cancelled }),
                json,
                &human,
            )?;
            Ok(ExitCode::SUCCESS)
        }
        PtcAction::Resume {
            checkpoint_id,
            session_id,
            approval_nonce,
            deny,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_resume_req(&checkpoint_id, &session_id, &approval_nonce, deny)?;
            let rep: PtcRunRep = call_postcard(&dir, CMD_PTC_RESUME, &req, "CMD_PTC_RESUME")?;
            let human = format!(
                "srx ptc resume: exec_id={} outcome={:?} wall_ms={} host_calls={}",
                rep.trace.exec_id, rep.outcome, rep.trace.wall_ms, rep.trace.host_calls_used
            );
            emit_json_or_text(&rep, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        PtcAction::Rollback {
            handle_json,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = parse_rollback_handle_input(&handle_json)?;
            let rep: PtcRollbackRep =
                call_postcard(&dir, CMD_PTC_ROLLBACK, &req, "CMD_PTC_ROLLBACK")?;
            let safe_paths: Vec<String> = rep
                .rolled_back_paths
                .iter()
                .map(|p| sanitize_terminal_text(p, false))
                .collect();
            let human = format!(
                "srx ptc rollback: exec_id={} restored={} files={}",
                rep.exec_id,
                rep.rolled_back_paths.len(),
                safe_paths.join(",")
            );
            emit_json_or_text(&rep, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
        PtcAction::ReadSpan {
            session_id,
            exec_id,
            slot_id,
            offset,
            max_bytes,
            state_dir,
            json,
        } => {
            let dir = state_dir.unwrap_or_else(default_state_dir);
            let req = build_read_span_req(&session_id, exec_id, slot_id, offset, max_bytes)?;
            let rep: PtcReadSpanRep =
                call_postcard(&dir, CMD_PTC_READ_SPAN, &req, "CMD_PTC_READ_SPAN")?;
            let safe_data = sanitize_terminal_text(&rep.data_utf8, true);
            let human = format!(
                "srx ptc read-span: exec_id={} slot_id={} offset={} total={} eof={}\n{safe_data}",
                rep.exec_id, rep.slot_id, rep.offset, rep.total_bytes, rep.eof
            );
            emit_json_or_text(&rep, json, &human)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_decoders_and_resume_req_validation() {
        assert_eq!(
            decode_hex_16("0102030405060708090a0b0c0d0e0f10", "id").ok(),
            Some([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16])
        );
        assert!(decode_hex_16("0102", "id").is_err());
        assert!(decode_hex_16("zz02030405060708090a0b0c0d0e0f10", "id").is_err());
        assert!(decode_hex_32(&"aa".repeat(32), "nonce").is_ok());
        assert!(decode_hex_32(&"aa".repeat(31), "nonce").is_err());

        let req = build_resume_req(&"11".repeat(16), &"22".repeat(16), &"33".repeat(32), true)
            .unwrap_or_else(|e| panic!("resume req: {e}"));
        assert!(!req.approved);
        assert!(
            build_resume_req(&"00".repeat(16), &"22".repeat(16), &"33".repeat(32), false).is_err()
        );
    }

    #[test]
    fn parse_rollback_handle_supports_inline_file_and_rejects_symlinks() {
        let json = serde_json::to_string(&TurnRollbackHandle {
            exec_id: 7,
            session_id: SessionId([1u8; 16]),
            entries: vec![srx_proto::ptc::PtcPreimageEntry {
                rel_path: "src/lib.rs".to_owned(),
                pre_digest: None,
                post_digest: None,
            }],
        })
        .unwrap_or_else(|e| panic!("encode handle: {e}"));
        assert!(parse_rollback_handle_input(&json).is_ok());

        let base = std::env::temp_dir().join(format!("srx-ptc-cli-{}", uuid::Uuid::now_v7()));
        std::fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir: {e}"));
        let file = base.join("handle.json");
        std::fs::write(&file, &json).unwrap_or_else(|e| panic!("write: {e}"));
        let at_arg = format!("@{}", file.display());
        assert!(parse_rollback_handle_input(&at_arg).is_ok());

        #[cfg(unix)]
        {
            let link = base.join("handle-link.json");
            std::os::unix::fs::symlink(&file, &link).unwrap_or_else(|e| panic!("symlink: {e}"));
            let link_arg = format!("@{}", link.display());
            assert!(parse_rollback_handle_input(&link_arg).is_err());
        }

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn read_span_req_enforces_bounds() {
        assert!(build_read_span_req(&"11".repeat(16), 5, 2, 0, 2048).is_ok());
        assert!(build_read_span_req(&"11".repeat(16), 5, 2, 0, 0).is_err());
        assert!(build_read_span_req(&"11".repeat(16), 5, 2, 0, 64 * 1024).is_err());
        assert!(build_read_span_req(&"11".repeat(16), 0, 2, 0, 64).is_err());
        assert!(build_read_span_req(&"11".repeat(16), 5, 0, 0, 64).is_err());
    }

    #[test]
    fn batch_ay_hardens_inline_caps_cancel_validation_and_terminal_sanitization() {
        let oversized = "a".repeat((MAX_ROLLBACK_HANDLE_FILE_BYTES as usize) + 1);
        assert!(parse_rollback_handle_input(&oversized).is_err());
        assert!(parse_rollback_handle_input("{\"a\":\"\0\"}").is_err());
        assert!(parse_rollback_handle_input("@").is_err());
        assert!(parse_rollback_handle_input("@../escape.json").is_err());

        assert!(build_cancel_req(0, &"11".repeat(16)).is_err());
        assert!(build_cancel_req(1, &"00".repeat(16)).is_err());
        assert!(build_cancel_req(1, &"11".repeat(16)).is_ok());

        let hostile = "ok\x1b[31m\x1b]52;c;abcd\x07\u{009B}32m\u{202E}\u{E0041}\nline2";
        assert_eq!(sanitize_terminal_text(hostile, true), "ok\nline2");
        assert_eq!(sanitize_terminal_text(hostile, false), "okline2");
    }
}
