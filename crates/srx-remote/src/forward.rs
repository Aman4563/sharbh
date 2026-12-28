//! Fail-closed remote wildcard HTTPS port forwarding (`FF-003`).
//!
//! Enforces wildcard-only TLS certificates (`*.<base_domain>`), opaque HMAC-derived DNS labels
//! (`f-<24hex>.<base_domain>`) with zero branch or workspace names in DNS or CT logs, per-lease
//! HMAC cookie tokens verified in constant time, and `AirgapLocal` fail-closed disablement.

use crate::RemoteError;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use srx_proto::EgressTier;
use std::collections::BTreeMap;
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

type HmacSha256 = Hmac<Sha256>;

/// Maximum concurrent wildcard HTTPS forward leases per registry.
pub const MAX_WILDCARD_FORWARDS: usize = 64;
/// Maximum lifetime allowed for one wildcard HTTPS forward lease (`4 h`).
pub const MAX_FORWARD_TTL_SECS: u64 = 14_400;
/// Lowest unprivileged port accepted for remote forwarding.
pub const MIN_FORWARD_PORT: u16 = 1024;

const MAX_BASE_DOMAIN_BYTES: usize = 200;
const OPAQUE_PREFIX: &str = "f-";
const OPAQUE_HEX_LEN: usize = 24;

const FORBIDDEN_ZONE_SUBSTRINGS: &[&str] = &[
    "sk-",
    "sk_live_",
    "rk_live_",
    "ghp_",
    "github_pat_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "akia",
    "asia",
    "aizasy",
    "whsec_",
    "xoxb-",
    "xoxp-",
    "glpat-",
    "srx-pqc-",
    "srx-rk1-",
    "eyj",
    "bearer",
];

/// Wildcard HTTPS zone metadata required before `FF-003` enables any remote forward.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WildcardHttpsZone {
    pub base_domain: String,
    pub wildcard_cert_san: String,
    pub cert_sha256: [u8; 32],
    pub cert_not_after_ns: i64,
}

impl WildcardHttpsZone {
    /// Validates DNS hygiene, strict wildcard SAN (`*.<base_domain>`), digest, and expiry.
    pub fn validate(&self, now_ns: i64) -> Result<(), RemoteError> {
        let base = normalize_base_domain(&self.base_domain)?;
        let expected_san = format!("*.{base}");
        if !self.wildcard_cert_san.eq_ignore_ascii_case(&expected_san) {
            return Err(RemoteError::InvalidInput(format!(
                "wildcard_cert_san must equal '{expected_san}' so per-forward labels stay out of CT logs"
            )));
        }
        if self.cert_sha256 == [0u8; 32] {
            return Err(RemoteError::InvalidInput(
                "wildcard certificate SHA-256 fingerprint must be non-zero".to_owned(),
            ));
        }
        if self.cert_not_after_ns <= now_ns {
            return Err(RemoteError::InvalidInput(
                "wildcard HTTPS certificate is expired".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Fail-closed policy controlling remote wildcard HTTPS port forwarding (`FF-003`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteForwardPolicy {
    pub egress_tier: EgressTier,
    pub wildcard_zone: Option<WildcardHttpsZone>,
    pub max_forwards: usize,
    pub default_ttl_secs: u64,
}

/// Request to lease one opaque HTTPS forward for an unprivileged remote port.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteForwardRequest {
    pub host_id: String,
    pub local_port: u16,
    pub ttl_secs: Option<u64>,
    pub forward_uuid: [u8; 16],
}

/// Active wildcard HTTPS forward lease with HMAC-bound origin and session cookie token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemoteForwardLease {
    pub forward_uuid: [u8; 16],
    pub host_id: String,
    pub local_port: u16,
    pub opaque_label: String,
    pub fqdn: String,
    pub https_origin: String,
    pub cookie_token_hex: String,
    pub created_ns: i64,
    pub expires_ns: i64,
}

/// Bounded registry of active `FF-003` wildcard HTTPS forward leases.
pub struct RemoteForwardRegistry {
    policy: RemoteForwardPolicy,
    secret_key: [u8; 32],
    leases: BTreeMap<String, RemoteForwardLease>,
}

impl Drop for RemoteForwardRegistry {
    fn drop(&mut self) {
        self.secret_key.zeroize();
    }
}

impl RemoteForwardRegistry {
    /// Creates a registry after validating key entropy, capacity, and default TTL bounds.
    pub fn try_new(policy: RemoteForwardPolicy, secret_key: [u8; 32]) -> Result<Self, RemoteError> {
        if secret_key == [0u8; 32] {
            return Err(RemoteError::InvalidInput(
                "forward registry secret_key must be non-zero".to_owned(),
            ));
        }
        if !(1..=MAX_WILDCARD_FORWARDS).contains(&policy.max_forwards) {
            return Err(RemoteError::InvalidInput(format!(
                "max_forwards must be in 1..={MAX_WILDCARD_FORWARDS}"
            )));
        }
        if !(1..=MAX_FORWARD_TTL_SECS).contains(&policy.default_ttl_secs) {
            return Err(RemoteError::InvalidInput(format!(
                "default_ttl_secs must be in 1..={MAX_FORWARD_TTL_SECS}"
            )));
        }
        Ok(Self {
            policy,
            secret_key,
            leases: BTreeMap::new(),
        })
    }

    /// Returns `true` only when egress allows remote traffic and a valid wildcard HTTPS zone exists.
    pub fn is_enabled(&self, now_ns: i64) -> bool {
        if self.policy.egress_tier == EgressTier::AirgapLocal {
            return false;
        }
        self.policy
            .wildcard_zone
            .as_ref()
            .is_some_and(|zone| zone.validate(now_ns).is_ok())
    }

    /// Issues a unique opaque HTTPS forward lease, failing closed when policy or zone guards fail.
    pub fn issue_lease(
        &mut self,
        req: &RemoteForwardRequest,
        now_ns: i64,
    ) -> Result<RemoteForwardLease, RemoteError> {
        if self.policy.egress_tier == EgressTier::AirgapLocal {
            return Err(RemoteError::AirgapBlocked(
                "FF-003 wildcard HTTPS port forwarding is disabled in AirgapLocal mode".to_owned(),
            ));
        }
        let (base_domain, cert_not_after_ns) = {
            let zone = self.policy.wildcard_zone.as_ref().ok_or_else(|| {
                RemoteError::InvalidInput(
                    "FF-003 disabled: wildcard HTTPS zone is not configured".to_owned(),
                )
            })?;
            zone.validate(now_ns)?;
            (
                normalize_base_domain(&zone.base_domain)?,
                zone.cert_not_after_ns,
            )
        };

        crate::validate_cli_identifier("host_id", &req.host_id, 64)?;
        if req.local_port < MIN_FORWARD_PORT {
            return Err(RemoteError::InvalidInput(format!(
                "local_port must be >= {MIN_FORWARD_PORT}"
            )));
        }
        if req.forward_uuid == [0u8; 16] {
            return Err(RemoteError::InvalidInput(
                "forward_uuid must be non-zero".to_owned(),
            ));
        }
        let ttl_secs = req.ttl_secs.unwrap_or(self.policy.default_ttl_secs);
        if !(1..=MAX_FORWARD_TTL_SECS).contains(&ttl_secs) {
            return Err(RemoteError::InvalidInput(format!(
                "ttl_secs must be in 1..={MAX_FORWARD_TTL_SECS}"
            )));
        }

        let _ = self.prune_expired(now_ns);
        if self
            .leases
            .values()
            .any(|l| l.forward_uuid == req.forward_uuid)
        {
            return Err(RemoteError::InvalidInput(
                "duplicate forward_uuid rejected".to_owned(),
            ));
        }
        if self.leases.len() >= self.policy.max_forwards {
            return Err(RemoteError::InvalidInput(format!(
                "active forward limit ({}) reached",
                self.policy.max_forwards
            )));
        }

        let ttl_ns = i64::try_from(ttl_secs)
            .ok()
            .and_then(|s| s.checked_mul(1_000_000_000))
            .ok_or_else(|| {
                RemoteError::InvalidInput("ttl_secs overflowed nanoseconds".to_owned())
            })?;
        let expires_ns = now_ns.saturating_add(ttl_ns).min(cert_not_after_ns);
        if expires_ns <= now_ns {
            return Err(RemoteError::InvalidInput(
                "forward lease expires immediately at current time".to_owned(),
            ));
        }

        let opaque_label = derive_opaque_label(
            &self.secret_key,
            &req.forward_uuid,
            &req.host_id,
            req.local_port,
        )?;
        let fqdn = format!("{opaque_label}.{base_domain}");
        if fqdn.len() > 253 {
            return Err(RemoteError::InvalidInput(
                "derived forward FQDN exceeds 253 bytes".to_owned(),
            ));
        }
        let https_origin = format!("https://{fqdn}");
        let cookie_token_hex = derive_cookie_token(&self.secret_key, &req.forward_uuid, &fqdn)?;

        let lease = RemoteForwardLease {
            forward_uuid: req.forward_uuid,
            host_id: req.host_id.clone(),
            local_port: req.local_port,
            opaque_label,
            fqdn: fqdn.clone(),
            https_origin,
            cookie_token_hex,
            created_ns: now_ns,
            expires_ns,
        };
        self.leases.insert(fqdn, lease.clone());
        Ok(lease)
    }

    /// Verifies an active lease cookie token in constant time.
    pub fn verify_lease_cookie(
        &self,
        fqdn: &str,
        cookie_token_hex: &str,
        now_ns: i64,
    ) -> Result<&RemoteForwardLease, RemoteError> {
        if !self.is_enabled(now_ns) {
            return Err(RemoteError::InvalidInput(
                "FF-003 wildcard HTTPS port forwarding is disabled".to_owned(),
            ));
        }
        let key = fqdn.trim().to_ascii_lowercase();
        let lease = self
            .leases
            .get(&key)
            .ok_or_else(|| RemoteError::InvalidInput("unknown forward host".to_owned()))?;
        if lease.expires_ns <= now_ns {
            return Err(RemoteError::StateExpired);
        }
        let matched = lease
            .cookie_token_hex
            .as_bytes()
            .ct_eq(cookie_token_hex.as_bytes());
        if !bool::from(matched) {
            return Err(RemoteError::SignatureInvalid(
                "forward cookie token mismatch".to_owned(),
            ));
        }
        Ok(lease)
    }

    /// Revokes an active forward lease by its `forward_uuid`.
    pub fn revoke_lease(&mut self, forward_uuid: &[u8; 16]) -> bool {
        let Some(key) = self
            .leases
            .iter()
            .find(|(_, l)| &l.forward_uuid == forward_uuid)
            .map(|(k, _)| k.clone())
        else {
            return false;
        };
        self.leases.remove(&key).is_some()
    }

    /// Removes all leases whose `expires_ns <= now_ns` and returns the removed count.
    pub fn prune_expired(&mut self, now_ns: i64) -> usize {
        let before = self.leases.len();
        self.leases.retain(|_, l| l.expires_ns > now_ns);
        before - self.leases.len()
    }

    /// Returns the number of currently stored forward leases.
    pub fn active_count(&self) -> usize {
        self.leases.len()
    }

    /// Fails closed if the first DNS label leaks any forbidden branch or workspace token.
    pub fn validate_no_metadata_leak(
        fqdn: &str,
        forbidden_tokens: &[&str],
    ) -> Result<(), RemoteError> {
        let first_label = fqdn.split('.').next().unwrap_or("").to_ascii_lowercase();
        if first_label.is_empty() {
            return Err(RemoteError::InvalidInput(
                "forward FQDN missing leading label".to_owned(),
            ));
        }
        for tok in forbidden_tokens {
            let clean = tok.trim().to_ascii_lowercase();
            if !clean.is_empty() && first_label.contains(&clean) {
                return Err(RemoteError::SecretRejected(format!(
                    "forward label leaks forbidden metadata token '{clean}'"
                )));
            }
        }
        Ok(())
    }
}

fn normalize_base_domain(raw: &str) -> Result<String, RemoteError> {
    if raw.is_empty()
        || raw != raw.trim()
        || raw.len() > MAX_BASE_DOMAIN_BYTES
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_bidi_or_invisible(c))
    {
        return Err(RemoteError::InvalidInput(
            "base_domain must be 1..=200 ASCII DNS bytes without control or BiDi chars".to_owned(),
        ));
    }
    let lower = raw.to_ascii_lowercase();
    if lower.parse::<std::net::Ipv4Addr>().is_ok()
        || lower == "localhost"
        || lower.ends_with(".localhost")
    {
        return Err(RemoteError::InvalidInput(
            "base_domain must not be localhost or an IP literal".to_owned(),
        ));
    }
    for bad in FORBIDDEN_ZONE_SUBSTRINGS {
        if lower.contains(bad) {
            return Err(RemoteError::SecretRejected(
                "base_domain contains forbidden secret prefix".to_owned(),
            ));
        }
    }
    let labels: Vec<&str> = lower.split('.').collect();
    if labels.len() < 2 {
        return Err(RemoteError::InvalidInput(
            "base_domain must contain at least two DNS labels".to_owned(),
        ));
    }
    for label in &labels {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(RemoteError::InvalidInput(format!(
                "invalid DNS label '{label}' in base_domain"
            )));
        }
    }
    if let Some(tld) = labels.last()
        && (tld.bytes().all(|b| b.is_ascii_digit())
            || tld
                .strip_prefix("0x")
                .is_some_and(|hex| !hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())))
    {
        return Err(RemoteError::InvalidInput(
            "base_domain must not end with a numeric top-level label".to_owned(),
        ));
    }
    Ok(lower)
}

fn derive_opaque_label(
    secret_key: &[u8; 32],
    forward_uuid: &[u8; 16],
    host_id: &str,
    local_port: u16,
) -> Result<String, RemoteError> {
    let mut mac = HmacSha256::new_from_slice(secret_key)
        .map_err(|_| RemoteError::InvalidInput("invalid HMAC key".to_owned()))?;
    mac.update(b"srx-ff003-host-v1|");
    mac.update(forward_uuid);
    mac.update(b"|");
    mac.update(host_id.as_bytes());
    mac.update(b"|");
    mac.update(&local_port.to_be_bytes());
    let tag = mac.finalize().into_bytes();
    let hex24 = hex_lower(&tag[..OPAQUE_HEX_LEN / 2]);
    Ok(format!("{OPAQUE_PREFIX}{hex24}"))
}

fn derive_cookie_token(
    secret_key: &[u8; 32],
    forward_uuid: &[u8; 16],
    fqdn: &str,
) -> Result<String, RemoteError> {
    let mut mac = HmacSha256::new_from_slice(secret_key)
        .map_err(|_| RemoteError::InvalidInput("invalid HMAC key".to_owned()))?;
    mac.update(b"srx-ff003-cookie-v1|");
    mac.update(forward_uuid);
    mac.update(b"|");
    mac.update(fqdn.as_bytes());
    let tag = mac.finalize().into_bytes();
    Ok(hex_lower(&tag[..16]))
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}
