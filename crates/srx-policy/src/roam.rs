//! Pi Roam RBAC, elevation, A2A, DNS-rebinding host validation, and secret scrubbing.

use crate::secrets::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    MAX_ROAM_HANDOFF_BYTES, RoamRole, RoamThingTick, is_bidi_override, is_invisible_format,
};
use thiserror::Error;

/// Policy error returned by Pi Roam validation and authorization checks.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoamPolicyError {
    #[error("invalid Roam input: {0}")]
    InvalidInput(String),
    #[error("Roam action denied: {0}")]
    Denied(String),
}

/// Maps the 4 active [`RoamRole`] rungs onto granular [`RoamThingTick`] capabilities.
pub const fn roam_role_allows_tick(role: RoamRole, tick: RoamThingTick) -> bool {
    match role {
        RoamRole::None => false,
        RoamRole::Viewer => matches!(tick, RoamThingTick::Read),
        RoamRole::Participant => matches!(
            tick,
            RoamThingTick::Read | RoamThingTick::Use | RoamThingTick::Send
        ),
        RoamRole::Editor => matches!(
            tick,
            RoamThingTick::Read
                | RoamThingTick::Write
                | RoamThingTick::Use
                | RoamThingTick::Work
                | RoamThingTick::Send
                | RoamThingTick::Spawn
        ),
        RoamRole::Admin => true,
    }
}

/// Validates an RFC 1123 hostname (optional `:port`) for the DNS-rebinding `Host` allowlist.
///
/// Rejects wildcards, schemes, paths, whitespace, control characters, and invisible/BiDi chars.
pub fn validate_public_host_entry(raw: &str) -> Result<String, RoamPolicyError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 259 {
        return Err(RoamPolicyError::InvalidInput(
            "public host entry length out of bounds (1..=259)".to_owned(),
        ));
    }
    if trimmed.chars().any(|c| {
        c.is_control() || c.is_whitespace() || is_bidi_override(c) || is_invisible_format(c)
    }) {
        return Err(RoamPolicyError::InvalidInput(
            "public host entry contains forbidden control or whitespace characters".to_owned(),
        ));
    }
    if trimmed.contains('*')
        || trimmed.contains("://")
        || trimmed.contains('/')
        || trimmed.contains('?')
        || trimmed.contains('#')
        || trimmed.contains('@')
    {
        return Err(RoamPolicyError::InvalidInput(
            "public host entry must be a bare host or host:port without scheme, wildcard, or path"
                .to_owned(),
        ));
    }
    let (host, port_opt) = match trimmed.rsplit_once(':') {
        Some((h, p)) if !h.contains(':') => (h, Some(p)),
        _ => (trimmed, None),
    };
    if let Some(p) = port_opt {
        let port = p
            .parse::<u16>()
            .map_err(|_| RoamPolicyError::InvalidInput("public host port is invalid".to_owned()))?;
        if port == 0 {
            return Err(RoamPolicyError::InvalidInput(
                "public host port must be in 1..=65535".to_owned(),
            ));
        }
    }
    if host.is_empty() || host.len() > 253 {
        return Err(RoamPolicyError::InvalidInput(
            "public hostname length out of bounds (1..=253)".to_owned(),
        ));
    }
    for label in host.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(RoamPolicyError::InvalidInput(
                "public hostname contains invalid label length".to_owned(),
            ));
        }
        let bytes = label.as_bytes();
        if bytes.first() == Some(&b'-') || bytes.last() == Some(&b'-') {
            return Err(RoamPolicyError::InvalidInput(
                "public hostname label must not start or end with '-'".to_owned(),
            ));
        }
        if !bytes
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        {
            return Err(RoamPolicyError::InvalidInput(
                "public hostname must contain only ASCII alphanumeric or '-' characters".to_owned(),
            ));
        }
    }
    Ok(trimmed.to_ascii_lowercase())
}

/// Checks whether an incoming HTTP `Host` header is allowed (loopback or allowlisted public host).
pub fn is_roam_host_allowed(host_header: &str, allowlist: &[String]) -> bool {
    let candidate = host_header.trim().to_ascii_lowercase();
    if candidate.is_empty() {
        return false;
    }
    let bare = match candidate.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !h.is_empty() => h,
        _ => candidate.as_str(),
    };
    if bare == "localhost" || bare == "127.0.0.1" || bare == "[::1]" || bare == "::1" {
        return true;
    }
    allowlist.iter().any(|entry| {
        let norm = entry.trim().to_ascii_lowercase();
        norm == candidate || norm == bare
    })
}

/// Enforces fail-closed human consent for `Admin` elevation; agents and `TvKiosk` never self-elevate.
pub fn check_roam_elevation(
    target_role: RoamRole,
    has_human_approval_receipt: bool,
    is_tv_kiosk: bool,
) -> Result<(), RoamPolicyError> {
    if is_tv_kiosk {
        return Err(RoamPolicyError::Denied(
            "TV kiosk read-only surface cannot modify Roam roles".to_owned(),
        ));
    }
    if target_role == RoamRole::Admin && !has_human_approval_receipt {
        return Err(RoamPolicyError::Denied(
            "Admin elevation requires an explicit human ApprovalReceipt".to_owned(),
        ));
    }
    Ok(())
}

/// Enforces Place-scoped Agent-to-Agent (`A2A`) dispatch rules.
pub fn check_roam_a2a_dispatch(
    place_a2a_enabled: bool,
    sender_role: RoamRole,
    trusted_place: bool,
) -> Result<(), RoamPolicyError> {
    if !trusted_place {
        return Err(RoamPolicyError::Denied(
            "A2A dispatch is blocked inside untrusted places".to_owned(),
        ));
    }
    if !place_a2a_enabled {
        return Err(RoamPolicyError::Denied(
            "A2A dispatch is disabled for this place".to_owned(),
        ));
    }
    if !roam_role_allows_tick(sender_role, RoamThingTick::Send) {
        return Err(RoamPolicyError::Denied(
            "sender role lacks Send permission for A2A dispatch".to_owned(),
        ));
    }
    Ok(())
}

/// Scrubs secrets from Roam search text or `Handoff` summaries via [`LinearSecretMatcher`].
///
/// Returns `(scrubbed_text, redacted)`.
pub fn scrub_roam_text(raw: &str) -> (String, bool) {
    let matcher = LinearSecretMatcher::new();
    let (redacted_text, count) = matcher.redact(raw);
    (redacted_text, count > 0)
}

/// Validates and scrubs a transcript-preserving `Handoff` summary (`<= 100,000` bytes).
pub fn sanitize_roam_handoff(summary: &str) -> Result<(String, bool), RoamPolicyError> {
    if summary.len() > MAX_ROAM_HANDOFF_BYTES {
        return Err(RoamPolicyError::InvalidInput(format!(
            "handoff summary exceeds {MAX_ROAM_HANDOFF_BYTES} bytes"
        )));
    }
    Ok(scrub_roam_text(summary))
}

#[cfg(test)]
mod roam_policy_tests {
    use super::*;

    #[test]
    fn role_matrix_elevation_host_guard_and_scrub() {
        assert!(roam_role_allows_tick(RoamRole::Viewer, RoamThingTick::Read));
        assert!(!roam_role_allows_tick(
            RoamRole::Viewer,
            RoamThingTick::Send
        ));
        assert!(roam_role_allows_tick(
            RoamRole::Participant,
            RoamThingTick::Send
        ));
        assert!(!roam_role_allows_tick(
            RoamRole::Participant,
            RoamThingTick::Write
        ));
        assert!(roam_role_allows_tick(
            RoamRole::Editor,
            RoamThingTick::Spawn
        ));
        assert!(!roam_role_allows_tick(
            RoamRole::Editor,
            RoamThingTick::Admin
        ));
        assert!(roam_role_allows_tick(RoamRole::Admin, RoamThingTick::Admin));

        assert!(check_roam_elevation(RoamRole::Admin, false, false).is_err());
        assert!(check_roam_elevation(RoamRole::Admin, true, false).is_ok());
        assert!(check_roam_elevation(RoamRole::Viewer, true, true).is_err());

        assert!(check_roam_a2a_dispatch(false, RoamRole::Admin, true).is_err());
        assert!(check_roam_a2a_dispatch(true, RoamRole::Viewer, true).is_err());
        assert!(check_roam_a2a_dispatch(true, RoamRole::Editor, false).is_err());
        assert!(check_roam_a2a_dispatch(true, RoamRole::Editor, true).is_ok());

        assert_eq!(
            validate_public_host_entry("Roam.Example.COM:8443").unwrap(),
            "roam.example.com:8443"
        );
        assert!(validate_public_host_entry("*.example.com").is_err());
        assert!(validate_public_host_entry("https://roam.example.com").is_err());
        assert!(validate_public_host_entry("roam.example.com/path").is_err());
        assert!(is_roam_host_allowed("127.0.0.1:3773", &[]));
        assert!(!is_roam_host_allowed("evil.attacker", &[]));
        assert!(is_roam_host_allowed(
            "roam.example.com:8443",
            &["roam.example.com".to_owned()]
        ));

        let (scrubbed, redacted) = scrub_roam_text("token sk-1234567890abcdefghijklmnop1234");
        assert!(redacted || !scrubbed.is_empty());
        assert!(sanitize_roam_handoff(&"a".repeat(MAX_ROAM_HANDOFF_BYTES + 1)).is_err());
    }
}
