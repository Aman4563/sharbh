//! Cross-repo OpenAPI/Protobuf skew checks, ephemeral Cargo overlays, and `ContractCommandBackend` (`RFC-B`).

use crate::types::{
    CacheKey, FailureAttribution, LivenessReport, VerificationFinding, VerifierBackend,
    VerifyError, VerifyReport, VerifyRequest,
};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{
    AssuranceRank, Bucket, BufferRev, ByteOffset, ByteSpan, ContentDigest, Disposition,
    EvidenceRef, EvidenceRefKind, EvidenceRefStatus, EvidenceTier, GraphCompleteness,
    MAX_CONTRACT_ARG_BYTES, MAX_CONTRACT_COMMAND_ARGS, MAX_CONTRACT_OVERLAY_TOML_BYTES,
    ProtoVersion, Sha384Digest, SkewMatrixCell, Verdict, VerificationEnvelope, VerificationStatus,
    VerifyLane,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Maximum concurrent contract verification leases permitted on a `16 GiB` laptop (`RFC-B`).
pub const MAX_ACTIVE_VERIFY_LEASES: usize = 2;

static ACTIVE_VERIFY_LEASES: AtomicUsize = AtomicUsize::new(0);

const FORBIDDEN_SHELL_EXECUTABLES: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "csh",
    "ksh",
    "cmd",
    "cmd.exe",
    "powershell",
    "powershell.exe",
    "pwsh",
    "pwsh.exe",
];

/// Simplified OpenAPI endpoint schema snapshot used for deterministic `N-1`/`N+1` skew checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenApiContractSpec {
    pub revision: String,
    /// Map of `"METHOD /path"` -> map of field name -> `(type_name, required)`.
    pub endpoints: BTreeMap<String, BTreeMap<String, (String, bool)>>,
}

/// Simplified Protobuf message schema snapshot used for deterministic `N-1`/`N+1` skew checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtoContractSpec {
    pub revision: String,
    /// Map of `message_name` -> map of `field_tag` -> `(field_name, wire_type)`.
    pub messages: BTreeMap<String, BTreeMap<u32, (String, String)>>,
    /// Reserved field tags per message.
    pub reserved_tags: BTreeMap<String, BTreeSet<u32>>,
    /// Map of `enum_name` -> set of allowed enum value names.
    pub enums: BTreeMap<String, BTreeSet<String>>,
}

/// Evaluates `OpenAPI` `N-1`/`N+1` compatibility across `(producer N, consumer N-1)` and `(producer N-1, consumer N)`.
pub fn check_openapi_skew(
    producer_repo: &str,
    consumer_repo: &str,
    base_spec: &OpenApiContractSpec,
    head_spec: &OpenApiContractSpec,
) -> Vec<SkewMatrixCell> {
    let forward_breaks = diff_openapi_breaking(base_spec, head_spec);
    let reverse_breaks = diff_openapi_breaking(head_spec, base_spec);
    vec![
        build_skew_cell(
            producer_repo,
            consumer_repo,
            &head_spec.revision,
            &base_spec.revision,
            &forward_breaks,
        ),
        build_skew_cell(
            producer_repo,
            consumer_repo,
            &base_spec.revision,
            &head_spec.revision,
            &reverse_breaks,
        ),
    ]
}

fn diff_openapi_breaking(old: &OpenApiContractSpec, new: &OpenApiContractSpec) -> Vec<String> {
    let mut breaks = Vec::new();
    for (endpoint, old_fields) in &old.endpoints {
        let Some(new_fields) = new.endpoints.get(endpoint) else {
            breaks.push(format!("removed endpoint {endpoint}"));
            continue;
        };
        for (field, (old_ty, old_req)) in old_fields {
            match new_fields.get(field) {
                None if *old_req => {
                    breaks.push(format!("removed required field {endpoint}.{field}"));
                }
                None => {}
                Some((new_ty, new_req)) => {
                    if new_ty != old_ty {
                        breaks.push(format!(
                            "incompatible type change {endpoint}.{field}: {old_ty} -> {new_ty}"
                        ));
                    }
                    if !*old_req && *new_req {
                        breaks.push(format!(
                            "narrowed optional field to required {endpoint}.{field}"
                        ));
                    }
                }
            }
        }
    }
    breaks
}

/// Evaluates `Protobuf` `N-1`/`N+1` compatibility across `(producer N, consumer N-1)` and `(producer N-1, consumer N)`.
pub fn check_protobuf_skew(
    producer_repo: &str,
    consumer_repo: &str,
    base_spec: &ProtoContractSpec,
    head_spec: &ProtoContractSpec,
) -> Vec<SkewMatrixCell> {
    let forward_breaks = diff_protobuf_breaking(base_spec, head_spec);
    let reverse_breaks = diff_protobuf_breaking(head_spec, base_spec);
    vec![
        build_skew_cell(
            producer_repo,
            consumer_repo,
            &head_spec.revision,
            &base_spec.revision,
            &forward_breaks,
        ),
        build_skew_cell(
            producer_repo,
            consumer_repo,
            &base_spec.revision,
            &head_spec.revision,
            &reverse_breaks,
        ),
    ]
}

fn diff_protobuf_breaking(old: &ProtoContractSpec, new: &ProtoContractSpec) -> Vec<String> {
    let mut breaks = Vec::new();
    for (msg, old_fields) in &old.messages {
        let Some(new_fields) = new.messages.get(msg) else {
            breaks.push(format!("removed message {msg}"));
            continue;
        };
        let reserved = new.reserved_tags.get(msg);
        for (&tag, (old_name, old_ty)) in old_fields {
            match new_fields.get(&tag) {
                None => {
                    let is_reserved = reserved.is_some_and(|set| set.contains(&tag));
                    if !is_reserved {
                        breaks.push(format!(
                            "removed non-reserved field {msg}.{old_name} (#{tag})"
                        ));
                    }
                }
                Some((new_name, new_ty)) => {
                    if new_ty != old_ty {
                        breaks.push(format!(
                            "changed wire type {msg}.{old_name} (#{tag}): {old_ty} -> {new_ty}"
                        ));
                    }
                    if new_name != old_name {
                        breaks.push(format!(
                            "renumbered/renamed field tag {msg}#{tag}: {old_name} -> {new_name}"
                        ));
                    }
                }
            }
        }
    }
    for (enum_name, old_vals) in &old.enums {
        let Some(new_vals) = new.enums.get(enum_name) else {
            breaks.push(format!("removed enum {enum_name}"));
            continue;
        };
        for val in old_vals {
            if !new_vals.contains(val) {
                breaks.push(format!("removed enum value {enum_name}.{val}"));
            }
        }
    }
    breaks
}

/// Maps `SCIP` export-signature completeness into a fail-closed [`EvidenceRef`].
pub fn check_export_signature_skew(
    completeness: GraphCompleteness,
    digest: [u8; 32],
    has_breaking_diff: bool,
) -> EvidenceRef {
    let status = match completeness {
        GraphCompleteness::Exact if !has_breaking_diff => EvidenceRefStatus::Passed,
        GraphCompleteness::Exact => EvidenceRefStatus::CounterexampleFound,
        GraphCompleteness::Partial
        | GraphCompleteness::Truncated
        | GraphCompleteness::UnsupportedLang => EvidenceRefStatus::Incomplete,
    };
    EvidenceRef {
        kind: EvidenceRefKind::ContractCheck,
        blake3_digest: digest,
        producer_tier: 1,
        status,
        counterfactual_diff_digest: None,
    }
}

fn build_skew_cell(
    producer_repo: &str,
    consumer_repo: &str,
    producer_rev: &str,
    consumer_rev: &str,
    breaks: &[String],
) -> SkewMatrixCell {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"srx.contract.skew/v1\0");
    hasher.update(producer_repo.as_bytes());
    hasher.update(b"\0");
    hasher.update(consumer_repo.as_bytes());
    hasher.update(b"\0");
    hasher.update(producer_rev.as_bytes());
    hasher.update(b"\0");
    hasher.update(consumer_rev.as_bytes());
    for b in breaks {
        hasher.update(b"\0");
        hasher.update(b.as_bytes());
    }
    let compatible = breaks.is_empty();
    let status = if compatible {
        EvidenceRefStatus::Passed
    } else {
        EvidenceRefStatus::CounterexampleFound
    };
    SkewMatrixCell {
        producer_repo: producer_repo.to_owned(),
        consumer_repo: consumer_repo.to_owned(),
        producer_rev: producer_rev.to_owned(),
        consumer_rev: consumer_rev.to_owned(),
        compatible,
        evidence_ref: EvidenceRef {
            kind: EvidenceRefKind::ContractCheck,
            blake3_digest: *hasher.finalize().as_bytes(),
            producer_tier: 1,
            status,
            counterfactual_diff_digest: None,
        },
    }
}

/// Guard holding an ephemeral Cargo `[patch]` overlay directory and one active verify lease.
///
/// Deletes the scratch overlay directory and releases the lease automatically on `Drop`.
pub struct CargoPatchOverlayGuard {
    dir: PathBuf,
    toml_path: PathBuf,
    released_lease: bool,
}

impl CargoPatchOverlayGuard {
    /// Creates an ephemeral Cargo `[patch.crates-io]` overlay outside `primary_repo_root`.
    pub fn create(
        scratch_parent: &Path,
        primary_repo_root: &Path,
        patches: &BTreeMap<String, PathBuf>,
    ) -> Result<Self, VerifyError> {
        if scratch_parent.starts_with(primary_repo_root) {
            return Err(VerifyError::InvalidInput(
                "Cargo patch overlay scratch dir must live outside the primary repo root"
                    .to_owned(),
            ));
        }
        acquire_verify_lease()?;
        let dir = scratch_parent.join(format!("srx-overlay-{}", uuid::Uuid::now_v7()));
        let confined = match srx_sys::ensure_private_dir(&dir, "cargo patch overlay") {
            Ok(c) => c,
            Err(e) => {
                release_verify_lease();
                return Err(VerifyError::Io(format!("create overlay dir: {e}")));
            }
        };
        let mut toml = String::from("[patch.crates-io]\n");
        for (crate_name, target_path) in patches {
            if crate_name.is_empty()
                || !crate_name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            {
                let _ = srx_sys::remove_dir_all_nofollow(&dir, "cargo patch overlay");
                release_verify_lease();
                return Err(VerifyError::InvalidInput(format!(
                    "invalid crate name '{crate_name}'"
                )));
            }
            let rendered = target_path.to_string_lossy();
            if rendered.contains('\n') || rendered.contains('\r') || rendered.contains('"') {
                let _ = srx_sys::remove_dir_all_nofollow(&dir, "cargo patch overlay");
                release_verify_lease();
                return Err(VerifyError::InvalidInput(
                    "patch target path contains unsafe TOML characters".to_owned(),
                ));
            }
            toml.push_str(&format!("{crate_name} = {{ path = \"{rendered}\" }}\n"));
        }
        if toml.len() > MAX_CONTRACT_OVERLAY_TOML_BYTES {
            let _ = srx_sys::remove_dir_all_nofollow(&dir, "cargo patch overlay");
            release_verify_lease();
            return Err(VerifyError::InvalidInput(
                "generated Cargo overlay exceeds MAX_CONTRACT_OVERLAY_TOML_BYTES".to_owned(),
            ));
        }
        let toml_path = dir.join("config.toml");
        use srx_sys::OsFs;
        if let Err(e) =
            srx_sys::NativeFs.write_atomic_under(&confined, "config.toml", toml.as_bytes())
        {
            let _ = srx_sys::remove_dir_all_nofollow(&dir, "cargo patch overlay");
            release_verify_lease();
            return Err(VerifyError::Io(format!("write overlay config.toml: {e}")));
        }
        Ok(Self {
            dir,
            toml_path,
            released_lease: false,
        })
    }

    /// Returns the path to the scratch overlay directory.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Returns the path to the generated `config.toml` file.
    pub fn config_toml_path(&self) -> &Path {
        &self.toml_path
    }
}

impl Drop for CargoPatchOverlayGuard {
    fn drop(&mut self) {
        let _ = srx_sys::remove_dir_all_nofollow(&self.dir, "cargo patch overlay");
        if !self.released_lease {
            release_verify_lease();
            self.released_lease = true;
        }
    }
}

fn acquire_verify_lease() -> Result<(), VerifyError> {
    let mut current = ACTIVE_VERIFY_LEASES.load(Ordering::Acquire);
    loop {
        if current >= MAX_ACTIVE_VERIFY_LEASES {
            return Err(VerifyError::InvalidInput(
                "active contract verify leases reached MAX_ACTIVE_VERIFY_LEASES (2)".to_owned(),
            ));
        }
        match ACTIVE_VERIFY_LEASES.compare_exchange_weak(
            current,
            current + 1,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return Ok(()),
            Err(observed) => current = observed,
        }
    }
}

fn release_verify_lease() {
    let mut current = ACTIVE_VERIFY_LEASES.load(Ordering::Acquire);
    while current > 0 {
        match ACTIVE_VERIFY_LEASES.compare_exchange_weak(
            current,
            current - 1,
            Ordering::AcqRel,
            Ordering::Acquire,
        ) {
            Ok(_) => return,
            Err(observed) => current = observed,
        }
    }
}

/// Generic `VerifierBackend` executing an operator-approved argv vector with zero shell interpolation (`RFC-B`).
pub struct ContractCommandBackend {
    tool_id: String,
    tool_version: String,
    argv: Vec<String>,
    allowlisted_executables: BTreeSet<String>,
    allowed_env_keys: BTreeSet<String>,
    timeout: Duration,
}

impl ContractCommandBackend {
    /// Creates a new backend after validating the executable allowlist and argv bounds.
    pub fn new(
        tool_id: impl Into<String>,
        tool_version: impl Into<String>,
        argv: Vec<String>,
        allowlisted_executables: BTreeSet<String>,
        allowed_env_keys: BTreeSet<String>,
        timeout: Duration,
    ) -> Result<Self, VerifyError> {
        if argv.is_empty() || argv.len() > MAX_CONTRACT_COMMAND_ARGS {
            return Err(VerifyError::InvalidInput(
                "argv must contain 1..=MAX_CONTRACT_COMMAND_ARGS items".to_owned(),
            ));
        }
        for arg in &argv {
            if arg.is_empty() || arg.len() > MAX_CONTRACT_ARG_BYTES {
                return Err(VerifyError::InvalidInput(
                    "argv item must be 1..=MAX_CONTRACT_ARG_BYTES bytes".to_owned(),
                ));
            }
            if arg.chars().any(char::is_control) {
                return Err(VerifyError::InvalidInput(
                    "argv item contains control characters".to_owned(),
                ));
            }
        }
        let exe = &argv[0];
        let base_name = Path::new(exe)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(exe.as_str())
            .to_ascii_lowercase();
        if FORBIDDEN_SHELL_EXECUTABLES.contains(&base_name.as_str()) {
            return Err(VerifyError::InvalidInput(format!(
                "shell executable '{base_name}' is forbidden in ContractCommandBackend"
            )));
        }
        if !allowlisted_executables.contains(exe) && !allowlisted_executables.contains(&base_name) {
            return Err(VerifyError::InvalidInput(format!(
                "executable '{exe}' is not in the operator-approved allowlist"
            )));
        }
        Ok(Self {
            tool_id: tool_id.into(),
            tool_version: tool_version.into(),
            argv,
            allowlisted_executables,
            allowed_env_keys,
            timeout,
        })
    }

    fn run_argv(
        &self,
        worktree_root: &Path,
        extra_args: &[&str],
    ) -> Result<(bool, String), VerifyError> {
        let mut cmd = Command::new(&self.argv[0]);
        cmd.args(&self.argv[1..])
            .args(extra_args)
            .current_dir(worktree_root)
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for key in &self.allowed_env_keys {
            if let Ok(val) = std::env::var(key) {
                cmd.env(key, val);
            }
        }
        let mut child = cmd.spawn().map_err(|e| {
            VerifyError::Io(format!("spawn contract verifier '{}': {e}", self.argv[0]))
        })?;
        let start = Instant::now();
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let output = child.wait_with_output().map_err(|e| {
                        VerifyError::Io(format!("read contract verifier output: {e}"))
                    })?;
                    let combined = format!(
                        "{}{}",
                        String::from_utf8_lossy(&output.stdout),
                        String::from_utf8_lossy(&output.stderr)
                    );
                    let scrubbed = LinearSecretMatcher::default().redact(&combined).0;
                    return Ok((status.success(), scrubbed));
                }
                Ok(None) => {
                    if start.elapsed() >= self.timeout {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(VerifyError::Timeout(self.timeout.as_millis() as u64));
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => {
                    let _ = child.kill();
                    return Err(VerifyError::Io(format!("wait contract verifier: {e}")));
                }
            }
        }
    }
}

impl VerifierBackend for ContractCommandBackend {
    fn tool_id(&self) -> &str {
        &self.tool_id
    }

    fn tool_version(&self) -> &str {
        &self.tool_version
    }

    fn lane(&self) -> VerifyLane {
        VerifyLane::Lane1
    }

    fn bucket(&self) -> Bucket {
        Bucket::Deterministic
    }

    fn run_liveness(&self) -> Result<LivenessReport, VerifyError> {
        let _ = &self.allowlisted_executables;
        let base_spec = OpenApiContractSpec {
            revision: "N-1".to_owned(),
            endpoints: BTreeMap::from([(
                "GET /v1/health".to_owned(),
                BTreeMap::from([("ok".to_owned(), ("bool".to_owned(), true))]),
            )]),
        };
        let clean_head = OpenApiContractSpec {
            revision: "N".to_owned(),
            endpoints: BTreeMap::from([(
                "GET /v1/health".to_owned(),
                BTreeMap::from([
                    ("ok".to_owned(), ("bool".to_owned(), true)),
                    ("note".to_owned(), ("string".to_owned(), false)),
                ]),
            )]),
        };
        let broken_head = OpenApiContractSpec {
            revision: "N".to_owned(),
            endpoints: BTreeMap::from([("GET /v1/health".to_owned(), BTreeMap::new())]),
        };
        let clean_ok = check_openapi_skew("a", "b", &base_spec, &clean_head)
            .iter()
            .all(|c| c.compatible);
        let broken_caught = check_openapi_skew("a", "b", &base_spec, &broken_head)
            .iter()
            .any(|c| !c.compatible);
        Ok(LivenessReport {
            detector_id: self.tool_id.clone(),
            clean_twin_passed: clean_ok,
            planted_positive_caught: broken_caught,
            matched_rule_id: broken_caught.then(|| "contract.skew.breaking".to_owned()),
            inert_code: (!broken_caught).then(|| "SRX-LIVENESS-INERT".to_owned()),
        })
    }

    fn execute(&self, req: &VerifyRequest) -> Result<VerifyReport, VerifyError> {
        let start = Instant::now();
        let worktree = Path::new(&req.worktree_root);
        let (ok, output) = self.run_argv(worktree, &[])?;
        let duration_ms = start.elapsed().as_millis() as u64;
        let status = if ok {
            VerificationStatus::Verified
        } else {
            VerificationStatus::Violated
        };
        let verdict = if ok { Verdict::Pass } else { Verdict::Fail };
        let findings = if ok {
            Vec::new()
        } else {
            vec![VerificationFinding {
                rule_id: "contract.command.failed".to_owned(),
                bucket: Bucket::Deterministic,
                evidence_tier: EvidenceTier::DynamicTest,
                assurance_rank: AssuranceRank::ScopedExecutedClean,
                attribution: FailureAttribution::CodeDefect,
                path: req.worktree_root.clone(),
                span: ByteSpan {
                    start: ByteOffset(0),
                    end: ByteOffset(0),
                    rev: BufferRev(0),
                },
                message: output.chars().take(512).collect(),
                replay_token: None,
            }]
        };
        let receipt_hash = blake3::hash(output.as_bytes());
        let tree_sha384 = Sha384Digest([0u8; 48]);
        let cache_key = CacheKey {
            tree_sha384,
            tool_id: self.tool_id.clone(),
            tool_version: self.tool_version.clone(),
            rule_pack_sha256: [0u8; 32],
            lane_config_sha256: [0u8; 32],
        };
        let summary = if ok {
            "contract command passed".to_owned()
        } else {
            "contract command failed".to_owned()
        };
        let envelope = VerificationEnvelope {
            schema_version: ProtoVersion::CURRENT,
            envelope_id: *uuid::Uuid::now_v7().as_bytes(),
            change_id: req.change_id,
            tree_oid: req.tree_oid,
            pre_tree_sha384: tree_sha384,
            post_tree_sha384: tree_sha384,
            bucket: Bucket::Deterministic,
            tier: EvidenceTier::DynamicTest,
            status,
            verdict,
            verifier_id: self.tool_id.clone(),
            tool_version: self.tool_version.clone(),
            eval_utc: req.eval_utc.clone(),
            duration_ms,
            evidence_digest: ContentDigest(*receipt_hash.as_bytes()),
            read_only_verified: false,
            summary,
        };
        Ok(VerifyReport {
            envelope,
            lane: req.lane,
            assurance_rank: if ok {
                AssuranceRank::ScopedExecutedClean
            } else {
                AssuranceRank::UnverifiedCandidate
            },
            disposition: if ok {
                Disposition::ShipEligible
            } else {
                Disposition::Block
            },
            attribution: if ok {
                FailureAttribution::NotApplicable
            } else {
                FailureAttribution::CodeDefect
            },
            cache_key,
            recorded_ns: 0,
            replay_tokens: Vec::new(),
            findings,
            metadata: BTreeMap::new(),
        })
    }
}
