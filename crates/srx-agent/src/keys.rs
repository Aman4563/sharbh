//! OS keyring custody of the `/undo` checkpoint encryption keys (`C-04`).

use srx_kernel::KernelError;
use srx_sandbox_sys::keychain::{KeychainError, KeychainRef, KeychainStore};
use srx_store::{CheckpointKey, CheckpointKeyStore};
use std::sync::Arc;
use zeroize::Zeroizing;

const SERVICE: &str = "sharbh.checkpoints";
const HEX_LEN: usize = 64;

/// [`CheckpointKeyStore`] over a keychain. It stores each key as hex text.
#[derive(Debug)]
pub struct KeychainCheckpointKeys<S>(S);

impl<S: KeychainStore> KeychainCheckpointKeys<S> {
    pub fn new(chain: S) -> Self {
        Self(chain)
    }
}

/// Names each keyring entry after its workspace, so that a store directory
/// copied over another workspace finds no key.
pub(crate) struct ScopedKeys {
    pub(crate) scope: String,
    pub(crate) keys: Arc<dyn CheckpointKeyStore>,
}

impl ScopedKeys {
    fn name(&self, key_id: &str) -> String {
        format!("{}.{key_id}", self.scope)
    }
}

impl CheckpointKeyStore for ScopedKeys {
    fn load(&self, key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        self.keys.load(&self.name(key_id))
    }

    fn save(&self, key_id: &str, key: &CheckpointKey) -> Result<(), KernelError> {
        self.keys.save(&self.name(key_id), key)
    }

    fn delete(&self, key_id: &str) -> Result<(), KernelError> {
        self.keys.delete(&self.name(key_id))
    }
}

/// Keyring of this platform: Keychain, Credential Manager, or Secret Service.
pub fn os_checkpoint_keys() -> Arc<dyn CheckpointKeyStore> {
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let chain = srx_sandbox_sys::keychain::OsKeychainStore::new();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let chain = srx_sandbox_sys::SecretToolStore::system(std::time::Duration::from_secs(30));
    Arc::new(KeychainCheckpointKeys::new(chain))
}

fn reference(key_id: &str) -> Result<KeychainRef, KernelError> {
    KeychainRef::parse(&format!("keychain://{SERVICE}/{key_id}")).map_err(unavailable)
}

fn unavailable(err: KeychainError) -> KernelError {
    KernelError::Storage(format!(
        "keyring unavailable ({err}); unlock or install the OS keyring, \
         or run with --ephemeral-checkpoints (no durable /undo)"
    ))
}

/// Error text never includes the stored value.
fn malformed() -> KernelError {
    KernelError::Storage("the checkpoint key in the keyring is malformed".to_owned())
}

fn decode(text: &str) -> Result<CheckpointKey, KernelError> {
    if text.len() != HEX_LEN || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(malformed());
    }
    let mut key = Zeroizing::new([0u8; HEX_LEN / 2]);
    for (i, slot) in key.iter_mut().enumerate() {
        *slot = text
            .get(2 * i..2 * i + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
            .ok_or_else(malformed)?;
    }
    Ok(CheckpointKey::new(*key))
}

impl<S: KeychainStore> CheckpointKeyStore for KeychainCheckpointKeys<S> {
    fn load(&self, key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        match self.0.read_secret(&reference(key_id)?) {
            Ok(text) => decode(&text).map(Some),
            Err(KeychainError::NotFound) => Ok(None),
            Err(e) => Err(unavailable(e)),
        }
    }

    fn save(&self, key_id: &str, key: &CheckpointKey) -> Result<(), KernelError> {
        let text = Zeroizing::new(key.iter().map(|b| format!("{b:02x}")).collect::<String>());
        self.0
            .write_secret(&reference(key_id)?, &text)
            .map_err(unavailable)
    }

    fn delete(&self, key_id: &str) -> Result<(), KernelError> {
        match self.0.delete_secret(&reference(key_id)?) {
            Ok(()) | Err(KeychainError::NotFound) => Ok(()),
            Err(e) => Err(unavailable(e)),
        }
    }
}
