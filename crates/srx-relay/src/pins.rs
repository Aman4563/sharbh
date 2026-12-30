//! Durable P-256 device pins and revocation tombstones for the gateway (`#1481`).
//!
//! `<state_dir>/pins/p256.json` (`0600`) is the only copy. Each operation reads the file
//! again, so an unreadable or corrupt file denies every P-256 approval. An exclusive lock
//! serializes writers in separate processes. A pinned key never changes, and a revoked
//! device ID never returns to the pinned state.

use crate::RelayError;
use serde::{Deserialize, Serialize};
use srx_sys::{NativeFs, OsFs};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::TryLockError;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;

const PIN_DIR: &str = "pins";
const PIN_FILE: &str = "p256.json";
const LOCK_FILE: &str = "p256.lock";
const PIN_VERSION: u32 = 1;
/// Holds `4,096` keys and `4,096` tombstones with escaped `128`-byte device IDs.
const MAX_PIN_FILE_BYTES: u64 = 4 * 1024 * 1024;
const LOCK_WAIT: Duration = Duration::from_secs(2);
const LOCK_RETRY: Duration = Duration::from_millis(10);
const P256_KEY_HEX_LEN: usize = 130;
const MAX_P256_FIELD_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Pin {
    Key(String),
    Revoked,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PinFile {
    version: u32,
    pins: BTreeMap<String, Pin>,
}

/// Why the store refused to accept a device key.
#[derive(Debug)]
pub(crate) enum PinRejection {
    Mismatch,
    Revoked,
    Full,
    Unavailable(RelayError),
}

/// Returns `true` when `value` is a legal P-256 approval, device, or nonce field.
pub(crate) fn is_valid_p256_field(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_P256_FIELD_BYTES
        && !value.contains('|')
        && !value
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || crate::is_invisible_format(c))
}

#[derive(Debug)]
pub(crate) struct PinStore {
    dir: PathBuf,
    max_devices: usize,
}

fn unavailable(detail: impl std::fmt::Display) -> RelayError {
    RelayError::ConfigInvalid {
        detail: format!("P-256 pin store unavailable: {detail}"),
    }
}

/// Returns `false` for a missing path. Every other failure or file type is an error.
fn exists_as(path: &Path, directory: bool) -> Result<bool, RelayError> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) => {
            let kind = meta.file_type();
            if kind.is_symlink() || kind.is_dir() != directory {
                return Err(unavailable("path is a symlink or has the wrong file type"));
            }
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(unavailable(e)),
    }
}

impl PinStore {
    pub(crate) fn new(state_dir: &Path, max_devices: usize) -> Self {
        Self {
            dir: state_dir.join(PIN_DIR),
            max_devices,
        }
    }

    /// Reads the current pins. Fails closed on any state other than absent or well formed.
    pub(crate) fn verify_readable(&self) -> Result<(), RelayError> {
        self.load().map(|_| ())
    }

    /// Accepts `pubkey` for `device_id`. The first key is durable before this returns.
    pub(crate) fn pin_or_verify(&self, device_id: &str, pubkey: &[u8]) -> Result<(), PinRejection> {
        if !is_valid_p256_field(device_id)
            || pubkey.len().saturating_mul(2) != P256_KEY_HEX_LEN
            || pubkey.first() != Some(&0x04)
        {
            return Err(PinRejection::Unavailable(unavailable(
                "invalid device ID or uncompressed P-256 public key",
            )));
        }
        let mut presented = String::with_capacity(pubkey.len().saturating_mul(2));
        for byte in pubkey {
            let _ = write!(presented, "{byte:02x}");
        }
        let _lock = self.lock().map_err(PinRejection::Unavailable)?;
        let mut pins = self.load().map_err(PinRejection::Unavailable)?;
        match pins.get(device_id) {
            Some(Pin::Key(pinned)) if bool::from(pinned.as_bytes().ct_eq(presented.as_bytes())) => {
                Ok(())
            }
            Some(Pin::Key(_)) => Err(PinRejection::Mismatch),
            Some(Pin::Revoked) => Err(PinRejection::Revoked),
            None if pins.len() >= self.max_devices => Err(PinRejection::Full),
            None => {
                pins.insert(device_id.to_owned(), Pin::Key(presented));
                self.persist(pins).map_err(PinRejection::Unavailable)
            }
        }
    }

    /// Frees the slots of expired pairings, but only when no device key slot is left.
    ///
    /// `srxd` sets `expires_ns` once and never reuses a pairing ID, so these cannot approve again.
    pub(crate) fn reclaim(&self, expired: &[&str]) -> Result<(), RelayError> {
        if self.load()?.len() < self.max_devices {
            return Ok(());
        }
        let _lock = self.lock()?;
        let mut pins = self.load()?;
        if pins.len() < self.max_devices {
            return Ok(());
        }
        let before = pins.len();
        for id in expired {
            pins.remove(*id);
        }
        if pins.len() == before {
            return Ok(());
        }
        self.persist(pins)
    }

    /// Tombstones may exceed the key limit, so a full store still records a revocation.
    fn max_entries(&self) -> usize {
        self.max_devices.saturating_mul(2)
    }

    /// Records a durable tombstone for each device ID.
    pub(crate) fn revoke(&self, device_ids: &[&str]) -> Result<(), RelayError> {
        let is_pending = |pins: &BTreeMap<String, Pin>, id: &str| {
            is_valid_p256_field(id)
                && match pins.get(id) {
                    Some(pin) => *pin != Pin::Revoked,
                    None => pins.len() < self.max_entries(),
                }
        };
        let current = self.load()?;
        if !device_ids.iter().any(|id| is_pending(&current, id)) {
            return Ok(());
        }
        let _lock = self.lock()?;
        let mut pins = self.load()?;
        for id in device_ids {
            if is_pending(&pins, id) {
                pins.insert((*id).to_owned(), Pin::Revoked);
            }
        }
        self.persist(pins)
    }

    fn load(&self) -> Result<BTreeMap<String, Pin>, RelayError> {
        use std::io::Read;
        let path = self.dir.join(PIN_FILE);
        if !exists_as(&self.dir, true)? {
            return Ok(BTreeMap::new());
        }
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK);
        }
        let file = match options.open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
            Err(e) => return Err(unavailable(e)),
        };
        let meta = file.metadata().map_err(unavailable)?;
        if !meta.file_type().is_file() {
            return Err(unavailable("path is not a regular file"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() != 1 || (meta.mode() & 0o077) != 0 {
                return Err(unavailable(
                    "pin file must be owner-only with a single link",
                ));
            }
        }
        if meta.len() > MAX_PIN_FILE_BYTES {
            return Err(unavailable("pin file exceeds maximum size"));
        }
        let mut bytes = Vec::new();
        file.take(MAX_PIN_FILE_BYTES.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(unavailable)?;
        if (bytes.len() as u64) > MAX_PIN_FILE_BYTES {
            return Err(unavailable("pin file exceeds maximum size"));
        }
        let file: PinFile = serde_json::from_slice(&bytes).map_err(unavailable)?;
        let well_formed = file.version == PIN_VERSION
            && file.pins.len() <= self.max_entries()
            && file.pins.iter().all(|(id, pin)| {
                is_valid_p256_field(id)
                    && match pin {
                        Pin::Key(key) => {
                            key.len() == P256_KEY_HEX_LEN
                                && key.starts_with("04")
                                && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
                        }
                        Pin::Revoked => true,
                    }
            });
        if !well_formed {
            return Err(unavailable("unsupported version or invalid entry"));
        }
        Ok(file.pins)
    }

    /// Holds an exclusive advisory lock until the returned file drops.
    fn lock(&self) -> Result<std::fs::File, RelayError> {
        exists_as(&self.dir, true)?;
        srx_sys::ensure_private_dir(&self.dir, "p256-pin-dir").map_err(unavailable)?;
        let path = self.dir.join(LOCK_FILE);
        exists_as(&path, false)?;
        let mut options = std::fs::OpenOptions::new();
        options.create(true).read(true).append(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options
                .custom_flags(srx_sys::UNIX_O_NOFOLLOW | srx_sys::UNIX_O_NONBLOCK)
                .mode(0o600);
        }
        let file = options.open(path).map_err(unavailable)?;
        let meta = file.metadata().map_err(unavailable)?;
        if !meta.file_type().is_file() {
            return Err(unavailable("lock file is not a regular file"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() != 1 || (meta.mode() & 0o077) != 0 {
                return Err(unavailable(
                    "lock file must be owner-only with a single link",
                ));
            }
        }
        // A suspended lock holder must deny approvals, not stall them without limit.
        let deadline = Instant::now() + LOCK_WAIT;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(LOCK_RETRY);
                }
                Err(TryLockError::WouldBlock) => {
                    return Err(unavailable("another process holds the lock"));
                }
                Err(TryLockError::Error(e)) => return Err(unavailable(e)),
            }
        }
    }

    /// Replaces the pin file atomically. Call only while [`Self::lock`] is held.
    fn persist(&self, pins: BTreeMap<String, Pin>) -> Result<(), RelayError> {
        let bytes = serde_json::to_vec(&PinFile {
            version: PIN_VERSION,
            pins,
        })
        .map_err(unavailable)?;
        let root = srx_sys::ensure_private_dir(&self.dir, "p256-pin-dir").map_err(unavailable)?;
        NativeFs
            .write_atomic_under(&root, PIN_FILE, &bytes)
            .map_err(unavailable)?;
        // Make a newly created `pins` directory entry durable too.
        #[cfg(unix)]
        if let Some(parent) = self.dir.parent() {
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(srx_sys::UNIX_O_NOFOLLOW)
                .open(parent)
                .and_then(|dir| dir.sync_all())
                .map_err(unavailable)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY_A: [u8; 65] = [0x04; 65];

    fn key_b() -> [u8; 65] {
        let mut key = KEY_A;
        key[64] = 0x05;
        key
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("srx-pins-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn full_store_refuses_new_devices_and_keeps_known_ones() {
        let dir = scratch("full");
        let store = PinStore::new(&dir, 1);
        assert!(store.pin_or_verify("dev-a", &KEY_A).is_ok());
        assert!(matches!(
            store.pin_or_verify("dev-b", &KEY_A),
            Err(PinRejection::Full)
        ));
        // Expired pairings free slots later, so a full store still records a revocation.
        assert!(store.revoke(&["dev-b"]).is_ok());
        assert!(store.reclaim(&["dev-a"]).is_ok());
        assert!(matches!(
            store.pin_or_verify("dev-b", &KEY_A),
            Err(PinRejection::Revoked)
        ));
        // The live tombstone still holds the only key slot.
        assert!(matches!(
            store.pin_or_verify("dev-c", &KEY_A),
            Err(PinRejection::Full)
        ));
        assert!(store.reclaim(&["dev-b"]).is_ok());
        assert!(store.pin_or_verify("dev-a", &KEY_A).is_ok());
        assert!(store.revoke(&["dev-a"]).is_ok());
        assert!(matches!(
            store.pin_or_verify("dev-a", &KEY_A),
            Err(PinRejection::Revoked)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_store_reads_earlier_pins_and_tombstones() {
        let dir = scratch("reopen");
        let first = PinStore::new(&dir, 8);
        assert!(first.pin_or_verify("dev-a", &KEY_A).is_ok());
        // Revocation before the first pin also blocks the device.
        assert!(first.revoke(&["dev-b", "dev-b"]).is_ok());

        let second = PinStore::new(&dir, 8);
        assert!(second.pin_or_verify("dev-a", &KEY_A).is_ok());
        assert!(matches!(
            second.pin_or_verify("dev-a", &key_b()),
            Err(PinRejection::Mismatch)
        ));
        assert!(matches!(
            second.pin_or_verify("dev-b", &KEY_A),
            Err(PinRejection::Revoked)
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_ids_never_reach_the_file() {
        let dir = scratch("invalid");
        let store = PinStore::new(&dir, 8);
        assert!(store.revoke(&["", "a|b", "a b"]).is_ok());
        assert!(!dir.join(PIN_DIR).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_wrong_file_type_fails_closed() -> std::io::Result<()> {
        let dir = scratch("type");
        std::fs::create_dir_all(&dir)?;
        std::fs::write(dir.join(PIN_DIR), b"not a directory")?;
        let store = PinStore::new(&dir, 8);
        assert!(store.verify_readable().is_err());
        assert!(store.revoke(&["dev-a"]).is_err());
        assert!(matches!(
            store.pin_or_verify("dev-a", &KEY_A),
            Err(PinRejection::Unavailable(_))
        ));
        std::fs::remove_dir_all(&dir)
    }

    #[test]
    fn pin_or_verify_rejects_invalid_ids_and_pubkeys() {
        let dir = scratch("bad-key");
        let store = PinStore::new(&dir, 8);
        assert!(matches!(
            store.pin_or_verify("bad|id", &KEY_A),
            Err(PinRejection::Unavailable(_))
        ));
        assert!(matches!(
            store.pin_or_verify("dev-\u{202e}a", &KEY_A),
            Err(PinRejection::Unavailable(_))
        ));
        assert!(matches!(
            store.pin_or_verify("dev-a", &[0x04; 32]),
            Err(PinRejection::Unavailable(_))
        ));
        assert!(matches!(
            store.pin_or_verify("dev-a", &[0x02; 65]),
            Err(PinRejection::Unavailable(_))
        ));
        assert!(!dir.join(PIN_DIR).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_permissive_or_hardlinked_pin_file() -> std::io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("perms");
        let pin_dir = dir.join(PIN_DIR);
        std::fs::create_dir_all(&pin_dir)?;
        std::fs::set_permissions(&pin_dir, std::fs::Permissions::from_mode(0o700))?;
        let pin_path = pin_dir.join(PIN_FILE);
        std::fs::write(&pin_path, br#"{"version":1,"pins":{}}"#)?;
        std::fs::set_permissions(&pin_path, std::fs::Permissions::from_mode(0o644))?;
        let store = PinStore::new(&dir, 8);
        assert!(store.verify_readable().is_err());

        std::fs::set_permissions(&pin_path, std::fs::Permissions::from_mode(0o600))?;
        assert!(store.verify_readable().is_ok());

        let hardlink = dir.join("p256.hardlink");
        std::fs::hard_link(&pin_path, &hardlink)?;
        assert!(store.verify_readable().is_err());
        std::fs::remove_dir_all(&dir)
    }
}
