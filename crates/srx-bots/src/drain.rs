//! Pure-Rust HTTP/1.1 two-phase `peek`/`ack` drain loop from `srx-relay` into `srx-bots`
//! profile spaces and optional `srxd` routine dispatch over `client.sock`.

use crate::profile_space::ProfileSpaceHandle;
use crate::routine::begin_step_intent;
use crate::webhook::{
    PeekedMailboxItem, RelayWebhookDrainer, VerifiedWebhook, decode_peeked_mailbox_envelope,
};
use crate::{BotError, hex_decode, hex_encode, is_invisible_format};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;
use uuid::Uuid;

/// Hard maximum HTTP response size read from `srx-relay` (`4 MiB`).
pub const MAX_DRAIN_HTTP_RESPONSE_BYTES: usize = 4 * 1024 * 1024;
/// Default number of mailbox envelopes requested per `peek` batch.
pub const DEFAULT_DRAIN_BATCH_LIMIT: usize = 64;
/// Maximum number of `peek` batches processed in one [`drain_relay_to_profile`] invocation.
pub const MAX_DRAIN_BATCHES: usize = 64;
const HTTP_IO_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_PREVIEW_BYTES: usize = 256;
const MAX_BEARER_TOKEN_BYTES: usize = 512;

/// Configuration for one live HTTP `peek`/`ack` drain run against `srx-relay`.
#[derive(Debug, Clone)]
pub struct RelayHttpDrainConfig {
    pub relay_addr: String,
    pub bearer_token: String,
    pub recipient_node_id: [u8; 32],
    pub batch_limit: usize,
    pub max_batches: usize,
    pub allow_remote: bool,
    pub daemon_state_dir: Option<PathBuf>,
}

/// Summary of one verified webhook persisted as a durable step intent (and dispatched to `srxd`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DispatchedRoutineRecord {
    pub intent_id_hex: String,
    pub run_id_hex: String,
    pub daemon_run_id: Option<String>,
    pub daemon_task_id: Option<String>,
    pub nonce: String,
    pub payload_bytes: usize,
}

/// Aggregate report emitted by [`drain_relay_to_profile`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveDrainReport {
    pub batches_processed: usize,
    pub peeked_envelopes: usize,
    pub verified_webhooks: usize,
    pub replayed_envelopes: usize,
    pub rejected_envelopes: usize,
    pub acked_envelopes: usize,
    pub pending_incomplete_manifests: usize,
    pub dispatched_routines: Vec<DispatchedRoutineRecord>,
    pub next_cursor: u64,
}

fn has_unsafe_header_chars(raw: &str) -> bool {
    raw.chars()
        .any(|c| c.is_control() || is_invisible_format(c) || c == '\r' || c == '\n')
}

fn validate_drain_config(
    cfg: &RelayHttpDrainConfig,
) -> Result<(SocketAddr, usize, usize), BotError> {
    if cfg.relay_addr.trim().is_empty() || has_unsafe_header_chars(&cfg.relay_addr) {
        return Err(BotError::InvalidInput(
            "relay_addr must be non-empty without control/CRLF/BiDi chars".to_owned(),
        ));
    }
    if cfg.bearer_token.trim().is_empty()
        || cfg.bearer_token.len() > MAX_BEARER_TOKEN_BYTES
        || cfg.bearer_token != cfg.bearer_token.trim()
        || has_unsafe_header_chars(&cfg.bearer_token)
    {
        return Err(BotError::InvalidInput(
            "bearer_token must be 1..=512 trimmed bytes without control/CRLF/BiDi chars".to_owned(),
        ));
    }
    if cfg.recipient_node_id == [0u8; 32] {
        return Err(BotError::InvalidInput(
            "recipient_node_id must not be all zeros".to_owned(),
        ));
    }
    let addr = match cfg.relay_addr.parse::<SocketAddr>() {
        Ok(sa) => sa,
        Err(_) => cfg
            .relay_addr
            .to_socket_addrs()
            .map_err(|e| BotError::Io(format!("resolve relay_addr '{}': {e}", cfg.relay_addr)))?
            .next()
            .ok_or_else(|| {
                BotError::InvalidInput(format!(
                    "relay_addr '{}' resolved to zero addresses",
                    cfg.relay_addr
                ))
            })?,
    };
    if !addr.ip().is_loopback() && !cfg.allow_remote {
        return Err(BotError::PolicyDenied(
            "non-loopback relay_addr requires --allow-remote".to_owned(),
        ));
    }
    let batch_limit = cfg.batch_limit.clamp(1, 256);
    let max_batches = cfg.max_batches.clamp(1, MAX_DRAIN_BATCHES);
    Ok((addr, batch_limit, max_batches))
}

fn http_post_json(
    addr: SocketAddr,
    host_header: &str,
    path: &str,
    bearer_token: &str,
    body_json: &serde_json::Value,
) -> Result<(u16, serde_json::Value), BotError> {
    let payload = serde_json::to_vec(body_json)
        .map_err(|e| BotError::InvalidInput(format!("encode relay HTTP JSON: {e}")))?;
    let mut stream = TcpStream::connect_timeout(&addr, HTTP_IO_TIMEOUT)
        .map_err(|e| BotError::Io(format!("connect srx-relay {addr}: {e}")))?;
    let _ = stream.set_read_timeout(Some(HTTP_IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(HTTP_IO_TIMEOUT));

    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: {host_header}\r\nAuthorization: Bearer {bearer_token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        payload.len()
    );
    stream
        .write_all(head.as_bytes())
        .map_err(|e| BotError::Io(format!("write srx-relay HTTP head: {e}")))?;
    stream
        .write_all(&payload)
        .map_err(|e| BotError::Io(format!("write srx-relay HTTP body: {e}")))?;
    stream
        .flush()
        .map_err(|e| BotError::Io(format!("flush srx-relay HTTP request: {e}")))?;

    let mut raw = Vec::new();
    let limit = (MAX_DRAIN_HTTP_RESPONSE_BYTES as u64).saturating_add(1);
    stream
        .take(limit)
        .read_to_end(&mut raw)
        .map_err(|e| BotError::Io(format!("read srx-relay HTTP response: {e}")))?;
    if raw.len() > MAX_DRAIN_HTTP_RESPONSE_BYTES {
        return Err(BotError::PayloadTooLarge {
            actual_bytes: raw.len(),
            max_bytes: MAX_DRAIN_HTTP_RESPONSE_BYTES,
        });
    }
    let text = String::from_utf8_lossy(&raw);
    let Some((resp_head, resp_body)) = text.split_once("\r\n\r\n") else {
        return Err(BotError::Io(
            "malformed HTTP response from srx-relay (missing header terminator)".to_owned(),
        ));
    };
    let status = resp_head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| BotError::Io("malformed HTTP status line from srx-relay".to_owned()))?;
    let json = if resp_body.trim().is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_str(resp_body)
            .map_err(|e| BotError::Io(format!("invalid JSON body from srx-relay: {e}")))?
    };
    Ok((status, json))
}

fn sanitize_preview(raw: &[u8], max_bytes: usize) -> String {
    let slice = &raw[..raw.len().min(max_bytes)];
    let lossy = String::from_utf8_lossy(slice);
    let scrubbed = LinearSecretMatcher::new().redact(&lossy).0;
    let mut out = String::with_capacity(scrubbed.len().min(max_bytes));
    for ch in scrubbed.chars() {
        if ch.is_control() || is_invisible_format(ch) {
            continue;
        }
        if out.len() + ch.len_utf8() > max_bytes {
            break;
        }
        out.push(ch);
    }
    out
}

fn decode_hex_fixed<const N: usize>(raw: &str) -> Result<[u8; N], BotError> {
    let bytes = hex_decode(raw)?;
    if bytes.len() != N {
        return Err(BotError::InvalidInput(format!(
            "expected {N} decoded hex bytes, got {}",
            bytes.len()
        )));
    }
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes);
    Ok(out)
}

#[cfg(unix)]
fn dispatch_webhook_to_srxd(
    state_dir: &Path,
    profile_slug: &str,
    verified: &VerifiedWebhook,
) -> Result<(String, String), BotError> {
    use srx_proto::{
        CMD_RUN_CREATE, CMD_TASK_CREATE, LocalRpcClient, RunCreateReq, RunRecord, SocketPlane,
        TaskCreateReq, TaskRecord,
    };

    let sock = state_dir.join("client.sock");
    let mut client = LocalRpcClient::connect(&sock, SocketPlane::Client)
        .map_err(|e| BotError::Io(format!("connect srxd client.sock: {e}")))?;
    let safe_nonce = sanitize_preview(verified.nonce.as_bytes(), 64);
    let preview = sanitize_preview(&verified.body, MAX_PREVIEW_BYTES);
    let body_sha_hex = hex_encode(&Sha256::digest(&verified.body));

    let run_req = RunCreateReq {
        name: format!("bot:{profile_slug}:{safe_nonce}"),
        worktree_id: None,
        max_depth: Some(1),
    };
    let run_body = serde_json::to_vec(&run_req)
        .map_err(|e| BotError::InvalidInput(format!("encode RunCreateReq: {e}")))?;
    let run_raw = client
        .call_raw(CMD_RUN_CREATE, run_body)
        .map_err(|e| BotError::Io(format!("srxd CMD_RUN_CREATE failed: {e}")))?;
    let run: RunRecord = serde_json::from_slice(&run_raw)
        .map_err(|e| BotError::Io(format!("decode RunRecord: {e}")))?;

    let task_req = TaskCreateReq {
        run_id: run.id.clone(),
        title: format!("webhook:{safe_nonce}"),
        spec: format!(
            "trust_rank=UntrustedExternal; bytes={}; sha256={body_sha_hex}; preview={preview}",
            verified.body.len()
        ),
        depends_on: Vec::new(),
    };
    let task_body = serde_json::to_vec(&task_req)
        .map_err(|e| BotError::InvalidInput(format!("encode TaskCreateReq: {e}")))?;
    let task_raw = client
        .call_raw(CMD_TASK_CREATE, task_body)
        .map_err(|e| BotError::Io(format!("srxd CMD_TASK_CREATE failed: {e}")))?;
    let task: TaskRecord = serde_json::from_slice(&task_raw)
        .map_err(|e| BotError::Io(format!("decode TaskRecord: {e}")))?;
    Ok((run.id, task.id))
}

#[cfg(not(unix))]
fn dispatch_webhook_to_srxd(
    _state_dir: &Path,
    _profile_slug: &str,
    _verified: &VerifiedWebhook,
) -> Result<(String, String), BotError> {
    Err(BotError::Io(
        "srxd client.sock routine dispatch requires Unix".to_owned(),
    ))
}

fn webhook_idempotency_key(slug: &str, verified: &VerifiedWebhook) -> [u8; 32] {
    let body_sha = Sha256::digest(&verified.body);
    let mut hasher = Sha256::new();
    hasher.update(b"SRX-WEBHOOK-INTENT-V1\0");
    hasher.update(slug.as_bytes());
    hasher.update(b"\0");
    hasher.update(verified.nonce.as_bytes());
    hasher.update(b"\0");
    hasher.update(body_sha);
    hasher.finalize().into()
}

/// Drains unexpired `BlindMailbox` envelopes from `srx-relay` via two-phase HTTP `peek`/`ack`.
///
/// Durable `bot_step_intents` persistence (plus CAS offload `> 16 KiB`) and optional `srxd`
/// `CMD_RUN_CREATE`/`CMD_TASK_CREATE` dispatch always commit BEFORE `POST /mailbox/ack`.
pub fn drain_relay_to_profile(
    cfg: &RelayHttpDrainConfig,
    handle: &ProfileSpaceHandle,
    cas_subkey: &[u8; 32],
    drainer: &mut RelayWebhookDrainer,
    now_ns: i64,
) -> Result<LiveDrainReport, BotError> {
    let (addr, batch_limit, max_batches) = validate_drain_config(cfg)?;
    let recipient_hex = hex_encode(&cfg.recipient_node_id);
    let mut report = LiveDrainReport::default();
    let mut cursor = 0u64;

    for _ in 0..max_batches {
        let peek_req = serde_json::json!({
            "recipient_node_id_hex": recipient_hex,
            "after_seq": cursor,
            "limit": batch_limit,
        });
        let (status, peek_json) = http_post_json(
            addr,
            &cfg.relay_addr,
            "/api/v1/identity/mailbox/peek",
            &cfg.bearer_token,
            &peek_req,
        )?;
        if status != 200 {
            return Err(BotError::Io(format!(
                "srx-relay mailbox peek returned HTTP {status}: {peek_json}"
            )));
        }
        let envs = peek_json
            .get("envelopes")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| BotError::Io("srx-relay peek missing 'envelopes' array".to_owned()))?;
        if envs.is_empty() {
            break;
        }
        report.batches_processed = report.batches_processed.saturating_add(1);
        report.peeked_envelopes = report.peeked_envelopes.saturating_add(envs.len());

        let mut items: Vec<PeekedMailboxItem> = Vec::with_capacity(envs.len());
        let mut malformed_ids: Vec<[u8; 16]> = Vec::new();
        let mut batch_max_seq = cursor;
        for env in envs {
            let seq = env
                .get("seq")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0);
            batch_max_seq = batch_max_seq.max(seq);
            let Some(id_hex) = env
                .get("envelope_id_hex")
                .and_then(serde_json::Value::as_str)
            else {
                return Err(BotError::Io(
                    "srx-relay peek envelope missing envelope_id_hex".to_owned(),
                ));
            };
            let env_id = decode_hex_fixed::<16>(id_hex)?;
            let Some(ct_hex) = env
                .get("ciphertext_hex")
                .and_then(serde_json::Value::as_str)
            else {
                malformed_ids.push(env_id);
                continue;
            };
            let Ok(ct_bytes) = hex_decode(ct_hex) else {
                malformed_ids.push(env_id);
                continue;
            };
            match decode_peeked_mailbox_envelope(env_id, seq, &ct_bytes) {
                Ok(item) => items.push(item),
                Err(_) => malformed_ids.push(env_id),
            }
        }

        let outcome = drainer.drain_peeked_batch(&items, now_ns)?;
        report.replayed_envelopes = report
            .replayed_envelopes
            .saturating_add(outcome.replayed_envelope_ids.len());
        report.rejected_envelopes = report
            .rejected_envelopes
            .saturating_add(outcome.rejected_envelope_ids.len() + malformed_ids.len());
        report.pending_incomplete_manifests = outcome.pending_incomplete_manifests;

        // Phase 1 commit: persist step intents + CAS offload and optional srxd dispatch BEFORE ack.
        for verified in &outcome.verified {
            let run_id = Uuid::now_v7().into_bytes();
            let idem_key = webhook_idempotency_key(&handle.slug, verified);
            let intent = begin_step_intent(
                &handle.store,
                run_id,
                idem_key,
                false,
                &verified.body,
                &handle.cas_dir,
                cas_subkey,
                now_ns,
            )?;
            let (daemon_run_id, daemon_task_id) = match cfg.daemon_state_dir.as_deref() {
                Some(sd) => {
                    let (rid, tid) = dispatch_webhook_to_srxd(sd, &handle.slug, verified)?;
                    (Some(rid), Some(tid))
                }
                None => (None, None),
            };
            report.verified_webhooks = report.verified_webhooks.saturating_add(1);
            report.dispatched_routines.push(DispatchedRoutineRecord {
                intent_id_hex: hex_encode(&intent.intent_id),
                run_id_hex: hex_encode(&intent.run_id),
                daemon_run_id,
                daemon_task_id,
                nonce: verified.nonce.clone(),
                payload_bytes: verified.body.len(),
            });
        }

        // Phase 2 ack: only after durable intent persistence and optional srxd dispatch succeeded.
        let mut to_ack = outcome.ackable_envelope_ids;
        to_ack.extend(malformed_ids);
        if !to_ack.is_empty() {
            let ack_hex: Vec<String> = to_ack.iter().map(|id| hex_encode(id)).collect();
            let ack_req = serde_json::json!({
                "recipient_node_id_hex": recipient_hex,
                "envelope_ids_hex": ack_hex,
            });
            let (ack_status, ack_json) = http_post_json(
                addr,
                &cfg.relay_addr,
                "/api/v1/identity/mailbox/ack",
                &cfg.bearer_token,
                &ack_req,
            )?;
            if ack_status != 200 {
                return Err(BotError::Io(format!(
                    "srx-relay mailbox ack returned HTTP {ack_status}: {ack_json}"
                )));
            }
            let acked = ack_json
                .get("acked")
                .and_then(serde_json::Value::as_u64)
                .unwrap_or(0) as usize;
            report.acked_envelopes = report.acked_envelopes.saturating_add(acked);
        }

        cursor = outcome.next_cursor.max(batch_max_seq);
        report.next_cursor = cursor;
        if envs.len() < batch_limit {
            break;
        }
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_drain_config_rejects_remote_without_flag_and_crlf_headers() {
        let remote = RelayHttpDrainConfig {
            relay_addr: "203.0.113.10:7840".to_owned(),
            bearer_token: "tok-123".to_owned(),
            recipient_node_id: [0x11u8; 32],
            batch_limit: 16,
            max_batches: 4,
            allow_remote: false,
            daemon_state_dir: None,
        };
        assert!(matches!(
            validate_drain_config(&remote),
            Err(BotError::PolicyDenied(_))
        ));
        assert!(
            validate_drain_config(&RelayHttpDrainConfig {
                allow_remote: true,
                ..remote.clone()
            })
            .is_ok()
        );
        assert!(
            validate_drain_config(&RelayHttpDrainConfig {
                relay_addr: "127.0.0.1:7840".to_owned(),
                bearer_token: "bad\r\ntok".to_owned(),
                ..remote
            })
            .is_err()
        );
    }

    #[test]
    fn sanitize_preview_strips_controls_bidi_and_secrets() {
        let raw = b"hello\x00\x07\xE2\x80\xAE token=sk-1234567890abcdefghijklmnop world";
        let clean = sanitize_preview(raw, 128);
        assert!(!clean.contains('\x07'));
        assert!(!clean.contains('\u{202E}'));
        assert!(!clean.contains("sk-1234567890abcdefghijklmnop"));
        assert!(clean.contains("hello"));
    }
}
