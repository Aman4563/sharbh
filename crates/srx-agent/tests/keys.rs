//! Custody of `/undo` checkpoint keys in a keychain (`C-04`).

use srx_agent::KeychainCheckpointKeys;
use srx_sandbox_sys::keychain::{InMemoryKeychainStore, KeychainError, KeychainRef, KeychainStore};
use srx_store::{CheckpointKey, CheckpointKeyStore};
use std::sync::Arc;
use zeroize::Zeroizing;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Clone, Default)]
struct Shared(Arc<InMemoryKeychainStore>);

impl KeychainStore for Shared {
    fn write_secret(&self, r: &KeychainRef, s: &str) -> Result<(), KeychainError> {
        self.0.write_secret(r, s)
    }

    fn read_secret(&self, r: &KeychainRef) -> Result<Zeroizing<String>, KeychainError> {
        self.0.read_secret(r)
    }

    fn delete_secret(&self, r: &KeychainRef) -> Result<(), KeychainError> {
        self.0.delete_secret(r)
    }
}

struct Locked;

impl KeychainStore for Locked {
    fn write_secret(&self, _r: &KeychainRef, _s: &str) -> Result<(), KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }

    fn read_secret(&self, _r: &KeychainRef) -> Result<Zeroizing<String>, KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }

    fn delete_secret(&self, _r: &KeychainRef) -> Result<(), KeychainError> {
        Err(KeychainError::LockedOrCanceled)
    }
}

#[test]
fn key_round_trips_through_the_keychain() -> TestResult {
    let chain = Shared::default();
    let keys = KeychainCheckpointKeys::new(chain.clone());
    assert!(keys.load("abc")?.is_none());
    keys.save("abc", &CheckpointKey::new([0x5A; 32]))?;
    let stored = chain.read_secret(&KeychainRef::parse("keychain://sharbh.checkpoints/abc")?)?;
    assert_eq!(stored.as_str(), "5a".repeat(32));
    assert_eq!(keys.load("abc")?.map(|k| *k), Some([0x5A; 32]));
    keys.delete("abc")?;
    keys.delete("abc")?;
    assert!(keys.load("abc")?.is_none());
    Ok(())
}

#[test]
fn locked_keychain_fails_closed_with_the_way_out() {
    let keys = KeychainCheckpointKeys::new(Locked);
    let key = CheckpointKey::new([1; 32]);
    for result in [
        keys.load("abc").map(|_| ()),
        keys.save("abc", &key),
        keys.delete("abc"),
    ] {
        let message = result.err().map(|e| e.to_string()).unwrap_or_default();
        assert!(message.contains("keyring unavailable"), "{message}");
        assert!(message.contains("--ephemeral-checkpoints"), "{message}");
    }
}

#[test]
fn malformed_stored_key_fails_closed() -> TestResult {
    let chain = Shared::default();
    let reference = KeychainRef::parse("keychain://sharbh.checkpoints/abc")?;
    for bad in ["zz".repeat(32), "5a".repeat(31), "é".repeat(32)] {
        chain.write_secret(&reference, &bad)?;
        let message = KeychainCheckpointKeys::new(chain.clone())
            .load("abc")
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(message.contains("malformed"), "{message}");
        assert!(!message.contains(&bad), "{message}");
    }
    assert!(KeychainCheckpointKeys::new(chain).load("a/b").is_err());
    Ok(())
}
