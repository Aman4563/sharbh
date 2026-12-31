//! Signed `ScheduledGrantV1` contracts and verification helpers (`ADR-0046`).

use crate::{
    EgressTier, KernelError, LinearSecretMatcher, SandboxTier, is_bidi_override,
    is_invisible_format, to_jcs,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use srx_proto::{MAX_GRANT_KEY_ID_BYTES, ScheduledGrantDepClass};
use subtle::ConstantTimeEq;

/// Domain-separation prefix for Ed25519 `ScheduledGrantV1` signatures.
pub const SCHEDULED_GRANT_DOMAIN: &[u8] = b"srx.scheduled_grant.v1\0";

/// Maximum TTL for a `RepoScoped` scheduled grant (`7 days`).
pub const MAX_GRANT_TTL_REPO_SCOPED_NS: i64 = 7 * 24 * 3_600 * 1_000_000_000;

/// Maximum TTL for an `ExternalOnly` scheduled grant (`24 hours`).
pub const MAX_GRANT_TTL_EXTERNAL_ONLY_NS: i64 = 24 * 3_600 * 1_000_000_000;

/// Unsigned canonical payload for an Ed25519-signed scheduled automation grant (`ADR-0046`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScheduledGrantV1 {
    pub grant_id: [u8; 16],
    pub automation_id: [u8; 16],
    pub workspace_id: [u8; 16],
    pub dep_class: ScheduledGrantDepClass,
    pub issuer_key_id: String,
    pub revocation_epoch: u64,
    pub repo_head_oid: Vec<u8>,
    pub allow_head_drift: bool,
    pub prompt_blake3: [u8; 32],
    pub allowed_tools_blake3: [u8; 32],
    pub max_runs: u64,
    pub max_usd_per_day_micro_usd: u64,
    pub max_usd_total_micro_usd: u64,
    pub sandbox_tier: SandboxTier,
    pub egress_tier: EgressTier,
    pub not_before_ns: i64,
    pub expires_ns: i64,
}

impl ScheduledGrantV1 {
    /// Validates identifiers, bounds, sandbox floor, TTL cap, and `K-INV-12` hygiene.
    pub fn validate(&self) -> Result<(), KernelError> {
        if self.grant_id == [0u8; 16] {
            return Err(KernelError::Storage(
                "scheduled grant_id must not be all-zero".to_owned(),
            ));
        }
        if self.automation_id == [0u8; 16] {
            return Err(KernelError::Storage(
                "scheduled automation_id must not be all-zero".to_owned(),
            ));
        }
        if self.workspace_id == [0u8; 16] {
            return Err(KernelError::Storage(
                "scheduled workspace_id must not be all-zero".to_owned(),
            ));
        }
        if self.prompt_blake3 == [0u8; 32] {
            return Err(KernelError::Storage(
                "scheduled prompt_blake3 must not be all-zero".to_owned(),
            ));
        }
        if self.allowed_tools_blake3 == [0u8; 32] {
            return Err(KernelError::Storage(
                "scheduled allowed_tools_blake3 must not be all-zero".to_owned(),
            ));
        }
        if self.issuer_key_id.is_empty() || self.issuer_key_id.len() > MAX_GRANT_KEY_ID_BYTES {
            return Err(KernelError::Storage(format!(
                "scheduled issuer_key_id must be 1..={MAX_GRANT_KEY_ID_BYTES} bytes"
            )));
        }
        if !self.issuer_key_id.is_ascii()
            || self.issuer_key_id.chars().any(|c| {
                c.is_control() || c.is_whitespace() || is_invisible_format(c) || is_bidi_override(c)
            })
        {
            return Err(KernelError::Storage(
                "scheduled issuer_key_id must be printable ASCII without whitespace or controls"
                    .to_owned(),
            ));
        }
        if !LinearSecretMatcher::new()
            .find_matches(self.issuer_key_id.as_bytes())
            .is_empty()
        {
            return Err(KernelError::Storage(
                "scheduled issuer_key_id contains potential secret material".to_owned(),
            ));
        }
        if !matches!(self.repo_head_oid.len(), 20 | 32)
            || self.repo_head_oid.iter().all(|&b| b == 0)
        {
            return Err(KernelError::Storage(
                "scheduled repo_head_oid must be a non-zero 20-byte or 32-byte digest".to_owned(),
            ));
        }
        if self.max_runs < 1 {
            return Err(KernelError::Storage(
                "scheduled max_runs must be at least 1".to_owned(),
            ));
        }
        if self.max_usd_per_day_micro_usd > self.max_usd_total_micro_usd {
            return Err(KernelError::Storage(
                "scheduled max_usd_per_day_micro_usd exceeds max_usd_total_micro_usd".to_owned(),
            ));
        }
        // In Sharbh's SandboxTier ordering, Tier1MicroVm (1) is strongest and Tier3WorktreeOnly (3) is weakest.
        if !matches!(
            self.sandbox_tier,
            SandboxTier::Tier1MicroVm | SandboxTier::Tier2OsSandbox
        ) {
            return Err(KernelError::Storage(
                "scheduled sandbox_tier must be Tier1MicroVm or Tier2OsSandbox".to_owned(),
            ));
        }
        if self.expires_ns <= self.not_before_ns {
            return Err(KernelError::Storage(
                "scheduled expires_ns must exceed not_before_ns".to_owned(),
            ));
        }
        let ttl_ns = self
            .expires_ns
            .checked_sub(self.not_before_ns)
            .ok_or_else(|| KernelError::Storage("scheduled grant TTL overflow".to_owned()))?;
        let ttl_cap = match self.dep_class {
            ScheduledGrantDepClass::RepoScoped => MAX_GRANT_TTL_REPO_SCOPED_NS,
            ScheduledGrantDepClass::ExternalOnly => MAX_GRANT_TTL_EXTERNAL_ONLY_NS,
        };
        if ttl_ns > ttl_cap {
            return Err(KernelError::Storage(format!(
                "scheduled grant TTL {ttl_ns} ns exceeds {} cap {ttl_cap} ns",
                self.dep_class.as_str()
            )));
        }
        Ok(())
    }

    /// Returns domain-separated RFC 8785 JCS bytes ready for Ed25519 signing or verification.
    pub fn canonical_signing_bytes(&self) -> Result<Vec<u8>, KernelError> {
        self.validate()?;
        let val = serde_json::to_value(self)
            .map_err(|e| KernelError::Storage(format!("serialize ScheduledGrantV1: {e}")))?;
        let jcs = to_jcs(&val)?;
        let mut out = Vec::with_capacity(SCHEDULED_GRANT_DOMAIN.len() + jcs.len());
        out.extend_from_slice(SCHEDULED_GRANT_DOMAIN);
        out.extend_from_slice(jcs.as_bytes());
        Ok(out)
    }
}

/// Validates that an Ed25519 verifying key is non-zero and not a small-order weak key.
pub fn validate_grant_pubkey(bytes: &[u8; 32]) -> Result<VerifyingKey, KernelError> {
    if bool::from(bytes.ct_eq(&[0u8; 32])) {
        return Err(KernelError::Storage(
            "scheduled grant issuer_pubkey must not be all-zero".to_owned(),
        ));
    }
    let vk = VerifyingKey::from_bytes(bytes).map_err(|_| {
        KernelError::Storage("scheduled grant issuer_pubkey is not a valid Ed25519 key".to_owned())
    })?;
    if vk.is_weak() {
        return Err(KernelError::Storage(
            "scheduled grant issuer_pubkey is a weak small-order Ed25519 key".to_owned(),
        ));
    }
    Ok(vk)
}

/// Ed25519-signed envelope around [`ScheduledGrantV1`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignedScheduledGrantV1 {
    pub grant: ScheduledGrantV1,
    pub issuer_pubkey: [u8; 32],
    pub signature: Vec<u8>,
}

impl SignedScheduledGrantV1 {
    /// Signs a validated [`ScheduledGrantV1`] with `signing_key`.
    pub fn sign(grant: ScheduledGrantV1, signing_key: &SigningKey) -> Result<Self, KernelError> {
        let issuer_pubkey = signing_key.verifying_key().to_bytes();
        let _ = validate_grant_pubkey(&issuer_pubkey)?;
        let msg = grant.canonical_signing_bytes()?;
        let sig: Signature = signing_key.sign(&msg);
        Ok(Self {
            grant,
            issuer_pubkey,
            signature: sig.to_bytes().to_vec(),
        })
    }

    /// Verifies signature, issuer key pin, bounds, and validity window at `now_ns`.
    pub fn verify(&self, expected_pubkey: &[u8; 32], now_ns: i64) -> Result<(), KernelError> {
        if !bool::from(self.issuer_pubkey.ct_eq(expected_pubkey)) {
            return Err(KernelError::Storage(
                "scheduled grant issuer_pubkey does not match expected key".to_owned(),
            ));
        }
        let vk = validate_grant_pubkey(&self.issuer_pubkey)?;
        let sig_bytes: [u8; 64] = self.signature.as_slice().try_into().map_err(|_| {
            KernelError::Storage("scheduled grant signature must be 64 bytes".to_owned())
        })?;
        let sig = Signature::from_bytes(&sig_bytes);
        let msg = self.grant.canonical_signing_bytes()?;
        vk.verify_strict(&msg, &sig).map_err(|_| {
            KernelError::Storage("scheduled grant Ed25519 signature verification failed".to_owned())
        })?;
        if now_ns < self.grant.not_before_ns || now_ns >= self.grant.expires_ns {
            return Err(KernelError::Storage(
                "scheduled grant is outside its validity window".to_owned(),
            ));
        }
        Ok(())
    }

    /// Checks whether `live_head_oid` satisfies the grant's `repo_head_oid` pin.
    pub fn check_head_pin(&self, live_head_oid: &[u8]) -> Result<(), KernelError> {
        if !self.grant.allow_head_drift && self.grant.repo_head_oid.as_slice() != live_head_oid {
            return Err(KernelError::Storage(
                "scheduled grant denied due to repository HEAD drift".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_grant(dep_class: ScheduledGrantDepClass) -> ScheduledGrantV1 {
        let now = 1_700_000_000_000_000_000i64;
        ScheduledGrantV1 {
            grant_id: [0x11; 16],
            automation_id: [0x22; 16],
            workspace_id: [0x33; 16],
            dep_class,
            issuer_key_id: "operator-key-01".to_owned(),
            revocation_epoch: 0,
            repo_head_oid: vec![0xAB; 20],
            allow_head_drift: false,
            prompt_blake3: [0x44; 32],
            allowed_tools_blake3: [0x55; 32],
            max_runs: 10,
            max_usd_per_day_micro_usd: 1_000_000,
            max_usd_total_micro_usd: 2_000_000,
            sandbox_tier: SandboxTier::Tier2OsSandbox,
            egress_tier: EgressTier::AirgapLocal,
            not_before_ns: now,
            expires_ns: now + 3_600_000_000_000,
        }
    }

    #[test]
    fn sign_verify_window_and_head_pin() -> Result<(), KernelError> {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let grant = sample_grant(ScheduledGrantDepClass::RepoScoped);
        let now = grant.not_before_ns;
        let signed = SignedScheduledGrantV1::sign(grant.clone(), &sk)?;

        signed.verify(&pk, now)?;
        signed.verify(&pk, grant.expires_ns - 1)?;
        assert!(signed.verify(&pk, now - 1).is_err());
        assert!(signed.verify(&pk, grant.expires_ns).is_err());

        let other_pk = SigningKey::from_bytes(&[8u8; 32])
            .verifying_key()
            .to_bytes();
        assert!(signed.verify(&other_pk, now).is_err());

        let mut tampered = signed.clone();
        tampered.grant.revocation_epoch = 1;
        assert!(tampered.verify(&pk, now).is_err());

        signed.check_head_pin(&[0xAB; 20])?;
        assert!(signed.check_head_pin(&[0xCD; 20]).is_err());

        let mut drift_ok = signed;
        drift_ok.grant.allow_head_drift = true;
        drift_ok.check_head_pin(&[0xCD; 20])?;
        Ok(())
    }

    #[test]
    fn rejects_weak_zero_keys_ttl_caps_tier3_and_secrets() -> Result<(), KernelError> {
        assert!(validate_grant_pubkey(&[0u8; 32]).is_err());
        let mut weak = [0u8; 32];
        weak[0] = 1;
        assert!(validate_grant_pubkey(&weak).is_err());

        let mut repo_too_long = sample_grant(ScheduledGrantDepClass::RepoScoped);
        repo_too_long.expires_ns = repo_too_long.not_before_ns + MAX_GRANT_TTL_REPO_SCOPED_NS + 1;
        assert!(repo_too_long.validate().is_err());

        let mut ext_too_long = sample_grant(ScheduledGrantDepClass::ExternalOnly);
        ext_too_long.expires_ns = ext_too_long.not_before_ns + MAX_GRANT_TTL_EXTERNAL_ONLY_NS + 1;
        assert!(ext_too_long.validate().is_err());

        let mut tier3 = sample_grant(ScheduledGrantDepClass::ExternalOnly);
        tier3.sandbox_tier = SandboxTier::Tier3WorktreeOnly;
        assert!(tier3.validate().is_err());

        let mut tier1 = sample_grant(ScheduledGrantDepClass::ExternalOnly);
        tier1.sandbox_tier = SandboxTier::Tier1MicroVm;
        tier1.validate()?;

        let mut secret_id = sample_grant(ScheduledGrantDepClass::ExternalOnly);
        secret_id.issuer_key_id = "sk-proj-1234567890abcdefghijklmnop".to_owned();
        assert!(secret_id.validate().is_err());
        Ok(())
    }
}
