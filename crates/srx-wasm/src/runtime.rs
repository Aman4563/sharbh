//! `ExtensionRuntime` host enforcing manifest signatures, immutable CAS FD loads,
//! capability imports, and fuel/memory limits (`specs/sandbox.md` §2.5, `FF-116`).

use crate::error::WasmError;
use crate::module::{NullHostDispatcher, ParsedWasmModule, WasmHostDispatcher};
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
/// Maximum JSON nesting depth accepted in one `event-stream` payload.
pub const MAX_EVENT_JSON_DEPTH: usize = 32;
/// Maximum accepted outliner patch proposals per plugin invocation (`FF-236`).
pub const MAX_OUTLINER_PROPOSALS: usize = 16;
/// Maximum byte length of one outliner patch target path (`FF-236`).
pub const MAX_OUTLINER_PATH_BYTES: usize = 256;
/// Maximum cached pages registered for `outliner-host::get-page` / `run-query`.
pub const MAX_OUTLINER_PAGES: usize = 64;
/// Maximum byte length of one registered outliner page (`256 KiB`).
pub const MAX_OUTLINER_PAGE_BYTES: usize = 256 * 1024;
/// Maximum byte length of one `outliner-host::run-query` expression (`4 KiB`).
pub const MAX_OUTLINER_QUERY_EXPR_BYTES: usize = 4_096;
/// Maximum byte length of one `outliner-host::run-query` JSON reply (`64 KiB`).
pub const MAX_OUTLINER_QUERY_REPLY_BYTES: usize = 64 * 1024;
/// Maximum UI slot patches accepted per plugin invocation (`sharbh:core/ui-slot-host@2.0.0`).
pub const MAX_UI_SLOT_PATCHES: usize = 32;
/// Maximum byte length of one UI slot identifier.
pub const MAX_UI_SLOT_ID_BYTES: usize = 128;
/// Maximum byte length of one UI slot JSON tree (`64 KiB`).
pub const MAX_UI_SLOT_TREE_JSON_BYTES: usize = 64 * 1024;
/// Maximum nesting depth permitted in a UI slot JSON tree.
pub const MAX_UI_SLOT_JSON_DEPTH: usize = 16;
/// Maximum host tool calls accepted per plugin invocation (`sharbh:core/tool-host@2.0.0`).
pub const MAX_TOOL_INVOCATIONS: usize = 32;
/// Maximum byte length of one tool name (`sharbh:core/tool-host@2.0.0`).
pub const MAX_TOOL_NAME_BYTES: usize = 64;
/// Maximum byte length of tool call JSON arguments (`64 KiB`).
pub const MAX_TOOL_ARGS_JSON_BYTES: usize = 64 * 1024;
/// Maximum byte length of tool call JSON reply (`64 KiB`).
pub const MAX_TOOL_REPLY_JSON_BYTES: usize = 64 * 1024;

/// One validated UI slot patch emitted by `sharbh:core/ui-slot-host@2.0.0::patch-slot`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSlotPatch {
    pub slot_id: String,
    pub tree_json: String,
}

fn validate_slot_id(slot_id: &str) -> Result<(), WasmError> {
    let first = slot_id.as_bytes().first().copied();
    let last = slot_id.as_bytes().last().copied();
    if slot_id.is_empty()
        || slot_id.len() > MAX_UI_SLOT_ID_BYTES
        || slot_id.trim() != slot_id
        || slot_id.contains("..")
        || !first.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !last.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !slot_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
    {
        return Err(WasmError::InvalidModule(format!(
            "invalid ui-slot id '{slot_id}'"
        )));
    }
    Ok(())
}

fn decode_numeric_html_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(idx) = rest.find("&#") {
        out.push_str(&rest[..idx]);
        let after = &rest[idx + 2..];
        let (is_hex, digits_src) =
            if let Some(h) = after.strip_prefix('x').or_else(|| after.strip_prefix('X')) {
                (true, h)
            } else {
                (false, after)
            };
        let radix = if is_hex { 16 } else { 10 };
        let digit_len = digits_src
            .bytes()
            .take(8)
            .take_while(|b| {
                if is_hex {
                    b.is_ascii_hexdigit()
                } else {
                    b.is_ascii_digit()
                }
            })
            .count();
        if digit_len > 0
            && let Ok(code) = u32::from_str_radix(&digits_src[..digit_len], radix)
        {
            let consumed = if digits_src.as_bytes().get(digit_len) == Some(&b';') {
                digit_len + 1
            } else {
                digit_len
            };
            if code != 0
                && let Some(ch) = char::from_u32(code)
            {
                out.push(ch);
            }
            rest = &digits_src[consumed..];
            continue;
        }
        out.push_str("&#");
        rest = after;
    }
    out.push_str(rest);
    out
}

fn has_inline_event_handler(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
        if prev_ok && bytes[i] == b'o' && bytes[i + 1] == b'n' {
            let mut j = i + 2;
            while j < bytes.len() && j - (i + 2) < 32 && bytes[j].is_ascii_lowercase() {
                j += 1;
            }
            if j > i + 2 {
                let mut k = j;
                while k < bytes.len() && bytes[k].is_ascii_whitespace() {
                    k += 1;
                }
                if k < bytes.len() && bytes[k] == b'=' {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

fn contains_active_script_markup(text: &str) -> bool {
    let decoded_lower = decode_numeric_html_entities(text).to_ascii_lowercase();
    let compact: String = decoded_lower
        .chars()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    const FORBIDDEN: &[&str] = &[
        "<script",
        "</script",
        "<iframe",
        "<object",
        "<embed",
        "<applet",
        "<foreignobject",
        "<feimage",
        "<meta",
        "<base",
        "javascript:",
        "vbscript:",
        "data:text/html",
        "data:image/svg",
        "srcdoc=",
    ];
    FORBIDDEN
        .iter()
        .any(|pat| decoded_lower.contains(pat) || compact.contains(pat))
        || has_inline_event_handler(&decoded_lower)
}

fn validate_ui_slot_json_value(value: &serde_json::Value, depth: usize) -> Result<(), WasmError> {
    if depth > MAX_UI_SLOT_JSON_DEPTH {
        return Err(WasmError::InvalidModule(format!(
            "ui-slot JSON nesting depth exceeded {MAX_UI_SLOT_JSON_DEPTH}"
        )));
    }
    match value {
        serde_json::Value::String(s) => {
            if contains_active_script_markup(s) {
                return Err(WasmError::PolicyDenied(
                    "ui-slot JSON contains forbidden active script string".to_owned(),
                ));
            }
            Ok(())
        }
        serde_json::Value::Array(items) => {
            for item in items {
                validate_ui_slot_json_value(item, depth + 1)?;
            }
            Ok(())
        }
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                if contains_active_script_markup(k) {
                    return Err(WasmError::PolicyDenied(
                        "ui-slot JSON key contains forbidden active script string".to_owned(),
                    ));
                }
                validate_ui_slot_json_value(v, depth + 1)?;
            }
            Ok(())
        }
        serde_json::Value::Null | serde_json::Value::Bool(_) | serde_json::Value::Number(_) => {
            Ok(())
        }
    }
}

/// Bounded, policy- and safety-mediated UI slot patch host scoped to one `sharbh:core@2.0.0`
/// invocation (`sharbh:core/ui-slot-host@2.0.0::patch-slot`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvocationUiSlotHost {
    patches: Vec<UiSlotPatch>,
}

impl InvocationUiSlotHost {
    /// Creates an empty invocation-scoped UI slot host.
    #[must_use]
    pub fn new() -> Self {
        Self {
            patches: Vec::new(),
        }
    }

    /// Returns the number of accepted UI slot patches.
    #[must_use]
    pub fn len(&self) -> usize {
        self.patches.len()
    }

    /// Returns `true` when no UI slot patches have been accepted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.patches.is_empty()
    }

    /// Returns all accepted UI slot patches recorded during this invocation.
    #[must_use]
    pub fn patches(&self) -> &[UiSlotPatch] {
        &self.patches
    }

    /// Validates a plugin UI slot patch against bounds, policy, JSON depth, active-script
    /// strings, and secret patterns before recording it.
    pub fn patch_slot(
        &mut self,
        slot_id: &str,
        tree_json: &str,
        gate: &dyn WasiV2PolicyGate,
    ) -> Result<(), WasmError> {
        if self.patches.len() >= MAX_UI_SLOT_PATCHES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        validate_slot_id(slot_id)?;
        if tree_json.is_empty() || tree_json.len() > MAX_UI_SLOT_TREE_JSON_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if tree_json.chars().any(|c| {
            crate::is_invisible_format(c) || (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
        }) {
            return Err(WasmError::InvalidModule(
                "ui-slot JSON contains forbidden control or invisible chars".to_owned(),
            ));
        }
        let verdict = gate.check_action("ui_slot_patch", slot_id)?;
        if !verdict.is_permitted() {
            return Err(WasmError::PolicyDenied(format!(
                "ui-slot patch denied by policy-gate: {verdict:?}"
            )));
        }
        let parsed: serde_json::Value = serde_json::from_str(tree_json)
            .map_err(|e| WasmError::InvalidModule(format!("invalid ui-slot JSON: {e}")))?;
        validate_ui_slot_json_value(&parsed, 0)?;
        let matcher = srx_policy::LinearSecretMatcher::new();
        if matches!(
            srx_policy::SecretMatcher::scan(&matcher, tree_json.as_bytes()),
            srx_policy::ScrubStatus::SecretFound { .. }
        ) {
            return Err(WasmError::PolicyDenied(
                "ui-slot JSON blocked: secret detected".to_owned(),
            ));
        }
        let stripped = sanitize_event_text(tree_json);
        if matches!(
            srx_policy::SecretMatcher::scan(&matcher, stripped.as_bytes()),
            srx_policy::ScrubStatus::SecretFound { .. }
        ) {
            return Err(WasmError::PolicyDenied(
                "ui-slot JSON blocked: obfuscated secret detected".to_owned(),
            ));
        }
        self.patches.push(UiSlotPatch {
            slot_id: slot_id.to_owned(),
            tree_json: tree_json.to_owned(),
        });
        Ok(())
    }
}

/// Host tool dispatcher bound into `sharbh:core/tool-host@2.0.0::invoke-tool`.
pub trait WasiV2ToolDispatcher: Send + Sync {
    fn invoke_tool(&self, tool_name: &str, args_json: &str) -> Result<String, WasmError>;
}

/// Default fail-closed `tool-host` dispatcher that rejects every tool call.
#[derive(Clone, Copy, Debug, Default)]
pub struct FailClosedToolDispatcher;

impl WasiV2ToolDispatcher for FailClosedToolDispatcher {
    fn invoke_tool(&self, _tool_name: &str, _args_json: &str) -> Result<String, WasmError> {
        Err(WasmError::PolicyDenied(
            "tool-host dispatcher is fail-closed".to_owned(),
        ))
    }
}

/// Audit record for one mediated `sharbh:core/tool-host@2.0.0::invoke-tool` call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToolHostCallRecord {
    pub tool_name: String,
    pub args_bytes: usize,
    pub reply_bytes: usize,
    pub redacted_hits: u32,
}

fn validate_tool_name(tool_name: &str) -> Result<(), WasmError> {
    let first = tool_name.as_bytes().first().copied();
    let last = tool_name.as_bytes().last().copied();
    if tool_name.is_empty()
        || tool_name.len() > MAX_TOOL_NAME_BYTES
        || tool_name.contains("..")
        || tool_name.contains("::")
        || !first.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        || matches!(last, Some(b'.' | b'-' | b':'))
        || !tool_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b':'))
    {
        return Err(WasmError::InvalidModule(format!(
            "invalid tool-host tool_name '{tool_name}'"
        )));
    }
    Ok(())
}

fn has_tool_invoke_grant(caps: &WitCapabilitySet, tool_name: &str) -> bool {
    let iface_ok = WitInterfaceId::parse("sharbh:core/tool-host@2.0.0")
        .map(|id| caps.contains(&srx_wit::WitCapability::Custom(id)))
        .unwrap_or(false);
    iface_ok
        || caps.contains(&srx_wit::WitCapability::ToolInvoke {
            tool_name: tool_name.to_owned(),
        })
}

/// Bounded, capability- and policy-mediated tool host scoped to one `sharbh:core@2.0.0`
/// invocation (`sharbh:core/tool-host@2.0.0::invoke-tool`).
pub struct InvocationToolHost {
    dispatcher: Arc<dyn WasiV2ToolDispatcher>,
    invocations: Vec<ToolHostCallRecord>,
}

impl core::fmt::Debug for InvocationToolHost {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("InvocationToolHost")
            .field("invocations", &self.invocations)
            .finish_non_exhaustive()
    }
}

impl Default for InvocationToolHost {
    fn default() -> Self {
        Self::new(Arc::new(FailClosedToolDispatcher))
    }
}

impl InvocationToolHost {
    /// Creates an invocation-scoped tool host backed by `dispatcher`.
    #[must_use]
    pub fn new(dispatcher: Arc<dyn WasiV2ToolDispatcher>) -> Self {
        Self {
            dispatcher,
            invocations: Vec::new(),
        }
    }

    /// Returns audit records for all tool calls dispatched during this invocation.
    #[must_use]
    pub fn invocations(&self) -> &[ToolHostCallRecord] {
        &self.invocations
    }

    /// Validates capability grant, JSON arguments, and policy verdict before dispatching,
    /// then sanitizes and redacts secrets from the host reply before returning it to the guest.
    pub fn invoke_tool(
        &mut self,
        tool_name: &str,
        args_json: &str,
        caps: &WitCapabilitySet,
        gate: &dyn WasiV2PolicyGate,
    ) -> Result<String, WasmError> {
        if self.invocations.len() >= MAX_TOOL_INVOCATIONS {
            return Err(WasmError::MemoryLimitExceeded);
        }
        validate_tool_name(tool_name)?;
        if !has_tool_invoke_grant(caps, tool_name) {
            return Err(WasmError::UndeclaredCapability(format!(
                "missing tool-host capability for '{tool_name}'"
            )));
        }
        if args_json.len() > MAX_TOOL_ARGS_JSON_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if args_json.chars().any(|c| {
            crate::is_invisible_format(c) || (c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
        }) {
            return Err(WasmError::InvalidModule(
                "tool-host args JSON contains forbidden control or invisible chars".to_owned(),
            ));
        }
        let parsed_args: serde_json::Value = serde_json::from_str(args_json)
            .map_err(|e| WasmError::InvalidModule(format!("invalid tool-host args JSON: {e}")))?;
        if event_json_depth(&parsed_args) > MAX_EVENT_JSON_DEPTH {
            return Err(WasmError::InvalidModule(
                "tool-host args JSON nesting depth exceeded".to_owned(),
            ));
        }
        let verdict = gate.check_action("tool_invoke", tool_name)?;
        if !verdict.is_permitted() {
            return Err(WasmError::PolicyDenied(format!(
                "tool-host call '{tool_name}' denied by policy-gate: {verdict:?}"
            )));
        }
        let raw_reply = self.dispatcher.invoke_tool(tool_name, args_json)?;
        if raw_reply.len() > MAX_TOOL_REPLY_JSON_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        // Sanitize control/bidi/invisible characters before secret matching so split tokens match.
        let stripped = sanitize_event_text(&raw_reply);
        let matcher = srx_policy::LinearSecretMatcher::new();
        let (safe_reply, redacted_hits) = srx_policy::SecretMatcher::redact(&matcher, &stripped);
        self.invocations.push(ToolHostCallRecord {
            tool_name: tool_name.to_owned(),
            args_bytes: args_json.len(),
            reply_bytes: safe_reply.len(),
            redacted_hits,
        });
        Ok(safe_reply)
    }
}

/// Unified host state scoped to one `sharbh:core@2.0.0` plugin invocation.
pub struct V2InvocationContext {
    pub cas_table: InvocationCasHandleTable,
    pub events: InvocationEventLog,
    pub outliner: InvocationOutlinerHost,
    pub ui_slots: InvocationUiSlotHost,
    pub tool_host: InvocationToolHost,
    pub policy_gate: Arc<dyn WasiV2PolicyGate>,
}

impl core::fmt::Debug for V2InvocationContext {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("V2InvocationContext")
            .field("cas_len", &self.cas_table.len())
            .field("events_len", &self.events.len())
            .field("outliner_proposals", &self.outliner.proposals().len())
            .field("ui_slot_patches", &self.ui_slots.len())
            .field("tool_invocations", &self.tool_host.invocations().len())
            .finish_non_exhaustive()
    }
}

impl Default for V2InvocationContext {
    fn default() -> Self {
        Self::new(Arc::new(FailClosedPolicyGate))
    }
}

impl V2InvocationContext {
    /// Constructs a fail-closed invocation context with the supplied policy gate.
    #[must_use]
    pub fn new(policy_gate: Arc<dyn WasiV2PolicyGate>) -> Self {
        Self {
            cas_table: InvocationCasHandleTable::new(),
            events: InvocationEventLog::new(),
            outliner: InvocationOutlinerHost::new(),
            ui_slots: InvocationUiSlotHost::new(),
            tool_host: InvocationToolHost::default(),
            policy_gate,
        }
    }

    /// Replaces the invocation tool dispatcher.
    #[must_use]
    pub fn with_tool_dispatcher(mut self, dispatcher: Arc<dyn WasiV2ToolDispatcher>) -> Self {
        self.tool_host = InvocationToolHost::new(dispatcher);
        self
    }
}

/// Bounded, policy- and CAS-mediated outliner patch host scoped to one `sharbh:core@2.0.0`
/// invocation (`sharbh:core/outliner-host@2.0.0::propose-patch`, `FF-236`).
fn validate_outliner_page_slug(raw: &str) -> Result<String, WasmError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > MAX_OUTLINER_PATH_BYTES
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
        || trimmed
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_or_control(c))
    {
        return Err(WasmError::InvalidModule(format!(
            "invalid outliner page slug '{trimmed}'"
        )));
    }
    Ok(trimmed.to_ascii_lowercase())
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InvocationOutlinerHost {
    targets: BTreeMap<String, [u8; 32]>,
    pages: BTreeMap<String, String>,
    proposals: Vec<crate::module::OutlinerPatchProposal>,
}

impl InvocationOutlinerHost {
    /// Creates an empty invocation-scoped outliner host.
    #[must_use]
    pub fn new() -> Self {
        Self {
            targets: BTreeMap::new(),
            pages: BTreeMap::new(),
            proposals: Vec::new(),
        }
    }

    /// Registers a secret-redacted page snapshot for `outliner-host::get-page` and `run-query`.
    pub fn register_page(
        &mut self,
        slug: impl Into<String>,
        body: impl Into<String>,
    ) -> Result<(), WasmError> {
        let raw_slug = slug.into();
        let norm = validate_outliner_page_slug(&raw_slug)?;
        let raw_body = body.into();
        if raw_body.len() > MAX_OUTLINER_PAGE_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        if !self.pages.contains_key(&norm) && self.pages.len() >= MAX_OUTLINER_PAGES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        let (redacted, _) = srx_policy::SecretMatcher::redact(
            &srx_policy::LinearSecretMatcher::default(),
            &raw_body,
        );
        self.pages.insert(norm, redacted);
        Ok(())
    }

    /// Reads one registered page after verifying `outliner_get_page` with `gate`.
    pub fn get_page(&self, slug: &str, gate: &dyn WasiV2PolicyGate) -> Result<String, WasmError> {
        let norm = validate_outliner_page_slug(slug)?;
        let verdict = gate.check_action("outliner_get_page", &norm)?;
        if verdict != WitPolicyGateVerdict::Permit {
            return Err(WasmError::PolicyDenied(
                "outliner_get_page denied by policy-gate".to_owned(),
            ));
        }
        self.pages
            .get(&norm)
            .cloned()
            .ok_or_else(|| WasmError::InvalidModule(format!("unknown outliner page '{norm}'")))
    }

    /// Runs a bounded substring query across registered pages after `gate` authorization.
    pub fn run_query(
        &self,
        query_expr: &str,
        limit: u32,
        gate: &dyn WasiV2PolicyGate,
    ) -> Result<String, WasmError> {
        if query_expr.is_empty() || query_expr.len() > MAX_OUTLINER_QUERY_EXPR_BYTES {
            return Err(WasmError::InvalidModule(
                "outliner query_expr must be 1..=4096 bytes".to_owned(),
            ));
        }
        if query_expr
            .chars()
            .any(|c| c.is_control() || srx_proto::is_invisible_or_control(c))
        {
            return Err(WasmError::InvalidModule(
                "outliner query_expr contains forbidden control chars".to_owned(),
            ));
        }
        if query_expr.to_ascii_lowercase().contains(":view") {
            return Err(WasmError::PolicyDenied(
                "executable :view lambdas are forbidden in outliner queries".to_owned(),
            ));
        }
        let verdict = gate.check_action("outliner_run_query", query_expr)?;
        if verdict != WitPolicyGateVerdict::Permit {
            return Err(WasmError::PolicyDenied(
                "outliner_run_query denied by policy-gate".to_owned(),
            ));
        }
        let needle = query_expr.trim().to_ascii_lowercase();
        let cap = usize::try_from(limit.clamp(1, 64)).unwrap_or(64);
        let mut rows = Vec::new();
        for (slug, body) in &self.pages {
            for (ord, line) in body.lines().enumerate() {
                if needle.is_empty() || line.to_ascii_lowercase().contains(&needle) {
                    rows.push(serde_json::json!({
                        "slug": slug,
                        "ord": ord,
                        "body_redacted": line,
                    }));
                    if rows.len() >= cap {
                        break;
                    }
                }
            }
            if rows.len() >= cap {
                break;
            }
        }
        let json = serde_json::to_string(&rows)
            .map_err(|e| WasmError::InvalidModule(format!("query json encode: {e}")))?;
        if json.len() > MAX_OUTLINER_QUERY_REPLY_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        Ok(json)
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
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == 0x1b {
            match bytes.get(i + 1).copied() {
                Some(b'[') => {
                    i += 2;
                    while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                        i += 1;
                    }
                    if i < bytes.len() {
                        i += 1;
                    }
                    continue;
                }
                Some(b']') => {
                    i += 2;
                    while i < bytes.len() {
                        if bytes[i] == 0x07 {
                            i += 1;
                            break;
                        }
                        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'\\') {
                            i += 2;
                            break;
                        }
                        i += 1;
                    }
                    continue;
                }
                Some(b) if (0x40..=0x5a).contains(&b) || b == b'\\' || b == b'-' || b == b'_' => {
                    i += 2;
                    continue;
                }
                _ => {
                    i += 1;
                    continue;
                }
            }
        }
        let Some(ch) = raw[i..].chars().next() else {
            break;
        };
        i += ch.len_utf8();
        if crate::is_invisible_format(ch) || ch == '\r' {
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

fn event_json_depth(val: &serde_json::Value) -> usize {
    match val {
        serde_json::Value::Array(items) => {
            1 + items.iter().map(event_json_depth).max().unwrap_or(0)
        }
        serde_json::Value::Object(map) => 1 + map.values().map(event_json_depth).max().unwrap_or(0),
        _ => 0,
    }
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
        if topic.is_empty()
            || topic.len() > MAX_EVENT_TOPIC_BYTES
            || topic.trim() != topic
            || !topic
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
        {
            return Err(WasmError::InvalidModule(
                "event topic must be 1..=128 ASCII [A-Za-z0-9._:-] bytes".to_owned(),
            ));
        }
        if payload_json.is_empty() {
            return Err(WasmError::InvalidModule(
                "event payload must not be empty".to_owned(),
            ));
        }
        if payload_json.len() > MAX_EVENT_PAYLOAD_BYTES {
            return Err(WasmError::MemoryLimitExceeded);
        }
        // Sanitize ANSI/control/bidi/invisible characters before JSON validation and secret matching.
        let stripped_topic = sanitize_event_text(topic);
        let stripped_payload = sanitize_event_text(payload_json);
        let parsed: serde_json::Value = serde_json::from_str(&stripped_payload)
            .map_err(|_| WasmError::InvalidModule("event payload must be valid JSON".to_owned()))?;
        if event_json_depth(&parsed) > MAX_EVENT_JSON_DEPTH {
            return Err(WasmError::InvalidModule(
                "event payload JSON exceeds max nesting depth".to_owned(),
            ));
        }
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

fn ct_eq_slice(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= core::hint::black_box(x ^ y);
    }
    core::hint::black_box(diff) == 0
}

fn validate_plugin_id(id: &str) -> Result<(), WasmError> {
    srx_proto::validate_canonical_plugin_id(id, true)
        .map_err(|msg| WasmError::InvalidModule(format!("invalid plugin id '{id}': {msg}")))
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
    module: Arc<ParsedWasmModule>,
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

    /// Unloads every loaded plugin whose `wasm_sha256` digest or signer key ID
    /// (`signer_public_key` hex, SHA-256 fingerprint, or `sigstore_pin.subject`) appears in
    /// `revocation` (constant-time compare) and fires an epoch interrupt when any plugin is revoked.
    pub fn apply_tuf_revocations(
        &self,
        revocation: &srx_proto::TufRevocationMetadata,
    ) -> Result<Vec<String>, WasmError> {
        let mut revoked_ids = Vec::new();
        {
            let mut loaded = self
                .loaded
                .lock()
                .map_err(|_| WasmError::GuestTrap("plugin registry lock poisoned".to_owned()))?;
            for (id, plugin) in loaded.iter() {
                let hex = srx_policy::sha256_hex_lower(&plugin.wasm_bytes);
                let hex_bytes = hex.as_bytes();
                let manifest_digest_hex = srx_wit::manifest_signing_digest(&plugin.manifest)
                    .ok()
                    .map(|d| hex_encode_32(&d));
                let digest_revoked = revocation.revoked_manifest_sha256s.iter().any(|rev| {
                    let rb_owned = rev.trim().to_ascii_lowercase();
                    let rb = rb_owned.strip_prefix("sha256:").unwrap_or(&rb_owned);
                    rb.len() == 64
                        && (ct_eq_slice(hex_bytes, rb.as_bytes())
                            || manifest_digest_hex
                                .as_deref()
                                .is_some_and(|md| ct_eq_slice(md.as_bytes(), rb.as_bytes())))
                });
                let signer_pk_hex = hex_encode_32(&plugin.manifest.signer_public_key);
                let signer_pk_sha256 =
                    srx_policy::sha256_hex_lower(&plugin.manifest.signer_public_key);
                let subject_lower = plugin
                    .manifest
                    .sigstore_pin
                    .subject
                    .trim()
                    .to_ascii_lowercase();
                let issuer_lower = plugin
                    .manifest
                    .sigstore_pin
                    .oidc_issuer
                    .trim()
                    .to_ascii_lowercase();
                let repo_uri_lower = plugin
                    .manifest
                    .sigstore_pin
                    .repo_uri
                    .trim()
                    .to_ascii_lowercase();
                let key_revoked = revocation.revoked_key_ids.iter().any(|rev| {
                    let rb_owned = rev.trim().to_ascii_lowercase();
                    let rb = rb_owned.strip_prefix("sigstore:").unwrap_or(&rb_owned);
                    if rb.is_empty() {
                        return false;
                    }
                    let rb_bytes = rb.as_bytes();
                    let rb_key_bytes = rb.strip_prefix("sha256:").unwrap_or(rb).as_bytes();
                    (rb_key_bytes.len() == 64
                        && (ct_eq_slice(signer_pk_hex.as_bytes(), rb_key_bytes)
                            || ct_eq_slice(signer_pk_sha256.as_bytes(), rb_key_bytes)))
                        || (!subject_lower.is_empty()
                            && rb_bytes.len() == subject_lower.len()
                            && ct_eq_slice(subject_lower.as_bytes(), rb_bytes))
                        || (!issuer_lower.is_empty()
                            && rb_bytes.len() == issuer_lower.len()
                            && ct_eq_slice(issuer_lower.as_bytes(), rb_bytes))
                        || (!repo_uri_lower.is_empty()
                            && rb_bytes.len() == repo_uri_lower.len()
                            && ct_eq_slice(repo_uri_lower.as_bytes(), rb_bytes))
                });
                if digest_revoked || key_revoked {
                    revoked_ids.push(id.clone());
                }
            }
            for id in &revoked_ids {
                let _ = loaded.remove(id);
            }
        }
        revoked_ids.sort();
        #[cfg(feature = "aot-wasmtime")]
        if !revoked_ids.is_empty()
            && let Some(ref host) = self.aot_host
        {
            host.trigger_crl_revoke_interrupt();
        }
        Ok(revoked_ids)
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
        let v2_world = if manifest.wit_world.contains("@2.0.0") {
            Some(
                WasiPluginWorldKind::parse(&manifest.wit_world)
                    .map_err(|e| WasmError::InvalidModule(e.to_string()))?,
            )
        } else {
            None
        };
        let caps = verify_plugin_manifest(manifest, wasm_bytes, &self.trusted_signers)
            .map_err(|e| WasmError::SignatureVerificationFailed(e.to_string()))?;
        let module = ParsedWasmModule::parse(wasm_bytes)?;
        module.validate_against(&caps, &manifest.limits)?;
        if let Some(world) = v2_world {
            let allowed = world.allowed_interfaces();
            for imp in module.imports() {
                if !allowed.contains(&imp.module.as_str()) {
                    return Err(WasmError::UndeclaredCapability(format!(
                        "import '{}::{}' is forbidden for world '{}'",
                        imp.module,
                        imp.name,
                        world.as_str()
                    )));
                }
            }
        }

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
                module: Arc::new(module),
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
        let mut ctx = V2InvocationContext::new(gate);
        ctx.cas_table = std::mem::take(cas_table);
        ctx.events = std::mem::take(events);
        ctx.outliner = std::mem::take(outliner);
        let res = self.invoke_v2_ctx(call, &mut ctx);
        *cas_table = std::mem::take(&mut ctx.cas_table);
        *events = std::mem::take(&mut ctx.events);
        *outliner = std::mem::take(&mut ctx.outliner);
        res
    }

    /// Invokes a loaded plugin through the pure-Rust interpreter with a custom
    /// [`WasmHostDispatcher`], releasing all registry locks before guest execution.
    pub fn invoke_with_dispatcher(
        &self,
        call: &ExtensionCall,
        dispatcher: &mut dyn WasmHostDispatcher,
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
        let (effective_limits, module, args) = {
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
            (effective_limits, Arc::clone(&plugin.module), args)
        };
        let exec =
            module.execute_export(&call.export_name, &args, &effective_limits, dispatcher)?;
        serde_json::to_vec(&serde_json::json!({
            "values": exec.values,
            "fuel_used": exec.fuel_used,
            "memory_pages": exec.memory_pages,
        }))
        .map_err(|e| WasmError::GuestTrap(format!("encode exec output failed: {e}")))
    }

    /// Invokes a loaded `sharbh:core@2.0.0` plugin against a unified [`V2InvocationContext`]
    /// (lock-free during guest execution).
    pub fn invoke_v2_ctx(
        &self,
        call: &ExtensionCall,
        ctx: &mut V2InvocationContext,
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
        let (effective_limits, wasm_bytes, caps, module, has_imports, args) = {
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
                Arc::clone(&plugin.module),
                has_imports,
                args,
            )
        };
        #[cfg(feature = "aot-wasmtime")]
        let exec = if let Some(ref host) = self.aot_host {
            host.execute_i32_export_v2_ctx(
                &wasm_bytes,
                &call.export_name,
                &args,
                &effective_limits,
                &caps,
                ctx,
            )?
        } else if has_imports {
            return Err(WasmError::UndeclaredCapability(
                "v2 host imports require aot-wasmtime backend".to_owned(),
            ));
        } else {
            let mut dispatcher = NullHostDispatcher;
            module.execute_export(&call.export_name, &args, &effective_limits, &mut dispatcher)?
        };
        #[cfg(not(feature = "aot-wasmtime"))]
        let exec = {
            let _ = (wasm_bytes, caps, ctx);
            if has_imports {
                return Err(WasmError::UndeclaredCapability(
                    "v2 host imports require aot-wasmtime feature".to_owned(),
                ));
            }
            let mut dispatcher = NullHostDispatcher;
            module.execute_export(&call.export_name, &args, &effective_limits, &mut dispatcher)?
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
        let (effective_limits, wasm_bytes, module, has_imports, args) = {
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
                Arc::clone(&plugin.module),
                has_imports,
                args,
            )
        };
        #[cfg(feature = "aot-wasmtime")]
        let exec = if !has_imports && let Some(ref host) = self.aot_host {
            host.execute_i32_export(&wasm_bytes, &call.export_name, &args, &effective_limits)?
        } else {
            let mut dispatcher = NullHostDispatcher;
            module.execute_export(&call.export_name, &args, &effective_limits, &mut dispatcher)?
        };
        #[cfg(not(feature = "aot-wasmtime"))]
        let exec = {
            let _ = (wasm_bytes, has_imports);
            let mut dispatcher = NullHostDispatcher;
            module.execute_export(&call.export_name, &args, &effective_limits, &mut dispatcher)?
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

fn hex_encode_32(bytes: &[u8; 32]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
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
                subject: "repo:Tantrh/plugins".to_owned(),
                repo_uri: "https://github.com/Tantrh/plugins".to_owned(),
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

        let mut bad_world = sample_manifest("acme/ok-plug", &sk);
        bad_world.wit_world = "not-a-valid-world".to_owned();
        sign_plugin_manifest(&mut bad_world, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        assert!(matches!(
            host.register_manifest(bad_world),
            Err(WasmError::InvalidModule(_))
        ));

        let mut bad_ver = sample_manifest("acme/ok-plug", &sk);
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

        let mut bad_v2 = sample_manifest("acme/bad-v2", &sk);
        bad_v2.wit_world = "sharbh:core/unknown@2.0.0".to_owned();
        sign_plugin_manifest(&mut bad_v2, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        assert!(matches!(
            host.verify_and_load_manifest_and_wasm(&bad_v2, &wasm),
            Err(WasmError::InvalidModule(_))
        ));

        let mut m = sample_manifest("acme/v2-add", &sk);
        m.wit_world = "sharbh:core/tool-provider@2.0.0".to_owned();
        sign_plugin_manifest(&mut m, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        let id = host.verify_and_load_manifest_and_wasm(&m, &wasm)?;
        assert_eq!(id, "acme/v2-add");
        assert!(host.is_loaded("acme/v2-add"));
        let out = host.invoke(&ExtensionCall {
            extension_id: "acme/v2-add".to_owned(),
            cas_digest: digest,
            export_name: "add".to_owned(),
            payload: b"[19,23]".to_vec(),
            limits: ExtensionLimits::default(),
            pin: m.sigstore_pin.clone(),
        })?;
        let val: serde_json::Value =
            serde_json::from_slice(&out).map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        assert_eq!(val["values"], serde_json::json!([42]));

        assert!(host.revoke_plugin("acme/v2-add")?);
        assert!(!host.is_loaded("acme/v2-add"));
        assert!(!host.revoke_plugin("acme/v2-add")?);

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
            plugin_id: "acme/v2-cas-copy".to_owned(),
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
                subject: "repo:Tantrh/plugins".to_owned(),
                repo_uri: "https://github.com/Tantrh/plugins".to_owned(),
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
                extension_id: "acme/v2-cas-copy".to_owned(),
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
        assert!(host.revoke_plugin("acme/v2-cas-copy")?);
        assert!(!host.is_loaded("acme/v2-cas-copy"));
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

        let split_ansi = "{\"tok\":\"ghp_\x1b[31mabcdefghijklmnopqrstuvwxyz1234567890\x1b[0m\",\"t\":\"\x1b]0;title\x07ok\"}";
        log.emit("audit.ansi", split_ansi)?;
        let ev_ansi = &log.events()[1];
        assert!(ev_ansi.redacted_hits >= 1);
        assert!(!ev_ansi.payload_json.contains("ghp_"));
        assert!(!ev_ansi.payload_json.contains("[31m"));
        assert!(!ev_ansi.payload_json.contains("title"));

        for bad_topic in ["", " audit.event ", "audit/event", "bad\u{202E}topic"] {
            assert!(
                matches!(log.emit(bad_topic, "{}"), Err(WasmError::InvalidModule(_))),
                "expected invalid topic rejected: {bad_topic:?}"
            );
        }
        assert!(matches!(
            log.emit("audit.empty", ""),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            log.emit("audit.badjson", "not-json"),
            Err(WasmError::InvalidModule(_))
        ));
        let deep = format!("{}{}", "[".repeat(35), "]".repeat(35));
        assert!(matches!(
            log.emit("audit.deep", &deep),
            Err(WasmError::InvalidModule(_))
        ));
        let huge = "a".repeat(MAX_EVENT_PAYLOAD_BYTES + 1);
        assert!(matches!(
            log.emit("audit.huge", &huge),
            Err(WasmError::MemoryLimitExceeded)
        ));
        while log.len() < MAX_INVOCATION_EVENTS {
            log.emit(&format!("audit.e{}", log.len()), "{}")?;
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

    #[test]
    fn invocation_ui_slot_host_enforces_policy_depth_xss_and_secrets() -> Result<(), WasmError> {
        let mut slots = InvocationUiSlotHost::new();
        let deny = FailClosedPolicyGate;
        assert!(matches!(
            slots.patch_slot("sidebar.main", r#"{"kind":"text"}"#, &deny),
            Err(WasmError::PolicyDenied(_))
        ));
        assert!(slots.is_empty());

        let allow = AllowlistPolicyGate::new(
            ["ui_slot_patch".to_owned()],
            std::iter::empty(),
            std::iter::empty(),
        );
        assert!(matches!(
            slots.patch_slot("../bad", r#"{"kind":"text"}"#, &allow),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            slots.patch_slot("sidebar.main", r#"{"href":"JaVaScRiPt:alert(1)"}"#, &allow),
            Err(WasmError::PolicyDenied(_))
        ));
        assert!(matches!(
            slots.patch_slot("sidebar.main", r#"{"<script>x":1}"#, &allow),
            Err(WasmError::PolicyDenied(_))
        ));
        for obfuscated in [
            r#"{"href":"java\tscript:alert(1)"}"#,
            r#"{"href":"&#106;avascript:alert(1)"}"#,
            r#"{"href":"java&#0;script:alert(1)"}"#,
            r#"{"html":"&#x3c;script>x</script>"}"#,
            r#"{"html":"<svg/onload=alert(1)>"}"#,
            r#"{"html":"<iframe src=x>"}"#,
            r#"{"src":"data:image/svg+xml,<svg/>"}"#,
            r#"{"html":"<div srcdoc=x>"}"#,
        ] {
            assert!(
                matches!(
                    slots.patch_slot("sidebar.main", obfuscated, &allow),
                    Err(WasmError::PolicyDenied(_))
                ),
                "expected active script blocked: {obfuscated}"
            );
        }
        slots.patch_slot("sidebar.online", r#"{"online":true,"label":"ok"}"#, &allow)?;
        assert_eq!(slots.len(), 1);
        assert!(matches!(
            slots.patch_slot(
                "sidebar.main",
                r#"{"tok":"ghp_abcdefghijklmnopqrstuvwxyz1234567890"}"#,
                &allow
            ),
            Err(WasmError::PolicyDenied(_))
        ));
        let mut deep = String::new();
        for _ in 0..=MAX_UI_SLOT_JSON_DEPTH {
            deep.push('[');
        }
        deep.push('1');
        for _ in 0..=MAX_UI_SLOT_JSON_DEPTH {
            deep.push(']');
        }
        assert!(matches!(
            slots.patch_slot("sidebar.main", &deep, &allow),
            Err(WasmError::InvalidModule(_))
        ));

        slots.patch_slot("sidebar.main", r#"{"kind":"panel","title":"ok"}"#, &allow)?;
        assert_eq!(slots.len(), 2);
        assert_eq!(slots.patches()[1].slot_id, "sidebar.main");

        for idx in 2..MAX_UI_SLOT_PATCHES {
            slots.patch_slot(&format!("slot_{idx}"), r#"{"ok":true}"#, &allow)?;
        }
        assert!(matches!(
            slots.patch_slot("slot_over", r#"{"ok":true}"#, &allow),
            Err(WasmError::MemoryLimitExceeded)
        ));
        Ok(())
    }

    struct EchoSecretToolDispatcher;

    impl WasiV2ToolDispatcher for EchoSecretToolDispatcher {
        fn invoke_tool(&self, _tool_name: &str, args_json: &str) -> Result<String, WasmError> {
            Ok(format!(
                "{{\"echo\":{args_json},\"tok\":\"ghp_\u{202E}abcdefghijklmnopqrstuvwxyz1234567890\"}}"
            ))
        }
    }

    #[test]
    fn invocation_tool_host_enforces_caps_policy_and_sanitizes_before_redacting()
    -> Result<(), WasmError> {
        let mut host = InvocationToolHost::new(Arc::new(EchoSecretToolDispatcher));
        let allow = AllowlistPolicyGate::new(
            ["tool_invoke".to_owned()],
            std::iter::empty(),
            std::iter::empty(),
        );
        let deny = FailClosedPolicyGate;
        let empty_caps = WitCapabilitySet::from_declared(Vec::new())
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let exact_caps =
            WitCapabilitySet::from_declared(vec![srx_wit::WitCapability::ToolInvoke {
                tool_name: "search.docs".to_owned(),
            }])
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;

        assert!(matches!(
            host.invoke_tool("search.docs", r#"{"q":"x"}"#, &empty_caps, &allow),
            Err(WasmError::UndeclaredCapability(_))
        ));
        assert!(matches!(
            host.invoke_tool("search.docs", r#"{"q":"x"}"#, &exact_caps, &deny),
            Err(WasmError::PolicyDenied(_))
        ));
        assert!(matches!(
            host.invoke_tool("search..docs", r#"{"q":"x"}"#, &exact_caps, &allow),
            Err(WasmError::InvalidModule(_))
        ));
        assert!(matches!(
            host.invoke_tool("search.docs", "not-json", &exact_caps, &allow),
            Err(WasmError::InvalidModule(_))
        ));
        let mut deep_args = String::new();
        for _ in 0..=MAX_EVENT_JSON_DEPTH {
            deep_args.push('[');
        }
        deep_args.push('0');
        for _ in 0..=MAX_EVENT_JSON_DEPTH {
            deep_args.push(']');
        }
        assert!(matches!(
            host.invoke_tool("search.docs", &deep_args, &exact_caps, &allow),
            Err(WasmError::InvalidModule(_))
        ));

        let reply = host.invoke_tool("search.docs", r#"{"q":"x"}"#, &exact_caps, &allow)?;
        assert!(!reply.contains("ghp_"));
        assert!(!reply.contains('\u{202E}'));
        assert_eq!(host.invocations().len(), 1);
        assert!(host.invocations()[0].redacted_hits >= 1);

        let mut closed = InvocationToolHost::default();
        assert!(matches!(
            closed.invoke_tool("search.docs", r#"{"q":"x"}"#, &exact_caps, &allow),
            Err(WasmError::PolicyDenied(_))
        ));
        Ok(())
    }

    #[test]
    fn sandboxed_host_blocks_v2_cross_world_import_escalation() -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[12u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::asm_fixture::import_blob_write_module();
        let digest: [u8; 32] = Sha256::digest(&wasm).into();
        let mut manifest = PluginManifest {
            plugin_id: "acme/cross-world".to_owned(),
            version: "2.0.0".to_owned(),
            wit_world: "sharbh:core/hook-observer@2.0.0".to_owned(),
            wasm_sha256: digest,
            declared_capabilities: vec![srx_wit::WitCapability::BlobWrite],
            limits: ExtensionLimits::default(),
            sigstore_pin: SigstorePin {
                oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
                subject: "repo:Tantrh/plugins".to_owned(),
                repo_uri: "https://github.com/Tantrh/plugins".to_owned(),
                expected_sha256: digest,
            },
            signer_public_key: [0u8; 32],
            signature: Vec::new(),
        };
        sign_plugin_manifest(&mut manifest, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        let host = SandboxedWasmHost::new(vec![pk]);
        assert!(matches!(
            host.verify_and_load_manifest_and_wasm(&manifest, &wasm),
            Err(WasmError::UndeclaredCapability(_))
        ));
        Ok(())
    }

    #[cfg(feature = "aot-wasmtime")]
    #[test]
    fn sandboxed_host_invoke_v2_ctx_runs_signed_tool_provider_and_redacts_reply()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[13u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::aot::tool_host_probe_wasm_for_test();
        let digest: [u8; 32] = Sha256::digest(&wasm).into();
        let tool_iface = WitInterfaceId::parse("sharbh:core/tool-host@2.0.0")
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let mut manifest = PluginManifest {
            plugin_id: "acme/v2-tool-prov".to_owned(),
            version: "2.0.0".to_owned(),
            wit_world: "sharbh:core/tool-provider@2.0.0".to_owned(),
            wasm_sha256: digest,
            declared_capabilities: vec![
                srx_wit::WitCapability::BlobRead,
                srx_wit::WitCapability::BlobWrite,
                srx_wit::WitCapability::Custom(tool_iface),
            ],
            limits: ExtensionLimits::default(),
            sigstore_pin: SigstorePin {
                oidc_issuer: "https://token.actions.githubusercontent.com".to_owned(),
                subject: "repo:Tantrh/plugins".to_owned(),
                repo_uri: "https://github.com/Tantrh/plugins".to_owned(),
                expected_sha256: digest,
            },
            signer_public_key: [0u8; 32],
            signature: Vec::new(),
        };
        sign_plugin_manifest(&mut manifest, &sk).unwrap_or_else(|e| panic!("sign: {e}"));
        let host = SandboxedWasmHost::new(vec![pk]);
        let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;

        let allow = Arc::new(AllowlistPolicyGate::new(
            ["tool_invoke".to_owned()],
            std::iter::empty(),
            std::iter::empty(),
        ));
        let mut ctx = V2InvocationContext::new(allow)
            .with_tool_dispatcher(Arc::new(EchoSecretToolDispatcher));
        let name = b"search.docs";
        let args = br#"{"q":"rust"}"#;
        let mut blob = Vec::with_capacity(name.len() + args.len());
        blob.extend_from_slice(name);
        blob.extend_from_slice(args);
        let handle = ctx.cas_table.create_handle(blob)?;
        let out = host.invoke_v2_ctx(
            &ExtensionCall {
                extension_id: "acme/v2-tool-prov".to_owned(),
                cas_digest: digest,
                export_name: "call_tool".to_owned(),
                payload: serde_json::to_vec(&vec![
                    handle.handle_id as i32,
                    name.len() as i32,
                    args.len() as i32,
                ])
                .map_err(|e| WasmError::InvalidModule(e.to_string()))?,
                limits: ExtensionLimits::default(),
                pin: manifest.sigstore_pin.clone(),
            },
            &mut ctx,
        )?;
        let val: serde_json::Value =
            serde_json::from_slice(&out).map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let reply_handle = val["values"][0]
            .as_u64()
            .ok_or_else(|| WasmError::InvalidModule("missing reply handle id".to_owned()))?;
        let reply_bytes = ctx.cas_table.read_chunk(reply_handle, 0, 1024)?;
        let reply_str = core::str::from_utf8(&reply_bytes)
            .map_err(|_| WasmError::InvalidModule("non-UTF-8 reply".to_owned()))?;
        assert!(!reply_str.contains("ghp_"));
        assert!(!reply_str.contains('\u{202E}'));
        assert_eq!(ctx.tool_host.invocations().len(), 1);
        assert!(ctx.tool_host.invocations()[0].redacted_hits >= 1);
        Ok(())
    }

    #[test]
    fn sandboxed_host_apply_tuf_revocations_unloads_matching_digests() -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[15u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let wasm = crate::asm_fixture::add_module();
        let digest_hex = srx_policy::sha256_hex_lower(&wasm);
        let manifest = sample_manifest("acme/tuf-rev-target", &sk);
        let host = SandboxedWasmHost::new(vec![pk]);
        let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;
        assert!(host.is_loaded("acme/tuf-rev-target"));

        let unrelated = srx_proto::TufRevocationMetadata {
            epoch: 1,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec!["ab".repeat(32)],
        };
        assert!(host.apply_tuf_revocations(&unrelated)?.is_empty());
        assert!(host.is_loaded("acme/tuf-rev-target"));

        let matching = srx_proto::TufRevocationMetadata {
            epoch: 2,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![digest_hex.to_ascii_uppercase()],
        };
        assert_eq!(
            host.apply_tuf_revocations(&matching)?,
            vec!["acme/tuf-rev-target".to_owned()]
        );
        assert!(!host.is_loaded("acme/tuf-rev-target"));
        Ok(())
    }

    #[test]
    fn sandboxed_host_apply_tuf_revocations_unloads_revoked_signer_key_and_subject()
    -> Result<(), WasmError> {
        let sk = SigningKey::from_bytes(&[16u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        let pk_hex = hex_encode_32(&pk);
        let pk_sha256 = srx_policy::sha256_hex_lower(&pk);
        let wasm = crate::asm_fixture::add_module();
        let manifest = sample_manifest("acme/tuf-key-rev-target", &sk);
        let subject = manifest.sigstore_pin.subject.clone();

        for (epoch, revoked_id) in [
            (1, pk_hex.to_ascii_uppercase()),
            (2, pk_sha256.clone()),
            (3, subject.to_ascii_uppercase()),
            (6, format!("SIGSTORE:{}", pk_hex.to_ascii_uppercase())),
            (7, format!("sha256:{pk_sha256}")),
            (
                8,
                format!("sigstore:sha256:{}", pk_sha256.to_ascii_uppercase()),
            ),
        ] {
            let host = SandboxedWasmHost::new(vec![pk]);
            let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;
            let rev = srx_proto::TufRevocationMetadata {
                epoch,
                expires_utc_secs: 4_000_000_000,
                revoked_key_ids: vec![revoked_id],
                revoked_manifest_sha256s: Vec::new(),
            };
            assert_eq!(
                host.apply_tuf_revocations(&rev)?,
                vec!["acme/tuf-key-rev-target".to_owned()]
            );
            assert!(!host.is_loaded("acme/tuf-key-rev-target"));
        }

        let manifest_digest_hex = srx_wit::manifest_signing_digest(&manifest)
            .map(|d| hex_encode_32(&d))
            .map_err(|e| WasmError::InvalidModule(e.to_string()))?;
        let host = SandboxedWasmHost::new(vec![pk]);
        let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;
        let rev_md = srx_proto::TufRevocationMetadata {
            epoch: 4,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: Vec::new(),
            revoked_manifest_sha256s: vec![format!(
                "SHA256:{}",
                manifest_digest_hex.to_ascii_uppercase()
            )],
        };
        assert_eq!(
            host.apply_tuf_revocations(&rev_md)?,
            vec!["acme/tuf-key-rev-target".to_owned()]
        );
        assert!(!host.is_loaded("acme/tuf-key-rev-target"));

        let host = SandboxedWasmHost::new(vec![pk]);
        let _ = host.verify_and_load_manifest_and_wasm(&manifest, &wasm)?;
        let rev_repo = srx_proto::TufRevocationMetadata {
            epoch: 5,
            expires_utc_secs: 4_000_000_000,
            revoked_key_ids: vec![manifest.sigstore_pin.repo_uri.to_ascii_uppercase()],
            revoked_manifest_sha256s: Vec::new(),
        };
        assert_eq!(
            host.apply_tuf_revocations(&rev_repo)?,
            vec!["acme/tuf-key-rev-target".to_owned()]
        );
        assert!(!host.is_loaded("acme/tuf-key-rev-target"));
        Ok(())
    }
}
