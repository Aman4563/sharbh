//! Durable, encrypted `/undo` turn checkpoint store (`file_turn_checkpoints`, issue `C-04`).

use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};
use srx_kernel::KernelError;
use srx_store::{
    CheckpointKey, CheckpointKeyStore, KERNEL_V1_DDL, TURN_CHECKPOINT_DDL, TurnCheckpointStore,
    TurnFileChange,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

const SESSION: [u8; 16] = [7u8; 16];
const POST: [u8; 32] = [9u8; 32];
const BIG: u64 = 1 << 20;
const SECRET: &[u8] = b"token=sk-proj-abcdefghij1234567890abcdefghij\r\n\x00\xff\xfe";

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// In-memory keyring that survives a store reopen, as the OS keyring does.
#[derive(Default)]
struct MemoryKeys(Mutex<BTreeMap<String, [u8; 32]>>);

impl MemoryKeys {
    fn ids(&self) -> Vec<String> {
        self.0
            .lock()
            .map_or_else(|_| Vec::new(), |m| m.keys().cloned().collect())
    }

    fn set_all(&self, key: [u8; 32]) {
        if let Ok(mut map) = self.0.lock() {
            map.values_mut().for_each(|value| *value = key);
        }
    }

    fn wipe(&self) {
        if let Ok(mut map) = self.0.lock() {
            map.clear();
        }
    }
}

impl CheckpointKeyStore for MemoryKeys {
    fn load(&self, key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        let map = self
            .0
            .lock()
            .map_err(|_| KernelError::Storage("poisoned".to_owned()))?;
        Ok(map.get(key_id).map(|key| CheckpointKey::new(*key)))
    }

    fn save(&self, key_id: &str, key: &CheckpointKey) -> Result<(), KernelError> {
        self.0
            .lock()
            .map_err(|_| KernelError::Storage("poisoned".to_owned()))?
            .insert(key_id.to_owned(), **key);
        Ok(())
    }

    fn delete(&self, key_id: &str) -> Result<(), KernelError> {
        self.0
            .lock()
            .map_err(|_| KernelError::Storage("poisoned".to_owned()))?
            .remove(key_id);
        Ok(())
    }
}

struct NoKeyring;

impl CheckpointKeyStore for NoKeyring {
    fn load(&self, _key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        Err(KernelError::Storage("keyring unavailable".to_owned()))
    }

    fn save(&self, _key_id: &str, _key: &CheckpointKey) -> Result<(), KernelError> {
        Err(KernelError::Storage("keyring unavailable".to_owned()))
    }

    fn delete(&self, _key_id: &str) -> Result<(), KernelError> {
        Err(KernelError::Storage("keyring unavailable".to_owned()))
    }
}

fn temp_dir(tag: &str) -> Result<PathBuf, std::io::Error> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("srx-turn-cp-{tag}-{nanos}-{seq}"));
    std::fs::create_dir_all(&dir)?;
    std::fs::canonicalize(&dir)
}

fn open(dir: &Path, keys: &Arc<MemoryKeys>) -> Result<TurnCheckpointStore, KernelError> {
    TurnCheckpointStore::open(dir, keys.clone())
}

fn fresh(tag: &str) -> Result<(PathBuf, Arc<MemoryKeys>), std::io::Error> {
    Ok((temp_dir(tag)?, Arc::new(MemoryKeys::default())))
}

fn blob_files(dir: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir.join("blobs"))? {
        out.push(entry?.path());
    }
    out.sort();
    Ok(out)
}

/// Every file of a store directory, including the database and its sidecars.
fn all_bytes(dir: &Path) -> Result<Vec<u8>, std::io::Error> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() {
            out.extend(std::fs::read(&path)?);
        }
    }
    for blob in blob_files(dir)? {
        out.extend(std::fs::read(blob)?);
    }
    Ok(out)
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn change(path: &str, pre: Option<&[u8]>, post: [u8; 32]) -> TurnFileChange {
    TurnFileChange {
        file_path: path.to_owned(),
        pre_image: pre.map(<[u8]>::to_vec),
        post_digest: post,
    }
}

#[test]
fn pre_images_survive_restart_byte_exact() -> TestResult {
    let (dir, keys) = fresh("reopen")?;
    let turn = open(&dir, &keys)?.record(SESSION, None, "a/b.env.txt", Some(SECRET), POST, 1)?;
    let store = open(&dir, &keys)?;
    assert_eq!(
        store.turn_changes(turn)?,
        vec![change("a/b.env.txt", Some(SECRET), POST)]
    );
    let turns = store.turns()?;
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].turn_index, turn);
    assert_eq!(turns[0].session_id, SESSION);
    assert_eq!(turns[0].files, vec!["a/b.env.txt".to_owned()]);
    Ok(())
}

#[test]
fn nothing_on_disk_reveals_the_content() -> TestResult {
    let (dir, keys) = fresh("plaintext")?;
    let post: [u8; 32] = Sha256::digest(b"new content").into();
    let store = open(&dir, &keys)?;
    store.record(SESSION, None, "a", Some(SECRET), post, 1)?;
    let disk = all_bytes(&dir)?;
    assert!(!contains(&disk, b"sk-proj-"));
    // Plaintext digests would let a reader confirm a guessed file.
    assert!(!contains(&disk, &Sha256::digest(SECRET)));
    assert!(!contains(&disk, &post));
    Ok(())
}

#[test]
fn each_blob_uses_a_fresh_nonce() -> TestResult {
    let (dir, keys) = fresh("nonce")?;
    let store = open(&dir, &keys)?;
    store.record(SESSION, None, "a", Some(b"same bytes"), POST, 1)?;
    store.record(SESSION, None, "a", Some(b"same bytes"), POST, 1)?;
    let blobs = blob_files(&dir)?;
    assert_eq!(blobs.len(), 2);
    let first = std::fs::read(&blobs[0])?;
    let second = std::fs::read(&blobs[1])?;
    assert_ne!(first[..12], second[..12]);
    assert_ne!(first, second);
    Ok(())
}

#[cfg(unix)]
#[test]
fn store_files_are_owner_only() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("modes")?.join("store");
    let store = open(&dir, &Arc::new(MemoryKeys::default()))?;
    store.record(SESSION, None, "a.rs", Some(b"secret"), POST, 1)?;
    let mode = |p: &Path| -> Result<u32, std::io::Error> {
        Ok(std::fs::symlink_metadata(p)?.permissions().mode() & 0o777)
    };
    assert_eq!(mode(&dir)?, 0o700);
    assert_eq!(mode(&dir.join("blobs"))?, 0o700);
    assert_eq!(mode(&dir.join("checkpoints.db"))?, 0o600);
    let blobs = blob_files(&dir)?;
    assert_eq!(blobs.len(), 1);
    assert_eq!(mode(&blobs[0])?, 0o600);
    Ok(())
}

#[test]
fn tampered_blob_fails_closed() -> TestResult {
    let (dir, keys) = fresh("tamper")?;
    let store = open(&dir, &keys)?;
    let turn = store.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
    let blob = blob_files(&dir)?.remove(0);
    let mut bytes = std::fs::read(&blob)?;
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    std::fs::write(&blob, &bytes)?;
    assert!(store.turn_changes(turn).is_err());

    // An attacker who also fixes the row digest still fails the AEAD tag.
    let digest: [u8; 32] = Sha256::digest(&bytes).into();
    Connection::open(dir.join("checkpoints.db"))?.execute(
        "UPDATE file_turn_checkpoints SET pre_image_cas = ?1",
        params![digest],
    )?;
    let err = store.turn_changes(turn);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("decrypt")));
    Ok(())
}

#[test]
fn blob_is_bound_to_its_checkpoint() -> TestResult {
    for tamper in [
        "UPDATE file_turn_checkpoints SET file_path = 'b'",
        "UPDATE file_turn_checkpoints SET turn_index = turn_index + 1",
        "UPDATE file_turn_checkpoints SET session_id = zeroblob(16)",
    ] {
        let (dir, keys) = fresh("bind")?;
        let store = open(&dir, &keys)?;
        let turn = store.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
        Connection::open(dir.join("checkpoints.db"))?.execute(tamper, [])?;
        let turn = if tamper.contains("turn_index") {
            turn + 1
        } else {
            turn
        };
        assert!(store.turn_changes(turn).is_err(), "accepted: {tamper}");
    }
    Ok(())
}

#[test]
fn rows_cannot_be_forged_into_a_delete() -> TestResult {
    // The zero marker makes undo delete the file. A missing post row hides it.
    for tamper in [
        "UPDATE file_turn_checkpoints SET pre_image_cas = zeroblob(32)",
        "DELETE FROM file_turn_post_images",
    ] {
        let (dir, keys) = fresh("forge")?;
        let store = open(&dir, &keys)?;
        let turn = store.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
        Connection::open(dir.join("checkpoints.db"))?.execute(tamper, [])?;
        assert!(store.turn_changes(turn).is_err(), "accepted: {tamper}");
    }
    Ok(())
}

#[test]
fn debug_output_never_shows_the_key() {
    let shown = format!("{:?}", CheckpointKey::new([0xAB; 32]));
    assert_eq!(shown, "CheckpointKey(..)");
}

#[test]
fn swapped_blobs_fail_closed() -> TestResult {
    let (dir, keys) = fresh("swap")?;
    let store = open(&dir, &keys)?;
    let turn = store.record(SESSION, None, "a", Some(b"content of a"), POST, 1)?;
    store.record(SESSION, Some(turn), "b", Some(b"content of b"), POST, 2)?;
    let db = Connection::open(dir.join("checkpoints.db"))?;
    let rows: Vec<([u8; 16], [u8; 32])> = db
        .prepare("SELECT checkpoint_id, pre_image_cas FROM file_turn_checkpoints ORDER BY rowid")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let name = |id: [u8; 16]| -> String { id.iter().map(|b| format!("{b:02x}")).collect() };
    let first = dir.join("blobs").join(name(rows[0].0));
    let second = dir.join("blobs").join(name(rows[1].0));
    let (a, b) = (std::fs::read(&first)?, std::fs::read(&second)?);
    std::fs::write(&first, &b)?;
    std::fs::write(&second, &a)?;
    for (id, digest) in [(rows[0].0, rows[1].1), (rows[1].0, rows[0].1)] {
        db.execute(
            "UPDATE file_turn_checkpoints SET pre_image_cas = ?1 WHERE checkpoint_id = ?2",
            params![digest, id],
        )?;
    }
    let err = store.turn_changes(turn);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("decrypt")));
    Ok(())
}

#[test]
fn wrong_key_fails_closed() -> TestResult {
    let (dir, keys) = fresh("wrong-key")?;
    let turn = open(&dir, &keys)?.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
    keys.set_all([0x42; 32]);
    let err = open(&dir, &keys)?.turn_changes(turn);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("decrypt")));
    Ok(())
}

#[test]
fn unavailable_keyring_writes_nothing() -> TestResult {
    let dir = temp_dir("no-keyring")?;
    let store = TurnCheckpointStore::open(&dir, Arc::new(NoKeyring))?;
    let err = store.record(SESSION, None, "a", Some(SECRET), POST, 1);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("keyring unavailable")));
    assert!(blob_files(&dir)?.is_empty());
    assert!(store.turns()?.is_empty());
    assert!(!contains(&all_bytes(&dir)?, b"sk-proj-"));
    Ok(())
}

#[test]
fn missing_key_is_never_replaced_while_checkpoints_exist() -> TestResult {
    let (dir, keys) = fresh("missing-key")?;
    let turn = open(&dir, &keys)?.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
    keys.wipe();
    let store = open(&dir, &keys)?;
    let err = store.record(SESSION, None, "a", Some(b"next"), POST, 2);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("missing")));
    assert!(keys.ids().is_empty());
    assert!(store.turn_changes(turn).is_err());
    // Listing needs no key, so the operator can still inspect and clear.
    assert_eq!(store.turns()?.len(), 1);
    Ok(())
}

#[test]
fn clear_deletes_blobs_and_the_key() -> TestResult {
    let (dir, keys) = fresh("clear")?;
    let store = open(&dir, &keys)?;
    store.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
    let first = keys.ids();
    assert_eq!(first.len(), 1);
    store.clear()?;
    assert!(keys.ids().is_empty());
    assert!(blob_files(&dir)?.is_empty());
    assert!(store.turns()?.is_empty());
    let turn = store.record(SESSION, None, "a", Some(b"again"), POST, 2)?;
    assert_ne!(keys.ids(), first);
    assert_eq!(
        store.turn_changes(turn)?,
        vec![change("a", Some(b"again"), POST)]
    );
    Ok(())
}

#[test]
fn row_capacity_fails_closed() -> TestResult {
    let (dir, keys) = fresh("rows")?;
    let store = TurnCheckpointStore::open_with_limits(&dir, keys, 2, BIG)?;
    let turn = store.record(SESSION, None, "a", Some(b"1"), POST, 1)?;
    store.record(SESSION, Some(turn), "b", Some(b"2"), POST, 2)?;
    let err = store.record(SESSION, Some(turn), "c", Some(b"3"), POST, 3);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("capacity")));
    assert_eq!(store.turn_changes(turn)?.len(), 2);
    assert_eq!(blob_files(&dir)?.len(), 2);
    Ok(())
}

#[test]
fn byte_capacity_fails_closed_without_writing() -> TestResult {
    let (dir, keys) = fresh("bytes")?;
    // One sealed blob is the content plus less than 100 bytes of overhead.
    let store = TurnCheckpointStore::open_with_limits(&dir, keys, 100, 1_200)?;
    store.record(SESSION, None, "a", Some(&[1u8; 1_000]), POST, 1)?;
    let err = store.record(SESSION, None, "b", Some(&[2u8; 500]), POST, 2);
    assert!(matches!(err, Err(KernelError::Storage(ref m)) if m.contains("capacity")));
    assert_eq!(store.turns()?.len(), 1);
    assert_eq!(blob_files(&dir)?.len(), 1);
    Ok(())
}

#[test]
fn turn_numbers_are_monotonic_and_not_reused_after_discard() -> TestResult {
    let (dir, keys) = fresh("monotonic")?;
    let store = open(&dir, &keys)?;
    let first = store.record(SESSION, None, "a", Some(b"1"), POST, 1)?;
    let second = store.record(SESSION, None, "a", Some(b"2"), POST, 2)?;
    assert!(second > first);
    store.discard(&store.load_turn(second)?)?;
    drop(store);
    let store = open(&dir, &keys)?;
    let third = store.record(SESSION, None, "a", Some(b"3"), POST, 3)?;
    assert!(third > second);
    Ok(())
}

#[test]
fn turn_changes_keep_earliest_pre_image_and_latest_post_digest() -> TestResult {
    let (dir, keys) = fresh("merge")?;
    let store = open(&dir, &keys)?;
    let turn = store.record(SESSION, None, "a", Some(b"v0"), [1u8; 32], 1)?;
    store.record(SESSION, Some(turn), "a", Some(b"v1"), [2u8; 32], 2)?;
    store.record(SESSION, Some(turn), "new", None, [3u8; 32], 3)?;
    store.record(SESSION, Some(turn), "new", Some(b""), [4u8; 32], 4)?;
    assert_eq!(
        store.turn_changes(turn)?,
        vec![
            change("a", Some(b"v0"), [2u8; 32]),
            change("new", None, [4u8; 32]),
        ]
    );
    Ok(())
}

#[test]
fn discard_removes_only_the_blobs_of_that_turn() -> TestResult {
    let (dir, keys) = fresh("gc")?;
    let store = open(&dir, &keys)?;
    let first = store.record(SESSION, None, "a", Some(b"kept"), POST, 1)?;
    let second = store.record(SESSION, None, "b", Some(b"gone"), POST, 2)?;
    store.record(SESSION, Some(second), "c", None, POST, 3)?;
    store.discard(&store.load_turn(second)?)?;
    assert_eq!(blob_files(&dir)?.len(), 1);
    assert_eq!(
        store.turn_changes(first)?,
        vec![change("a", Some(b"kept"), POST)]
    );
    assert!(store.turn_changes(second)?.is_empty());
    Ok(())
}

#[test]
fn unsafe_paths_are_rejected() -> TestResult {
    let (dir, keys) = fresh("paths")?;
    let store = open(&dir, &keys)?;
    for bad in ["", "  ", "/etc/passwd", "../x", "a/../../x", "a\\b", "a\nb"] {
        assert!(
            store
                .record(SESSION, None, bad, Some(b"x"), POST, 1)
                .is_err(),
            "expected reject for {bad:?}"
        );
    }
    assert!(store.turns()?.is_empty());
    Ok(())
}

#[cfg(unix)]
#[test]
fn symlinked_blob_and_store_dir_fail_closed() -> TestResult {
    let (dir, keys) = fresh("symlink")?;
    let store = open(&dir, &keys)?;
    let turn = store.record(SESSION, None, "a", Some(b"original"), POST, 1)?;
    let blob = blob_files(&dir)?.remove(0);
    let outside = dir.join("outside");
    std::fs::rename(&blob, &outside)?;
    std::os::unix::fs::symlink(&outside, &blob)?;
    assert!(store.turn_changes(turn).is_err());

    let link = temp_dir("symlink-dir")?.join("link");
    std::os::unix::fs::symlink(&dir, &link)?;
    assert!(open(&link, &keys).is_err());
    Ok(())
}

#[test]
fn table_definition_matches_kernel_schema() {
    fn table_block(ddl: &str) -> Option<String> {
        let start = ddl.find("file_turn_checkpoints (")?;
        let rest = &ddl[start..];
        let end = rest.find(") STRICT;")?;
        Some(rest[..end].split_whitespace().collect::<Vec<_>>().join(" "))
    }
    let kernel = table_block(KERNEL_V1_DDL);
    assert!(kernel.is_some());
    assert_eq!(table_block(TURN_CHECKPOINT_DDL), kernel);
}

#[test]
fn discard_keeps_an_edit_that_arrives_after_the_load() -> TestResult {
    let (dir, keys) = fresh("late")?;
    let store = open(&dir, &keys)?;
    let turn = store.record(SESSION, None, "a", Some(b"before a"), POST, 1)?;
    let loaded = store.load_turn(turn)?;
    // A running agent adds to the same turn while `/undo` restores it.
    store.record(SESSION, Some(turn), "b", Some(b"before b"), POST, 2)?;
    store.discard(&loaded)?;
    assert_eq!(
        store.turn_changes(turn)?,
        vec![change("b", Some(b"before b"), POST)]
    );
    assert_eq!(blob_files(&dir)?.len(), 1);
    Ok(())
}
