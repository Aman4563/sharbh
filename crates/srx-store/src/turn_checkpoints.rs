//! Durable, encrypted per-turn pre-image checkpoints for `/undo` (`file_turn_checkpoints`).
//!
//! One store directory holds `checkpoints.db` and encrypted `blobs/`.
//! `srxd` keeps single-writer custody of `srx-kernel.db`, so agent workers use
//! this separate database with the same `file_turn_checkpoints` table.
//!
//! Secrets in pre-images: undo must restore byte-exact content, so the store
//! encrypts each pre-image and never redacts it. Each blob uses `AES-256-GCM`
//! with a fresh nonce, and its associated data binds it to one checkpoint row.
//! The key lives behind [`CheckpointKeyStore`] (the OS keyring in production).
//! There is no plaintext path: without the keyring, [`TurnCheckpointStore::record`]
//! fails and writes nothing. The database holds paths, ciphertext digests, and
//! sealed post-edit digests (`K-INV-12`).

use crate::ddl::{open_db_nofollow, prepare_db_and_sidecars_0600};
use crate::seal::{CheckpointKey, CheckpointKeyStore, SEAL_OVERHEAD, open, random, seal};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use srx_kernel::KernelError;
use srx_sys::{ConfinedDir, NativeFs, OsFs};
use std::collections::BTreeSet;
use std::fmt;
use std::path::{Component, Path};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use uuid::Uuid;

/// Maximum checkpoint rows that one store keeps before it fails closed.
pub const MAX_TURN_CHECKPOINT_ROWS: usize = 4_096;
/// Maximum total encrypted blob bytes that one store keeps before it fails closed.
pub const MAX_TURN_CHECKPOINT_BYTES: u64 = 256 * 1024 * 1024;
const MAX_PATH_BYTES: usize = 4_096;
const CAPACITY_HINT: &str = "run `srx-agent checkpoints --clear`";
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
/// `pre_image_cas` value for a file that did not exist before the turn.
const ABSENT_PRE_IMAGE: [u8; 32] = [0u8; 32];
const PRE_IMAGE_DOMAIN: &[u8] = b"srx:undo:pre:v1";
const POST_IMAGE_DOMAIN: &[u8] = b"srx:undo:post:v1";

/// Schema of one checkpoint store. `file_turn_checkpoints` matches `srx-kernel.db`.
pub const TURN_CHECKPOINT_DDL: &str = "
CREATE TABLE IF NOT EXISTS file_turn_checkpoints (
    checkpoint_id BLOB PRIMARY KEY CHECK (length(checkpoint_id) = 16),
    session_id BLOB NOT NULL CHECK (length(session_id) = 16),
    turn_index INTEGER NOT NULL CHECK (turn_index >= 0),
    file_path TEXT NOT NULL,
    pre_image_cas BLOB NOT NULL CHECK (length(pre_image_cas) = 32),
    created_ns INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS file_turn_post_images (
    checkpoint_id BLOB PRIMARY KEY CHECK (length(checkpoint_id) = 16),
    post_image_sealed BLOB NOT NULL CHECK (length(post_image_sealed) = 60)
) STRICT;
CREATE TABLE IF NOT EXISTS turn_counter (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_turn INTEGER NOT NULL CHECK (last_turn >= 0)
) STRICT;
CREATE TABLE IF NOT EXISTS checkpoint_key (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    key_id TEXT NOT NULL
) STRICT;
";

/// Net change of one file inside one turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnFileChange {
    pub file_path: String,
    /// Bytes before the turn. `None` means that the turn created the file.
    pub pre_image: Option<Vec<u8>>,
    /// `SHA-256` of the content that the last edit of the turn wrote.
    pub post_digest: [u8; 32],
}

/// The rows of one turn at the moment of a load.
#[derive(Debug)]
pub struct LoadedTurn {
    pub changes: Vec<TurnFileChange>,
    checkpoint_ids: Vec<[u8; 16]>,
}

/// One durable turn that `/undo` can restore.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnSummary {
    pub turn_index: u64,
    pub session_id: [u8; 16],
    pub files: Vec<String>,
    pub created_ns: i64,
}

/// `SQLite` rows plus encrypted blobs for `/undo` across process restarts.
pub struct TurnCheckpointStore {
    conn: Mutex<Connection>,
    blobs: ConfinedDir,
    keys: Arc<dyn CheckpointKeyStore>,
    /// Last key that the keyring returned, with its id.
    cached: Mutex<Option<(String, CheckpointKey)>>,
    max_rows: usize,
    max_bytes: u64,
}

impl fmt::Debug for TurnCheckpointStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TurnCheckpointStore")
            .field("blobs", &self.blobs.as_path())
            .finish_non_exhaustive()
    }
}

/// Fields of one row that the associated data of its ciphertexts binds.
struct RowBinding<'a> {
    checkpoint_id: &'a [u8; 16],
    session_id: &'a [u8; 16],
    turn: i64,
    file_path: &'a str,
}

impl RowBinding<'_> {
    fn aad(&self, domain: &[u8], extra: &[u8]) -> Vec<u8> {
        let path_len = (self.file_path.len() as u64).to_be_bytes();
        [
            domain,
            self.checkpoint_id,
            self.session_id,
            &self.turn.to_be_bytes(),
            &path_len,
            self.file_path.as_bytes(),
            extra,
        ]
        .concat()
    }
}

fn storage(context: &str, err: impl std::fmt::Display) -> KernelError {
    KernelError::Storage(format!("turn checkpoint {context}: {err}"))
}

fn validate_path(path: &str) -> Result<(), KernelError> {
    let safe = !path.trim().is_empty()
        && path.len() <= MAX_PATH_BYTES
        && !path.contains('\\')
        && !path
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
        && !Path::new(path).components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        });
    if safe {
        Ok(())
    } else {
        Err(storage("path", "must be a safe relative path"))
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn to_turn(raw: i64) -> Result<u64, KernelError> {
    u64::try_from(raw).map_err(|e| storage("turn index", e))
}

fn stored_key_id(conn: &Connection) -> Result<Option<String>, KernelError> {
    conn.query_row("SELECT key_id FROM checkpoint_key WHERE id = 1", [], |r| {
        r.get(0)
    })
    .optional()
    .map_err(|e| storage("key id", e))
}

fn row_count(conn: &Connection) -> Result<usize, KernelError> {
    let rows: i64 = conn
        .query_row("SELECT COUNT(*) FROM file_turn_checkpoints", [], |r| {
            r.get(0)
        })
        .map_err(|e| storage("count", e))?;
    usize::try_from(rows).map_err(|e| storage("count", e))
}

impl TurnCheckpointStore {
    /// Opens or creates the store in `dir` with the default capacity limits.
    ///
    /// Opening does not contact the keyring. Listing and discard work without it.
    pub fn open(dir: &Path, keys: Arc<dyn CheckpointKeyStore>) -> Result<Self, KernelError> {
        Self::open_with_limits(
            dir,
            keys,
            MAX_TURN_CHECKPOINT_ROWS,
            MAX_TURN_CHECKPOINT_BYTES,
        )
    }

    /// Opens or creates the store in `dir` with explicit capacity limits.
    pub fn open_with_limits(
        dir: &Path,
        keys: Arc<dyn CheckpointKeyStore>,
        max_rows: usize,
        max_bytes: u64,
    ) -> Result<Self, KernelError> {
        srx_sys::ensure_private_dir(dir, "checkpoint store").map_err(|e| storage("dir", e))?;
        let blobs = srx_sys::ensure_private_dir(&dir.join("blobs"), "checkpoint blobs")
            .map_err(|e| storage("blob dir", e))?;
        let db_path = dir.join("checkpoints.db");
        prepare_db_and_sidecars_0600(&db_path)?;
        let conn = open_db_nofollow(&db_path)?;
        conn.busy_timeout(BUSY_TIMEOUT)
            .map_err(|e| storage("busy timeout", e))?;
        conn.execute_batch("PRAGMA synchronous=FULL;")
            .and_then(|()| conn.execute_batch(TURN_CHECKPOINT_DDL))
            .map_err(|e| storage("schema", e))?;
        Ok(Self {
            conn: Mutex::new(conn),
            blobs,
            keys,
            cached: Mutex::new(None),
            max_rows,
            max_bytes,
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, KernelError> {
        self.conn
            .lock()
            .map_err(|_| storage("lock", "lock poisoned"))
    }

    fn lock_cache(&self) -> Result<MutexGuard<'_, Option<(String, CheckpointKey)>>, KernelError> {
        self.cached
            .lock()
            .map_err(|_| storage("lock", "lock poisoned"))
    }

    /// Returns the key that `key_id` names, or `None` when the keyring has none.
    fn load_key(&self, key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        let mut cached = self.lock_cache()?;
        if let Some((_, key)) = cached.as_ref().filter(|(id, _)| id == key_id) {
            return Ok(Some(key.clone()));
        }
        let key = self.keys.load(key_id)?;
        *cached = key.clone().map(|k| (key_id.to_owned(), k));
        Ok(key)
    }

    /// Returns the key for new rows. Creates one only while no row exists.
    fn key_for_write(&self, conn: &Connection, rows: usize) -> Result<CheckpointKey, KernelError> {
        if let Some(key_id) = stored_key_id(conn)?
            && let Some(key) = self.load_key(&key_id)?
        {
            return Ok(key);
        }
        if rows > 0 {
            return Err(missing_key());
        }
        let key_id = hex(&random::<16>()?);
        let key = CheckpointKey::new(random()?);
        self.keys.save(&key_id, &key)?;
        conn.execute(
            "INSERT INTO checkpoint_key (id, key_id) VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET key_id = excluded.key_id",
            params![key_id],
        )
        .map_err(|e| storage("key id", e))?;
        *self.lock_cache()? = Some((key_id, key.clone()));
        Ok(key)
    }

    /// Records one pre-image before the caller writes the file.
    ///
    /// `turn = None` allocates a new turn number that no earlier turn used.
    /// The method returns the turn number. It fails closed at capacity and when
    /// the keyring is unavailable.
    pub fn record(
        &self,
        session_id: [u8; 16],
        turn: Option<u64>,
        file_path: &str,
        pre_image: Option<&[u8]>,
        post_digest: [u8; 32],
        now_ns: i64,
    ) -> Result<u64, KernelError> {
        validate_path(file_path)?;
        let mut conn = self.lock()?;
        // The write lock serializes capacity checks, blob writes, and blob GC.
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| storage("begin", e))?;
        let rows = row_count(&tx)?;
        if rows >= self.max_rows {
            return Err(storage(
                "capacity",
                format!("row limit {} reached; {CAPACITY_HINT}", self.max_rows),
            ));
        }
        if let Some(bytes) = pre_image {
            let sealed_len = (bytes.len() + SEAL_OVERHEAD) as u64;
            if self.blob_bytes_in_use()?.saturating_add(sealed_len) > self.max_bytes {
                return Err(storage(
                    "capacity",
                    format!("byte limit {} reached; {CAPACITY_HINT}", self.max_bytes),
                ));
            }
        }
        let key = self.key_for_write(&tx, rows)?;
        let last: Option<i64> = tx
            .query_row("SELECT last_turn FROM turn_counter WHERE id = 1", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(|e| storage("counter read", e))?;
        let last = to_turn(last.unwrap_or(0))?;
        let turn = turn.unwrap_or_else(|| last.saturating_add(1));
        let turn_sql = i64::try_from(turn).map_err(|e| storage("turn index", e))?;
        let checkpoint_id = Uuid::now_v7().into_bytes();
        let binding = RowBinding {
            checkpoint_id: &checkpoint_id,
            session_id: &session_id,
            turn: turn_sql,
            file_path,
        };
        let pre_digest = match pre_image {
            Some(bytes) => {
                let sealed = seal(&key, &binding.aad(PRE_IMAGE_DOMAIN, &[]), bytes)?;
                NativeFs
                    .write_atomic_under(&self.blobs, &hex(&checkpoint_id), &sealed)
                    .map_err(|e| storage("blob write", e))?;
                sha256(&sealed)
            }
            None => ABSENT_PRE_IMAGE,
        };
        // Binding `pre_digest` here stops a row from claiming "file did not exist".
        let post_sealed = seal(
            &key,
            &binding.aad(POST_IMAGE_DOMAIN, &pre_digest),
            &post_digest,
        )?;
        tx.execute(
            "INSERT INTO turn_counter (id, last_turn) VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET last_turn = max(last_turn, excluded.last_turn)",
            params![turn_sql],
        )
        .and_then(|_| {
            tx.execute(
                "INSERT INTO file_turn_checkpoints
                 (checkpoint_id, session_id, turn_index, file_path, pre_image_cas, created_ns)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    checkpoint_id,
                    session_id,
                    turn_sql,
                    file_path,
                    pre_digest,
                    now_ns
                ],
            )
        })
        .and_then(|_| {
            tx.execute(
                "INSERT INTO file_turn_post_images (checkpoint_id, post_image_sealed)
                 VALUES (?1, ?2)",
                params![checkpoint_id, post_sealed],
            )
        })
        .map_err(|e| storage("insert", e))?;
        tx.commit().map_err(|e| storage("commit", e))?;
        Ok(turn)
    }

    /// Lists durable turns in ascending turn order.
    pub fn turns(&self) -> Result<Vec<TurnSummary>, KernelError> {
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT turn_index, session_id, file_path, created_ns
                 FROM file_turn_checkpoints ORDER BY turn_index, rowid",
            )
            .map_err(|e| storage("list", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, [u8; 16]>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| storage("list", e))?;
        let mut out: Vec<TurnSummary> = Vec::new();
        for row in rows {
            let (turn, session_id, path, created_ns) = row.map_err(|e| storage("list", e))?;
            let turn_index = to_turn(turn)?;
            match out.last_mut() {
                Some(last) if last.turn_index == turn_index => {
                    if !last.files.contains(&path) {
                        last.files.push(path);
                    }
                }
                _ => out.push(TurnSummary {
                    turn_index,
                    session_id,
                    files: vec![path],
                    created_ns,
                }),
            }
        }
        Ok(out)
    }

    /// Returns the changes of [`Self::load_turn`].
    pub fn turn_changes(&self, turn: u64) -> Result<Vec<TurnFileChange>, KernelError> {
        self.load_turn(turn).map(|loaded| loaded.changes)
    }

    /// Loads one net change per file: earliest pre-image and latest post digest.
    ///
    /// The method fails closed when the key is missing or wrong, a path is
    /// unsafe, or a row or blob was changed.
    pub fn load_turn(&self, turn: u64) -> Result<LoadedTurn, KernelError> {
        let turn_sql = i64::try_from(turn).map_err(|e| storage("turn index", e))?;
        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(
                "SELECT c.checkpoint_id, c.session_id, c.file_path, c.pre_image_cas,
                        p.post_image_sealed
                 FROM file_turn_checkpoints c
                 LEFT JOIN file_turn_post_images p ON p.checkpoint_id = c.checkpoint_id
                 WHERE c.turn_index = ?1 ORDER BY c.rowid",
            )
            .map_err(|e| storage("load", e))?;
        let rows = stmt
            .query_map(params![turn_sql], |r| {
                Ok((
                    r.get::<_, [u8; 16]>(0)?,
                    r.get::<_, [u8; 16]>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, [u8; 32]>(3)?,
                    r.get::<_, Option<Vec<u8>>>(4)?,
                ))
            })
            .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
            .map_err(|e| storage("load", e))?;
        if rows.is_empty() {
            return Ok(LoadedTurn {
                changes: Vec::new(),
                checkpoint_ids: Vec::new(),
            });
        }
        let key_id = stored_key_id(&conn)?.ok_or_else(missing_key)?;
        let key = self.load_key(&key_id)?.ok_or_else(missing_key)?;
        let checkpoint_ids = rows.iter().map(|row| row.0).collect();
        let mut out: Vec<TurnFileChange> = Vec::new();
        for (checkpoint_id, session_id, file_path, pre_digest, post_sealed) in rows {
            validate_path(&file_path)?;
            let binding = RowBinding {
                checkpoint_id: &checkpoint_id,
                session_id: &session_id,
                turn: turn_sql,
                file_path: &file_path,
            };
            let post_sealed = post_sealed.ok_or_else(|| storage("load", "post record missing"))?;
            let post_digest: [u8; 32] = open(
                &key,
                &binding.aad(POST_IMAGE_DOMAIN, &pre_digest),
                &post_sealed,
            )?
            .try_into()
            .map_err(|_| storage("load", "post record has a wrong length"))?;
            if let Some(change) = out.iter_mut().find(|c| c.file_path == file_path) {
                change.post_digest = post_digest;
                continue;
            }
            let pre_image = if pre_digest == ABSENT_PRE_IMAGE {
                None
            } else {
                let sealed = self.read_blob(&checkpoint_id, &pre_digest)?;
                Some(open(&key, &binding.aad(PRE_IMAGE_DOMAIN, &[]), &sealed)?)
            };
            out.push(TurnFileChange {
                file_path,
                pre_image,
                post_digest,
            });
        }
        Ok(LoadedTurn {
            changes: out,
            checkpoint_ids,
        })
    }

    /// Deletes the loaded rows and their blobs. A row that another process
    /// added to the turn after the load stays.
    pub fn discard(&self, loaded: &LoadedTurn) -> Result<(), KernelError> {
        self.delete_rows(|tx| {
            let mut deleted = 0;
            for id in &loaded.checkpoint_ids {
                tx.execute(
                    "DELETE FROM file_turn_post_images WHERE checkpoint_id = ?1",
                    params![id],
                )?;
                deleted += tx.execute(
                    "DELETE FROM file_turn_checkpoints WHERE checkpoint_id = ?1",
                    params![id],
                )?;
            }
            Ok(deleted)
        })
    }

    /// Deletes all checkpoints, blobs, and the key. Turn numbers stay monotonic.
    ///
    /// The rows and blobs go first. An error after that means that the key is
    /// still in the keyring, and a second call removes it.
    pub fn clear(&self) -> Result<(), KernelError> {
        self.delete_rows(|tx| {
            tx.execute("DELETE FROM file_turn_post_images", [])?;
            tx.execute("DELETE FROM file_turn_checkpoints", [])
        })?;
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| storage("begin", e))?;
        // Another process can record between the two transactions.
        if row_count(&tx)? == 0
            && let Some(key_id) = stored_key_id(&tx)?
        {
            *self.lock_cache()? = None;
            self.keys.delete(&key_id)?;
            tx.execute("DELETE FROM checkpoint_key", [])
                .map_err(|e| storage("key id", e))?;
        }
        tx.commit().map_err(|e| storage("commit", e))
    }

    fn delete_rows(
        &self,
        delete: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<usize>,
    ) -> Result<(), KernelError> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| storage("begin", e))?;
        delete(&tx).map_err(|e| storage("delete", e))?;
        tx.commit().map_err(|e| storage("commit", e))?;
        // Remove blobs only after the row delete is durable.
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| storage("begin", e))?;
        let referenced: BTreeSet<String> = {
            let mut stmt = tx
                .prepare("SELECT checkpoint_id FROM file_turn_checkpoints")
                .map_err(|e| storage("gc", e))?;
            stmt.query_map([], |r| r.get::<_, [u8; 16]>(0))
                .and_then(|rows| rows.map(|r| r.map(|id| hex(&id))).collect())
                .map_err(|e| storage("gc", e))?
        };
        for entry in std::fs::read_dir(self.blobs.as_path()).map_err(|e| storage("gc", e))? {
            let entry = entry.map_err(|e| storage("gc", e))?;
            let keep = entry
                .file_name()
                .to_str()
                .is_some_and(|name| referenced.contains(name));
            if !keep {
                srx_sys::remove_regular_file_nofollow(&entry.path(), "checkpoint blob")
                    .map_err(|e| storage("gc", e))?;
            }
        }
        tx.commit().map_err(|e| storage("commit", e))
    }

    fn blob_bytes_in_use(&self) -> Result<u64, KernelError> {
        let mut total = 0u64;
        for entry in std::fs::read_dir(self.blobs.as_path()).map_err(|e| storage("usage", e))? {
            let meta = entry
                .and_then(|e| e.metadata())
                .map_err(|e| storage("usage", e))?;
            total = total.saturating_add(meta.len());
        }
        Ok(total)
    }

    /// Reads one encrypted blob and checks its ciphertext digest.
    fn read_blob(
        &self,
        checkpoint_id: &[u8; 16],
        digest: &[u8; 32],
    ) -> Result<Vec<u8>, KernelError> {
        let path = self.blobs.as_path().join(hex(checkpoint_id));
        let bytes =
            srx_sys::read_regular_file_capped(&path, MAX_TURN_CHECKPOINT_BYTES, "checkpoint blob")
                .map_err(|e| storage("blob read", e))?;
        if sha256(&bytes) != *digest {
            return Err(storage("blob read", "digest mismatch"));
        }
        Ok(bytes)
    }
}

fn missing_key() -> KernelError {
    storage(
        "key",
        format!("missing from the OS keyring; these turns cannot be restored, {CAPACITY_HINT}"),
    )
}
