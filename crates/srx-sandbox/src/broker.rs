//! Proxy-side broker secret reference parser and resolver (`FF-012`).
//!
//! Keeps all credential values strictly inside the host broker boundary; only opaque
//! references (`aws://`, `op://`, `keychain://`) cross into configs or child planners.

use crate::SandboxError;
pub use srx_policy::{BrokerSecretRef, MAX_BROKER_REF_BYTES};
use std::collections::BTreeMap;
use zeroize::Zeroizing;

/// Maximum byte length allowed for one resolved broker secret value.
pub const MAX_BROKER_SECRET_BYTES: usize = 64 * 1024;

/// Returns `true` for ASCII C0/DEL, C1 controls, BiDi override/isolate markers, and zero-width chars.
#[allow(dead_code)]
pub(crate) use srx_proto::is_invisible_or_control as is_bidi_or_invisible_control;

/// Parses and validates an opaque `aws://`, `op://`, or `keychain://` credential reference.
///
/// Delegates to [`srx_policy::parse_broker_secret_ref`] so `srx-bots` and `srx-sandbox` share
/// one canonical parser without adding an `srx-bots -> srx-sandbox` dependency edge.
pub fn parse_broker_secret_ref(raw: &str) -> Result<BrokerSecretRef, SandboxError> {
    srx_policy::parse_broker_secret_ref(raw).map_err(|e| SandboxError::PolicyDenied(e.to_string()))
}

/// Resolves validated [`BrokerSecretRef`] values strictly inside the host broker process.
pub trait BrokerSecretResolver: Send + Sync {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError>;
}

/// In-memory [`BrokerSecretResolver`] for tests and explicit broker fixture injection.
#[derive(Default)]
pub struct InMemoryBrokerResolver {
    secrets: BTreeMap<String, Zeroizing<String>>,
}

impl InMemoryBrokerResolver {
    /// Creates an empty broker secret map.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a secret under a validated opaque reference without echoing the value in errors.
    pub fn insert(&mut self, raw_ref: &str, value: impl Into<String>) -> Result<(), SandboxError> {
        let parsed = parse_broker_secret_ref(raw_ref)?;
        let secret = Zeroizing::new(value.into());
        if secret.is_empty() || secret.len() > MAX_BROKER_SECRET_BYTES || secret.contains('\0') {
            return Err(SandboxError::PolicyDenied(
                "broker secret value must be non-empty, NUL-free, and within size limits"
                    .to_owned(),
            ));
        }
        self.secrets.insert(parsed.redacted_label(), secret);
        Ok(())
    }
}

impl BrokerSecretResolver for InMemoryBrokerResolver {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError> {
        let label = reference.redacted_label();
        self.secrets
            .get(&label)
            .map(|v| v.as_str().to_owned())
            .ok_or_else(|| {
                SandboxError::PolicyDenied(format!("broker reference not found: {label}"))
            })
    }
}

/// Resolves `keychain://<service>/<account>` references through any [`srx_sandbox_sys::KeychainStore`].
#[cfg(feature = "proxy")]
pub struct KeychainStoreBrokerResolver<S: srx_sandbox_sys::KeychainStore> {
    store: S,
}

#[cfg(feature = "proxy")]
impl<S: srx_sandbox_sys::KeychainStore> KeychainStoreBrokerResolver<S> {
    /// Creates a broker resolver backed by `store`.
    pub const fn new(store: S) -> Self {
        Self { store }
    }
}

#[cfg(feature = "proxy")]
impl<S: srx_sandbox_sys::KeychainStore> BrokerSecretResolver for KeychainStoreBrokerResolver<S> {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError> {
        let BrokerSecretRef::OsKeychain { service, account } = reference else {
            return Err(SandboxError::PolicyDenied(
                "OS keychain resolver handles only keychain:// references".to_owned(),
            ));
        };
        let uri = format!("keychain://{service}/{account}");
        let parsed = srx_sandbox_sys::KeychainRef::parse(&uri)
            .map_err(|e| SandboxError::PolicyDenied(format!("invalid keychain ref: {e}")))?;
        self.store
            .read_secret(&parsed)
            .map(|s| s.as_str().to_owned())
            .map_err(|e| SandboxError::PolicyDenied(format!("keychain lookup failed: {e}")))
    }
}

/// Live OS keychain [`BrokerSecretResolver`] owned exclusively by `srx-proxy`.
#[cfg(feature = "proxy")]
pub struct OsKeychainBrokerResolver(KeychainStoreBrokerResolver<srx_sandbox_sys::OsKeychainStore>);

#[cfg(feature = "proxy")]
impl Default for OsKeychainBrokerResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "proxy")]
impl OsKeychainBrokerResolver {
    /// Creates a live OS keychain broker resolver.
    pub const fn new() -> Self {
        Self(KeychainStoreBrokerResolver::new(
            srx_sandbox_sys::OsKeychainStore::new(),
        ))
    }
}

#[cfg(feature = "proxy")]
impl BrokerSecretResolver for OsKeychainBrokerResolver {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError> {
        self.0.resolve(reference)
    }
}

/// Chains an optional primary resolver (e.g. `--broker-stdin-json`) before a fallback resolver.
#[cfg(feature = "proxy")]
pub struct ChainedBrokerResolver {
    primary: Option<std::sync::Arc<dyn BrokerSecretResolver>>,
    fallback: std::sync::Arc<dyn BrokerSecretResolver>,
}

#[cfg(feature = "proxy")]
impl ChainedBrokerResolver {
    /// Creates a chained resolver querying `primary` first, then `fallback`.
    pub fn new(
        primary: Option<std::sync::Arc<dyn BrokerSecretResolver>>,
        fallback: std::sync::Arc<dyn BrokerSecretResolver>,
    ) -> Self {
        Self { primary, fallback }
    }
}

#[cfg(feature = "proxy")]
impl BrokerSecretResolver for ChainedBrokerResolver {
    fn resolve(&self, reference: &BrokerSecretRef) -> Result<String, SandboxError> {
        if let Some(ref primary) = self.primary
            && let Ok(val) = primary.resolve(reference)
        {
            return Ok(val);
        }
        self.fallback.resolve(reference)
    }
}
