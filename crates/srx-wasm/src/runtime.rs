//! `ExtensionRuntime` host enforcing manifest signatures, immutable CAS FD loads,
//! capability imports, and fuel/memory limits (`specs/sandbox.md` §2.5, `FF-116`).

use crate::error::WasmError;
use crate::module::{NullHostDispatcher, ParsedWasmModule};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use srx_proto::OwnedIpcHandle;
use srx_wit::{
    ExtensionLimits, MAX_PUT_BLOB_BYTES, OpaqueCasHandle, PluginManifest, SigstorePin,
    WasiPluginWorldKind, WitCapabilitySet, WitInterfaceId, WitPolicyGateVerdict,
    verify_plugin_manifest,
};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::sync::{Arc, Mutex};

/// Maximum pending plugin manifests accepted ahead of CAS load.
pub const MAX_PENDING_MANIFESTS: usize = 256;
/// Maximum concurrently loaded WASM plugins allowed per host.
pub const MAX_LOADED_PLUGINS: usize = 128;
/// Maximum number of `i32` arguments forwarded to a plugin export.
pub const MAX_I32_ARGS: usize = 64;
/// Maximum opaque `cas-handle` entries retained inside one plugin invocation.
pub const MAX_INVOCATION_CAS_HANDLES: usize = 64;
/// Maximum byte length returned by one `cas-handle.read-chunk` call (`32 KiB`).
pub const MAX_CAS_READ_CHUNK_BYTES: u32 = 32 * 1024;
/// Maximum events emitted by one plugin invocation (`sharbh:core/event-stream@2.0.0`).
pub const MAX_INVOCATION_EVENTS: usize = 64;
/// Maximum byte length of one event topic string.
pub const MAX_EVENT_TOPIC_BYTES: usize = 128;
/// Maximum byte length of one event JSON payload (`4 KiB`).
pub const MAX_EVENT_PAYLOAD_BYTES: usize = 4 * 1024;
/// Maximum accepted outliner patch proposals per plugin invocation (`FF-236`).
pub const MAX_OUTLINER_PROPOSALS: usize = 16;
/// Maximum byte length of one outliner patch target path (`FF-236`).
pub const MAX_OUTLINER_PATH_BYTES: usize = 256;

/// Bounded, policy- and CAS-mediated outliner patch host scoped to one `sharbh:core@2.0.0`
/// invocation (`sharbh:core/outliner-host@2.0.0::propose-patch`, `FF-236`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvocationOutlinerHost {
    targets: BTreeMap<String, [u8; 32]>,
    proposals: Vec<crate::module::OutlinerPatchProposal>,
}

impl InvocationOutlinerHost {
    /// Creates an empty invocation-scoped outliner host.
    #[must_use]
    pub fn new() -> Self {
        Self {
            targets: BTreeMap::new(),
            proposals: Vec::new(),
        }
    }

    /// Registers a safe vault-relative target path and its current BLAKE3 digest.
    pub fn register_target(
        &mut self,
        rel_path: impl Into<String>,
        current_blake3: [u8; 32],
    ) -> Result<(), WasmError> {
        let path = rel_path.into();
        if path.is_empty()
            || path.len() > MAX_OUTLINER_PATH_BYTES
            || !srx_policy::is_safe_vault_rel_path(&path)
        {
            return Err(WasmError::InvalidModule(format!(
                "unsafe outliner target path '{path}'"
            )));
        }
        if ct_eq_32(&current_blake3, &[0u8; 32]) {
            return Err(WasmError::CasDigestMismatch);
        }
        self.targets.insert(path, current_blake3);
        Ok(())
    }

    /// Returns all accepted patch proposals recorded during this invocation.
    #[must_use]
    pub fn proposals(&self) -> &[crate::module::OutlinerPatchProposal] {
        &self.proposals
    }

    /// Validates a plugin patch proposal through `gate` and `mediate_outliner_plugin_patch`.
    pub fn propose_patch(
        &mut self,
        rel_path: &str,
        expected_blake3: [u8; 32],
        patch_bytes: Vec<u8>,
        gate: &dyn WasiV2PolicyGate,
    ) -> Result<(), WasmError> {
        if self.proposals.len() >= MAX_OUTLINER_PROPOSALS {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if rel_path.is_empty() || rel_path.len() > MAX_OUTLINER_PATH_BYTES {
            return Err(WasmError::InvalidModule(
                "outliner patch path must be 1..=256 bytes".to_owned(),
            ));
        }
        if patch_bytes.len() > crate::module::MAX_OUTLINER_PATCH_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let actual_blake3 = *self.targets.get(rel_path).ok_or_else(|| {
            WasmError::InvalidModule(format!("unregistered outliner target '{rel_path}'"))
        })?;
        let policy_verdict = gate.check_action("outliner_propose_patch", rel_path)?;
        let proposal = crate::module::OutlinerPatchProposal {
            rel_path: rel_path.to_owned(),
            expected_blake3,
            actual_blake3,
            patch_bytes,
            policy_verdict,
        };
        crate::module::mediate_outliner_plugin_patch(&proposal)?;
        self.proposals.push(proposal);
        Ok(())
    }
}

/// One sanitized, secret-scrubbed event emitted by `sharbh:core/event-stream@2.0.0`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InvocationEvent {
    pub topic: String,
    pub payload_json: String,
    pub redacted_hits: u32,
}

fn sanitize_event_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if crate::is_invisible_format(ch) {
            continue;
        }
        if ch == '\r' {
            continue;
        }
        if ch == '\n' || ch == '\t' {
            out.push(' ');
            continue;
        }
        if ch.is_control() {
            continue;
        }
        out.push(ch);
    }
    out
}

/// Bounded, sanitize-before-redact event log scoped to one `sharbh:core@2.0.0` invocation.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvocationEventLog {
    events: Vec<InvocationEvent>,
}

impl InvocationEventLog {
    /// Creates an empty invocation-scoped event log.
    #[must_use]
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    /// Returns the number of recorded events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns `true` when no events have been recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Returns all sanitized, redacted events emitted during the invocation.
    #[must_use]
    pub fn events(&self) -> &[InvocationEvent] {
        &self.events
    }

    /// Validates, strips control/invisible characters, redacts secrets, and records one event.
    pub fn emit(&mut self, topic: &str, payload_json: &str) -> Result<(), WasmError> {
        if self.events.len() >= MAX_INVOCATION_EVENTS {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let clean_topic_raw = topic.trim();
        if clean_topic_raw.is_empty()
            || clean_topic_raw.len() > MAX_EVENT_TOPIC_BYTES
            || clean_topic_raw
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WasmError::InvalidModule(
                "event topic must be 1..=128 non-control, non-invisible bytes".to_owned(),
            ));
        }
        if payload_json.len() > MAX_EVENT_PAYLOAD_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        // Sanitize control/bidi/invisible characters before secret matching so split tokens match.
        let stripped_topic = sanitize_event_text(clean_topic_raw);
        let stripped_payload = sanitize_event_text(payload_json);
        let matcher = srx_policy::LinearSecretMatcher::new();
        let (safe_topic, topic_hits) = srx_policy::SecretMatcher::redact(&matcher, &stripped_topic);
        let (safe_payload, payload_hits) =
            srx_policy::SecretMatcher::redact(&matcher, &stripped_payload);
        self.events.push(InvocationEvent {
            topic: safe_topic,
            payload_json: safe_payload,
            redacted_hits: topic_hits.saturating_add(payload_hits),
        });
        Ok(())
    }
}

/// Maps a four-state `sharbh:core/policy-gate@2.0.0` verdict to a canonical `i32` code.
#[must_use]
pub const fn verdict_to_i32(verdict: WitPolicyGateVerdict) -> i32 {
    match verdict {
        WitPolicyGateVerdict::Permit => 0,
        WitPolicyGateVerdict::RequireApproval => 1,
        WitPolicyGateVerdict::RequireDeclassification => 2,
        WitPolicyGateVerdict::Forbid => 3,
    }
}

/// Four-state host policy gate bound into `sharbh:core/policy-gate@2.0.0`.
pub trait WasiV2PolicyGate: Send + Sync {
    fn check_action(&self, action: &str, resource: &str)
    -> Result<WitPolicyGateVerdict, WasmError>;
}

/// Default fail-closed `policy-gate` implementation that denies every guest action.
#[derive(Clone, Copy, Debug, Default)]
pub struct FailClosedPolicyGate;

impl WasiV2PolicyGate for FailClosedPolicyGate {
    fn check_action(
        &self,
        _action: &str,
        _resource: &str,
    ) -> Result<WitPolicyGateVerdict, WasmError> {
        Ok(WitPolicyGateVerdict::Forbid)
    }
}

fn validate_gate_token(field: &str, raw: &str) -> Result<(), WasmError> {
    if raw.is_empty()
        || raw.len() > 128
        || raw.trim() != raw
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(WasmError::PolicyDenied(format!(
            "invalid policy-gate {field}"
        )));
    }
    Ok(())
}

/// Allowlist-based four-state `policy-gate` favoring stricter escalation on overlap.
#[derive(Clone, Debug, Default)]
pub struct AllowlistPolicyGate {
    permitted_actions: BTreeSet<String>,
    approval_actions: BTreeSet<String>,
    declass_actions: BTreeSet<String>,
}

impl AllowlistPolicyGate {
    /// Constructs a four-state allowlist gate.
    #[must_use]
    pub fn new(
        permitted_actions: impl IntoIterator<Item = String>,
        approval_actions: impl IntoIterator<Item = String>,
        declass_actions: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            permitted_actions: permitted_actions.into_iter().collect(),
            approval_actions: approval_actions.into_iter().collect(),
            declass_actions: declass_actions.into_iter().collect(),
        }
    }
}

impl WasiV2PolicyGate for AllowlistPolicyGate {
    fn check_action(
        &self,
        action: &str,
        resource: &str,
    ) -> Result<WitPolicyGateVerdict, WasmError> {
        validate_gate_token("action", action)?;
        validate_gate_token("resource", resource)?;
        if self.declass_actions.contains(action) {
            return Ok(WitPolicyGateVerdict::RequireDeclassification);
        }
        if self.approval_actions.contains(action) {
            return Ok(WitPolicyGateVerdict::RequireApproval);
        }
        if self.permitted_actions.contains(action) {
            return Ok(WitPolicyGateVerdict::Permit);
        }
        Ok(WitPolicyGateVerdict::Forbid)
    }
}

/// Invocation-scoped opaque `cas-handle` table (`sharbh:core/cas-store@2.0.0`).
///
/// Guests never observe raw host filesystem paths and cannot read beyond bounded chunks.
#[derive(Clone, Debug, Default)]
pub struct InvocationCasHandleTable {
    next_id: u64,
    entries: BTreeMap<u64, (OpaqueCasHandle, Vec<u8>)>,
}

impl InvocationCasHandleTable {
    /// Creates an empty invocation-scoped handle table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: 1,
            entries: BTreeMap::new(),
        }
    }

    /// Returns the number of live opaque handles.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no opaque handles are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Verifies `bytes` against `digest` and allocates a read-only opaque handle.
    pub fn open_handle(
        &mut self,
        digest: [u8; 32],
        bytes: Vec<u8>,
    ) -> Result<OpaqueCasHandle, WasmError> {
        if self.entries.len() >= MAX_INVOCATION_CAS_HANDLES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if bytes.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let actual: [u8; 32] = Sha256::digest(&bytes).into();
        if ct_eq_32(&digest, &[0u8; 32]) || !ct_eq_32(&actual, &digest) {
            return Err(WasmError::CasDigestMismatch);
        }
        self.insert_verified(digest, bytes)
    }

    /// Stores `bytes` under its computed SHA-256 digest and allocates a read-only opaque handle.
    pub fn create_handle(&mut self, bytes: Vec<u8>) -> Result<OpaqueCasHandle, WasmError> {
        if self.entries.len() >= MAX_INVOCATION_CAS_HANDLES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if bytes.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if ct_eq_32(&digest, &[0u8; 32]) {
            return Err(WasmError::CasDigestMismatch);
        }
        self.insert_verified(digest, bytes)
    }

    fn insert_verified(
        &mut self,
        digest: [u8; 32],
        bytes: Vec<u8>,
    ) -> Result<OpaqueCasHandle, WasmError> {
        let id = self.next_id;
        let handle = OpaqueCasHandle::new(id, digest, bytes.len() as u64, true)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        self.next_id = self.next_id.saturating_add(1).max(1);
        self.entries.insert(id, (handle.clone(), bytes));
        Ok(handle)
    }

    /// Returns the SHA-256 digest bound to `handle_id`.
    pub fn digest(&self, handle_id: u64) -> Result<[u8; 32], WasmError> {
        let (handle, _) = self
            .entries
            .get(&handle_id)
            .ok_or_else(|| WasmError::InvalidModule("unknown cas-handle id".to_owned()))?;
        Ok(handle.digest)
    }

    /// Returns the total byte length bound to `handle_id`.
    pub fn byte_len(&self, handle_id: u64) -> Result<u64, WasmError> {
        let (handle, _) = self
            .entries
            .get(&handle_id)
            .ok_or_else(|| WasmError::InvalidModule("unknown cas-handle id".to_owned()))?;
        Ok(handle.byte_len)
    }

    /// Reads a bounded chunk from `handle_id` starting at `offset`.
    pub fn read_chunk(
        &self,
        handle_id: u64,
        offset: u64,
        max_bytes: u32,
    ) -> Result<Vec<u8>, WasmError> {
        if max_bytes == 0 || max_bytes > MAX_CAS_READ_CHUNK_BYTES {
            return Err(WasmError::InvalidModule(format!(
                "read-chunk max_bytes must be in 1..={MAX_CAS_READ_CHUNK_BYTES}"
            )));
        }
        let (_, bytes) = self
            .entries
            .get(&handle_id)
            .ok_or_else(|| WasmError::InvalidModule("unknown cas-handle id".to_owned()))?;
        let Ok(start) = usize::try_from(offset) else {
            return Ok(Vec::new());
        };
        if start >= bytes.len() {
            return Ok(Vec::new());
        }
        let end = start.saturating_add(max_bytes as usize).min(bytes.len());
        Ok(bytes[start..end].to_vec())
    }
}

fn ct_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for i in 0..32 {
        diff |= core::hint::black_box(a[i] ^ b[i]);
    }
    core::hint::black_box(diff) == 0
}

fn is_windows_reserved_name(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name);
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn validate_plugin_id(id: &str) -> Result<(), WasmError> {
    if id.is_empty()
        || id.len() > 64
        || id.trim() != id
        || id == "."
        || id.starts_with('-')
        || id.starts_with('.')
        || id.ends_with('.')
        || id.contains(':')
        || id.contains('/')
        || id.contains('\\')
        || id.contains("..")
        || is_windows_reserved_name(id)
        || id
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || crate::is_invisible_format(c))
    {
        return Err(WasmError::InvalidModule(format!(
            "invalid plugin id '{id}'"
        )));
    }
    Ok(())
}

/// Invocation envelope for a verified plugin (`specs/sandbox.md` §2.5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionCall {
    pub extension_id: String,
    pub cas_digest: [u8; 32],
    pub export_name: String,
    pub payload: Vec<u8>,
    pub limits: ExtensionLimits,
    pub pin: SigstorePin,
}

/// Durable polyglot extension runtime trait (`specs/sandbox.md` §2.5).
pub trait ExtensionRuntime: Send + Sync {
    fn verify_and_load_cas(
        &self,
        cas_handle: OwnedIpcHandle,
        pin: &SigstorePin,
    ) -> Result<String, WasmError>;
    fn invoke(&self, call: &ExtensionCall) -> Result<Vec<u8>, WasmError>;
    fn unload(&self, extension_id: &str) -> Result<(), WasmError>;
}

struct LoadedPlugin {
    manifest: PluginManifest,
    caps: WitCapabilitySet,
    module: ParsedWasmModule,
    wasm_bytes: Arc<[u8]>,
}

/// Standalone `srx-wasm` extension host with fail-closed verification and resource caps.
pub struct SandboxedWasmHost {
    trusted_signers: Vec<[u8; 32]>,
    pending_manifests: Mutex<BTreeMap<[u8; 32], PluginManifest>>,
    loaded: Mutex<BTreeMap<String, LoadedPlugin>>,
    #[cfg(feature = "aot-wasmtime")]
    aot_host: Option<crate::aot::WasmtimeAotHost>,
    #[cfg(feature = "aot-wasmtime")]
    cwasm_cache_dir: Option<std::path::PathBuf>,
}

impl SandboxedWasmHost {
    /// Creates a new plugin host trusting only the supplied Ed25519 verifying keys.
    pub fn new(trusted_signers: Vec<[u8; 32]>) -> Self {
        Self {
            trusted_signers,
            pending_manifests: Mutex::new(BTreeMap::new()),
            loaded: Mutex::new(BTreeMap::new()),
            #[cfg(feature = "aot-wasmtime")]
            aot_host: crate::aot::WasmtimeAotHost::new().ok(),
            #[cfg(feature = "aot-wasmtime")]
            cwasm_cache_dir: None,
        }
    }

    /// Configures a machine-local ephemeral `.cwasm` cache directory for AOT loads.
    #[cfg(feature = "aot-wasmtime")]
    #[must_use]
    pub fn with_cwasm_cache_dir(mut self, dir: std::path::PathBuf) -> Self {
        self.cwasm_cache_dir = Some(dir);
        self
    }

    /// Returns `true` when the `wasmtime` 48 LTS AOT execution backend is active.
    #[must_use]
    pub fn aot_enabled(&self) -> bool {
        #[cfg(feature = "aot-wasmtime")]
        {
            self.aot_host.is_some()
        }
        #[cfg(not(feature = "aot-wasmtime"))]
        {
            false
        }
    }

    /// Unloads `extension_id` and fires an epoch interrupt to halt active AOT guests (`<= 1 s`).
    pub fn revoke_plugin(&self, extension_id: &str) -> Result<bool, WasmError> {
        validate_plugin_id(extension_id)?;
        let was_loaded = {
            let mut loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            loaded.remove(extension_id).is_some()
        };
        #[cfg(feature = "aot-wasmtime")]
        if let Some(ref host) = self.aot_host {
            host.trigger_crl_revoke_interrupt();
        }
        Ok(was_loaded)
    }

    /// Registers a signed [`PluginManifest`] keyed by `wasm_sha256` ahead of CAS FD loading.
    pub fn register_manifest(&self, manifest: PluginManifest) -> Result<(), WasmError> {
        validate_plugin_id(&manifest.plugin_id)?;
        if manifest.version.is_empty()
            || manifest.version.len() > 64
            || manifest.version.starts_with('-')
            || manifest.version.starts_with('.')
            || manifest.version.ends_with('.')
            || manifest.version.contains("..")
            || manifest
                .version
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || crate::is_invisible_format(c))
        {
            return Err(WasmError::InvalidModule(
                "invalid plugin manifest version".to_owned(),
            ));
        }
        let _ = WitInterfaceId::parse(&manifest.wit_world)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let _ = WitCapabilitySet::from_declared(manifest.declared_capabilities.clone())
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        manifest
            .limits
            .validate()
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        manifest
            .sigstore_pin
            .validate()
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        if ct_eq_32(&manifest.wasm_sha256, &[0u8; 32])
            || !ct_eq_32(
                &manifest.wasm_sha256,
                &manifest.sigstore_pin.expected_sha256,
            )
        {
            return Err(WasmError::CasDigestMismatch);
        }
        if manifest.signature.len() != 64
            || manifest.signature.iter().all(|&b| b == 0)
            || ct_eq_32(&manifest.signer_public_key, &[0u8; 32])
            || !self
                .trusted_signers
                .iter()
                .any(|k| ct_eq_32(k, &manifest.signer_public_key))
        {
            return Err(WasmError::SignatureVerificationFailed(
                "untrusted or unsigned manifest rejected before registration".to_owned(),
            ));
        }
        let mut pending = self
            .pending_manifests
            .lock()
            .map_err(|_| WasmError::GuestTrap("manifest registry lock poisoned".to_owned()))?;
        if !pending.contains_key(&manifest.wasm_sha256) && pending.len() >= MAX_PENDING_MANIFESTS {
            return Err(WasmError::InvalidModule(format!(
                "pending manifest registry exceeded {MAX_PENDING_MANIFESTS} entries"
            )));
        }
        pending.insert(manifest.wasm_sha256, manifest);
        Ok(())
    }

    /// Verifies manifest signature, digest, imports, memory, and table ceilings before admitting.
    pub fn verify_and_load_manifest_and_wasm(
        &self,
        manifest: &PluginManifest,
        wasm_bytes: &[u8],
    ) -> Result<String, WasmError> {
        validate_plugin_id(&manifest.plugin_id)?;
        if manifest.wit_world.contains("@2.0.0") {
            let _ = WasiPluginWorldKind::parse(&manifest.wit_world)
                .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        }
        let caps = verify_plugin_manifest(manifest, wasm_bytes, &self.trusted_signers)
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        let module = ParsedWasmModule::parse(wasm_bytes)?;
        module.validate_against(&caps, &manifest.limits)?;

        #[cfg(feature = "aot-wasmtime")]
        if let Some(ref host) = self.aot_host {
            if let Some(ref cache_dir) = self.cwasm_cache_dir {
                let _ = host.compile_and_cache_cwasm(cache_dir, wasm_bytes)?;
            } else {
                let _ = host.compile_portable_wasm_to_cwasm_bytes(wasm_bytes)?;
            }
        }

        let id = manifest.plugin_id.clone();
        let mut loaded = self
            .loaded
            .lock()
            .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
        if !loaded.contains_key(&id) && loaded.len() >= MAX_LOADED_PLUGINS {
            return Err(WasmError::InvalidModule(format!(
                "loaded plugin registry exceeded {MAX_LOADED_PLUGINS} entries"
            )));
        }
        loaded.insert(
            id.clone(),
            LoadedPlugin {
                manifest: manifest.clone(),
                caps,
                module,
                wasm_bytes: Arc::from(wasm_bytes),
            },
        );
        Ok(id)
    }

    /// Returns whether `extension_id` is currently loaded.
    pub fn is_loaded(&self, extension_id: &str) -> bool {
        self.loaded
            .lock()
            .map(|m| m.contains_key(extension_id))
            .unwrap_or(false)
    }

    /// Invokes a loaded `sharbh:core@2.0.0` plugin with capability-gated `cas-store` and
    /// four-state `policy-gate` host imports (lock-free during guest execution).
    pub fn invoke_v2(
        &self,
        call: &ExtensionCall,
        cas_table: &mut InvocationCasHandleTable,
        gate: Arc<dyn WasiV2PolicyGate>,
    ) -> Result<Vec<u8>, WasmError> {
        let mut events = InvocationEventLog::new();
        self.invoke_v2_with_events(call, cas_table, &mut events, gate)
    }

    /// Invokes a loaded `sharbh:core@2.0.0` plugin with capability-gated `cas-store`,
    /// `event-stream`, `monotonic-clock`, and four-state `policy-gate` host imports.
    pub fn invoke_v2_with_events(
        &self,
        call: &ExtensionCall,
        cas_table: &mut InvocationCasHandleTable,
        events: &mut InvocationEventLog,
        gate: Arc<dyn WasiV2PolicyGate>,
    ) -> Result<Vec<u8>, WasmError> {
        let mut outliner = InvocationOutlinerHost::new();
        self.invoke_v2_full(call, cas_table, events, &mut outliner, gate)
    }

    /// Invokes a loaded `sharbh:core@2.0.0` plugin with capability-gated `cas-store`,
    /// `event-stream`, `monotonic-clock`, `outliner-host`, and four-state `policy-gate` imports.
    pub fn invoke_v2_full(
        &self,
        call: &ExtensionCall,
        cas_table: &mut InvocationCasHandleTable,
        events: &mut InvocationEventLog,
        outliner: &mut InvocationOutlinerHost,
        gate: Arc<dyn WasiV2PolicyGate>,
    ) -> Result<Vec<u8>, WasmError> {
        validate_plugin_id(&call.extension_id)?;
        call.limits
            .validate()
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        call.pin
            .validate()
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        if call.export_name.is_empty()
            || call.export_name.len() > 128
            || call.export_name.trim() != call.export_name
            || call
                .export_name
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WasmError::InvalidModule(
                "export_name must be 1..=128 non-control, non-invisible bytes".to_owned(),
            ));
        }
        if call.payload.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if ct_eq_32(&call.cas_digest, &[0u8; 32])
            || !ct_eq_32(&call.cas_digest, &call.pin.expected_sha256)
        {
            return Err(WasmError::CasDigestMismatch);
        }
        let (effective_limits, wasm_bytes, caps, has_imports, args) = {
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            if !ct_eq_32(&plugin.manifest.wasm_sha256, &call.cas_digest) {
                return Err(WasmError::CasDigestMismatch);
            }
            if call.pin != plugin.manifest.sigstore_pin {
                return Err(WasmError::SignatureVerificationFailed(
                    "sigstore pin mismatch on invoke_v2".to_owned(),
                ));
            }
            let effective_limits = plugin.manifest.limits.clamp(&call.limits);
            let args = decode_i32_args(&call.payload)?;
            let has_imports = !plugin.module.imports().is_empty();
            (
                effective_limits,
                Arc::clone(&plugin.wasm_bytes),
                plugin.caps.clone(),
                has_imports,
                args,
            )
        };
        #[cfg(feature = "aot-wasmtime")]
        let exec = if let Some(ref host) = self.aot_host {
            host.execute_i32_export_v2_full(
                &wasm_bytes,
                &call.export_name,
                &args,
                &effective_limits,
                &caps,
                cas_table,
                events,
                outliner,
                gate,
            )?
        } else if has_imports {
            return Err(WasmError::UndeclaredCapability(
                "v2 host imports require aot-wasmtime backend".to_owned(),
            ));
        } else {
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            let mut dispatcher = NullHostDispatcher;
            plugin.module.execute_export(
                &call.export_name,
                &args,
                &effective_limits,
                &mut dispatcher,
            )?
        };
        #[cfg(not(feature = "aot-wasmtime"))]
        let exec = {
            let _ = (wasm_bytes, caps, cas_table, events, outliner, gate);
            if has_imports {
                return Err(WasmError::UndeclaredCapability(
                    "v2 host imports require aot-wasmtime feature".to_owned(),
                ));
            }
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            let mut dispatcher = NullHostDispatcher;
            plugin.module.execute_export(
                &call.export_name,
                &args,
                &effective_limits,
                &mut dispatcher,
            )?
        };
        serde_json::to_vec(&serde_json::json!({
            "values": exec.values,
            "fuel_used": exec.fuel_used,
            "memory_pages": exec.memory_pages,
        }))
        .map_err(|e| WasmError::GuestTrap(format!("encode exec output failed: {e}")))
    }
}

fn decode_i32_args(payload: &[u8]) -> Result<Vec<i32>, WasmError> {
    if payload.is_empty() {
        return Ok(Vec::new());
    }
    if let Ok(vals) = serde_json::from_slice::<Vec<i32>>(payload) {
        if vals.len() > MAX_I32_ARGS {
            return Err(WasmError::InvalidModule(
                "too many i32 arguments".to_owned(),
            ));
        }
        return Ok(vals);
    }
    if payload.len().is_multiple_of(4) {
        if payload.len() / 4 > MAX_I32_ARGS {
            return Err(WasmError::InvalidModule(
                "too many i32 arguments".to_owned(),
            ));
        }
        return Ok(payload
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| i32::from_le_bytes(*c))
            .collect());
    }
    Err(WasmError::InvalidModule(
        "invalid i32 argument payload".to_owned(),
    ))
}

impl ExtensionRuntime for SandboxedWasmHost {
    fn verify_and_load_cas(
        &self,
        cas_handle: OwnedIpcHandle,
        pin: &SigstorePin,
    ) -> Result<String, WasmError> {
        pin.validate()
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        let file = std::fs::File::from(cas_handle);
        let meta = file
            .metadata()
            .map_err(|e| WasmError::InvalidModule(format!("stat CAS handle failed: {e}")))?;
        if !meta.file_type().is_file() {
            return Err(WasmError::InvalidModule(
                "CAS handle must refer to a regular file".to_owned(),
            ));
        }
        if meta.len() == 0 {
            return Err(WasmError::InvalidModule(
                "CAS handle refers to an empty file".to_owned(),
            ));
        }
        if meta.len() > MAX_PUT_BLOB_BYTES as u64 {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let mut limited = file.take((MAX_PUT_BLOB_BYTES as u64) + 1);
        let mut bytes = Vec::new();
        limited
            .read_to_end(&mut bytes)
            .map_err(|e| WasmError::InvalidModule(format!("read CAS handle failed: {e}")))?;
        if bytes.is_empty() {
            return Err(WasmError::InvalidModule(
                "CAS wasm payload is empty".to_owned(),
            ));
        }
        if bytes.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }

        let actual: [u8; 32] = Sha256::digest(&bytes).into();
        if !ct_eq_32(&actual, &pin.expected_sha256) {
            return Err(WasmError::CasDigestMismatch);
        }

        let manifest = {
            let pending = self
                .pending_manifests
                .lock()
                .map_err(|_| WasmError::GuestTrap("manifest registry lock poisoned".to_owned()))?;
            pending.get(&actual).cloned().ok_or_else(|| {
                WasmError::SignatureVerificationFailed(
                    "no signed manifest registered for CAS digest".to_owned(),
                )
            })?
        };
        if manifest.sigstore_pin != *pin {
            return Err(WasmError::SignatureVerificationFailed(
                "sigstore pin mismatch against registered manifest".to_owned(),
            ));
        }
        self.verify_and_load_manifest_and_wasm(&manifest, &bytes)
    }

    fn invoke(&self, call: &ExtensionCall) -> Result<Vec<u8>, WasmError> {
        validate_plugin_id(&call.extension_id)?;
        call.limits
            .validate()
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        call.pin
            .validate()
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        if call.export_name.is_empty()
            || call.export_name.len() > 128
            || call.export_name.trim() != call.export_name
            || call
                .export_name
                .chars()
                .any(|c| c.is_control() || crate::is_invisible_format(c))
        {
            return Err(WasmError::InvalidModule(
                "export_name must be 1..=128 non-control, non-invisible bytes".to_owned(),
            ));
        }
        if call.payload.len() > MAX_PUT_BLOB_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if ct_eq_32(&call.cas_digest, &[0u8; 32])
            || !ct_eq_32(&call.cas_digest, &call.pin.expected_sha256)
        {
            return Err(WasmError::CasDigestMismatch);
        }
        let (effective_limits, wasm_bytes, has_imports, args) = {
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            if !ct_eq_32(&plugin.manifest.wasm_sha256, &call.cas_digest) {
                return Err(WasmError::CasDigestMismatch);
            }
            if call.pin != plugin.manifest.sigstore_pin {
                return Err(WasmError::SignatureVerificationFailed(
                    "sigstore pin mismatch on invoke".to_owned(),
                ));
            }
            let effective_limits = plugin.manifest.limits.clamp(&call.limits);
            let args = decode_i32_args(&call.payload)?;
            let has_imports = !plugin.module.imports().is_empty();
            (
                effective_limits,
                Arc::clone(&plugin.wasm_bytes),
                has_imports,
                args,
            )
        };
        #[cfg(feature = "aot-wasmtime")]
        let exec = if !has_imports && let Some(ref host) = self.aot_host {
            host.execute_i32_export(&wasm_bytes, &call.export_name, &args, &effective_limits)?
        } else {
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            let mut dispatcher = NullHostDispatcher;
            plugin.module.execute_export(
                &call.export_name,
                &args,
                &effective_limits,
                &mut dispatcher,
            )?
        };
        #[cfg(not(feature = "aot-wasmtime"))]
        let exec = {
            let _ = (wasm_bytes, has_imports);
            let loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            let plugin = loaded
                .get(&call.extension_id)
                .ok_or_else(|| WasmError::PluginNotFound(call.extension_id.clone()))?;
            let mut dispatcher = NullHostDispatcher;
            plugin.module.execute_export(
                &call.export_name,
                &args,
                &effective_limits,
                &mut dispatcher,
            )?
        };
        serde_json::to_vec(&serde_json::json!({
            "values": exec.values,
            "fuel_used": exec.fuel_used,
            "memory_pages": exec.memory_pages,
        }))
        .map_err(|e| WasmError::GuestTrap(format!("encode exec output failed: {e}")))
    }

    fn unload(&self, extension_id: &str) -> Result<(), WasmError> {
        validate_plugin_id(extension_id)?;
        let mut loaded = self
            .loaded
            .lock()
            .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
        loaded
            .remove(extension_id)
            .map(|_| ())
            .ok_or_else(|| WasmError::PluginNotFound(extension_id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use srx_wit::sign_plugin_manifest;

    fn sample_manifest(id: &str, sk: &SigningKey) -> PluginManifest {
        let wasm = crate::asm_fixture::add_module();
        let digest: [u8; 32] = Sha256::digest(&wasm).into();
        let mut m = PluginManifest {
            plugin_id: id.to_owned(),
            version: "1.0.0".to_owned(),
            wit_world: "sharbh:core/plugin@1.0.0".to_owned(),
            wasm_sha256: digest,
            declared_capabilities: Vec::new(),
            limits: ExtensionLimits::default(),
            sigstore_pin: SigstorePin {
                oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
                subject: "repo:SharbhDev/plugins".to_owned(),
                repo_uri: "https://github.com/SharbhDev/plugins".to_owned(),
                expected_sha256: digest,
            },
            signer_public_key: [0u8; 32],
            signature: Vec::new(),
        };
        sign_plugin_manifest(&mut m, sk).unwrap_or_else(|e| panic!("sign manifest: {e}"));
        m
    }

    #[test]
    fn register_and_unload_reject_reserved_leading_dash_ids_and_bad_world_or_version() {
        let sk = SigningKey::from_bytes(&[0x44u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let host = SandboxedWasmHost::new(vec![pk]);

        for bad_id in ["-flag", ".hidden", "plug.", "plug:ads", "CON", "nul.wasm"] {
            let m = sample_manifest(bad_id, &sk);
            assert!(matches!(
                host.register_manifest(m),
                Err(WasmError::InvalidModule(_))
            ));
            assert!(matches!(
                host.unload(bad_id),
                Err(WasmError::InvalidModule(_))
            ));
        }

        let mut bad_world = sample_manifest("ok-plug", &sk);
        bad_world.wit_world = "not-a-valid-world".to_owned();
        sign_plugin_manifest(&mut bad_world, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        assert!(matches!(
            host.register_manifest(bad_world),
            Err(WasmError::InvalidModule(_))
        ));

        let mut bad_ver = sample_manifest("ok-plug", &sk);
        bad_ver.version = "-1.0.0".to_owned();
        sign_plugin_manifest(&mut bad_ver, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        assert!(matches!(
            host.register_manifest(bad_ver),
            Err(WasmError::InvalidModule(_))
        ));
    }

    #[test]
    fn invocation_cas_handle_table_enforces_bounds_and_digest() -> Result<(), WasmError> {
        let mut table = InvocationCasHandleTable::new();
        let data = b"hello cas handle world".to_vec();
        let digest: [u8; 32] = Sha256::digest(&data).into();
        let handle = table.open_handle(digest, data.clone())?;
        assert_eq!(table.len(), 1);
        assert_eq!(table.digest(handle.handle_id)?, digest);
        assert_eq!(table.byte_len(handle.handle_id)?, data.len() as u64);
        assert_eq!(table.read_chunk(handle.handle_id, 6, 3)?, b"cas");
        assert!(table.read_chunk(handle.handle_id, 999, 8)?.is_empty());
        assert!(matches!(
            table.read_chunk(handle.handle_id, 0, MAX_CAS_READ_CHUNK_BYTES + 1),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            table.open_handle([0xaa; 32], data.clone()),
            Err(WasmError::CasDigestMismatch)
        ));
        assert!(matches!(
            table.open_handle([0u8; 32], data),
            Err(WasmError::CasDigestMismatch)
        ));

        for idx in 1..MAX_INVOCATION_CAS_HANDLES {
            let _ = table.create_handle(format!("blob-{idx}").into_bytes())?;
        }
        assert!(matches!(
            table.create_handle(b"overflow".to_vec()),
            Err(WasmError::MemoryLimitExceeded)
        ));
        Ok(())
    }

    #[test]
    fn wasi_v2_policy_gate_is_fail_closed_and_maps_four_states() -> Result<(), WasmError> {
        let deny_all = FailClosedPolicyGate;
        assert_eq!(
            deny_all.check_action("read_cas", "blob")?,
            WitPolicyGateVerdict::Forbid
        );
        let gate = AllowlistPolicyGate::new(
            ["read_cas".to_owned(), "write_file".to_owned()],
            ["write_file".to_owned()],
            ["egress_net".to_owned()],
        );
        assert_eq!(verdict_to_i32(gate.check_action("read_cas", "blob")?), 0);
        assert_eq!(
            verdict_to_i32(gate.check_action("write_file", "src/lib.rs")?),
            1
        );
        assert_eq!(
            verdict_to_i32(gate.check_action("egress_net", "example.test")?),
            2
        );
        assert_eq!(verdict_to_i32(gate.check_action("exec_cmd", "sh")?), 3);
        assert!(matches!(
            gate.check_action("", "res"),
            Err(WasmError::PolicyDenied(_))
        ));
        Ok(())
    }

    #[test]
    fn sandboxed_host_validates_v2_worlds_and_revokes_plugin() -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[9u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::asm_fixture::add_module();
        let digest: [u8; 32] = Sha256::digest(&wasm).into();

        #[cfg(feature = "aot-wasmtime")]
        let cache_dir =
            std::env::temp_dir().join(format!("srx-runtime-cwasm-{}", std::process::id()));
        #[cfg(feature = "aot-wasmtime")]
        let _ = std::fs::remove_dir_all(&cache_dir);
        #[cfg(feature = "aot-wasmtime")]
        std::fs::create_dir_all(&cache_dir)
            .map_err(|e| WasmError::InvalidModule(format!("mkdir cache: {e}")))?;

        let host = SandboxedWasmHost::new(vec![pk]);
        #[cfg(feature = "aot-wasmtime")]
        let host = host.with_cwasm_cache_dir(cache_dir.clone());

        let mut bad_v2 = sample_manifest("bad-v2", &sk);
        bad_v2.wit_world = "sharbh:core/unknown@2.0.0".to_owned();
        sign_plugin_manifest(&mut bad_v2, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        assert!(matches!(
            host.verify_and_load_manifest_and_wasm(&bad_v2, &wasm),
            Err(WasmError::InvalidModule(_))
        ));

        let mut m = sample_manifest("v2-add", &sk);
        m.wit_world = "sharbh:core/tool-provider@2.0.0".to_owned();
        sign_plugin_manifest(&mut m, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        let id = host.verify_and_load_manifest_and_wasm(&m, &wasm)?;
        assert_eq!(id, "v2-add");
        assert!(host.is_loaded("v2-add"));
        let out = host.invoke(&ExtensionCall {
            extension_id: "v2-add".to_owned(),
            cas_digest: digest,
            export_name: "add".to_owned(),
            payload: b"[19,23]".to_vec(),
            limits: ExtensionLimits::default(),
            pin: m.sigstore_pin.clone(),
        })?;
        let val: serde_json::Value =
            serde_json::from_slice(&out).map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        assert_eq!(val["values"], serde_json::json!([42]));

        assert!(host.revoke_plugin("v2-add")?);
        assert!(!host.is_loaded("v2-add"));
        assert!(!host.revoke_plugin("v2-add")?);

        #[cfg(feature = "aot-wasmtime")]
        {
            assert!(host.aot_enabled());
            let cwasm_count = std::fs::read_dir(&cache_dir)
                .map_err(|e| WasmError::InvalidModule(format!("read_dir cache: {e}")))?
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().ends_with(".cwasm"))
                .count();
            assert_eq!(cwasm_count, 1);
            let _ = std::fs::remove_dir_all(&cache_dir);
        }
        Ok(())
    }

    #[cfg(feature = "aot-wasmtime")]
    #[test]
    fn sandboxed_host_invoke_v2_runs_signed_cas_and_policy_plugin() -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[11u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::aot::cas_store_roundtrip_probe_wasm_for_test();
        let digest: [u8; 32] = Sha256::digest(&wasm).into();

        let mut manifest = PluginManifest {
            plugin_id: "v2-cas-copy".to_owned(),
            version: "2.0.0".to_owned(),
            wit_world: "sharbh:core/tool-provider@2.0.0".to_owned(),
            wasm_sha256: digest,
            declared_capabilities: vec![
                srx_wit::WitCapability::BlobRead,
                srx_wit::WitCapability::BlobWrite,
            ],
            limits: ExtensionLimits::default(),
            sigstore_pin: SigstorePin {
                oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
                subject: "repo:SharbhDev/plugins".to_owned(),
                repo_uri: "https://github.com/SharbhDev/plugins".to_owned(),
                expected_sha256: digest,
            },
            signer_public_key: [0u8; 32],
            signature: Vec::new(),
        };
        sign_plugin_manifest(&mut manifest, &sk).unwrap_or_else(|e| panic!("sign: {e}"));

        let host = SandboxedWasmHost::new(vec![pk]);
        let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;

        let mut table = InvocationCasHandleTable::new();
        let src = table.create_handle(b"signed-v2-cas-bytes".to_vec())?;
        let gate = Arc::new(FailClosedPolicyGate);
        let out = host.invoke_v2(
            &ExtensionCall {
                extension_id: "v2-cas-copy".to_owned(),
                cas_digest: digest,
                export_name: "copy".to_owned(),
                payload: serde_json::to_vec(&vec![src.handle_id as i32])
                    .map_err(|e| WasmError::InvalidModule(e.to_string()))?,
                limits: ExtensionLimits::default(),
                pin: manifest.sigstore_pin.clone(),
            },
            &mut table,
            gate,
        )?;
        let val: serde_json::Value =
            serde_json::from_slice(&out).map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let new_id = val["values"][0]
            .as_u64()
            .ok_or_else(|| WasmError::InvalidModule("missing returned handle id".to_owned()))?;
        assert_eq!(table.len(), 2);
        assert_eq!(table.read_chunk(new_id, 0, 128)?, b"signed-v2-cas-bytes");
        assert!(host.revoke_plugin("v2-cas-copy")?);
        assert!(!host.is_loaded("v2-cas-copy"));
        Ok(())
    }

    #[test]
    fn invocation_event_log_sanitizes_before_redacting_and_enforces_caps() -> Result<(), WasmError>
    {
        let mut log = InvocationEventLog::new();
        let split_secret = "{\"tok\":\"ghp_\u{202E}abcdefghijklmnopqrstuvwxyz1234567890\"}";
        log.emit("audit.event", split_secret)?;
        assert_eq!(log.len(), 1);
        let ev = &log.events()[0];
        assert!(ev.redacted_hits >= 1);
        assert!(!ev.payload_json.contains("ghp_"));
        assert!(!ev.payload_json.contains('\u{202E}'));

        assert!(matches!(
            log.emit("", "{}"),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            log.emit("bad\u{202E}topic", "{}"),
            Err(WasmError::InvalidModule(_))
        ));
        let huge = "a".repeat(MAX_EVENT_PAYLOAD_BYTES + 1);
        assert!(matches!(
            log.emit("audit.huge", &huge),
            Err(WasmError::MemoryLimitExceeded)
        ));
        for idx in 1..MAX_INVOCATION_EVENTS {
            log.emit(&format!("audit.e{idx}"), "{}")?;
        }
        assert!(matches!(
            log.emit("audit.overflow", "{}"),
            Err(WasmError::MemoryLimitExceeded)
        ));
        Ok(())
    }

    #[test]
    fn invocation_outliner_host_mediates_policy_cas_path_and_secrets() -> Result<(), WasmError> {
        let mut outliner = InvocationOutlinerHost::new();
        let digest = [0x42u8; 32];
        assert!(matches!(
            outliner.register_target("../escape.md", digest),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            outliner.register_target("notes/plan.md", [0u8; 32]),
            Err(WasmError::CasDigestMismatch)
        ));
        outliner.register_target("notes/plan.md", digest)?;

        let deny_gate = FailClosedPolicyGate;
        assert!(matches!(
            outliner.propose_patch("notes/plan.md", digest, b"- item\n".to_vec(), &deny_gate),
            Err(WasmError::UndeclaredCapability(_))
        ));
        assert!(outliner.proposals().is_empty());

        let allow_gate = AllowlistPolicyGate::new(
            ["outliner_propose_patch".to_owned()],
            std::iter::empty(),
            std::iter::empty(),
        );
        assert!(matches!(
            outliner.propose_patch("notes/other.md", digest, b"- item\n".to_vec(), &allow_gate),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            outliner.propose_patch(
                "notes/plan.md",
                [0x99u8; 32],
                b"- item\n".to_vec(),
                &allow_gate
            ),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            outliner.propose_patch(
                "notes/plan.md",
                digest,
                b"ghp_abcdefghijklmnopqrstuvwxyz1234567890".to_vec(),
                &allow_gate
            ),
            Err(WasmError::InvalidModule(_))
        ));
        outliner.propose_patch(
            "notes/plan.md",
            digest,
            b"- verified\n".to_vec(),
            &allow_gate,
        )?;
        assert_eq!(outliner.proposals().len(), 1);
        assert_eq!(outliner.proposals()[0].rel_path, "notes/plan.md");
        assert_eq!(outliner.proposals()[0].patch_bytes, b"- verified\n");

        for _ in 1..MAX_OUTLINER_PROPOSALS {
            outliner.propose_patch("notes/plan.md", digest, b"- item\n".to_vec(), &allow_gate)?;
        }
        assert!(matches!(
            outliner.propose_patch("notes/plan.md", digest, b"- extra\n".to_vec(), &allow_gate),
            Err(WasmError::MemoryLimitExceeded)
        ));
        Ok(())
    }
}
