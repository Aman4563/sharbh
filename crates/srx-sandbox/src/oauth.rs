//! OAuth 2.1 PKCE `S256`, RFC 9728 Protected Resource Metadata, and RFC 8707 audience token vault (`ADR-0035`).
//!
//! Keeps token custody strictly inside the `srx-sandbox` / `srx-proxy` trust boundary with zero
//! HTTP/TLS dependencies in default builds and zero tokens exposed to `srxd`.

use crate::SandboxError;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::{EgressTier, is_invisible_or_control};
use std::collections::BTreeMap;
use std::fmt;
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

/// Maximum byte size accepted for an RFC 9728 Protected Resource Metadata JSON document (`64 KiB`).
pub const MAX_RFC9728_METADATA_BYTES: usize = 64 * 1024;

/// Maximum number of active RFC 8707-bound tokens retained in [`OAuthTokenVault`].
pub const MAX_OAUTH_TOKENS: usize = 128;

/// Mandatory PKCE code challenge method under OAuth 2.1 (`S256`).
pub const PKCE_METHOD_S256: &str = "S256";

const MAX_OAUTH_FIELD_BYTES: usize = 2048;

/// Encodes `bytes` using RFC 4648 URL-safe base64 without padding.
pub fn encode_base64url_no_pad(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity((bytes.len() * 4).div_ceil(3));
    let mut i = 0;
    while i < bytes.len() {
        let b0 = bytes[i];
        let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
        let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < bytes.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        }
        if i + 2 < bytes.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        }
        i += 3;
    }
    out
}

fn compute_s256_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    encode_base64url_no_pad(&digest)
}

fn is_valid_pkce_verifier(verifier: &str) -> bool {
    (43..=128).contains(&verifier.len())
        && verifier
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~'))
}

fn is_valid_oauth_state(state: &str) -> bool {
    !state.is_empty() && state.len() <= 256 && state.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

/// OAuth 2.1 PKCE `S256` challenge pair with zeroized verifier and redacted `Debug` output.
pub struct PkceChallenge {
    verifier: Zeroizing<String>,
    challenge: String,
    state: Zeroizing<String>,
}

impl fmt::Debug for PkceChallenge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PkceChallenge")
            .field("verifier", &"[REDACTED]")
            .field("challenge", &self.challenge)
            .field("method", &PKCE_METHOD_S256)
            .field("state", &"[REDACTED]")
            .finish()
    }
}

impl PkceChallenge {
    /// Generates a fresh CSPRNG PKCE `S256` verifier, challenge, and CSRF state.
    pub fn generate() -> Result<Self, SandboxError> {
        let mut v_bytes = [0u8; 32];
        let mut s_bytes = [0u8; 24];
        getrandom::fill(&mut v_bytes).map_err(|e| {
            SandboxError::HelperSpawnFailed(format!("getrandom verifier failed: {e}"))
        })?;
        getrandom::fill(&mut s_bytes)
            .map_err(|e| SandboxError::HelperSpawnFailed(format!("getrandom state failed: {e}")))?;
        let verifier = Zeroizing::new(encode_base64url_no_pad(&v_bytes));
        let state = Zeroizing::new(encode_base64url_no_pad(&s_bytes));
        let challenge = compute_s256_challenge(&verifier);
        Ok(Self {
            verifier,
            challenge,
            state,
        })
    }

    /// Builds a validated PKCE `S256` pair from an existing RFC 7636 verifier and state.
    pub fn from_verifier(verifier: &str, state: &str) -> Result<Self, SandboxError> {
        if !is_valid_pkce_verifier(verifier) {
            return Err(SandboxError::PolicyDenied(
                "PKCE verifier must be 43..=128 RFC 7636 unreserved ASCII chars".to_owned(),
            ));
        }
        if !is_valid_oauth_state(state) {
            return Err(SandboxError::PolicyDenied(
                "OAuth state must be 1..=256 printable non-space ASCII chars".to_owned(),
            ));
        }
        Ok(Self {
            verifier: Zeroizing::new(verifier.to_owned()),
            challenge: compute_s256_challenge(verifier),
            state: Zeroizing::new(state.to_owned()),
        })
    }

    /// Returns the secret PKCE code verifier.
    #[must_use]
    pub fn verifier(&self) -> &str {
        &self.verifier
    }

    /// Returns the URL-safe base64 SHA-256 code challenge.
    #[must_use]
    pub fn challenge(&self) -> &str {
        &self.challenge
    }

    /// Returns `"S256"`.
    #[must_use]
    pub const fn method(&self) -> &'static str {
        PKCE_METHOD_S256
    }

    /// Returns the CSRF state parameter.
    #[must_use]
    pub fn state(&self) -> &str {
        &self.state
    }
}

/// Verifies `verifier` against `expected_challenge` using constant-time equality.
#[must_use]
pub fn verify_pkce_s256(verifier: &str, expected_challenge: &str) -> bool {
    if !is_valid_pkce_verifier(verifier) {
        return false;
    }
    let computed = compute_s256_challenge(verifier);
    bool::from(computed.as_bytes().ct_eq(expected_challenge.as_bytes()))
}

fn is_loopback_http_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    if authority.contains('@') {
        return false;
    }
    if let Some(after_bracket) = authority.strip_prefix("[::1]") {
        after_bracket.is_empty()
            || after_bracket
                .strip_prefix(':')
                .is_some_and(|p| p.parse::<u16>().is_ok_and(|port| port > 0))
    } else if let Some(after_v4) = authority.strip_prefix("127.0.0.1") {
        after_v4.is_empty()
            || after_v4
                .strip_prefix(':')
                .is_some_and(|p| p.parse::<u16>().is_ok_and(|port| port > 0))
    } else {
        false
    }
}

fn extract_origin(url: &str) -> Result<String, SandboxError> {
    if url.is_empty()
        || url.len() > MAX_OAUTH_FIELD_BYTES
        || url.trim() != url
        || url.chars().any(is_invisible_or_control)
        || url.contains('\\')
        || url.contains('#')
    {
        return Err(SandboxError::PolicyDenied(
            "OAuth URL is empty, oversized, or contains unsafe characters".to_owned(),
        ));
    }
    let (scheme, rest) = if let Some(r) = url.strip_prefix("https://") {
        ("https", r)
    } else if let Some(r) = url.strip_prefix("http://") {
        ("http", r)
    } else {
        return Err(SandboxError::PolicyDenied(
            "OAuth URL must use https:// or loopback http://".to_owned(),
        ));
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    if authority.is_empty() || authority.contains('@') || authority.contains('?') {
        return Err(SandboxError::PolicyDenied(
            "OAuth URL authority is invalid or contains userinfo".to_owned(),
        ));
    }
    let origin = format!("{scheme}://{authority}").to_ascii_lowercase();
    if scheme == "http" && !is_loopback_http_url(&origin) {
        return Err(SandboxError::PolicyDenied(
            "plain http:// OAuth URL is permitted only on loopback".to_owned(),
        ));
    }
    Ok(origin)
}

fn normalize_origin(raw: &str) -> Result<String, SandboxError> {
    let trimmed = raw.trim_end_matches('/');
    extract_origin(trimmed)
}

/// Validated subset of RFC 9728 OAuth 2.0 Protected Resource Metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtectedResourceMetadata {
    pub resource: String,
    #[serde(default)]
    pub authorization_servers: Vec<String>,
    #[serde(default)]
    pub scopes_supported: Vec<String>,
    #[serde(default)]
    pub bearer_methods_supported: Vec<String>,
}

/// Parses and validates an RFC 9728 Protected Resource Metadata JSON payload.
pub fn parse_and_validate_rfc9728_metadata(
    raw_json: &[u8],
    expected_resource_origin: &str,
    allowed_issuers: &[String],
    egress_tier: EgressTier,
) -> Result<ProtectedResourceMetadata, SandboxError> {
    if egress_tier == EgressTier::AirgapLocal {
        return Err(SandboxError::InsufficientAirgap {
            backend: "oauth-broker".to_owned(),
            reason: "OAuth 2.1 metadata discovery is blocked in AirgapLocal; opt into an egress tier to authorize remote MCP servers.".to_owned(),
        });
    }
    if raw_json.is_empty() || raw_json.len() > MAX_RFC9728_METADATA_BYTES {
        return Err(SandboxError::PolicyDenied(
            "RFC 9728 metadata payload is empty or exceeds 64 KiB cap".to_owned(),
        ));
    }
    let text = std::str::from_utf8(raw_json).map_err(|_| {
        SandboxError::PolicyDenied("RFC 9728 metadata must be valid UTF-8".to_owned())
    })?;
    if text
        .chars()
        .any(|c| !matches!(c, '\n' | '\r' | '\t') && is_invisible_or_control(c))
    {
        return Err(SandboxError::PolicyDenied(
            "RFC 9728 metadata contains control or invisible characters".to_owned(),
        ));
    }
    let expected_origin = normalize_origin(expected_resource_origin)?;
    let expected_is_loopback = is_loopback_http_url(&expected_origin);
    let meta: ProtectedResourceMetadata = serde_json::from_str(text)
        .map_err(|e| SandboxError::PolicyDenied(format!("invalid RFC 9728 JSON: {e}")))?;
    if meta.resource.contains("..") || meta.resource.contains('?') || meta.resource.contains('#') {
        return Err(SandboxError::PolicyDenied(
            "RFC 9728 resource identifier contains disallowed path/query/fragment".to_owned(),
        ));
    }
    let resource_origin = extract_origin(&meta.resource)?;
    if resource_origin != expected_origin {
        return Err(SandboxError::PolicyDenied(format!(
            "RFC 9728 resource origin '{resource_origin}' does not match expected '{expected_origin}'"
        )));
    }
    if meta.authorization_servers.is_empty() {
        return Err(SandboxError::PolicyDenied(
            "RFC 9728 metadata must declare at least one authorization_server".to_owned(),
        ));
    }
    let normalized_allow: Vec<String> = allowed_issuers
        .iter()
        .filter_map(|i| normalize_origin(i).ok())
        .collect();
    for issuer in &meta.authorization_servers {
        if issuer.contains('?') || issuer.contains('#') || issuer.contains("..") {
            return Err(SandboxError::PolicyDenied(
                "RFC 9728 authorization_server URL contains query, fragment, or traversal"
                    .to_owned(),
            ));
        }
        let issuer_origin = extract_origin(issuer)?;
        if issuer_origin.starts_with("http://") && !expected_is_loopback {
            return Err(SandboxError::PolicyDenied(
                "RFC 9728 authorization_server cannot downgrade to http:// for non-loopback resource"
                    .to_owned(),
            ));
        }
        let same_origin = issuer_origin == expected_origin;
        let explicitly_allowed = normalized_allow.iter().any(|a| a == &issuer_origin);
        if !same_origin && !explicitly_allowed {
            return Err(SandboxError::PolicyDenied(format!(
                "RFC 9728 authorization_server '{issuer_origin}' is neither same-origin nor operator-allowlisted"
            )));
        }
    }
    Ok(meta)
}

/// RFC 8707 audience-bound OAuth 2.1 access token stored strictly in the proxy boundary.
pub struct BoundAccessToken {
    access_token: Zeroizing<String>,
    pub resource_origin: String,
    pub issuer: String,
    pub scope: String,
    pub expires_at_secs: u64,
}

impl fmt::Debug for BoundAccessToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundAccessToken")
            .field("access_token", &"[REDACTED]")
            .field("resource_origin", &self.resource_origin)
            .field("issuer", &self.issuer)
            .field("scope", &self.scope)
            .field("expires_at_secs", &self.expires_at_secs)
            .finish()
    }
}

impl BoundAccessToken {
    /// Creates a new RFC 8707-bound token record without exposing raw token bytes in errors.
    pub fn new(
        access_token: impl Into<String>,
        resource_origin: &str,
        issuer: &str,
        scope: &str,
        expires_at_secs: u64,
    ) -> Result<Self, SandboxError> {
        let token = Zeroizing::new(access_token.into());
        if token.is_empty()
            || token.len() > 8192
            || token.contains('\0')
            || token.contains('\r')
            || token.contains('\n')
        {
            return Err(SandboxError::PolicyDenied(
                "OAuth access token must be non-empty, <= 8192 bytes, and control-free".to_owned(),
            ));
        }
        let norm_resource = normalize_origin(resource_origin)?;
        let norm_issuer = normalize_origin(issuer)?;
        if scope.chars().any(is_invisible_or_control) || scope.len() > MAX_OAUTH_FIELD_BYTES {
            return Err(SandboxError::PolicyDenied(
                "OAuth scope contains invalid characters or exceeds limit".to_owned(),
            ));
        }
        Ok(Self {
            access_token: token,
            resource_origin: norm_resource,
            issuer: norm_issuer,
            scope: scope.to_owned(),
            expires_at_secs,
        })
    }
}

type TokenKey = (String, String, String);

/// In-memory vault binding OAuth 2.1 tokens to exact `(resource_origin, issuer, scope)` tuples.
#[derive(Default)]
pub struct OAuthTokenVault {
    tokens: BTreeMap<TokenKey, BoundAccessToken>,
}

impl OAuthTokenVault {
    /// Creates an empty token vault.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or replaces an audience-bound access token within [`MAX_OAUTH_TOKENS`].
    pub fn store_token(&mut self, token: BoundAccessToken) -> Result<(), SandboxError> {
        let key = (
            token.resource_origin.clone(),
            token.issuer.clone(),
            token.scope.clone(),
        );
        if !self.tokens.contains_key(&key) && self.tokens.len() >= MAX_OAUTH_TOKENS {
            return Err(SandboxError::PolicyDenied(format!(
                "OAuth token vault capacity ({MAX_OAUTH_TOKENS}) exceeded"
            )));
        }
        self.tokens.insert(key, token);
        Ok(())
    }

    /// Resolves a non-expired token only on exact `(resource_origin, issuer, scope)` match.
    pub fn resolve_for_request(
        &self,
        resource_origin: &str,
        issuer: &str,
        scope: &str,
        now_secs: u64,
    ) -> Result<Zeroizing<String>, SandboxError> {
        let norm_resource = normalize_origin(resource_origin)?;
        let norm_issuer = normalize_origin(issuer)?;
        let key = (norm_resource, norm_issuer, scope.to_owned());
        let Some(entry) = self.tokens.get(&key) else {
            return Err(SandboxError::PolicyDenied(
                "no RFC 8707-bound OAuth token matches (resource, issuer, scope)".to_owned(),
            ));
        };
        if now_secs >= entry.expires_at_secs {
            return Err(SandboxError::PolicyDenied(
                "OAuth access token expired".to_owned(),
            ));
        }
        Ok(entry.access_token.clone())
    }
}

fn percent_encode_query(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push('%');
            let hi = (b >> 4) & 0x0f;
            let lo = b & 0x0f;
            out.push(char::from(if hi < 10 {
                b'0' + hi
            } else {
                b'A' + (hi - 10)
            }));
            out.push(char::from(if lo < 10 {
                b'0' + lo
            } else {
                b'A' + (lo - 10)
            }));
        }
    }
    out
}

/// Builds an OAuth 2.1 authorization URL enforcing PKCE `S256`, RFC 8707 `resource`, and loopback redirect.
pub fn build_oauth_authorize_url(
    auth_endpoint: &str,
    client_id: &str,
    redirect_uri: &str,
    resource: &str,
    scope: &str,
    pkce: &PkceChallenge,
) -> Result<String, SandboxError> {
    let _ = extract_origin(auth_endpoint)?;
    if auth_endpoint.contains('?') || auth_endpoint.contains('#') {
        return Err(SandboxError::PolicyDenied(
            "authorization endpoint must not contain query or fragment".to_owned(),
        ));
    }
    if !is_loopback_http_url(redirect_uri) {
        return Err(SandboxError::PolicyDenied(
            "OAuth redirect_uri must be strictly loopback (http://127.0.0.1 or http://[::1])"
                .to_owned(),
        ));
    }
    let _ = extract_origin(resource)?;
    if client_id.is_empty() || client_id.chars().any(is_invisible_or_control) {
        return Err(SandboxError::PolicyDenied(
            "invalid OAuth client_id".to_owned(),
        ));
    }
    if scope.chars().any(is_invisible_or_control) {
        return Err(SandboxError::PolicyDenied("invalid OAuth scope".to_owned()));
    }
    Ok(format!(
        "{auth_endpoint}?response_type=code&client_id={}&redirect_uri={}&scope={}&resource={}&state={}&code_challenge={}&code_challenge_method={}",
        percent_encode_query(client_id),
        percent_encode_query(redirect_uri),
        percent_encode_query(scope),
        percent_encode_query(resource),
        percent_encode_query(pkce.state()),
        percent_encode_query(pkce.challenge()),
        pkce.method()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_rfc7636_appendix_b_vector_and_redaction() -> Result<(), Box<dyn std::error::Error>> {
        let pkce = PkceChallenge::from_verifier(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk",
            "csrf-state-1",
        )?;
        assert_eq!(pkce.method(), "S256");
        assert_eq!(
            pkce.challenge(),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert!(verify_pkce_s256(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk",
            pkce.challenge()
        ));
        assert!(!verify_pkce_s256(
            "wrong-verifier-0000000000000000000000000000000",
            pkce.challenge()
        ));
        let dbg = format!("{pkce:?}");
        assert!(!dbg.contains("dBjftJeZ4CVP"));
        assert!(!dbg.contains("csrf-state-1"));

        let generated = PkceChallenge::generate()?;
        assert!(is_valid_pkce_verifier(generated.verifier()));
        assert!(verify_pkce_s256(
            generated.verifier(),
            generated.challenge()
        ));
        Ok(())
    }

    #[test]
    fn rfc9728_validation_enforces_airgap_origin_and_issuer_allowlist() {
        let same_origin_json = br#"{
            "resource": "https://mcp.example.com/mcp",
            "authorization_servers": ["https://mcp.example.com"],
            "scopes_supported": ["mcp:read"]
        }"#;
        assert!(matches!(
            parse_and_validate_rfc9728_metadata(
                same_origin_json,
                "https://mcp.example.com",
                &[],
                EgressTier::AirgapLocal
            ),
            Err(SandboxError::InsufficientAirgap { .. })
        ));
        let parsed = parse_and_validate_rfc9728_metadata(
            same_origin_json,
            "https://mcp.example.com",
            &[],
            EgressTier::InternetRelay,
        );
        assert!(parsed.is_ok());

        let third_party_json = br#"{
            "resource": "https://mcp.example.com/mcp",
            "authorization_servers": ["https://auth.partner.example"]
        }"#;
        assert!(
            parse_and_validate_rfc9728_metadata(
                third_party_json,
                "https://mcp.example.com",
                &[],
                EgressTier::InternetRelay
            )
            .is_err()
        );
        assert!(
            parse_and_validate_rfc9728_metadata(
                third_party_json,
                "https://mcp.example.com",
                &["https://auth.partner.example".to_owned()],
                EgressTier::InternetRelay
            )
            .is_ok()
        );

        let userinfo_json = br#"{
            "resource": "https://user@mcp.example.com/mcp",
            "authorization_servers": ["https://mcp.example.com"]
        }"#;
        assert!(
            parse_and_validate_rfc9728_metadata(
                userinfo_json,
                "https://mcp.example.com",
                &[],
                EgressTier::InternetRelay
            )
            .is_err()
        );
    }

    #[test]
    fn rfc8707_vault_binding_and_loopback_authorize_url() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut vault = OAuthTokenVault::new();
        let tok = BoundAccessToken::new(
            "secret-access-token-value",
            "https://mcp.example.com",
            "https://auth.example.com",
            "mcp:read",
            1000,
        )?;
        assert!(!format!("{tok:?}").contains("secret-access-token-value"));
        vault.store_token(tok)?;

        let resolved = vault.resolve_for_request(
            "https://mcp.example.com",
            "https://auth.example.com",
            "mcp:read",
            999,
        )?;
        assert_eq!(resolved.as_str(), "secret-access-token-value");
        assert!(
            vault
                .resolve_for_request(
                    "https://other.example.com",
                    "https://auth.example.com",
                    "mcp:read",
                    999
                )
                .is_err()
        );
        assert!(
            vault
                .resolve_for_request(
                    "https://mcp.example.com",
                    "https://auth.example.com",
                    "mcp:read",
                    1000
                )
                .is_err()
        );

        let pkce = PkceChallenge::generate()?;
        assert!(
            build_oauth_authorize_url(
                "https://auth.example.com/authorize",
                "sharbh-cli",
                "https://evil.example.com/cb",
                "https://mcp.example.com/mcp",
                "mcp:read",
                &pkce
            )
            .is_err()
        );
        let url = build_oauth_authorize_url(
            "https://auth.example.com/authorize",
            "sharbh-cli",
            "http://127.0.0.1:43123/cb",
            "https://mcp.example.com/mcp",
            "mcp:read",
            &pkce,
        )?;
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("resource=https%3A%2F%2Fmcp.example.com%2Fmcp"));
        Ok(())
    }
}
