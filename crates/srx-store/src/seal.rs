//! `AES-256-GCM` sealing and key custody for `/undo` checkpoints.

use aes_gcm::{
    Aes256Gcm, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use srx_kernel::KernelError;
use std::fmt;
use std::ops::Deref;
use zeroize::Zeroizing;

const NONCE_LEN: usize = 12;

/// Bytes that sealing adds to a plaintext: the nonce and the tag.
pub(crate) const SEAL_OVERHEAD: usize = NONCE_LEN + 16;

/// One 256-bit checkpoint encryption key. It is zeroized on drop.
#[derive(Clone)]
pub struct CheckpointKey(Zeroizing<[u8; 32]>);

impl CheckpointKey {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Generates a random 256-bit checkpoint key from the OS CSPRNG.
    pub fn generate() -> Result<Self, KernelError> {
        Ok(Self::new(random::<32>()?))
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

fn cipher(key: &CheckpointKey) -> Result<Aes256Gcm, KernelError> {
    Aes256Gcm::new_from_slice(key.as_slice()).map_err(|_| failed("key is not usable"))
}

/// Encrypts `plain` under a fresh random nonce. Returns `nonce || ciphertext || tag`.
pub(crate) fn seal(key: &CheckpointKey, aad: &[u8], plain: &[u8]) -> Result<Vec<u8>, KernelError> {
    let nonce_bytes: [u8; NONCE_LEN] = random()?;
    let nonce = Nonce::from(nonce_bytes);
    let ciphertext = cipher(key)?
        .encrypt(&nonce, Payload { msg: plain, aad })
        .map_err(|_| failed("encrypt failed"))?;
    let mut out = Vec::with_capacity(NONCE_LEN + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypts a [`seal`] result. Fails on a wrong key, changed bytes, or other `aad`.
pub(crate) fn open(key: &CheckpointKey, aad: &[u8], sealed: &[u8]) -> Result<Vec<u8>, KernelError> {
    let denied = || failed("decrypt failed: wrong key or changed data");
    let (nonce_bytes, body) = sealed.split_first_chunk::<NONCE_LEN>().ok_or_else(denied)?;
    let nonce = Nonce::from(*nonce_bytes);
    cipher(key)?
        .decrypt(&nonce, Payload { msg: body, aad })
        .map_err(|_| denied())
}

/// Encrypts `plain` under `key` with a fresh random nonce and associated data `aad`.
pub fn seal_checkpoint_bytes(
    key: &CheckpointKey,
    aad: &[u8],
    plain: &[u8],
) -> Result<Vec<u8>, KernelError> {
    seal(key, aad, plain)
}

/// Decrypts bytes produced by [`seal_checkpoint_bytes`], failing closed on wrong key, tamper, or AAD mismatch.
pub fn open_checkpoint_bytes(
    key: &CheckpointKey,
    aad: &[u8],
    sealed: &[u8],
) -> Result<Vec<u8>, KernelError> {
    open(key, aad, sealed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex_bytes(hex: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(hex.len() / 2);
        let bytes = hex.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            let pair = std::str::from_utf8(&bytes[i..i + 2]).unwrap_or("00");
            out.push(u8::from_str_radix(pair, 16).unwrap_or(0));
            i += 2;
        }
        out
    }

    #[test]
    fn nist_aes_256_gcm_vectors_and_tamper_rejection() {
        // NIST CAVS gcmEncryptExtIV256.rsp vector (non-empty plaintext).
        let key_pt = hex_bytes("460fc864972261c2560e1eb88761ff1c992b982497bd2ac36c04071cbb8e5d99");
        let key_arr: [u8; 32] = key_pt.try_into().unwrap_or([0u8; 32]);
        let key = CheckpointKey::new(key_arr);
        let nonce = hex_bytes("8a4a16b9e210eb68bcb6f58d");
        let plaintext = hex_bytes("99e4e926ffe927f691893fb79a96b067");
        let ct = hex_bytes("133fc15751621b5f325c7ff71ce08324");
        let tag = hex_bytes("ec4e87e0cf74a13618d0b68636ba9fa7");

        let mut sealed = Vec::with_capacity(nonce.len() + ct.len() + tag.len());
        sealed.extend_from_slice(&nonce);
        sealed.extend_from_slice(&ct);
        sealed.extend_from_slice(&tag);

        let opened = open(&key, b"", &sealed);
        assert_eq!(opened.ok(), Some(plaintext));

        // Wrong AAD must fail closed.
        assert!(open(&key, b"wrong-aad", &sealed).is_err());

        // Single bit-flip in ciphertext/tag must fail closed.
        let mut tampered = sealed.clone();
        tampered[NONCE_LEN] ^= 0x01;
        assert!(open(&key, b"", &tampered).is_err());

        // Round-trip through seal() with non-empty AAD.
        let rt = seal(&key, b"row-aad-v1", b"checkpoint payload")
            .unwrap_or_else(|e| panic!("seal failed: {e}"));
        assert_eq!(rt.len(), b"checkpoint payload".len() + SEAL_OVERHEAD);
        assert_eq!(
            open(&key, b"row-aad-v1", &rt).ok(),
            Some(b"checkpoint payload".to_vec())
        );
        assert!(open(&key, b"row-aad-v2", &rt).is_err());

        // NIST CAVS vector with non-empty AAD (empty plaintext).
        let aad_key: [u8; 32] =
            hex_bytes("78dc4e0aaf52d935c3c01eea57428f00ca1fd475f5da86a49c8dd73d68c8e223")
                .try_into()
                .unwrap_or([0u8; 32]);
        let aad_nonce = hex_bytes("d79cf22d504cc793c3fb6c8a");
        let aad = hex_bytes("b96baa8c1c75a671bfb2d08d06be5f36");
        let aad_tag = hex_bytes("3e5d486aa2e30b22e040b85723a06e76");
        let mut aad_sealed = Vec::with_capacity(aad_nonce.len() + aad_tag.len());
        aad_sealed.extend_from_slice(&aad_nonce);
        aad_sealed.extend_from_slice(&aad_tag);
        assert_eq!(
            open(&CheckpointKey::new(aad_key), &aad, &aad_sealed).ok(),
            Some(Vec::new())
        );
        assert!(open(&CheckpointKey::new(aad_key), b"", &aad_sealed).is_err());
    }
}
