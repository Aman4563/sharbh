#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! End-to-end test pairing `srx-relay`'s zero-SQLite `SegmentedMailboxStore` with `srx-bots`'s
//! two-phase `peek`/`ack` [`RelayWebhookDrainer`] and crash-before-ack restart recovery.

use hmac::{Hmac, Mac};
use sha2::Sha256;
use srx_bots::{
    BotStateStore, PeekedMailboxItem, RelayWebhookDrainer, RelayedWebhookPayload, WebhookConfig,
    WebhookProviderProfile, WebhookVerifier,
};
use srx_relay::{BlindMailboxEnvelope, SegmentedMailboxStore, split_webhook_chunks};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let d = std::env::temp_dir().join(format!("srx-drain-{tag}-{}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap_or_else(|e| panic!("mkdir: {e}"));
    d
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn slack_sig(secret: &[u8], ts: i64, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret).unwrap_or_else(|e| panic!("hmac: {e}"));
    let ts_str = ts.to_string();
    mac.update(b"v0:");
    mac.update(ts_str.as_bytes());
    mac.update(b":");
    mac.update(body);
    format!("v0={}", hex_lower(&mac.finalize().into_bytes()))
}

fn github_sig(secret: &[u8], body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret).unwrap_or_else(|e| panic!("hmac: {e}"));
    mac.update(body);
    format!("sha256={}", hex_lower(&mac.finalize().into_bytes()))
}

#[test]
fn two_phase_peek_ack_handles_chunked_github_slack_crash_recovery_and_forged_dlq() {
    let relay_dir = temp_dir("relay");
    let bot_dir = temp_dir("bot");
    let bot_db_path = bot_dir.join("srx-bots.db");

    let secret = b"super-secret-webhook-signing-key-32b".to_vec();
    let recipient = [0x42u8; 32];
    let sender = [0x99u8; 32];
    let arrival_secs = 1_700_000_000i64;
    let arrival_ns = arrival_secs * 1_000_000_000;
    let expires_ns = arrival_ns + 14 * 24 * 3_600 * 1_000_000_000;

    // 1. Build a 130 KiB GitHub webhook payload split into 3 chunks (60 KiB net max each).
    let gh_body = vec![b'G'; 130 * 1024];
    let gh_delivery = "11111111-2222-3333-4444-555555555555";
    let gh_payload = RelayedWebhookPayload {
        provider: WebhookProviderProfile::GitHub,
        signature_header: github_sig(&secret, &gh_body),
        timestamp_secs: None,
        delivery_key: Some(gh_delivery.to_owned()),
        received_ns: arrival_ns,
        raw_body: gh_body,
    };
    let gh_bytes = serde_json::to_vec(&gh_payload).unwrap_or_else(|e| panic!("ser gh: {e}"));
    let (gh_chunks, gh_manifest) =
        split_webhook_chunks(&gh_bytes).unwrap_or_else(|e| panic!("split gh: {e}"));
    assert_eq!(gh_chunks.len(), 7);

    // 2. Build a single-packet Slack webhook arrived at arrival_secs.
    let slack_body = br#"{"event":{"type":"app_mention","text":"hi"}}"#.to_vec();
    let slack_payload = RelayedWebhookPayload {
        provider: WebhookProviderProfile::Slack,
        signature_header: slack_sig(&secret, arrival_secs - 5, &slack_body),
        timestamp_secs: Some(arrival_secs - 5),
        delivery_key: Some("Ev01SLACK".to_owned()),
        received_ns: arrival_ns,
        raw_body: slack_body,
    };
    let slack_bytes =
        serde_json::to_vec(&slack_payload).unwrap_or_else(|e| panic!("ser slack: {e}"));

    // 3. Build a forged Slack webhook (must DLQ without consuming valid replay slots).
    let forged_payload = RelayedWebhookPayload {
        provider: WebhookProviderProfile::Slack,
        signature_header: format!("v0={}", "00".repeat(32)),
        timestamp_secs: Some(arrival_secs - 5),
        delivery_key: Some("Ev01FORGED".to_owned()),
        received_ns: arrival_ns,
        raw_body: br#"{"event":"forged"}"#.to_vec(),
    };
    let forged_bytes =
        serde_json::to_vec(&forged_payload).unwrap_or_else(|e| panic!("ser forged: {e}"));

    type ChunkMeta = (Option<[u8; 32]>, Option<u8>, Option<u8>, Vec<u8>);
    // Deposit into zero-SQLite 0600 SegmentedMailboxStore and track chunk metadata.
    let mut chunk_meta: BTreeMap<[u8; 16], ChunkMeta> = BTreeMap::new();
    {
        let mut relay = SegmentedMailboxStore::open(&relay_dir, 64 * 1024 * 1024, arrival_ns)
            .unwrap_or_else(|e| panic!("open relay: {e}"));
        for (idx, chunk) in gh_chunks.iter().enumerate() {
            let env_id = [0x10 + idx as u8; 16];
            let env =
                BlindMailboxEnvelope::new_padded(env_id, recipient, sender, expires_ns, chunk)
                    .unwrap_or_else(|e| panic!("pad gh chunk: {e}"));
            relay
                .deposit(env, arrival_ns)
                .unwrap_or_else(|e| panic!("deposit gh chunk: {e}"));
            chunk_meta.insert(
                env_id,
                (
                    Some(gh_manifest),
                    Some(idx as u8),
                    Some(gh_chunks.len() as u8),
                    chunk.clone(),
                ),
            );
        }
        let slack_id = [0x20; 16];
        relay
            .deposit(
                BlindMailboxEnvelope::new_padded(
                    slack_id,
                    recipient,
                    sender,
                    expires_ns,
                    &slack_bytes,
                )
                .unwrap_or_else(|e| panic!("pad slack: {e}")),
                arrival_ns,
            )
            .unwrap_or_else(|e| panic!("deposit slack: {e}"));
        chunk_meta.insert(slack_id, (None, None, None, slack_bytes.clone()));

        let forged_id = [0x30; 16];
        relay
            .deposit(
                BlindMailboxEnvelope::new_padded(
                    forged_id,
                    recipient,
                    sender,
                    expires_ns,
                    &forged_bytes,
                )
                .unwrap_or_else(|e| panic!("pad forged: {e}")),
                arrival_ns,
            )
            .unwrap_or_else(|e| panic!("deposit forged: {e}"));
        chunk_meta.insert(forged_id, (None, None, None, forged_bytes.clone()));
    }

    // Drain batch #1 (host wakes up 5 days later), then simulate CRASH before calling relay.ack.
    let wake_ns = arrival_ns + 5 * 24 * 3_600 * 1_000_000_000;
    {
        let mut relay = SegmentedMailboxStore::open(&relay_dir, 64 * 1024 * 1024, wake_ns)
            .unwrap_or_else(|e| panic!("reopen relay: {e}"));
        let peeked = relay.peek(recipient, 0, 16, wake_ns);
        assert_eq!(peeked.len(), 9);
        let items: Vec<PeekedMailboxItem> = peeked
            .iter()
            .map(|p| {
                let (m, i, c, pt) = chunk_meta
                    .get(&p.envelope.envelope_id)
                    .cloned()
                    .unwrap_or_else(|| panic!("missing meta"));
                PeekedMailboxItem {
                    envelope_id: p.envelope.envelope_id,
                    seq: p.seq,
                    manifest_sha256: m,
                    chunk_index: i,
                    chunk_count: c,
                    plaintext_bytes: pt,
                }
            })
            .collect();

        let store = Arc::new(
            BotStateStore::open(&bot_db_path).unwrap_or_else(|e| panic!("open bot db: {e}")),
        );
        let mut cfg = WebhookConfig::new(secret.clone()).unwrap_or_else(|e| panic!("cfg: {e}"));
        cfg.max_body_bytes = 1024 * 1024;
        let mut drainer =
            RelayWebhookDrainer::new(WebhookVerifier::with_state_store(cfg, Arc::clone(&store)));
        let outcome = drainer
            .drain_peeked_batch(&items, wake_ns)
            .unwrap_or_else(|e| panic!("drain 1: {e}"));
        assert_eq!(outcome.verified.len(), 2);
        assert_eq!(outcome.rejected_envelope_ids, vec![[0x30; 16]]);
        assert_eq!(outcome.ackable_envelope_ids.len(), 9);
        assert_eq!(outcome.pending_incomplete_manifests, 0);
        // Simulate crash here: DO NOT call relay.ack!
        let dlq = store
            .list_webhook_dlq(10)
            .unwrap_or_else(|e| panic!("dlq: {e}"));
        assert_eq!(dlq.len(), 1);
    }

    // Drain batch #2 after crash restart: all 8 valid envelopes replay cleanly, zero dupes!
    {
        let mut relay = SegmentedMailboxStore::open(&relay_dir, 64 * 1024 * 1024, wake_ns + 1_000)
            .unwrap_or_else(|e| panic!("reopen relay 2: {e}"));
        let peeked = relay.peek(recipient, 0, 16, wake_ns + 1_000);
        assert_eq!(peeked.len(), 9);
        let items: Vec<PeekedMailboxItem> = peeked
            .iter()
            .map(|p| {
                let (m, i, c, pt) = chunk_meta
                    .get(&p.envelope.envelope_id)
                    .cloned()
                    .unwrap_or_else(|| panic!("missing meta"));
                PeekedMailboxItem {
                    envelope_id: p.envelope.envelope_id,
                    seq: p.seq,
                    manifest_sha256: m,
                    chunk_index: i,
                    chunk_count: c,
                    plaintext_bytes: pt,
                }
            })
            .collect();

        let store = Arc::new(
            BotStateStore::open(&bot_db_path).unwrap_or_else(|e| panic!("reopen bot db: {e}")),
        );
        let mut cfg = WebhookConfig::new(secret).unwrap_or_else(|e| panic!("cfg: {e}"));
        cfg.max_body_bytes = 1024 * 1024;
        let mut drainer = RelayWebhookDrainer::new(WebhookVerifier::with_state_store(cfg, store));
        let outcome = drainer
            .drain_peeked_batch(&items, wake_ns + 1_000)
            .unwrap_or_else(|e| panic!("drain 2: {e}"));
        assert!(outcome.verified.is_empty());
        assert_eq!(outcome.replayed_envelope_ids.len(), 8);
        assert_eq!(outcome.rejected_envelope_ids, vec![[0x30; 16]]);
        assert_eq!(outcome.ackable_envelope_ids.len(), 9);

        let acked = relay
            .ack(recipient, &outcome.ackable_envelope_ids, wake_ns + 2_000)
            .unwrap_or_else(|e| panic!("ack: {e}"));
        assert_eq!(acked, 9);
        assert!(relay.peek(recipient, 0, 16, wake_ns + 3_000).is_empty());
    }

    let _ = std::fs::remove_dir_all(&relay_dir);
    let _ = std::fs::remove_dir_all(&bot_dir);
}
