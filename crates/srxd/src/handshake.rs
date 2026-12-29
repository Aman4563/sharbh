//! Handshake authentication authority for local IPC connections.
//!
//! The authority holds the registered capability-token digests and the sealed
//! reconnect secret. It fails closed: an unknown or revoked token digest is
//! rejected, and a reconnect request is rejected when no reconnect secret is
//! configured. Same-UID `OsPeerCredOnly` clients pass through to the OS
//! peer-credential checks in `server.rs`.

use std::sync::RwLock;

use sha2::{Digest, Sha256};
use srx_proto::{ClientHello, HandshakeAuth, Ready, ReconnectSecret, ServerHello, ct_eq_32};

use crate::DaemonError;

/// Domain separator for capability-token digests.
const TOKEN_DIGEST_DOMAIN: &[u8] = b"srx-capability-token-v1\0";

/// Hard cap on simultaneously registered capability-token digests.
pub const MAX_TOKEN_DIGESTS: usize = 1024;

/// Registered token digests and reconnect secret for handshake checks.
#[derive(Debug, Default)]
pub struct HandshakeAuthority {
    tokens: RwLock<Vec<[u8; 32]>>,
    reconnect_secret: RwLock<Option<ReconnectSecret>>,
}

fn poisoned() -> DaemonError {
    DaemonError::Io("handshake authority lock poisoned".to_owned())
}

fn rejected(reason: &str) -> DaemonError {
    DaemonError::Policy(format!("handshake rejected: {reason}"))
}

impl HandshakeAuthority {
    /// Creates an empty authority that accepts no token digest and no reconnect.
    pub fn new() -> Self {
        Self::default()
    }

    /// Computes the wire digest of a raw 32-byte capability token.
    pub fn token_digest(raw_token: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(TOKEN_DIGEST_DOMAIN);
        hasher.update(raw_token);
        hasher.finalize().into()
    }

    /// Registers one capability-token digest. Duplicate digests are ignored.
    pub fn register_token_digest(&self, digest: [u8; 32]) -> Result<(), DaemonError> {
        if digest == [0u8; 32] {
            return Err(DaemonError::BadRequest(
                "capability token digest must be non-zero".to_owned(),
            ));
        }
        let mut tokens = self.tokens.write().map_err(|_| poisoned())?;
        if tokens.iter().any(|t| ct_eq_32(t, &digest)) {
            return Ok(());
        }
        if tokens.len() >= MAX_TOKEN_DIGESTS {
            return Err(DaemonError::Policy(
                "capability token registry is full".to_owned(),
            ));
        }
        tokens.push(digest);
        Ok(())
    }

    /// Revokes one capability-token digest. Returns `true` when it was present.
    pub fn revoke_token_digest(&self, digest: &[u8; 32]) -> Result<bool, DaemonError> {
        let mut tokens = self.tokens.write().map_err(|_| poisoned())?;
        let before = tokens.len();
        tokens.retain(|t| !ct_eq_32(t, digest));
        Ok(tokens.len() != before)
    }

    /// Installs the sealed daemon-to-shim reconnect secret.
    pub fn set_reconnect_secret(&self, secret: ReconnectSecret) -> Result<(), DaemonError> {
        *self.reconnect_secret.write().map_err(|_| poisoned())? = Some(secret);
        Ok(())
    }

    /// Removes the reconnect secret, so later reconnect requests fail closed.
    pub fn clear_reconnect_secret(&self) -> Result<(), DaemonError> {
        *self.reconnect_secret.write().map_err(|_| poisoned())? = None;
        Ok(())
    }

    /// Checks a presented digest against every registered digest in constant time.
    fn token_known(&self, presented: &[u8; 32]) -> Result<bool, DaemonError> {
        let tokens = self.tokens.read().map_err(|_| poisoned())?;
        let mut found = 0u8;
        for t in tokens.iter() {
            found |= u8::from(ct_eq_32(t, presented));
        }
        // The all-zero digest is never valid, even if a caller bypassed registration.
        let nonzero = u8::from(!ct_eq_32(presented, &[0u8; 32]));
        Ok((found & nonzero) == 1)
    }

    /// Authenticates a `ClientHello` and returns whether `Ready` must carry a reconnect MAC.
    pub fn verify_hello(&self, hello: &ClientHello) -> Result<bool, DaemonError> {
        match hello.auth {
            HandshakeAuth::OsPeerCredOnly => Ok(false),
            HandshakeAuth::CapabilityTokenDigest(digest) => {
                if self.token_known(&digest)? {
                    Ok(false)
                } else {
                    Err(rejected("unknown or revoked capability token"))
                }
            }
            HandshakeAuth::ReconnectChallenge => {
                if hello.client_nonce == [0u8; 32] {
                    return Err(rejected("reconnect requires a non-zero client nonce"));
                }
                let configured = self
                    .reconnect_secret
                    .read()
                    .map_err(|_| poisoned())?
                    .is_some();
                if configured {
                    Ok(true)
                } else {
                    Err(rejected("reconnect secret not configured"))
                }
            }
        }
    }

    /// Verifies the client `Ready` against the `ServerHello` the daemon sent.
    pub fn verify_ready(
        &self,
        hello: &ClientHello,
        server_hello: &ServerHello,
        ready: &Ready,
    ) -> Result<(), DaemonError> {
        if ready.negotiated != server_hello.negotiated {
            return Err(DaemonError::BadRequest(
                "Ready negotiated version mismatch".to_owned(),
            ));
        }
        if !server_hello.requires_reconnect_mac {
            if ready.reconnect_mac.is_some() {
                return Err(rejected("unexpected reconnect MAC"));
            }
            return Ok(());
        }
        let Some(mac) = ready.reconnect_mac.as_ref() else {
            return Err(rejected("missing reconnect MAC"));
        };
        let guard = self.reconnect_secret.read().map_err(|_| poisoned())?;
        let Some(secret) = guard.as_ref() else {
            return Err(rejected("reconnect secret not configured"));
        };
        let ok = secret
            .verify_challenge_mac(&hello.client_nonce, &server_hello.daemon_nonce, mac)
            .map_err(|_| rejected("reconnect MAC check failed"))?;
        if ok {
            Ok(())
        } else {
            Err(rejected("invalid reconnect MAC"))
        }
    }
}
