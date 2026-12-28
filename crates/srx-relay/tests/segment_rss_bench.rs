#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Burst-load RSS benchmark and regression guard for `srx-relay` `0600` segments (`ADR-0036`).
//!
//! Deposits `1,024 × 64 KiB` (`64.0 MiB` ciphertext across `4` recipients × `256` envelopes),
//! reloads cold from disk, drains in batched `peek(16)` + `ack` cycles, and asserts peak RSS
//! stays strictly below the `40 MiB` `ADR-0036` Exit Trigger budget.

use srx_relay::{
    BlindMailboxEnvelope, MAX_MAILBOX_GLOBAL_BYTES, MAX_MAILBOX_PER_RECIPIENT_V3,
    SegmentedMailboxStore,
};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const RECIPIENTS: usize = 4;
const ENVELOPES_PER_RECIPIENT: usize = MAX_MAILBOX_PER_RECIPIENT_V3; // 256
const TOTAL_ENVELOPES: usize = RECIPIENTS * ENVELOPES_PER_RECIPIENT; // 1,024
const PADDED_BYTES: usize = 65_536; // 64 KiB MAILBOX_PAD_LARGE_BYTES
const MAX_RSS_BUDGET_MIB: f64 = 40.0;
const MAX_COMPACT_DISK_BYTES: u64 = 72 * 1024 * 1024;
const ONE_DAY_NS: i64 = 86_400 * 1_000_000_000;

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn temp_dir() -> TempDirGuard {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("srx-relay-rss-{}-{nanos}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    TempDirGuard(dir)
}

fn sample_rss_mib() -> f64 {
    srx_sys::detect_self_rss_bytes()
        .map(|b| (b as f64) / (1024.0 * 1024.0))
        .unwrap_or(0.0)
}

#[test]
fn adr0036_burst_load_segment_rss_stays_under_40_mib() {
    let dir = temp_dir();
    let now = 2_000_000_000_000_000_000i64;
    let sender = [0xAAu8; 32];
    let net_payload = vec![0x5Bu8; 60 * 1024];

    let rss_start = sample_rss_mib();
    let mut peak_rss = rss_start;

    // Phase 1: Deposit 1,024 x 64 KiB = 64 MiB of padded envelopes across 4 recipients.
    let mut store = SegmentedMailboxStore::open(&dir.0, MAX_MAILBOX_GLOBAL_BYTES, now)
        .unwrap_or_else(|e| panic!("open store: {e}"));
    let t_dep = Instant::now();
    for r in 0..RECIPIENTS {
        let mut recipient = [0u8; 32];
        recipient[0] = (r + 1) as u8;
        recipient[31] = 0xE1;
        for i in 0..ENVELOPES_PER_RECIPIENT {
            let mut env_id = [0u8; 16];
            env_id[0..4].copy_from_slice(&(r as u32).to_le_bytes());
            env_id[4..8].copy_from_slice(&(i as u32).to_le_bytes());
            env_id[15] = 0x42;
            let env = BlindMailboxEnvelope::new_padded(
                env_id,
                recipient,
                sender,
                now + ONE_DAY_NS * 14,
                &net_payload,
            )
            .unwrap_or_else(|e| panic!("new_padded: {e}"));
            assert_eq!(env.mls_ciphertext.len(), PADDED_BYTES);
            let _ = store
                .deposit(env, now)
                .unwrap_or_else(|e| panic!("deposit ({r},{i}): {e}"));
        }
    }
    let deposit_ms = t_dep.elapsed().as_millis();
    let disk_bytes = store.disk_bytes();
    let rss_after_deposit = sample_rss_mib();
    peak_rss = peak_rss.max(rss_after_deposit);
    assert_eq!(store.pending_count(), TOTAL_ENVELOPES);
    assert!(
        disk_bytes < MAX_COMPACT_DISK_BYTES,
        "SRXMBX2 disk footprint too large: {disk_bytes} bytes"
    );
    drop(store);

    // Verify 0600 file permissions on every segment file on Unix.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for entry in std::fs::read_dir(&dir.0).unwrap_or_else(|e| panic!("read_dir: {e}")) {
            let entry = entry.unwrap_or_else(|e| panic!("entry: {e}"));
            let mode = entry
                .metadata()
                .unwrap_or_else(|e| panic!("meta: {e}"))
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600, "segment file must stay 0600");
        }
    }

    // Phase 2: Cold reload from disk into offset index (must not pull 64 MiB into RAM).
    let t_rel = Instant::now();
    let mut reloaded = SegmentedMailboxStore::open(&dir.0, MAX_MAILBOX_GLOBAL_BYTES, now)
        .unwrap_or_else(|e| panic!("reload store: {e}"));
    let reload_ms = t_rel.elapsed().as_millis();
    let rss_after_reload = sample_rss_mib();
    peak_rss = peak_rss.max(rss_after_reload);
    assert_eq!(reloaded.pending_count(), TOTAL_ENVELOPES);

    // Phase 3: Batched peek(16) + ack drain verifying every envelope length and draining to 0.
    let t_dr = Instant::now();
    let mut drained = 0usize;
    for r in 0..RECIPIENTS {
        let mut recipient = [0u8; 32];
        recipient[0] = (r + 1) as u8;
        recipient[31] = 0xE1;
        loop {
            let batch = reloaded.peek(recipient, 0, 16, now);
            if batch.is_empty() {
                break;
            }
            let mut ids = Vec::with_capacity(batch.len());
            for item in &batch {
                assert_eq!(item.envelope.mls_ciphertext.len(), PADDED_BYTES);
                ids.push(item.envelope.envelope_id);
            }
            let acked = reloaded
                .ack(recipient, &ids, now)
                .unwrap_or_else(|e| panic!("ack batch: {e}"));
            assert_eq!(acked, batch.len());
            drained = drained.saturating_add(acked);
        }
    }
    let drain_ms = t_dr.elapsed().as_millis();
    let rss_after_drain = sample_rss_mib();
    peak_rss = peak_rss.max(rss_after_drain);
    assert_eq!(drained, TOTAL_ENVELOPES);
    assert_eq!(reloaded.pending_count(), 0);

    let disk_mib = (disk_bytes as f64) / (1024.0 * 1024.0);
    println!(
        "BENCH srx-relay segments | envelopes={TOTAL_ENVELOPES} ciphertext_mib=64.00 disk_mib={disk_mib:.2} rss_start_mib={rss_start:.2} rss_deposit_mib={rss_after_deposit:.2} rss_reload_mib={rss_after_reload:.2} rss_drain_mib={rss_after_drain:.2} peak_rss_mib={peak_rss:.2} deposit_ms={deposit_ms} reload_ms={reload_ms} drain_ms={drain_ms}"
    );
    assert!(
        peak_rss < MAX_RSS_BUDGET_MIB,
        "ADR-0036 Exit Trigger breached: peak_rss_mib={peak_rss:.2} >= {MAX_RSS_BUDGET_MIB:.1}"
    );
}
