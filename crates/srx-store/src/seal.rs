//! `AES-256-GCM` sealing and key custody for `/undo` checkpoints.

use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use srx_kernel::KernelError;
use std::fmt;
use std::ops::Deref;
use zeroize::Zeroizing;

/// Bytes that sealing adds to a plaintext: the nonce and the tag.
pub(crate) const SEAL_OVERHEAD: usize = NONCE_LEN + 16;

/// One 256-bit checkpoint encryption key. It is zeroized on drop.
#[derive(Clone)]
pub struct CheckpointKey(Zeroizing<[u8; 32]>);

impl CheckpointKey {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(Zeroizing::new(bytes))
    }
}

impl Deref for CheckpointKey {
    type Target = [u8; 32];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl fmt::Debug for CheckpointKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CheckpointKey(..)")
    }
}

/// Custody of checkpoint keys. Production uses the OS keyring.
///
/// An `Err` means that the keyring cannot be used. The store then fails closed.
pub trait CheckpointKeyStore: Send + Sync {
    /// Returns `Ok(None)` when no key exists under `key_id`.
    fn load(&self, key_id: &str) -> Result<Option<CheckpointKey>, KernelError>;
    fn save(&self, key_id: &str, key: &CheckpointKey) -> Result<(), KernelError>;
    /// Removes a key. A missing key is not an error.
    fn delete(&self, key_id: &str) -> Result<(), KernelError>;
}

fn failed(what: &str) -> KernelError {
    KernelError::Storage(format!("turn checkpoint {what}"))
}

pub(crate) fn random<const N: usize>() -> Result<[u8; N], KernelError> {
    let mut out = [0u8; N];
    getrandom::fill(&mut out).map_err(|_| failed("random source failed"))?;
    Ok(out)
}

fn cipher(key: &CheckpointKey) -> Result<LessSafeKey, KernelError> {
    UnboundKey::new(&AES_256_GCM, key.as_slice())
        .map(LessSafeKey::new)
        .map_err(|_| failed("key is not usable"))
}

/// Encrypts `plain` under a fresh random nonce. Returns `nonce || ciphertext || tag`.
pub(crate) fn seal(key: &CheckpointKey, aad: &[u8], plain: &[u8]) -> Result<Vec<u8>, KernelError> {
    let nonce: [u8; NONCE_LEN] = random()?;
    let mut body = Vec::with_capacity(plain.len() + SEAL_OVERHEAD);
    body.extend_from_slice(plain);
    cipher(key)?
        .seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(aad),
            &mut body,
        )
        .map_err(|_| failed("encrypt failed"))?;
    body.splice(0..0, nonce);
    Ok(body)
}

/// Decrypts a [`seal`] result. Fails on a wrong key, changed bytes, or other `aad`.
pub(crate) fn open(key: &CheckpointKey, aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KernelError> {
    let denied = || failed("decrypt failed: wrong key or changed data");
    let (nonce, body) = sealed.split_first_chunk::<NONCE_LEN>().ok_or_else(denied)?;
    let mut body = body.to_vec();
    let len = cipher(key)?
        .open_in_place(
            Nonce::assume_unique_for_key(*nonce),
            Aad::from(aad),
            &mut body,
        )
        .map_err(|_| denied())?
        .len();
    body.truncate(len);
    Ok(body)
}
