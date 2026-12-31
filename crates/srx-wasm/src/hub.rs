//! Bridge connecting `HubArtifactClass::WasiPlugin` manifests, `WasiCapabilityProof`
//! validation, `CedarPolicyEngine` forbid-only overlays, and `TufRevocationMetadata` CRLs
//! to [`SandboxedWasmHost`] (`FF-172`, `ADR-0015`).

use crate::error::WasmError;
use crate::runtime::{SandboxedWasmHost, WasiV2PolicyGate};
use srx_policy::{
    ActionRisk, AgentMode, AutonomyMode, CedarPolicyEngine, EgressTier, OfflineSigstoreBundle,
    OfflineSigstoreTrustedRoot, PluginCrlState, PluginEntityAttrs, PolicyContext, PolicyRequest,
    PolicyVerdict, SandboxTier, SessionId, SurfaceKind, TrustRank, VerifiedSigstoreBundle,
    sha256_hex_lower, verify_offline_sigstore_bundle, verify_wasi_plugin_capability_proof,
};
use srx_proto::{HubManifest, TufRevocationMetadata};
use srx_wit::{
    ExtensionLimits, PluginManifest, WasiPluginWorldKind, WitCapability, WitPolicyGateVerdict,
    manifest_signing_digest, validate_wasi_capability_proof,
};
use std::collections::BTreeSet;
use std::sync::Arc;

fn ct_eq_ascii_lower(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= core::hint::black_box(x.to_ascii_lowercase() ^ y.to_ascii_lowercase());
    }
    core::hint::black_box(diff) == 0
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

fn map_v2_action_to_cedar(action: &str) -> Option<(&'static str, &'static str, ActionRisk)> {
    match action {
        "read_cas" | "outliner_get_page" | "outliner_run_query" => {
            Some(("ReadFile", "File", ActionRisk::ReadOnly))
        }
        "run_hook" => Some(("RunPluginHook", "Plugin", ActionRisk::ReadOnly)),
        "ui_slot_patch" => Some(("MountPluginSlot", "Plugin", ActionRisk::LocalReversible)),
        "write_file" | "outliner_propose_patch" => {
            Some(("WriteFile", "File", ActionRisk::LocalStateWrite))
        }
        "tool_invoke" => Some(("InvokeTool", "Tool", ActionRisk::LocalStateWrite)),
        "egress_net" => Some(("EgressHttp", "Endpoint", ActionRisk::NetworkRead)),
        "exec_cmd" => Some(("ExecCommand", "Tool", ActionRisk::DestructiveOrPrivilege)),
        _ => None,
    }
}

fn cap_to_interface_id(cap: &WitCapability) -> &str {
    match cap {
        WitCapability::BlobRead | WitCapability::BlobWrite => "sharbh:core/cas-store@2.0.0",
        WitCapability::EventEmit => "sharbh:core/event-stream@2.0.0",
        WitCapability::ClockRead => "wasi:clocks/monotonic-clock@0.3.0",
        WitCapability::ToolInvoke { .. } => "sharbh:core/tool-host@2.0.0",
        WitCapability::Custom(id) => id.as_str(),
    }
}

/// Returns the fail-closed default `Cedar` [`PolicyContext`] for a `WASI 0.3` plugin call.
#[must_use]
pub fn default_plugin_context(session_id: SessionId) -> PolicyContext {
    PolicyContext {
        session_id,
        autonomy_mode: AutonomyMode::PairXp,
        sandbox_tier: SandboxTier::Tier2OsSandbox,
        egress_tier: EgressTier::AirgapLocal,
        agent_mode: AgentMode::Build,
        tainted_by_untrusted_read: false,
        action_consumes_tainted_input: false,
        target_is_pinned_llm_provider: false,
        source_trust_rank: TrustRank::VerifiedArtifact,
        action_risk: ActionRisk::ReadOnly,
        human_approved: false,
        hardware_biometric_verified: false,
        voice_confirmed: false,
        has_verified_tier3_override: false,
        pinned_allowlist_match: false,
        room_shared: false,
        scrubbed_clean: true,
        surface_kind: SurfaceKind::Cli,
        peer_role: String::new(),
        peer_verified: false,
        peer_revoked: false,
        target_url_scheme: None,
        target_url_host: None,
        target_url_path: None,
        expected_source_digest: None,
        declassification: None,
    }
}

/// `CedarPolicyEngine`-backed four-state host policy gate for `sharbh:core/policy-gate@2.0.0`.
pub struct CedarWasiV2PolicyGate {
    engine: Arc<CedarPolicyEngine>,
    plugin_attrs: PluginEntityAttrs,
    base_context: PolicyContext,
    crl_state: PluginCrlState,
    now_ns: i64,
}

impl CedarWasiV2PolicyGate {
    /// Constructs a `Cedar`-backed gate using default sensible plugin policy context.
    #[must_use]
    pub fn new(
        engine: Arc<CedarPolicyEngine>,
        plugin_attrs: PluginEntityAttrs,
        session_id: SessionId,
        crl_state: PluginCrlState,
        now_ns: i64,
    ) -> Self {
        Self {
            engine,
            plugin_attrs,
            base_context: default_plugin_context(session_id),
            crl_state,
            now_ns,
        }
    }

    /// Overrides the 3-state CRL freshness (`Fresh`, `Stale`, `UnboundLocal`).
    #[must_use]
    pub fn with_crl_state(mut self, crl_state: PluginCrlState) -> Self {
        self.crl_state = crl_state;
        self
    }

    /// Overrides the base [`PolicyContext`] used for action evaluations.
    #[must_use]
    pub fn with_context(mut self, base_context: PolicyContext) -> Self {
        self.base_context = base_context;
        self
    }

    /// Returns the verified `Srx::Plugin` attributes bound to this gate.
    #[must_use]
    pub fn plugin_attrs(&self) -> &PluginEntityAttrs {
        &self.plugin_attrs
    }

    /// Returns the effective 3-state CRL freshness bound to this gate.
    #[must_use]
    pub fn crl_state(&self) -> PluginCrlState {
        self.crl_state
    }
}

fn hex_encode_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode_32(raw: &str) -> Option<[u8; 32]> {
    let trimmed = raw.trim();
    if trimmed.len() != 64 {
        return None;
    }
    let bytes = trimmed.as_bytes();
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = (bytes[i * 2] as char).to_digit(16)?;
        let lo = (bytes[i * 2 + 1] as char).to_digit(16)?;
        *slot = ((hi << 4) | lo) as u8;
    }
    Some(out)
}

fn strip_prefix_ci<'a>(raw: &'a str, prefix: &str) -> &'a str {
    if raw.len() >= prefix.len()
        && raw
            .as_bytes()
            .get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix.as_bytes()))
    {
        &raw[prefix.len()..]
    } else {
        raw
    }
}

fn is_key_id_revoked(revocation: &TufRevocationMetadata, candidate: &str) -> bool {
    let trimmed_candidate = strip_prefix_ci(candidate.trim(), "sigstore:");
    if trimmed_candidate.is_empty() {
        return false;
    }
    revocation.revoked_key_ids.iter().any(|rev| {
        let trimmed_rev = strip_prefix_ci(rev.trim(), "sigstore:");
        !trimmed_rev.is_empty() && ct_eq_ascii_lower(trimmed_rev, trimmed_candidate)
    })
}

fn strip_key_prefixes_ci(raw: &str) -> &str {
    let without_sigstore = strip_prefix_ci(raw.trim(), "sigstore:");
    strip_prefix_ci(without_sigstore, "sha256:")
}

fn is_hex_key_or_fingerprint_revoked(revocation: &TufRevocationMetadata, key_hex: &str) -> bool {
    let norm_key = strip_key_prefixes_ci(key_hex);
    if norm_key.is_empty() {
        return false;
    }
    let fp = hex_decode_32(norm_key).map(|pk_bytes| sha256_hex_lower(&pk_bytes));
    revocation.revoked_key_ids.iter().any(|rev| {
        let norm_rev = strip_key_prefixes_ci(rev);
        !norm_rev.is_empty()
            && (ct_eq_ascii_lower(norm_rev, norm_key)
                || fp
                    .as_deref()
                    .is_some_and(|digest| ct_eq_ascii_lower(norm_rev, digest)))
    })
}

fn validate_sigstore_pin_field(field: &str, raw: &str) -> Result<(), WasmError> {
    if raw.is_empty()
        || raw.len() > 256
        || raw.trim() != raw
        || raw
            .chars()
            .any(|c| c.is_control() || crate::is_invisible_format(c))
    {
        return Err(WasmError::SignatureVerificationFailed(format!(
            "invalid PluginManifest sigstore_pin.{field}"
        )));
    }
    Ok(())
}

impl WasiV2PolicyGate for CedarWasiV2PolicyGate {
    fn check_action(
        &self,
        action: &str,
        resource: &str,
    ) -> Result<WitPolicyGateVerdict, WasmError> {
        validate_gate_token("action", action)?;
        validate_gate_token("resource", resource)?;
        let Some((cedar_action, resource_type, action_risk)) = map_v2_action_to_cedar(action)
        else {
            return Ok(WitPolicyGateVerdict::Forbid);
        };
        let mut context = self.base_context.clone();
        context.action_risk = action_risk;
        let req = PolicyRequest {
            principal_type: "Plugin".to_owned(),
            principal_id: self.plugin_attrs.plugin_id.clone(),
            action: cedar_action.to_owned(),
            resource_type: resource_type.to_owned(),
            resource_id: resource.to_owned(),
            context,
        };
        let Ok(decision) = self.engine.evaluate_with_plugin_attrs(
            &req,
            Some(&self.plugin_attrs),
            self.crl_state,
            self.now_ns,
        ) else {
            return Ok(WitPolicyGateVerdict::Forbid);
        };
        Ok(match decision.verdict {
            PolicyVerdict::Permit => WitPolicyGateVerdict::Permit,
            PolicyVerdict::RequireApproval { .. } => WitPolicyGateVerdict::RequireApproval,
            PolicyVerdict::RequireDeclassification { .. } => {
                WitPolicyGateVerdict::RequireDeclassification
            }
            PolicyVerdict::Forbid { .. } => WitPolicyGateVerdict::Forbid,
        })
    }
}

/// Inputs required to verify and activate a `HubArtifactClass::WasiPlugin` inside
/// [`SandboxedWasmHost`].
pub struct HubWasiActivationRequest<'a> {
    pub hub_manifest: &'a HubManifest,
    pub plugin_manifest: &'a PluginManifest,
    pub wasm_bytes: &'a [u8],
    pub cedar_policy_src: &'a str,
    pub allowed_capabilities: &'a BTreeSet<String>,
    pub allow_wasi_plugins: bool,
    pub revocation: Option<&'a TufRevocationMetadata>,
    pub crl_state: PluginCrlState,
    pub receipt_verifying_key: [u8; 32],
    pub session_id: SessionId,
    pub now_ns: i64,
    pub repo_id: &'a str,
    pub sigstore: Option<(&'a OfflineSigstoreBundle, &'a OfflineSigstoreTrustedRoot)>,
}

/// Verified, loaded `HubArtifactClass::WasiPlugin` handle and its bound `Cedar` policy gate.
pub struct HubWasiActivation {
    pub plugin_id: String,
    pub world: WasiPluginWorldKind,
    pub policy_gate: Arc<CedarWasiV2PolicyGate>,
    pub effective_limits: ExtensionLimits,
    pub sigstore: Option<VerifiedSigstoreBundle>,
}

/// Verifies an offline Sigstore/Rekor bundle against `trusted_root` and binds both the
/// artifact SHA-256 digest and signer identity to `plugin_manifest.sigstore_pin` (`FF-172`).
pub fn verify_hub_wasi_sigstore(
    wasm_bytes: &[u8],
    plugin_manifest: &PluginManifest,
    bundle: &OfflineSigstoreBundle,
    trusted_root: &OfflineSigstoreTrustedRoot,
) -> Result<VerifiedSigstoreBundle, WasmError> {
    validate_sigstore_pin_field("subject", &plugin_manifest.sigstore_pin.subject)?;
    validate_sigstore_pin_field("oidc_issuer", &plugin_manifest.sigstore_pin.oidc_issuer)?;
    validate_sigstore_pin_field("repo_uri", &plugin_manifest.sigstore_pin.repo_uri)?;
    let actual_sha256_hex = sha256_hex_lower(wasm_bytes);
    let pin_sha_hex = hex_encode_32(&plugin_manifest.sigstore_pin.expected_sha256);
    let manifest_sha_hex = hex_encode_32(&plugin_manifest.wasm_sha256);
    if !ct_eq_ascii_lower(&actual_sha256_hex, &pin_sha_hex)
        || !ct_eq_ascii_lower(&pin_sha_hex, &manifest_sha_hex)
    {
        return Err(WasmError::SignatureVerificationFailed(
            "PluginManifest sigstore_pin.expected_sha256 does not match wasm_bytes or wasm_sha256"
                .to_owned(),
        ));
    }
    let verified = verify_offline_sigstore_bundle(bundle, trusted_root, Some(&actual_sha256_hex))
        .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
    if verified.signer_id != plugin_manifest.sigstore_pin.subject {
        return Err(WasmError::SignatureVerificationFailed(format!(
            "Sigstore signer '{}' does not match PluginManifest sigstore_pin.subject '{}'",
            verified.signer_id, plugin_manifest.sigstore_pin.subject
        )));
    }
    Ok(verified)
}

/// Verifies a Hub `WasiPlugin` manifest, `WasiCapabilityProof`, `TUF` revocation list,
/// `Cedar` forbid-only overlay, and signed `PluginManifest`, then loads the module into `host`.
pub fn activate_hub_wasi_plugin(
    host: &SandboxedWasmHost,
    req: &HubWasiActivationRequest<'_>,
) -> Result<HubWasiActivation, WasmError> {
    if !req.allow_wasi_plugins {
        return Err(WasmError::PolicyDenied(
            "Hub WASI 0.3 plugins are disabled (allow_wasi_plugins=false)".to_owned(),
        ));
    }
    if req.hub_manifest.is_blind_holdout {
        return Err(WasmError::PolicyDenied(format!(
            "manifest '{}' is a blind holdout and cannot be activated",
            req.hub_manifest.id
        )));
    }
    verify_wasi_plugin_capability_proof(
        req.hub_manifest,
        req.cedar_policy_src,
        req.allowed_capabilities,
    )
    .map_err(|e| WasmError::PolicyDenied(e.to_string()))?;

    let proof = req
        .hub_manifest
        .wasi_capability_proof
        .as_ref()
        .ok_or_else(|| WasmError::PolicyDenied("missing wasi_capability_proof".to_owned()))?;
    let (world, _) = validate_wasi_capability_proof(proof)
        .map_err(|e| WasmError::PolicyDenied(e.to_string()))?;

    let actual_sha256_hex = sha256_hex_lower(req.wasm_bytes);
    if req.wasm_bytes.len() as u64 != req.hub_manifest.byte_size
        || !ct_eq_ascii_lower(&actual_sha256_hex, &req.hub_manifest.sha256)
    {
        return Err(WasmError::CasDigestMismatch);
    }
    if req.hub_manifest.id != req.plugin_manifest.plugin_id {
        return Err(WasmError::PolicyDenied(format!(
            "HubManifest id '{}' does not match PluginManifest plugin_id '{}'",
            req.hub_manifest.id, req.plugin_manifest.plugin_id
        )));
    }
    let manifest_digest_hex = manifest_signing_digest(req.plugin_manifest)
        .map(|d| hex_encode_32(&d))
        .map_err(|e| WasmError::PolicyDenied(format!("manifest digest failed: {e}")))?;

    if let Some(revocation) = req.revocation {
        let is_revoked = revocation.revoked_manifest_sha256s.iter().any(|rev| {
            let norm = strip_prefix_ci(rev.trim(), "sha256:");
            ct_eq_ascii_lower(&actual_sha256_hex, norm)
                || ct_eq_ascii_lower(&manifest_digest_hex, norm)
        });
        if is_revoked {
            let _ = host.revoke_plugin(&req.plugin_manifest.plugin_id);
            return Err(WasmError::PolicyDenied(format!(
                "Hub WASI plugin '{}' is revoked by TUF CRL epoch {}",
                req.plugin_manifest.plugin_id, revocation.epoch
            )));
        }
        let signer_pk_hex = hex_encode_32(&req.plugin_manifest.signer_public_key);
        if is_hex_key_or_fingerprint_revoked(revocation, &signer_pk_hex)
            || is_key_id_revoked(revocation, &req.plugin_manifest.sigstore_pin.subject)
            || is_key_id_revoked(revocation, &req.plugin_manifest.sigstore_pin.oidc_issuer)
            || is_key_id_revoked(revocation, &req.plugin_manifest.sigstore_pin.repo_uri)
        {
            let _ = host.revoke_plugin(&req.plugin_manifest.plugin_id);
            return Err(WasmError::PolicyDenied(format!(
                "Hub WASI plugin '{}' signer is revoked by TUF CRL epoch {}",
                req.plugin_manifest.plugin_id, revocation.epoch
            )));
        }
    }

    if req.plugin_manifest.wit_world != proof.wit_world {
        return Err(WasmError::PolicyDenied(format!(
            "plugin manifest wit_world '{}' does not match Hub proof '{}'",
            req.plugin_manifest.wit_world, proof.wit_world
        )));
    }
    if req.plugin_manifest.limits.fuel_budget > proof.max_fuel_budget
        || req.plugin_manifest.limits.max_linear_memory_bytes > proof.max_linear_memory_bytes
        || req.plugin_manifest.limits.wall_timeout_ms > proof.max_wall_timeout_ms
        || req.plugin_manifest.limits.max_table_elements > proof.max_table_elements
    {
        return Err(WasmError::PolicyDenied(
            "plugin manifest resource limits exceed Hub WasiCapabilityProof ceilings".to_owned(),
        ));
    }

    let proof_caps: BTreeSet<&str> = proof
        .declared_capabilities
        .iter()
        .map(String::as_str)
        .collect();
    for cap in &req.plugin_manifest.declared_capabilities {
        let iface = cap_to_interface_id(cap);
        if !proof_caps.contains(iface) {
            return Err(WasmError::UndeclaredCapability(format!(
                "capability interface '{iface}' exceeds Hub WasiCapabilityProof"
            )));
        }
    }

    let engine = Arc::new(
        CedarPolicyEngine::with_forbid_overlays(
            req.receipt_verifying_key,
            &[req.cedar_policy_src.to_owned()],
        )
        .map_err(|e| WasmError::PolicyDenied(format!("Hub Cedar overlay rejected: {e}")))?,
    );

    let sigstore = match req.sigstore {
        Some((bundle, trusted_root)) => Some(verify_hub_wasi_sigstore(
            req.wasm_bytes,
            req.plugin_manifest,
            bundle,
            trusted_root,
        )?),
        None => None,
    };

    if let Some(verified) = sigstore.as_ref()
        && req.now_ns > 0
        && verified.rekor_integrated_ns > req.now_ns
    {
        let _ = host.revoke_plugin(&req.plugin_manifest.plugin_id);
        return Err(WasmError::SignatureVerificationFailed(
            "Sigstore Rekor integrated time is in the future relative to now_ns".to_owned(),
        ));
    }

    if let (Some(verified), Some((_, trusted_root)), Some(revocation)) =
        (sigstore.as_ref(), req.sigstore, req.revocation)
    {
        let signer_revoked = trusted_root
            .signer_identities
            .iter()
            .filter(|s| s.id == verified.signer_id)
            .any(|s| is_hex_key_or_fingerprint_revoked(revocation, &s.public_key_hex));
        if is_key_id_revoked(revocation, &verified.signer_id)
            || is_key_id_revoked(revocation, &verified.tlog_id)
            || is_hex_key_or_fingerprint_revoked(revocation, &trusted_root.tlog_public_key_hex)
            || signer_revoked
        {
            let _ = host.revoke_plugin(&req.plugin_manifest.plugin_id);
            return Err(WasmError::PolicyDenied(format!(
                "Hub WASI plugin '{}' Sigstore key or tlog is revoked by TUF CRL epoch {}",
                req.plugin_manifest.plugin_id, revocation.epoch
            )));
        }
    }

    let effective_crl_state = if let Some(revocation) = req.revocation {
        let crl_expired = revocation.expires_utc_secs <= 0
            || req.now_ns <= 0
            || req.now_ns / 1_000_000_000 >= revocation.expires_utc_secs;
        if crl_expired && req.crl_state == PluginCrlState::Fresh {
            PluginCrlState::Stale
        } else {
            req.crl_state
        }
    } else {
        req.crl_state
    };

    let plugin_id = host.verify_and_load_manifest_and_wasm(req.plugin_manifest, req.wasm_bytes)?;
    let plugin_attrs = PluginEntityAttrs {
        plugin_id: plugin_id.clone(),
        cas_digest: actual_sha256_hex,
        signed: true,
        revoked: false,
        quarantined: false,
        trust_origin: "hub_verified".to_owned(),
        repo_id: req.repo_id.to_owned(),
        granted_caps: proof.declared_capabilities.iter().cloned().collect(),
    };
    let policy_gate = Arc::new(CedarWasiV2PolicyGate::new(
        engine,
        plugin_attrs,
        req.session_id,
        effective_crl_state,
        req.now_ns,
    ));
    Ok(HubWasiActivation {
        plugin_id,
        world,
        policy_gate,
        effective_limits: req.plugin_manifest.limits.clone(),
        sigstore,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;
    use sha2::{Digest, Sha256};
    use srx_proto::{HubArtifactClass, WasiCapabilityProof};
    #[cfg(feature = "aot-wasmtime")]
    use srx_wit::WitInterfaceId;
    use srx_wit::{SigstorePin, sign_plugin_manifest};

    const FORBID_OVERLAY: &str = r#"forbid (
    principal is Srx::Plugin,
    action == Srx::Action::"InvokeTool",
    resource == Srx::Tool::"forbidden.tool"
);"#;

    fn sample_hub_manifest(
        id: &str,
        wasm: &[u8],
        world: &str,
        caps: Vec<String>,
        cedar_src: &str,
    ) -> HubManifest {
        HubManifest {
            schema_version: 1,
            id: id.to_owned(),
            class: HubArtifactClass::WasiPlugin,
            version: "2.0.0".to_owned(),
            license_spdx: "Apache-2.0".to_owned(),
            sha256: sha256_hex_lower(wasm),
            byte_size: wasm.len() as u64,
            chunk_size: 65_536,
            chunk_sha256s: vec![sha256_hex_lower(wasm)],
            mirrors: vec![srx_proto::MirrorLocator {
                url: "https://hub.sharbh.dev/plugins/test-plugin.wasm".to_owned(),
                commit_oid: None,
                provider: "r2".to_owned(),
            }],
            canonical_chat_template: None,
            is_blind_holdout: false,
            wasi_capability_proof: Some(WasiCapabilityProof {
                wit_world: world.to_owned(),
                declared_capabilities: caps,
                cedar_policy_sha256: sha256_hex_lower(cedar_src.as_bytes()),
                max_fuel_budget: ExtensionLimits::default().fuel_budget,
                max_linear_memory_bytes: ExtensionLimits::default().max_linear_memory_bytes,
                max_wall_timeout_ms: ExtensionLimits::default().wall_timeout_ms,
                max_table_elements: ExtensionLimits::default().max_table_elements,
            }),
        }
    }

    fn sign_manifest(
        sk: &SigningKey,
        plugin_id: &str,
        world: &str,
        wasm: &[u8],
        caps: Vec<WitCapability>,
        limits: ExtensionLimits,
    ) -> PluginManifest {
        let digest: [u8; 32] = Sha256::digest(wasm).into();
        let mut manifest = PluginManifest {
            plugin_id: plugin_id.to_owned(),
            version: "2.0.0".to_owned(),
            wit_world: world.to_owned(),
            wasm_sha256: digest,
            declared_capabilities: caps,
            limits,
            sigstore_pin: SigstorePin {
                oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
                subject: "repo:Tantrh/plugins".to_owned(),
                repo_uri: "https://github.com/Tantrh/plugins".to_owned(),
                expected_sha256: digest,
            },
            signer_public_key: [0u8; 32],
            signature: Vec::new(),
        };
        sign_plugin_manifest(&mut manifest, sk).unwrap_or_else(|e| panic!("sign: {e}"));
        manifest
    }

    #[test]
    fn cedar_wasi_v2_policy_gate_enforces_revoked_stale_crl_and_forbid_overlay()
    -> Result<(), WasmError> {
        let engine = Arc::new(
            CedarPolicyEngine::with_forbid_overlays([0x22u8; 32], &[FORBID_OVERLAY.to_owned()])
                .map_err(|e| WasmError::PolicyDenied(e.to_string()))?,
        );
        let attrs = PluginEntityAttrs {
            plugin_id: "acme/hub-plug".to_owned(),
            cas_digest: "aa".repeat(32),
            signed: true,
            revoked: false,
            quarantined: false,
            trust_origin: "hub_verified".to_owned(),
            repo_id: "Tantrh/plugins".to_owned(),
            granted_caps: BTreeSet::new(),
        };
        let gate = CedarWasiV2PolicyGate::new(
            Arc::clone(&engine),
            attrs.clone(),
            SessionId([1u8; 16]),
            PluginCrlState::Fresh,
            1_000,
        );
        assert_eq!(
            gate.check_action("tool_invoke", "docs.find")?,
            WitPolicyGateVerdict::Permit
        );
        assert_eq!(
            gate.check_action("tool_invoke", "forbidden.tool")?,
            WitPolicyGateVerdict::Forbid
        );
        assert_eq!(
            gate.check_action("unknown_action", "x")?,
            WitPolicyGateVerdict::Forbid
        );

        let stale_gate = gate.with_crl_state(PluginCrlState::Stale);
        assert_eq!(
            stale_gate.check_action("tool_invoke", "docs.find")?,
            WitPolicyGateVerdict::Forbid
        );
        assert_eq!(
            stale_gate.check_action("read_cas", "blob-1")?,
            WitPolicyGateVerdict::Permit
        );

        let revoked_attrs = PluginEntityAttrs {
            revoked: true,
            ..attrs
        };
        let revoked_gate = CedarWasiV2PolicyGate::new(
            engine,
            revoked_attrs,
            SessionId([1u8; 16]),
            PluginCrlState::Fresh,
            1_000,
        );
        assert_eq!(
            revoked_gate.check_action("read_cas", "blob-1")?,
            WitPolicyGateVerdict::Forbid
        );
        Ok(())
    }

    #[test]
    fn cedar_wasi_v2_policy_gate_authorizes_outliner_read_and_query_with_forbid_overlay()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[0x44u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let overlay = r#"forbid (
    principal is Srx::Plugin,
    action == Srx::Action::"ReadFile",
    resource == Srx::File::"private"
);"#;
        let engine = Arc::new(
            CedarPolicyEngine::with_forbid_overlays(pk, &[overlay.to_owned()])
                .map_err(|e| WasmError::PolicyDenied(e.to_string()))?,
        );
        let attrs = PluginEntityAttrs {
            plugin_id: "acme/hub-outliner".to_owned(),
            cas_digest: "ab".repeat(32),
            signed: true,
            revoked: false,
            quarantined: false,
            trust_origin: "hub_verified".to_owned(),
            repo_id: "Tantrh/plugins".to_owned(),
            granted_caps: BTreeSet::from(["sharbh:core/outliner-host@2.0.0".to_owned()]),
        };
        let gate = CedarWasiV2PolicyGate::new(
            engine,
            attrs,
            SessionId([2u8; 16]),
            PluginCrlState::Fresh,
            1_000,
        );
        assert_eq!(
            gate.check_action("outliner_get_page", "arch")?,
            WitPolicyGateVerdict::Permit
        );
        assert_eq!(
            gate.check_action("outliner_get_page", "private")?,
            WitPolicyGateVerdict::Forbid
        );
        assert_eq!(
            gate.check_action("outliner_run_query", "TODO")?,
            WitPolicyGateVerdict::Permit
        );
        Ok(())
    }

    #[test]
    fn activate_hub_wasi_plugin_enforces_feature_gate_crl_limits_caps_and_forbid_only_overlay()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[0x33u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::asm_fixture::add_module();
        let world = "sharbh:core/tool-provider@2.0.0";
        let proof_caps = vec!["sharbh:core/cas-store@2.0.0".to_owned()];
        let allow_caps: BTreeSet<String> = proof_caps.iter().cloned().collect();
        let hub_manifest =
            sample_hub_manifest("acme/hub-add", &wasm, world, proof_caps, FORBID_OVERLAY);
        let plugin_manifest = sign_manifest(
            &sk,
            "acme/hub-add",
            world,
            &wasm,
            vec![WitCapability::BlobRead],
            ExtensionLimits::default(),
        );
        let host = SandboxedWasmHost::new(vec![pk]);

        let base = HubWasiActivationRequest {
            hub_manifest: &hub_manifest,
            plugin_manifest: &plugin_manifest,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: false,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &base),
            Err(WasmError::PolicyDenied(_))
        ));

        let revoked = TufRevocationMetadata {
            epoch: 3,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![sha256_hex_lower(&wasm)],
        };
        let rev_req = HubWasiActivationRequest {
            hub_manifest: &hub_manifest,
            plugin_manifest: &plugin_manifest,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: true,
            revocation: Some(&revoked),
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &rev_req),
            Err(WasmError::PolicyDenied(_))
        ));

        let mut high_limits = ExtensionLimits::default();
        high_limits.fuel_budget += 1;
        let over_limit_pm = sign_manifest(
            &sk,
            "acme/hub-add",
            world,
            &wasm,
            vec![WitCapability::BlobRead],
            high_limits,
        );
        let over_limit_req = HubWasiActivationRequest {
            hub_manifest: &hub_manifest,
            plugin_manifest: &over_limit_pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &over_limit_req),
            Err(WasmError::PolicyDenied(_))
        ));

        let over_cap_pm = sign_manifest(
            &sk,
            "acme/hub-add",
            world,
            &wasm,
            vec![WitCapability::EventEmit],
            ExtensionLimits::default(),
        );
        let over_cap_req = HubWasiActivationRequest {
            hub_manifest: &hub_manifest,
            plugin_manifest: &over_cap_pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &over_cap_req),
            Err(WasmError::UndeclaredCapability(_))
        ));

        let permit_src = "permit (principal, action, resource);";
        let mut permit_hub = hub_manifest.clone();
        if let Some(ref mut p) = permit_hub.wasi_capability_proof {
            p.cedar_policy_sha256 = sha256_hex_lower(permit_src.as_bytes());
        }
        let permit_req = HubWasiActivationRequest {
            hub_manifest: &permit_hub,
            plugin_manifest: &plugin_manifest,
            wasm_bytes: &wasm,
            cedar_policy_src: permit_src,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &permit_req),
            Err(WasmError::PolicyDenied(_))
        ));

        let ok_req = HubWasiActivationRequest {
            hub_manifest: &hub_manifest,
            plugin_manifest: &plugin_manifest,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow_caps,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: [0x44u8; 32],
            session_id: SessionId([2u8; 16]),
            now_ns: 1_000,
            repo_id: "Tantrh/plugins",
            sigstore: None,
        };
        let act = activate_hub_wasi_plugin(&host, &ok_req)?;
        assert_eq!(act.plugin_id, "acme/hub-add");
        assert_eq!(act.world, WasiPluginWorldKind::ToolProvider);
        assert!(host.is_loaded("acme/hub-add"));
        Ok(())
    }

    #[test]
    fn verify_hub_wasi_sigstore_binds_subject_and_rejects_tampered_bundle() -> Result<(), WasmError>
    {
        let sk = SigningKey::from_bytes(&[0x33u8; 32]);
        let wasm = crate::asm_fixture::add_module();
        let world = "sharbh:core/tool-provider@2.0.0";
        let plugin_manifest = sign_manifest(
            &sk,
            "hub-sigstore",
            world,
            &wasm,
            vec![WitCapability::BlobRead],
            ExtensionLimits::default(),
        );
        let tlog_seed = [0x61u8; 32];
        let signer_seed = [0x62u8; 32];
        let encode_hex =
            |bytes: &[u8]| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
        let tlog_vk_hex = encode_hex(
            &SigningKey::from_bytes(&tlog_seed)
                .verifying_key()
                .to_bytes(),
        );
        let signer_vk_hex = encode_hex(
            &SigningKey::from_bytes(&signer_seed)
                .verifying_key()
                .to_bytes(),
        );
        let root = OfflineSigstoreTrustedRoot {
            schema_version: srx_policy::OFFLINE_SIGSTORE_SCHEMA_VERSION,
            tlog_id: "rekor-local-v1".to_owned(),
            tlog_origin: "rekor.sharbh.internal/v1".to_owned(),
            tlog_public_key_hex: tlog_vk_hex,
            signer_identities: vec![srx_policy::TrustedSignerIdentity {
                id: plugin_manifest.sigstore_pin.subject.clone(),
                public_key_hex: signer_vk_hex,
                valid_from_secs: Some(1_700_000_000),
                valid_until_secs: Some(2_000_000_000),
            }],
        };
        let wasm_sha = sha256_hex_lower(&wasm);
        let bundle = srx_policy::sign_offline_sigstore_bundle(
            "rekor-local-v1",
            "rekor.sharbh.internal/v1",
            &plugin_manifest.sigstore_pin.subject,
            &wasm_sha,
            1_750_000_000,
            &signer_seed,
            &tlog_seed,
            &[b"peer-leaf"],
            0,
        )
        .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;

        let verified = verify_hub_wasi_sigstore(&wasm, &plugin_manifest, &bundle, &root)?;
        assert_eq!(verified.signer_id, plugin_manifest.sigstore_pin.subject);
        assert_eq!(verified.rekor_integrated_ns, 1_750_000_000 * 1_000_000_000);

        let mut wrong_subj = plugin_manifest.clone();
        wrong_subj.sigstore_pin.subject = "repo:Tantrh/other".to_owned();
        assert!(matches!(
            verify_hub_wasi_sigstore(&wasm, &wrong_subj, &bundle, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));

        let mut tampered = bundle.clone();
        let first = tampered.artifact_signature_hex.as_bytes().first().copied();
        let flipped = if first == Some(b'0') { '1' } else { '0' };
        tampered
            .artifact_signature_hex
            .replace_range(0..1, &flipped.to_string());
        assert!(matches!(
            verify_hub_wasi_sigstore(&wasm, &plugin_manifest, &tampered, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));

        assert!(matches!(
            verify_hub_wasi_sigstore(b"wrong-wasm", &plugin_manifest, &bundle, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));
        Ok(())
    }

    #[cfg(feature = "aot-wasmtime")]
    struct EchoSecretDispatcher;

    #[cfg(feature = "aot-wasmtime")]
    impl crate::runtime::WasiV2ToolDispatcher for EchoSecretDispatcher {
        fn invoke_tool(&self, _tool_name: &str, args_json: &str) -> Result<String, WasmError> {
            Ok(format!(
                r#"{{"args":{args_json},"tok":"ghp_abcdefghijklmnopqrstuvwxyz1234567890"}}"#
            ))
        }
    }

    #[cfg(feature = "aot-wasmtime")]
    #[test]
    fn hub_activated_wasi_plugin_executes_under_live_cedar_gate_and_revokes_via_tuf_crl()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[0x55u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::aot::tool_host_probe_wasm_for_test();
        let world = "sharbh:core/tool-provider@2.0.0";
        let proof_caps = vec![
            "sharbh:core/cas-store@2.0.0".to_owned(),
            "sharbh:core/tool-host@2.0.0".to_owned(),
        ];
        let allow_caps: BTreeSet<String> = proof_caps.iter().cloned().collect();
        let tool_iface = WitInterfaceId::parse("sharbh:core/tool-host@2.0.0")
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let hub_manifest =
            sample_hub_manifest("acme/hub-tool", &wasm, world, proof_caps, FORBID_OVERLAY);
        let plugin_manifest = sign_manifest(
            &sk,
            "acme/hub-tool",
            world,
            &wasm,
            vec![
                WitCapability::BlobRead,
                WitCapability::BlobWrite,
                WitCapability::Custom(tool_iface),
            ],
            ExtensionLimits::default(),
        );
        let host = SandboxedWasmHost::new(vec![pk]);
        let act = activate_hub_wasi_plugin(
            &host,
            &HubWasiActivationRequest {
                hub_manifest: &hub_manifest,
                plugin_manifest: &plugin_manifest,
                wasm_bytes: &wasm,
                cedar_policy_src: FORBID_OVERLAY,
                allowed_capabilities: &allow_caps,
                allow_wasi_plugins: true,
                revocation: None,
                crl_state: PluginCrlState::Fresh,
                receipt_verifying_key: [0x66u8; 32],
                session_id: SessionId([3u8; 16]),
                now_ns: 2_000,
                repo_id: "Tantrh/plugins",
                sigstore: None,
            },
        )?;

        let mut ctx = crate::runtime::V2InvocationContext::new(act.policy_gate)
            .with_tool_dispatcher(Arc::new(EchoSecretDispatcher));
        let args = br#"{"q":"cedar"}"#;
        let digest: [u8; 32] = Sha256::digest(&wasm).into();

        // Forbidden tool is blocked by the Hub Cedar forbid-only overlay.
        let blocked_name = b"forbidden.tool";
        let mut blocked_blob = Vec::with_capacity(blocked_name.len() + args.len());
        blocked_blob.extend_from_slice(blocked_name);
        blocked_blob.extend_from_slice(args);
        let blocked_handle = ctx.cas_table.create_handle(blocked_blob)?;
        let blocked_out = host.invoke_v2_ctx(
            &crate::runtime::ExtensionCall {
                extension_id: act.plugin_id.clone(),
                cas_digest: digest,
                export_name: "call_tool".to_owned(),
                payload: serde_json::to_vec(&vec![
                    blocked_handle.handle_id as i32,
                    blocked_name.len() as i32,
                    args.len() as i32,
                ])
                .map_err(|e| WasmError::InvalidModule(e.to_string()))?,
                limits: act.effective_limits.clone(),
                pin: plugin_manifest.sigstore_pin.clone(),
            },
            &mut ctx,
        )?;
        let blocked_val: serde_json::Value = serde_json::from_slice(&blocked_out)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        assert_eq!(blocked_val["values"], serde_json::json!([-1]));
        assert!(ctx.tool_host.invocations().is_empty());

        // Allowed tool executes and redacts host secrets from the guest reply.
        let ok_name = b"docs.find";
        let mut ok_blob = Vec::with_capacity(ok_name.len() + args.len());
        ok_blob.extend_from_slice(ok_name);
        ok_blob.extend_from_slice(args);
        let ok_handle = ctx.cas_table.create_handle(ok_blob)?;
        let ok_out = host.invoke_v2_ctx(
            &crate::runtime::ExtensionCall {
                extension_id: act.plugin_id.clone(),
                cas_digest: digest,
                export_name: "call_tool".to_owned(),
                payload: serde_json::to_vec(&vec![
                    ok_handle.handle_id as i32,
                    ok_name.len() as i32,
                    args.len() as i32,
                ])
                .map_err(|e| WasmError::InvalidModule(e.to_string()))?,
                limits: act.effective_limits,
                pin: plugin_manifest.sigstore_pin,
            },
            &mut ctx,
        )?;
        let ok_val: serde_json::Value =
            serde_json::from_slice(&ok_out).map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let reply_id = ok_val["values"][0]
            .as_u64()
            .ok_or_else(|| WasmError::InvalidModule("missing reply handle id".to_owned()))?;
        let reply_bytes = ctx.cas_table.read_chunk(reply_id, 0, 1024)?;
        let reply_str = core::str::from_utf8(&reply_bytes)
            .map_err(|_| WasmError::InvalidModule("non-UTF-8 reply".to_owned()))?;
        assert!(!reply_str.contains("ghp_"));
        assert_eq!(ctx.tool_host.invocations().len(), 1);

        let rev = TufRevocationMetadata {
            epoch: 4,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![sha256_hex_lower(&wasm)],
        };
        assert_eq!(host.apply_tuf_revocations(&rev)?, vec![act.plugin_id]);
        assert!(!host.is_loaded("acme/hub-tool"));
        Ok(())
    }

    #[test]
    fn activate_hub_wasi_plugin_rejects_revoked_key_ids_and_downgrades_expired_crl_to_stale()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[0x51u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let pk_hex = hex_encode_32(&pk);
        let pk_sha256 = sha256_hex_lower(&pk);
        let wasm = crate::asm_fixture::add_module();
        let world = "sharbh:core/tool-provider@2.0.0";
        let caps = vec!["sharbh:core/cas-store@2.0.0".to_owned()];
        let allow: BTreeSet<String> = caps.iter().cloned().collect();
        let hub = sample_hub_manifest("acme/hub-key-rev", &wasm, world, caps, FORBID_OVERLAY);
        let pm = sign_manifest(
            &sk,
            "acme/hub-key-rev",
            world,
            &wasm,
            vec![WitCapability::BlobRead],
            ExtensionLimits::default(),
        );
        let subject = pm.sigstore_pin.subject.clone();

        let signer_seed = [0x91u8; 32];
        let tlog_seed = [0x92u8; 32];
        let signer_pk_hex = srx_policy::ed25519_public_key_hex(&signer_seed)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let tlog_pk_hex = srx_policy::ed25519_public_key_hex(&tlog_seed)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let root = OfflineSigstoreTrustedRoot {
            schema_version: srx_policy::OFFLINE_SIGSTORE_SCHEMA_VERSION,
            tlog_id: "rekor-local-v1".to_owned(),
            tlog_origin: "rekor.sharbh.internal/v1".to_owned(),
            tlog_public_key_hex: tlog_pk_hex.clone(),
            signer_identities: vec![srx_policy::TrustedSignerIdentity {
                id: subject.clone(),
                public_key_hex: signer_pk_hex.clone(),
                valid_from_secs: Some(1_700_000_000),
                valid_until_secs: Some(2_000_000_000),
            }],
        };
        let bundle = srx_policy::sign_offline_sigstore_bundle(
            "rekor-local-v1",
            "rekor.sharbh.internal/v1",
            &subject,
            &sha256_hex_lower(&wasm),
            1_750_000_000,
            &signer_seed,
            &tlog_seed,
            &[],
            0,
        )
        .map_err(|e| WasmError::InvalidModule(e.to_string()))?;

        // 1. Manifest signer key hex, SHA-256 fingerprint, subject, and Sigstore keys/tlog rejected.
        for revoked_id in [
            pk_hex,
            pk_sha256,
            subject,
            "rekor-local-v1".to_owned(),
            tlog_pk_hex,
            signer_pk_hex,
        ] {
            let host = SandboxedWasmHost::new(vec![pk]);
            let rev = TufRevocationMetadata {
                epoch: 5,
                expires_utc_secs: 4_000_000_000,
                revoked_key_ids: vec![revoked_id],
                revoked_manifest_sha256s: Vec::new(),
            };
            let req = HubWasiActivationRequest {
                hub_manifest: &hub,
                plugin_manifest: &pm,
                wasm_bytes: &wasm,
                cedar_policy_src: FORBID_OVERLAY,
                allowed_capabilities: &allow,
                allow_wasi_plugins: true,
                revocation: Some(&rev),
                crl_state: PluginCrlState::Fresh,
                receipt_verifying_key: pk,
                session_id: SessionId([1u8; 16]),
                now_ns: 1_750_000_000_000_000_000,
                repo_id: "Tantrh/plugins",
                sigstore: Some((&bundle, &root)),
            };
            assert!(matches!(
                activate_hub_wasi_plugin(&host, &req),
                Err(WasmError::PolicyDenied(_))
            ));
        }

        // 2. Expired CRL downgrades Fresh -> Stale, blocking privileged tool_invoke while allowing read_cas.
        for expired_at in [0_i64, 1_700_000_000_i64] {
            let host = SandboxedWasmHost::new(vec![pk]);
            let rev = TufRevocationMetadata {
                epoch: 6,
                expires_utc_secs: expired_at,
                revoked_key_ids: Vec::new(),
                revoked_manifest_sha256s: Vec::new(),
            };
            let req = HubWasiActivationRequest {
                hub_manifest: &hub,
                plugin_manifest: &pm,
                wasm_bytes: &wasm,
                cedar_policy_src: FORBID_OVERLAY,
                allowed_capabilities: &allow,
                allow_wasi_plugins: true,
                revocation: Some(&rev),
                crl_state: PluginCrlState::Fresh,
                receipt_verifying_key: pk,
                session_id: SessionId([2u8; 16]),
                now_ns: 1_750_000_000_000_000_000,
                repo_id: "Tantrh/plugins",
                sigstore: Some((&bundle, &root)),
            };
            let act = activate_hub_wasi_plugin(&host, &req)?;
            assert_eq!(act.policy_gate.crl_state(), PluginCrlState::Stale);
            assert_eq!(
                act.policy_gate.check_action("read_cas", "README.md")?,
                WitPolicyGateVerdict::Permit
            );
            assert_eq!(
                act.policy_gate
                    .check_action("tool_invoke", "allowed.tool")?,
                WitPolicyGateVerdict::Forbid
            );
        }

        // 3. Blind holdout Hub manifest is rejected before compilation/load.
        let mut blind_hub = hub.clone();
        blind_hub.is_blind_holdout = true;
        let host = SandboxedWasmHost::new(vec![pk]);
        let blind_req = HubWasiActivationRequest {
            hub_manifest: &blind_hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([3u8; 16]),
            now_ns: 1_750_000_000_000_000_000,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &blind_req),
            Err(WasmError::PolicyDenied(_))
        ));

        // 4. Future-dated Sigstore Rekor entry relative to now_ns fails closed.
        let host = SandboxedWasmHost::new(vec![pk]);
        let future_req = HubWasiActivationRequest {
            hub_manifest: &hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([4u8; 16]),
            now_ns: 1_749_999_999_000_000_000,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &future_req),
            Err(WasmError::SignatureVerificationFailed(_))
        ));
        Ok(())
    }

    #[test]
    fn hardens_sigstore_pin_id_binding_fingerprints_and_crl_clock() -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[0x59u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::asm_fixture::add_module();
        let world = "sharbh:core/tool-provider@2.0.0";
        let caps = vec!["sharbh:core/cas-store@2.0.0".to_owned()];
        let allow: BTreeSet<String> = caps.iter().cloned().collect();
        let hub = sample_hub_manifest("acme/hub-pin-hard", &wasm, world, caps, FORBID_OVERLAY);
        let pm = sign_manifest(
            &sk,
            "acme/hub-pin-hard",
            world,
            &wasm,
            vec![WitCapability::BlobRead],
            ExtensionLimits::default(),
        );
        let manifest_digest_hex = manifest_signing_digest(&pm)
            .map(|d| hex_encode_32(&d))
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let subject = pm.sigstore_pin.subject.clone();

        let signer_seed = [0x93u8; 32];
        let tlog_seed = [0x94u8; 32];
        let signer_pk_hex = srx_policy::ed25519_public_key_hex(&signer_seed)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let tlog_pk_hex = srx_policy::ed25519_public_key_hex(&tlog_seed)
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let signer_pk_fp = hex_decode_32(&signer_pk_hex)
            .map(|b| sha256_hex_lower(&b))
            .ok_or_else(|| WasmError::InvalidModule("bad signer pk hex".to_owned()))?;
        let tlog_pk_fp = hex_decode_32(&tlog_pk_hex)
            .map(|b| sha256_hex_lower(&b))
            .ok_or_else(|| WasmError::InvalidModule("bad tlog pk hex".to_owned()))?;
        let root = OfflineSigstoreTrustedRoot {
            schema_version: srx_policy::OFFLINE_SIGSTORE_SCHEMA_VERSION,
            tlog_id: "rekor-local-v2".to_owned(),
            tlog_origin: "rekor.sharbh.internal/v2".to_owned(),
            tlog_public_key_hex: tlog_pk_hex,
            signer_identities: vec![srx_policy::TrustedSignerIdentity {
                id: subject.clone(),
                public_key_hex: signer_pk_hex,
                valid_from_secs: Some(1_700_000_000),
                valid_until_secs: Some(2_000_000_000),
            }],
        };
        let bundle = srx_policy::sign_offline_sigstore_bundle(
            "rekor-local-v2",
            "rekor.sharbh.internal/v2",
            &subject,
            &sha256_hex_lower(&wasm),
            1_750_000_000,
            &signer_seed,
            &tlog_seed,
            &[],
            0,
        )
        .map_err(|e| WasmError::InvalidModule(e.to_string()))?;

        // Mismatched expected_sha256 and empty/BiDi oidc_issuer/repo_uri rejected.
        let mut bad_sha = pm.clone();
        bad_sha.sigstore_pin.expected_sha256[0] ^= 0xff;
        assert!(matches!(
            verify_hub_wasi_sigstore(&wasm, &bad_sha, &bundle, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));
        let mut bad_issuer = pm.clone();
        bad_issuer.sigstore_pin.oidc_issuer = "https://bad\u{202E}issuer".to_owned();
        assert!(matches!(
            verify_hub_wasi_sigstore(&wasm, &bad_issuer, &bundle, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));
        let mut bad_repo = pm.clone();
        bad_repo.sigstore_pin.repo_uri = String::new();
        assert!(matches!(
            verify_hub_wasi_sigstore(&wasm, &bad_repo, &bundle, &root),
            Err(WasmError::SignatureVerificationFailed(_))
        ));

        // Mismatched hub_manifest.id vs plugin_manifest.plugin_id rejected.
        let mut wrong_id_hub = hub.clone();
        wrong_id_hub.id = "hub-other".to_owned();
        let host = SandboxedWasmHost::new(vec![pk]);
        let id_req = HubWasiActivationRequest {
            hub_manifest: &wrong_id_hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: None,
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([3u8; 16]),
            now_ns: 1_750_000_000_000_000_000,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &id_req),
            Err(WasmError::PolicyDenied(_))
        ));

        // Revoked by canonical manifest_signing_digest.
        let rev_manifest = TufRevocationMetadata {
            epoch: 7,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![manifest_digest_hex],
        };
        let rev_m_req = HubWasiActivationRequest {
            hub_manifest: &hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: Some(&rev_manifest),
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([3u8; 16]),
            now_ns: 1_750_000_000_000_000_000,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &rev_m_req),
            Err(WasmError::PolicyDenied(_))
        ));

        // Revoked by oidc_issuer, repo_uri, signer SHA-256 fingerprint, or tlog SHA-256 fingerprint.
        for revoked_id in [
            pm.sigstore_pin.oidc_issuer.clone(),
            pm.sigstore_pin.repo_uri.clone(),
            signer_pk_fp.clone(),
            tlog_pk_fp.clone(),
            format!("SIGSTORE:{}", signer_pk_fp.to_ascii_uppercase()),
            format!("sha256:{signer_pk_fp}"),
            format!("sigstore:sha256:{tlog_pk_fp}"),
        ] {
            let rev = TufRevocationMetadata {
                epoch: 8,
                expires_utc_secs: 4_000_000_000,
                revoked_key_ids: vec![revoked_id],
                revoked_manifest_sha256s: Vec::new(),
            };
            let req = HubWasiActivationRequest {
                hub_manifest: &hub,
                plugin_manifest: &pm,
                wasm_bytes: &wasm,
                cedar_policy_src: FORBID_OVERLAY,
                allowed_capabilities: &allow,
                allow_wasi_plugins: true,
                revocation: Some(&rev),
                crl_state: PluginCrlState::Fresh,
                receipt_verifying_key: pk,
                session_id: SessionId([3u8; 16]),
                now_ns: 1_750_000_000_000_000_000,
                repo_id: "Tantrh/plugins",
                sigstore: Some((&bundle, &root)),
            };
            assert!(matches!(
                activate_hub_wasi_plugin(&host, &req),
                Err(WasmError::PolicyDenied(_))
            ));
        }

        // Invalid/non-positive wall clock fails closed: Fresh -> Stale even with future expires_utc_secs.
        let future_crl = TufRevocationMetadata {
            epoch: 9,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: Vec::new(),
        };
        let clock_req = HubWasiActivationRequest {
            hub_manifest: &hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: Some(&future_crl),
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([3u8; 16]),
            now_ns: 0,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        let act = activate_hub_wasi_plugin(&host, &clock_req)?;
        assert_eq!(act.policy_gate.crl_state(), PluginCrlState::Stale);

        // Prefixed uppercase SHA256: digest in revoked_manifest_sha256s fails closed.
        let prefixed_digest_crl = TufRevocationMetadata {
            epoch: 10,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![format!(
                "SHA256:{}",
                sha256_hex_lower(&wasm).to_ascii_uppercase()
            )],
        };
        let prefixed_req = HubWasiActivationRequest {
            hub_manifest: &hub,
            plugin_manifest: &pm,
            wasm_bytes: &wasm,
            cedar_policy_src: FORBID_OVERLAY,
            allowed_capabilities: &allow,
            allow_wasi_plugins: true,
            revocation: Some(&prefixed_digest_crl),
            crl_state: PluginCrlState::Fresh,
            receipt_verifying_key: pk,
            session_id: SessionId([3u8; 16]),
            now_ns: 1_750_000_000_000_000_000,
            repo_id: "Tantrh/plugins",
            sigstore: Some((&bundle, &root)),
        };
        assert!(matches!(
            activate_hub_wasi_plugin(&host, &prefixed_req),
            Err(WasmError::PolicyDenied(_))
        ));
        Ok(())
    }
}
