//! Per-Space SQLite WAL store for `srx-spaces.db` (`ADR-0036`).
//!
//! Keeps `srx-identity.db` (`v3`), `srx-kernel.db` (`v13`), and `srx-audit.db` (`v1`) unchanged.

use crate::ddl::{
    DbCustodyLock, apply_pragmas, open_db_nofollow, prepare_db_and_sidecars_0600,
    verify_sidecars_0600_lstat,
};
use rusqlite::{Connection, OptionalExtension, params};
use srx_kernel::KernelError;
use srx_kernel::collab::spaces::{DetachedEpochHeader, SpaceDagNode};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Schema version (`PRAGMA user_version`) for `srx-spaces.db` (`ADR-0036`).
pub const SPACES_V1_USER_VERSION: u32 = 1;

/// Non-rewindable `STRICT` DDL for per-Space `srx-spaces.db` (`3` tables, `4` `ABORT` triggers).
pub const SPACES_V1_DDL: &str = r#"
CREATE TABLE IF NOT EXISTS space_dag_nodes (
    space_id TEXT NOT NULL,
    node_hash BLOB PRIMARY KEY CHECK(length(node_hash) = 32),
    author_pk BLOB NOT NULL CHECK(length(author_pk) = 32),
    node_json TEXT NOT NULL,
    created_ns INTEGER NOT NULL
) STRICT;

CREATE TRIGGER IF NOT EXISTS trg_space_dag_nodes_no_update
BEFORE UPDATE ON space_dag_nodes
BEGIN
    SELECT RAISE(ABORT, 'srx-spaces.db space_dag_nodes is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_space_dag_nodes_no_delete
BEFORE DELETE ON space_dag_nodes
BEGIN
    SELECT RAISE(ABORT, 'srx-spaces.db space_dag_nodes is append-only');
END;

CREATE TABLE IF NOT EXISTS space_epoch_headers (
    space_id TEXT NOT NULL,
    epoch INTEGER NOT NULL,
    header_sha256 BLOB NOT NULL CHECK(length(header_sha256) = 32),
    header_json TEXT NOT NULL,
    PRIMARY KEY (space_id, epoch)
) STRICT;

CREATE TRIGGER IF NOT EXISTS trg_space_epoch_headers_no_update
BEFORE UPDATE ON space_epoch_headers
BEGIN
    SELECT RAISE(ABORT, 'srx-spaces.db space_epoch_headers is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_space_epoch_headers_no_delete
BEFORE DELETE ON space_epoch_headers
BEGIN
    SELECT RAISE(ABORT, 'srx-spaces.db space_epoch_headers is append-only');
END;

CREATE TABLE IF NOT EXISTS space_consumed_approval_nonces (
    space_id TEXT NOT NULL,
    request_id BLOB NOT NULL CHECK(length(request_id) = 16),
    action_digest BLOB NOT NULL CHECK(length(action_digest) = 32),
    consumed_ns INTEGER NOT NULL,
    PRIMARY KEY (space_id, request_id)
) STRICT;
"#;

/// Single-writer SQLite WAL store for per-Space `srx-spaces.db` (`0600`, `O_NOFOLLOW`, `DbCustodyLock`).
pub struct SpacesStore {
    conn: Mutex<Connection>,
    path: Option<PathBuf>,
    // Keep last so Rust drops `Connection` before releasing `<db_path>.lock`.
    _custody_lock: Option<DbCustodyLock>,
}

fn validate_space_id_arg(space_id: &str) -> Result<(), KernelError> {
    if space_id.is_empty()
        || space_id.len() > 64
        || space_id
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
    {
        return Err(KernelError::Storage("invalid space_id".to_owned()));
    }
    Ok(())
}

fn epoch_to_i64(epoch: u64) -> Result<i64, KernelError> {
    if epoch == 0 {
        return Err(KernelError::Storage("epoch must be >= 1".to_owned()));
    }
    i64::try_from(epoch).map_err(|_| KernelError::Storage("epoch exceeds i64::MAX".to_owned()))
}

fn ct_eq_slice(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

impl SpacesStore {
    /// Opens or initializes an on-disk `srx-spaces.db` with `O_NOFOLLOW` and mode `0600`.
    pub fn open(path: &Path) -> Result<Self, KernelError> {
        let custody_lock = DbCustodyLock::acquire(path)?;
        prepare_db_and_sidecars_0600(path)?;
        let conn = open_db_nofollow(path)?;
        let store = Self::init(conn, false, Some(path.to_path_buf()), Some(custody_lock))?;
        verify_sidecars_0600_lstat(path)?;
        Ok(store)
    }

    /// Opens an in-memory `srx-spaces.db` for isolated unit tests.
    pub fn open_in_memory() -> Result<Self, KernelError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| KernelError::Storage(format!("open in-memory spaces db: {e}")))?;
        Self::init(conn, true, None, None)
    }

    /// Returns the on-disk path when opened from disk.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    fn init(
        conn: Connection,
        is_memory: bool,
        path: Option<PathBuf>,
        custody_lock: Option<DbCustodyLock>,
    ) -> Result<Self, KernelError> {
        apply_pragmas(&conn, 4_096, is_memory)?;
        let ver: u32 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(|e| KernelError::Storage(format!("read spaces user_version: {e}")))?;
        if ver > SPACES_V1_USER_VERSION {
            return Err(KernelError::Storage(format!(
                "unsupported spaces user_version {ver}; max supported is {SPACES_V1_USER_VERSION}"
            )));
        }
        conn.execute_batch(SPACES_V1_DDL)
            .map_err(|e| KernelError::Storage(format!("apply spaces v1 ddl: {e}")))?;
        if ver == 0 {
            conn.pragma_update(None, "user_version", SPACES_V1_USER_VERSION)
                .map_err(|e| KernelError::Storage(format!("set spaces v1 user_version: {e}")))?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
            path,
            _custody_lock: custody_lock,
        })
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, KernelError> {
        self.conn
            .lock()
            .map_err(|_| KernelError::Storage("spaces db mutex poisoned".to_owned()))
    }

    /// Verifies signature and appends one [`SpaceDagNode`] idempotently into `space_dag_nodes`.
    pub fn append_dag_node(&self, node: &SpaceDagNode) -> Result<(), KernelError> {
        srx_kernel::collab::spaces::verify_space_dag_node(node)
            .map_err(|e| KernelError::Storage(format!("reject invalid space DAG node: {e}")))?;
        let json = serde_json::to_string(node)
            .map_err(|e| KernelError::Storage(format!("serialize space DAG node: {e}")))?;
        let conn = self.lock()?;
        conn.execute(
            "INSERT OR IGNORE INTO space_dag_nodes (space_id, node_hash, author_pk, node_json, created_ns)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                node.space_id,
                node.node_hash.as_slice(),
                node.author_pk.as_slice(),
                json,
                node.created_ns
            ],
        )
        .map_err(|e| KernelError::Storage(format!("append space DAG node: {e}")))?;
        Ok(())
    }

    /// Lists all persisted [`SpaceDagNode`] rows for `space_id` ordered by `(created_ns, node_hash)`.
    pub fn list_dag_nodes(&self, space_id: &str) -> Result<Vec<SpaceDagNode>, KernelError> {
        validate_space_id_arg(space_id)?;
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT node_json FROM space_dag_nodes
                 WHERE space_id = ?1
                 ORDER BY created_ns ASC, node_hash ASC",
            )
            .map_err(|e| KernelError::Storage(format!("prepare list_dag_nodes: {e}")))?;
        let rows = stmt
            .query_map(params![space_id], |r| r.get::<_, String>(0))
            .map_err(|e| KernelError::Storage(format!("query list_dag_nodes: {e}")))?;
        let mut out = Vec::new();
        for row in rows {
            let json = row.map_err(|e| KernelError::Storage(format!("read dag row: {e}")))?;
            let node: SpaceDagNode = serde_json::from_str(&json)
                .map_err(|e| KernelError::Storage(format!("decode space DAG node: {e}")))?;
            if node.space_id != space_id {
                return Err(KernelError::Storage(
                    "space DAG node space_id mismatch".to_owned(),
                ));
            }
            srx_kernel::collab::spaces::verify_space_dag_node(&node)
                .map_err(|e| KernelError::Storage(format!("corrupt space DAG node: {e}")))?;
            out.push(node);
        }
        Ok(out)
    }

    /// Persists a detached epoch header keyed by `(space_id, epoch)`.
    pub fn put_epoch_header(&self, header: &DetachedEpochHeader) -> Result<[u8; 32], KernelError> {
        validate_space_id_arg(&header.space_id)?;
        let epoch_i64 = epoch_to_i64(header.epoch)?;
        let sha = header
            .header_sha256()
            .map_err(|e| KernelError::Storage(format!("hash epoch header: {e}")))?;
        let json = serde_json::to_string(header)
            .map_err(|e| KernelError::Storage(format!("serialize epoch header: {e}")))?;
        let conn = self.lock()?;
        let existing: Option<Vec<u8>> = conn
            .query_row(
                "SELECT header_sha256 FROM space_epoch_headers WHERE space_id = ?1 AND epoch = ?2",
                params![header.space_id, epoch_i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("check existing epoch header: {e}")))?;
        if let Some(existing_sha) = existing {
            if existing_sha.len() == 32 && ct_eq_slice(&existing_sha, &sha) {
                return Ok(sha);
            }
            return Err(KernelError::Storage(
                "conflicting epoch header for (space_id, epoch)".to_owned(),
            ));
        }
        conn.execute(
            "INSERT INTO space_epoch_headers (space_id, epoch, header_sha256, header_json)
             VALUES (?1, ?2, ?3, ?4)",
            params![header.space_id, epoch_i64, sha.as_slice(), json],
        )
        .map_err(|e| KernelError::Storage(format!("insert epoch header: {e}")))?;
        Ok(sha)
    }

    /// Loads a persisted detached epoch header by `(space_id, epoch)`.
    pub fn get_epoch_header(
        &self,
        space_id: &str,
        epoch: u64,
    ) -> Result<Option<([u8; 32], DetachedEpochHeader)>, KernelError> {
        validate_space_id_arg(space_id)?;
        let epoch_i64 = epoch_to_i64(epoch)?;
        let conn = self.lock()?;
        let row: Option<(Vec<u8>, String)> = conn
            .query_row(
                "SELECT header_sha256, header_json FROM space_epoch_headers
                 WHERE space_id = ?1 AND epoch = ?2",
                params![space_id, epoch_i64],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| KernelError::Storage(format!("get epoch header: {e}")))?;
        let Some((sha_vec, json)) = row else {
            return Ok(None);
        };
        if sha_vec.len() != 32 {
            return Err(KernelError::Storage(
                "corrupt header_sha256 length in srx-spaces.db".to_owned(),
            ));
        }
        let mut sha = [0u8; 32];
        sha.copy_from_slice(&sha_vec);
        let header: DetachedEpochHeader = serde_json::from_str(&json)
            .map_err(|e| KernelError::Storage(format!("decode epoch header: {e}")))?;
        if header.space_id != space_id || header.epoch != epoch {
            return Err(KernelError::Storage(
                "epoch header identity mismatch in srx-spaces.db".to_owned(),
            ));
        }
        let computed = header
            .header_sha256()
            .map_err(|e| KernelError::Storage(format!("hash loaded epoch header: {e}")))?;
        if !ct_eq_slice(&computed, &sha) {
            return Err(KernelError::Storage(
                "epoch header digest mismatch in srx-spaces.db".to_owned(),
            ));
        }
        Ok(Some((sha, header)))
    }

    /// Atomically consumes `(space_id, request_id)` for single-use edit-approval CAS.
    ///
    /// Returns `Ok(true)` for the first winning surface and `Ok(false)` on duplicate/replay.
    pub fn consume_approval_request_cas(
        &self,
        space_id: &str,
        request_id: [u8; 16],
        action_digest: [u8; 32],
        consumed_ns: i64,
    ) -> Result<bool, KernelError> {
        validate_space_id_arg(space_id)?;
        if request_id == [0u8; 16] || action_digest == [0u8; 32] {
            return Err(KernelError::Storage(
                "request_id and action_digest must be non-zero".to_owned(),
            ));
        }
        let conn = self.lock()?;
        let rows = conn
            .execute(
                "INSERT OR IGNORE INTO space_consumed_approval_nonces (space_id, request_id, action_digest, consumed_ns)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    space_id,
                    request_id.as_slice(),
                    action_digest.as_slice(),
                    consumed_ns
                ],
            )
            .map_err(|e| KernelError::Storage(format!("consume approval request CAS: {e}")))?;
        Ok(rows == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AuditStore;
    use ed25519_dalek::SigningKey;
    use srx_kernel::collab::spaces::{MemberDekStanza, SpaceDagOp, sign_space_dag_node};
    use srx_kernel::{AuditCategory, AuditOutboxEntry, BreakerConfig, OutboxSeq};
    use uuid::Uuid;

    fn temp_dir(label: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d = std::env::temp_dir().join(format!(
            "srx-spaces-db-{label}-{}-{nanos}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        if let Err(e) = std::fs::create_dir_all(&d) {
            panic!("mkdir: {e}");
        }
        d
    }

    #[test]
    fn spaces_db_persists_0600_rejects_symlink_enforces_append_only_and_cas() {
        let dir = temp_dir("persist");
        let db_path = dir.join("srx-spaces.db");
        let sk = SigningKey::from_bytes(&[0x55u8; 32]);
        let node = match sign_space_dag_node(
            "team-alpha",
            vec![],
            &sk,
            SpaceDagOp::Genesis {
                space_id: "team-alpha".to_owned(),
                epoch: 1,
                epoch_header_sha256: [0x12u8; 32],
                dek_commitment_sha256: [0x34u8; 32],
            },
            1_000,
        ) {
            Ok(n) => n,
            Err(e) => panic!("sign genesis: {e}"),
        };
        let hdr = DetachedEpochHeader {
            space_id: "team-alpha".to_owned(),
            epoch: 1,
            dek_commitment_sha256: [0x34u8; 32],
            stanzas: vec![MemberDekStanza {
                member_pk: sk.verifying_key().to_bytes(),
                envelope_ver: 1,
                stanza_bytes: vec![0x99u8; 32],
            }],
        };

        let expected_sha = {
            let store = match SpacesStore::open(&db_path) {
                Ok(s) => s,
                Err(e) => panic!("open spaces db: {e}"),
            };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = match std::fs::symlink_metadata(&db_path) {
                    Ok(m) => m.permissions().mode() & 0o777,
                    Err(e) => panic!("stat db: {e}"),
                };
                assert_eq!(mode, 0o600);
            }
            assert!(store.append_dag_node(&node).is_ok());
            // Append-only trigger blocks DELETE.
            let conn = match store.lock() {
                Ok(c) => c,
                Err(e) => panic!("lock: {e}"),
            };
            assert!(conn.execute("DELETE FROM space_dag_nodes", []).is_err());
            drop(conn);
            let sha = match store.put_epoch_header(&hdr) {
                Ok(s) => s,
                Err(e) => panic!("put hdr: {e}"),
            };
            assert_eq!(
                store
                    .consume_approval_request_cas("team-alpha", [1u8; 16], [2u8; 32], 100)
                    .ok(),
                Some(true)
            );
            assert_eq!(
                store
                    .consume_approval_request_cas("team-alpha", [1u8; 16], [2u8; 32], 101)
                    .ok(),
                Some(false)
            );
            sha
        };

        // Reopen confirms persistence across restart.
        {
            let store = match SpacesStore::open(&db_path) {
                Ok(s) => s,
                Err(e) => panic!("reopen spaces db: {e}"),
            };
            let nodes = match store.list_dag_nodes("team-alpha") {
                Ok(n) => n,
                Err(e) => panic!("list nodes: {e}"),
            };
            assert_eq!(nodes.len(), 1);
            assert_eq!(nodes[0].node_hash, node.node_hash);
            let loaded = match store.get_epoch_header("team-alpha", 1) {
                Ok(Some(v)) => v,
                Ok(None) => panic!("missing epoch header"),
                Err(e) => panic!("get hdr: {e}"),
            };
            assert_eq!(loaded.0, expected_sha);
            assert_eq!(loaded.1, hdr);
            // CAS state persists across reopen.
            assert_eq!(
                store
                    .consume_approval_request_cas("team-alpha", [1u8; 16], [2u8; 32], 102)
                    .ok(),
                Some(false)
            );
        }

        // Symlink path fails closed.
        #[cfg(unix)]
        {
            let link_path = dir.join("symlink-spaces.db");
            if let Err(e) = std::os::unix::fs::symlink(&db_path, &link_path) {
                panic!("symlink: {e}");
            }
            assert!(SpacesStore::open(&link_path).is_err());
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn frozen_audit_db_v1_accepts_space_and_edit_approval_ext_jcs() {
        let audit = match AuditStore::open_in_memory(BreakerConfig::default()) {
            Ok(a) => a,
            Err(e) => panic!("audit open: {e}"),
        };
        let e1 = AuditOutboxEntry {
            outbox_seq: OutboxSeq(1),
            event_id: Uuid::from_u128(0x1111_2222_3333_4444_5555_6666_7777_8888),
            category: AuditCategory::PolicyDecision,
            actor: "srxd".to_owned(),
            payload_jcs: r#"{"op":"remove_member_and_rotate"}"#.to_owned(),
            created_ns: 1_000,
        };
        assert!(
            audit
                .append_event_with_ext(&e1, r#"{"srx_space_v1":{"epoch":2,"space":"alpha"}}"#)
                .is_ok()
        );
        let e2 = AuditOutboxEntry {
            outbox_seq: OutboxSeq(2),
            event_id: Uuid::from_u128(0x9999_AAAA_BBBB_CCCC_DDDD_EEEE_FFFF_0001),
            category: AuditCategory::TaskLifecycle,
            actor: "srx-web".to_owned(),
            payload_jcs: r#"{"op":"edit_confirm"}"#.to_owned(),
            created_ns: 2_000,
        };
        assert!(
            audit
                .append_event_with_ext(
                    &e2,
                    r#"{"srx_edit_approval_v1":{"edited_patch_sha256":"00"}}"#
                )
                .is_ok()
        );
        let events = match audit.recent_events(10, None) {
            Ok(ev) => ev,
            Err(e) => panic!("recent_events: {e}"),
        };
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn spaces_db_blocks_epoch_header_updates_equivocation_and_zero_args() {
        let store = match SpacesStore::open_in_memory() {
            Ok(s) => s,
            Err(e) => panic!("open in-memory: {e}"),
        };
        let sk = SigningKey::from_bytes(&[0x66u8; 32]);
        let hdr = DetachedEpochHeader {
            space_id: "team-beta".to_owned(),
            epoch: 1,
            dek_commitment_sha256: [0x11u8; 32],
            stanzas: vec![MemberDekStanza {
                member_pk: sk.verifying_key().to_bytes(),
                envelope_ver: 1,
                stanza_bytes: vec![0xaa; 16],
            }],
        };
        let sha = match store.put_epoch_header(&hdr) {
            Ok(s) => s,
            Err(e) => panic!("put hdr: {e}"),
        };
        // Identical re-insert is idempotent.
        assert_eq!(store.put_epoch_header(&hdr).ok(), Some(sha));

        // Equivocating header for same (space_id, epoch) is rejected.
        let mut alt = hdr.clone();
        alt.dek_commitment_sha256 = [0x22u8; 32];
        assert!(store.put_epoch_header(&alt).is_err());

        // UPDATE trigger blocks direct mutation.
        {
            let conn = match store.lock() {
                Ok(c) => c,
                Err(e) => panic!("lock: {e}"),
            };
            assert!(
                conn.execute(
                    "UPDATE space_epoch_headers SET header_json = '{}' WHERE space_id = 'team-beta'",
                    [],
                )
                .is_err()
            );
        }

        // Invalid epoch bounds, control/BiDi space_id, and zero CAS IDs rejected.
        let mut zero_epoch = hdr.clone();
        zero_epoch.epoch = 0;
        assert!(store.put_epoch_header(&zero_epoch).is_err());
        let mut max_epoch = hdr;
        max_epoch.epoch = u64::MAX;
        assert!(store.put_epoch_header(&max_epoch).is_err());
        assert!(store.list_dag_nodes("bad\u{202E}id").is_err());
        assert!(
            store
                .consume_approval_request_cas("team-beta", [0u8; 16], [1u8; 32], 10)
                .is_err()
        );
        assert!(
            store
                .consume_approval_request_cas("team-beta", [1u8; 16], [0u8; 32], 10)
                .is_err()
        );
    }
}
