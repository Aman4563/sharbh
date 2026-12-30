//! Fallback ladder router, quota-aware failover, cost math, and cache-miss attribution (`FF-038`, `V-AGT-25`).

use crate::lease::{hex_lower_bytes, spend_leg_id};
use crate::quota::system_now_ns;
use crate::{
    AccountHandle, AirgapLlmGate, BillingClass, BlobDigest, CacheMissReason, CacheRetention,
    CancelToken, CredentialPool, DEFAULT_SPEND_RESERVATION_TTL_NS, EngineKind, GrammarValidator,
    LlmError, LlmRequest, LlmTransport, LlmUsage, MAX_RETRY_WALL_MS, ModelCatalog, ModelIntent,
    QuotaDecision, QuotaTracker, RotationStrategy, RuntimeClass, SoftCapTransition,
    SpendLeaseLedger, SpendReservationGuard, SpendReservationSink, StreamChunk,
    StreamCommitTracker, estimate_max_request_cost_micros, has_dynamic_aggregator_suffix,
    quota_key,
};
use serde::{Deserialize, Serialize};
use srx_proto::{EgressTier, HoldReason, MeshPrivateScope, StandardProfile};
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

/// Price multiplier in basis points for cached input tokens (`1_000` = `10%`).
pub const DEFAULT_CACHED_INPUT_DISCOUNT_BPS: u16 = 1_000;
/// Price multiplier in basis points for cache-write input tokens (`12_500` = `1.25x`).
pub const DEFAULT_CACHE_WRITE_SURCHARGE_BPS: u16 = 12_500;
/// Default TTL in nanoseconds for prompt caches (`5 min`).
pub const DEFAULT_TTL_EXPIRY_NS: i64 = 300_000_000_000;
/// Maximum account rotations attempted per candidate model.
pub const MAX_POOL_ROTATIONS_PER_CANDIDATE: usize = 8;
/// Maximum transport attempts across the fallback ladder.
pub const MAX_ROUTE_ATTEMPTS: usize = 12;
/// Maximum number of session cache-affinity entries retained in memory.
pub const MAX_TRACKED_SESSIONS: usize = 1_024;
/// Maximum metadata-only chunks buffered before the first output byte commits a live stream.
const MAX_PRE_COMMIT_META_CHUNKS: usize = 16;

const SCALE_PER_MTOK_BPS: u128 = 10_000_000_000;

const fn default_billing_class() -> BillingClass {
    BillingClass::MeteredPayg
}

/// One model candidate inside a [`FallbackLadder`] tier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteCandidate {
    pub provider: String,
    pub model_id: String,
    pub family: String,
    pub is_local: bool,
    pub strategy: RotationStrategy,
    #[serde(default = "default_billing_class")]
    pub billing_class: BillingClass,
    #[serde(default)]
    pub allow_dynamic_routing: bool,
}

impl RouteCandidate {
    /// Creates a candidate that defaults to [`RotationStrategy::StickyCache`].
    pub fn new(
        provider: impl Into<String>,
        model_id: impl Into<String>,
        family: impl Into<String>,
        is_local: bool,
    ) -> Self {
        Self {
            provider: provider.into(),
            model_id: model_id.into(),
            family: family.into(),
            is_local,
            strategy: RotationStrategy::StickyCache,
            billing_class: if is_local {
                BillingClass::LocalFree
            } else {
                BillingClass::MeteredPayg
            },
            allow_dynamic_routing: false,
        }
    }

    /// Overrides the account-pool [`RotationStrategy`] for this candidate.
    pub fn with_strategy(mut self, strategy: RotationStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    /// Overrides the [`BillingClass`] assigned to this candidate (`ADR-0014`).
    pub fn with_billing_class(mut self, billing_class: BillingClass) -> Self {
        self.billing_class = billing_class;
        self
    }

    /// Explicitly permits dynamic aggregator suffixes (`:fastest`, `:cheapest`, `:auto`).
    pub fn with_allow_dynamic_routing(mut self, allow: bool) -> Self {
        self.allow_dynamic_routing = allow;
        self
    }
}

/// Explicit local-first routing outcome for `select_route`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteDecision {
    Local(RuntimeClass, EngineKind),
    LanVpn(String),
    CloudProxy,
    AvailabilityHold { reason: HoldReason },
    Hold(String),
    Deny(String),
}

/// Mutable router state tracking the active foreground cancellation token.
#[derive(Clone, Debug, Default)]
pub struct RouterState {
    pub active_fg_cancel: Option<CancelToken>,
}

impl RouterState {
    /// Cancels and clears the active foreground turn (used on `EditPredict`).
    pub fn cancel_foreground(&mut self) -> bool {
        if let Some(tok) = self.active_fg_cancel.take() {
            tok.cancel();
            true
        } else {
            false
        }
    }
}

/// Emits a typed [`RouteDecision::AvailabilityHold`] for donor preemption with zero silent downgrade.
pub fn donor_preemption_hold(local_model: &str) -> (RouteDecision, String) {
    (
        RouteDecision::AvailabilityHold {
            reason: HoldReason::DonorPreempted,
        },
        format!("[Retry on mesh] [Run on local {local_model}] [Cancel]"),
    )
}

/// Pure local-first route selector enforcing `RuntimeClass`, `EgressTier`, `StandardProfile`,
/// and opt-in [`MeshPrivateScope`].
pub fn select_route(
    intent: ModelIntent,
    tier: EgressTier,
    available_local: Option<(RuntimeClass, EngineKind)>,
    has_distinct_local: bool,
    lan_endpoint: Option<&str>,
    profile: StandardProfile,
    scope: MeshPrivateScope,
) -> RouteDecision {
    let eligible_local = available_local.filter(|(class, _)| {
        !(*class == RuntimeClass::DiscoveredBestEffort
            && (intent == ModelIntent::LocalPrivate || tier == EgressTier::AirgapLocal))
    });

    if intent == ModelIntent::LocalPrivate {
        if tier == EgressTier::AirgapLocal {
            return match eligible_local {
                Some((RuntimeClass::SupervisedAirgap, kind)) => {
                    RouteDecision::Local(RuntimeClass::SupervisedAirgap, kind)
                }
                _ => RouteDecision::Hold("no supervised airgap engine available".to_owned()),
            };
        }
        return match eligible_local {
            Some((RuntimeClass::SupervisedAirgap, kind)) => {
                RouteDecision::Local(RuntimeClass::SupervisedAirgap, kind)
            }
            Some((RuntimeClass::PersonalMeshSupervised, kind))
                if scope == MeshPrivateScope::PersonalFleet =>
            {
                RouteDecision::Local(RuntimeClass::PersonalMeshSupervised, kind)
            }
            _ if scope == MeshPrivateScope::PersonalFleet => match lan_endpoint {
                Some(ep) if !ep.is_empty() => RouteDecision::LanVpn(ep.to_owned()),
                _ => RouteDecision::Hold(
                    "LocalPrivate requires supervised local or PersonalFleet mesh peer".to_owned(),
                ),
            },
            _ => RouteDecision::Hold(
                "LocalPrivate requires local-only supervised engine or opt-in personal-fleet scope"
                    .to_owned(),
            ),
        };
    }

    if intent == ModelIntent::Verify {
        if let Some((class, kind)) = eligible_local
            && has_distinct_local
        {
            return RouteDecision::Local(class, kind);
        }
        return match tier {
            EgressTier::AirgapLocal => {
                RouteDecision::Hold("distinct verifier required under AirgapLocal".to_owned())
            }
            EgressTier::LanVpnMesh => match lan_endpoint {
                Some(ep) if !ep.is_empty() => RouteDecision::LanVpn(ep.to_owned()),
                _ => RouteDecision::Hold("distinct verifier required under LanVpnMesh".to_owned()),
            },
            EgressTier::InternetRelay => RouteDecision::CloudProxy,
        };
    }

    match tier {
        EgressTier::AirgapLocal => match eligible_local {
            Some((class, kind)) => RouteDecision::Local(class, kind),
            None => RouteDecision::Hold("no supervised airgap engine available".to_owned()),
        },
        EgressTier::LanVpnMesh => match eligible_local {
            Some((class, kind)) => RouteDecision::Local(class, kind),
            None => match lan_endpoint {
                Some(ep) if !ep.is_empty() => RouteDecision::LanVpn(ep.to_owned()),
                _ => RouteDecision::Deny("public cloud blocked under LanVpnMesh".to_owned()),
            },
        },
        EgressTier::InternetRelay => match intent {
            ModelIntent::Quick | ModelIntent::EditPredict => match eligible_local {
                Some((class, kind)) => RouteDecision::Local(class, kind),
                None => RouteDecision::CloudProxy,
            },
            ModelIntent::Standard => match profile {
                StandardProfile::LocalOnly => match eligible_local {
                    Some((class, kind)) => RouteDecision::Local(class, kind),
                    None => RouteDecision::Hold(
                        "local_only profile requires an eligible local engine".to_owned(),
                    ),
                },
                StandardProfile::Hybrid => match eligible_local {
                    Some((class, kind)) => RouteDecision::Local(class, kind),
                    None => RouteDecision::CloudProxy,
                },
            },
            ModelIntent::Deep => RouteDecision::CloudProxy,
            ModelIntent::Verify | ModelIntent::LocalPrivate => RouteDecision::CloudProxy,
        },
    }
}

/// Ordered candidate lists indexed by [`ModelIntent`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallbackLadder {
    quick: Vec<RouteCandidate>,
    standard: Vec<RouteCandidate>,
    deep: Vec<RouteCandidate>,
    verify: Vec<RouteCandidate>,
    local_private: Vec<RouteCandidate>,
}

impl Default for FallbackLadder {
    fn default() -> Self {
        Self::default_ladder()
    }
}

impl FallbackLadder {
    /// Builds the default fallback ladder from bundled offline models.
    pub fn default_ladder() -> Self {
        Self {
            quick: vec![
                RouteCandidate::new("mistral", "devstral-small", "mistral", false),
                RouteCandidate::new("deepseek", "deepseek-r1", "deepseek", false),
                RouteCandidate::new("ollama", "qwen2.5-coder:7b", "qwen", true),
            ],
            standard: vec![
                RouteCandidate::new("anthropic", "claude-sonnet-4", "claude", false),
                RouteCandidate::new("openai", "gpt-5", "gpt", false),
                RouteCandidate::new("google", "gemini-2.5-pro", "gemini", false),
            ],
            deep: vec![
                RouteCandidate::new("anthropic", "claude-opus-4", "claude", false),
                RouteCandidate::new("openai", "gpt-5", "gpt", false),
                RouteCandidate::new("google", "gemini-2.5-pro", "gemini", false),
            ],
            verify: vec![
                RouteCandidate::new("openai", "gpt-5", "gpt", false),
                RouteCandidate::new("anthropic", "claude-sonnet-4", "claude", false),
                RouteCandidate::new("google", "gemini-2.5-pro", "gemini", false),
                RouteCandidate::new("deepseek", "deepseek-r1", "deepseek", false),
            ],
            local_private: vec![
                RouteCandidate::new("ollama", "qwen2.5-coder:7b", "qwen", true),
                RouteCandidate::new("llama-cpp", "local-gguf", "llama", true),
                RouteCandidate::new("mlx-lm", "local-mlx", "mlx", true),
            ],
        }
    }

    /// Returns the configured candidate slice for `intent`.
    pub fn candidates_for(&self, intent: ModelIntent) -> &[RouteCandidate] {
        match intent {
            ModelIntent::Quick => &self.quick,
            ModelIntent::Standard => &self.standard,
            ModelIntent::Deep => &self.deep,
            ModelIntent::Verify => &self.verify,
            ModelIntent::LocalPrivate => &self.local_private,
            ModelIntent::EditPredict => &self.quick,
        }
    }

    /// Returns a mutable candidate vector for `intent`.
    pub fn candidates_for_mut(&mut self, intent: ModelIntent) -> &mut Vec<RouteCandidate> {
        match intent {
            ModelIntent::Quick => &mut self.quick,
            ModelIntent::Standard => &mut self.standard,
            ModelIntent::Deep => &mut self.deep,
            ModelIntent::Verify => &mut self.verify,
            ModelIntent::LocalPrivate => &mut self.local_private,
            ModelIntent::EditPredict => &mut self.quick,
        }
    }

    /// Replaces the candidate list for `intent`.
    pub fn with_candidates(mut self, intent: ModelIntent, candidates: Vec<RouteCandidate>) -> Self {
        *self.candidates_for_mut(intent) = candidates;
        self
    }

    /// Resolves eligible candidates and enforces airgap limits and distinct-family `Verify`.
    pub fn resolve(
        &self,
        intent: ModelIntent,
        egress_tier: EgressTier,
        author_family: Option<&str>,
    ) -> Result<Vec<RouteCandidate>, LlmError> {
        let gate = AirgapLlmGate::new(egress_tier);
        let effective_intent = gate.route_intent(intent);
        let mut candidates = self.candidates_for(effective_intent).to_vec();

        if egress_tier == EgressTier::AirgapLocal || effective_intent == ModelIntent::LocalPrivate {
            candidates.retain(|c| c.is_local);
            if candidates.is_empty() {
                return Err(LlmError::AirgapBlocked);
            }
        }

        if intent == ModelIntent::Verify {
            let Some(af) = author_family.map(str::trim).filter(|s| !s.is_empty()) else {
                return Err(LlmError::NoEligibleCandidate { intent });
            };
            candidates.retain(|c| !c.family.eq_ignore_ascii_case(af));
            if candidates.is_empty() {
                return Err(LlmError::NoEligibleCandidate { intent });
            }
        }

        if candidates.is_empty() {
            return Err(LlmError::NoEligibleCandidate {
                intent: effective_intent,
            });
        }
        Ok(candidates)
    }
}

/// Integer break-even estimate to switch a warm prompt cache (`V-AGT-25`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheSwitchEstimate {
    pub current_model: String,
    pub target_model: String,
    pub stay_cost_micros: u128,
    pub switch_cost_micros: u128,
    pub is_worth_switching: bool,
    pub break_even_turns: Option<u64>,
}

/// Routed completion or stream output with attribution metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteOutcome<T> {
    pub value: T,
    pub usage: LlmUsage,
    pub provider: String,
    pub model_id: String,
    pub account: AccountHandle,
    pub attempts: u8,
}

#[derive(Clone)]
struct SessionAffinity {
    prefix_hash: BlobDigest,
    provider: String,
    account: AccountHandle,
    last_used_ns: i64,
}

enum RouteResult {
    Complete(String, LlmUsage),
    Stream(Vec<StreamChunk>, LlmUsage),
}

/// Airgap-safe, quota-aware router that combines catalog, pool, and transports (`FF-038`).
pub struct LlmRouter {
    catalog: Arc<dyn ModelCatalog>,
    pool: Arc<dyn CredentialPool>,
    transport: Arc<dyn LlmTransport>,
    local_transport: Option<Arc<dyn LlmTransport>>,
    quota: Arc<QuotaTracker>,
    backpressure: Arc<crate::AmberBackpressureController>,
    ladder: FallbackLadder,
    egress_tier: EgressTier,
    allow_paid_spillover: bool,
    spend_lease: Option<Arc<SpendLeaseLedger>>,
    spend_sink: Arc<dyn SpendReservationSink>,
    cache_ttl_ns: i64,
    now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>,
    affinity: Mutex<BTreeMap<[u8; 16], SessionAffinity>>,
}

impl fmt::Debug for LlmRouter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sessions = self
            .affinity
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .len();
        f.debug_struct("LlmRouter")
            .field("egress_tier", &self.egress_tier)
            .field("cache_ttl_ns", &self.cache_ttl_ns)
            .field("has_local_transport", &self.local_transport.is_some())
            .field("tracked_sessions", &sessions)
            .finish()
    }
}

impl LlmRouter {
    /// Creates a new router bound to `egress_tier`, a mandatory `spend_sink`, and runtime dependencies.
    pub fn new(
        catalog: Arc<dyn ModelCatalog>,
        pool: Arc<dyn CredentialPool>,
        transport: Arc<dyn LlmTransport>,
        quota: Arc<QuotaTracker>,
        ladder: FallbackLadder,
        egress_tier: EgressTier,
        spend_sink: Arc<dyn SpendReservationSink>,
    ) -> Self {
        Self {
            catalog,
            pool,
            transport,
            local_transport: None,
            quota,
            backpressure: Arc::new(crate::AmberBackpressureController::new()),
            ladder,
            egress_tier,
            allow_paid_spillover: false,
            spend_lease: None,
            spend_sink,
            cache_ttl_ns: DEFAULT_TTL_EXPIRY_NS,
            now_ns_fn: Arc::new(system_now_ns),
            affinity: Mutex::new(BTreeMap::new()),
        }
    }

    /// Returns the mandatory [`SpendReservationSink`] used for every pre-flight call.
    pub fn spend_sink(&self) -> &Arc<dyn SpendReservationSink> {
        &self.spend_sink
    }

    /// Injects a deterministic clock for TTL expiry and affinity tests.
    pub fn with_clock(mut self, now_ns_fn: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self {
        self.now_ns_fn = now_ns_fn;
        self
    }

    /// Sets the TTL expiry threshold in milliseconds for prompt caches.
    pub fn with_cache_ttl_ms(mut self, ttl_ms: u64) -> Self {
        self.cache_ttl_ns = i64::try_from(ttl_ms)
            .unwrap_or(i64::MAX)
            .saturating_mul(1_000_000);
        self
    }

    /// Attaches a dedicated transport for `is_local` candidates.
    pub fn with_local_transport(mut self, local_transport: Arc<dyn LlmTransport>) -> Self {
        self.local_transport = Some(local_transport);
        self
    }

    /// Controls whether an exhausted [`BillingClass::QuotaPack`] may spill to paid candidates.
    pub fn with_allow_paid_spillover(mut self, allow: bool) -> Self {
        self.allow_paid_spillover = allow;
        self
    }

    /// Attaches a local anti-burst [`SpendLeaseLedger`] enforcing hard per-agent budgets.
    pub fn with_spend_lease(mut self, ledger: Arc<SpendLeaseLedger>) -> Self {
        self.spend_lease = Some(ledger);
        self
    }

    /// Returns the attached [`SpendLeaseLedger`], if any.
    pub fn spend_lease(&self) -> Option<&Arc<SpendLeaseLedger>> {
        self.spend_lease.as_ref()
    }

    /// Returns the active [`EgressTier`].
    pub fn egress_tier(&self) -> EgressTier {
        self.egress_tier
    }

    /// Returns a reference to the active [`FallbackLadder`].
    pub fn ladder(&self) -> &FallbackLadder {
        &self.ladder
    }

    /// Returns a shared handle to the underlying [`QuotaTracker`].
    pub fn quota(&self) -> Arc<QuotaTracker> {
        Arc::clone(&self.quota)
    }

    /// Attaches a shared [`AmberBackpressureController`](crate::AmberBackpressureController).
    pub fn with_backpressure(
        mut self,
        controller: Arc<crate::AmberBackpressureController>,
    ) -> Self {
        self.backpressure = controller;
        self
    }

    /// Returns a shared handle to the active [`AmberBackpressureController`](crate::AmberBackpressureController).
    pub fn backpressure(&self) -> Arc<crate::AmberBackpressureController> {
        Arc::clone(&self.backpressure)
    }

    /// Caps concurrent fan-out slots for `provider` under `amber` (`<= 2`) or `red` (`0`).
    pub fn effective_fanout_slots(&self, provider: &str, requested_slots: u32) -> u32 {
        self.backpressure
            .effective_fanout_slots(provider, requested_slots)
    }

    /// Estimates break-even turns to switch from a warm cached model (`V-AGT-25`).
    /// Returns `None` when either model is absent from the catalog.
    pub fn estimate_cache_switch(
        &self,
        current_model: &str,
        target_model: &str,
        prefix_tokens: u32,
        avg_new_input_tokens: u32,
        avg_output_tokens: u32,
        remaining_turns: u64,
    ) -> Option<CacheSwitchEstimate> {
        let (cur_in, cur_out) = self.catalog.price_micros_per_mtok(current_model)?;
        let (tgt_in, tgt_out) = self.catalog.price_micros_per_mtok(target_model)?;

        let discount = u128::from(DEFAULT_CACHED_INPUT_DISCOUNT_BPS);
        let bps: u128 = 10_000;
        let prefix = u128::from(prefix_tokens);
        let new_in = u128::from(avg_new_input_tokens);
        let new_out = u128::from(avg_output_tokens);

        let cur_cached_prefix_scaled = prefix
            .saturating_mul(u128::from(cur_in))
            .saturating_mul(discount);
        let cur_new_scaled = new_in
            .saturating_mul(u128::from(cur_in))
            .saturating_add(new_out.saturating_mul(u128::from(cur_out)))
            .saturating_mul(bps);
        let stay_per_turn_scaled = cur_cached_prefix_scaled.saturating_add(cur_new_scaled);

        let tgt_cold_prefix_scaled = prefix
            .saturating_mul(u128::from(tgt_in))
            .saturating_mul(bps);
        let tgt_warm_prefix_scaled = prefix
            .saturating_mul(u128::from(tgt_in))
            .saturating_mul(discount);
        let tgt_new_scaled = new_in
            .saturating_mul(u128::from(tgt_in))
            .saturating_add(new_out.saturating_mul(u128::from(tgt_out)))
            .saturating_mul(bps);
        let tgt_turn1_scaled = tgt_cold_prefix_scaled.saturating_add(tgt_new_scaled);
        let tgt_later_scaled = tgt_warm_prefix_scaled.saturating_add(tgt_new_scaled);

        let rem = u128::from(remaining_turns);
        let stay_total_scaled = stay_per_turn_scaled.saturating_mul(rem);
        let switch_total_scaled = if remaining_turns == 0 {
            0
        } else {
            tgt_turn1_scaled.saturating_add(tgt_later_scaled.saturating_mul(rem - 1))
        };

        let stay_cost_micros = ceil_scaled_to_micros(stay_total_scaled);
        let switch_cost_micros = ceil_scaled_to_micros(switch_total_scaled);
        let is_worth_switching = remaining_turns > 0 && switch_cost_micros < stay_cost_micros;

        let break_even_turns = if tgt_turn1_scaled <= stay_per_turn_scaled {
            Some(1)
        } else if stay_per_turn_scaled > tgt_later_scaled {
            let extra_turn1 = tgt_turn1_scaled.saturating_sub(stay_per_turn_scaled);
            let saving_per_turn = stay_per_turn_scaled.saturating_sub(tgt_later_scaled);
            let additional_turns = ceil_div(extra_turn1, saving_per_turn);
            u64::try_from(1u128.saturating_add(additional_turns)).ok()
        } else {
            None
        };

        Some(CacheSwitchEstimate {
            current_model: current_model.to_owned(),
            target_model: target_model.to_owned(),
            stay_cost_micros,
            switch_cost_micros,
            is_worth_switching,
            break_even_turns,
        })
    }

    /// Routes a complete response through the ladder, pool, and quota tracker.
    pub async fn route_complete(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
    ) -> Result<RouteOutcome<String>, LlmError> {
        self.route_complete_bulk(req, author_family, false).await
    }

    /// Routes a complete response, enforcing `BillingClass::QuotaPack` bulk-wave denial when `is_bulk_wave` is true.
    pub async fn route_complete_bulk(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        is_bulk_wave: bool,
    ) -> Result<RouteOutcome<String>, LlmError> {
        let cancel = CancelToken::new();
        let outcome = self
            .route_inner(req, author_family, false, cancel, is_bulk_wave)
            .await?;
        let text = match outcome.value {
            RouteResult::Complete(t, _) => t,
            RouteResult::Stream(_, _) => {
                return Err(LlmError::TransportFailed {
                    detail: "unexpected stream variant for complete route".to_owned(),
                });
            }
        };
        Ok(RouteOutcome {
            value: text,
            usage: outcome.usage,
            provider: outcome.provider,
            model_id: outcome.model_id,
            account: outcome.account,
            attempts: outcome.attempts,
        })
    }

    /// Routes a stream response with cooperative cancellation and grammar checks.
    pub async fn route_stream(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        cancel: CancelToken,
    ) -> Result<RouteOutcome<Vec<StreamChunk>>, LlmError> {
        self.route_stream_bulk(req, author_family, cancel, false)
            .await
    }

    /// Routes a stream response, enforcing `BillingClass::QuotaPack` bulk-wave denial when `is_bulk_wave` is true.
    pub async fn route_stream_bulk(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        cancel: CancelToken,
        is_bulk_wave: bool,
    ) -> Result<RouteOutcome<Vec<StreamChunk>>, LlmError> {
        let outcome = self
            .route_inner(req, author_family, true, cancel, is_bulk_wave)
            .await?;
        let chunks = match outcome.value {
            RouteResult::Stream(c, _) => c,
            RouteResult::Complete(_, _) => {
                return Err(LlmError::TransportFailed {
                    detail: "unexpected complete variant for stream route".to_owned(),
                });
            }
        };
        Ok(RouteOutcome {
            value: chunks,
            usage: outcome.usage,
            provider: outcome.provider,
            model_id: outcome.model_id,
            account: outcome.account,
            attempts: outcome.attempts,
        })
    }

    /// Routes a live incremental stream with pre-first-byte failover and post-first-byte commitment.
    pub async fn route_stream_live(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        cancel: CancelToken,
    ) -> Result<RouteOutcome<mpsc::Receiver<Result<StreamChunk, LlmError>>>, LlmError> {
        self.route_stream_live_bulk(req, author_family, cancel, false)
            .await
    }

    /// Routes a live incremental stream with `BillingClass::QuotaPack` bulk-wave enforcement.
    pub async fn route_stream_live_bulk(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        cancel: CancelToken,
        is_bulk_wave: bool,
    ) -> Result<RouteOutcome<mpsc::Receiver<Result<StreamChunk, LlmError>>>, LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        let (gate, effective_intent, candidates) =
            self.resolve_sorted_candidates(&req, author_family)?;

        let mut last_root_error: Option<LlmError> = None;
        let mut attempts: u8 = 0;
        let mut wall_waited_ms: u64 = 0;
        let mut refreshed_accounts: HashSet<String> = HashSet::new();
        let mut quota_pack_exhausted = false;
        let mut spend_cap_tripped = false;

        'candidates: for candidate in &candidates {
            let is_free_local =
                candidate.is_local && candidate.billing_class == BillingClass::LocalFree;
            if spend_cap_tripped && !is_free_local {
                continue;
            }
            if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                set_root_error(
                    &mut last_root_error,
                    LlmError::RetryCapExceeded { attempts },
                );
                break;
            }
            if quota_pack_exhausted
                && !self.allow_paid_spillover
                && matches!(
                    candidate.billing_class,
                    BillingClass::MeteredPayg | BillingClass::ByokDirect
                )
            {
                continue;
            }
            if let Err(err) =
                crate::check_pack_bulk_admission(candidate.billing_class, is_bulk_wave)
            {
                set_root_error(&mut last_root_error, err);
                continue;
            }
            if has_dynamic_aggregator_suffix(&candidate.model_id)
                && !candidate.allow_dynamic_routing
            {
                set_root_error(
                    &mut last_root_error,
                    LlmError::DynamicAggregatorSuffixBlocked {
                        model_id: candidate.model_id.clone(),
                    },
                );
                continue;
            }
            let class = candidate.is_local.then_some(RuntimeClass::SupervisedAirgap);
            if let Err(err) =
                gate.check_remote_allowed(effective_intent, class, MeshPrivateScope::LocalOnly)
            {
                set_root_error(&mut last_root_error, err);
                continue;
            }

            if !self
                .handle_quota_decision(
                    &candidate.provider,
                    &mut wall_waited_ms,
                    &mut last_root_error,
                    &cancel,
                )
                .await?
                || !self
                    .handle_local_rate_limit(
                        &candidate.provider,
                        &mut wall_waited_ms,
                        &mut last_root_error,
                        &cancel,
                    )
                    .await?
            {
                continue;
            }

            let transport = if candidate.is_local {
                if let Some(local) = self.local_transport.as_deref() {
                    local
                } else if self.egress_tier == EgressTier::AirgapLocal
                    || effective_intent == ModelIntent::LocalPrivate
                {
                    set_root_error(&mut last_root_error, LlmError::AirgapBlocked);
                    continue;
                } else {
                    self.transport.as_ref()
                }
            } else {
                self.transport.as_ref()
            };

            let mut tried_accounts: HashSet<String> = HashSet::new();

            'rotations: for _rot in 0..MAX_POOL_ROTATIONS_PER_CANDIDATE {
                if cancel.is_cancelled() {
                    return Err(LlmError::StreamCancelled);
                }
                if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                    set_root_error(
                        &mut last_root_error,
                        LlmError::RetryCapExceeded { attempts },
                    );
                    break 'candidates;
                }

                let account_guard = match self
                    .pool
                    .select(&candidate.provider, candidate.strategy, req.prefix_hash)
                    .await
                {
                    Ok(acct) => acct,
                    Err(err) => {
                        set_root_error(&mut last_root_error, err);
                        break;
                    }
                };
                let account = account_guard.handle().clone();

                if !tried_accounts.insert(account.0.clone()) {
                    break;
                }

                let acct_quota_key = quota_key(&candidate.provider, &account);
                if !self
                    .handle_quota_decision(
                        &acct_quota_key,
                        &mut wall_waited_ms,
                        &mut last_root_error,
                        &cancel,
                    )
                    .await?
                    || !self
                        .handle_local_rate_limit(
                            &acct_quota_key,
                            &mut wall_waited_ms,
                            &mut last_root_error,
                            &cancel,
                        )
                        .await?
                {
                    continue;
                }

                let mut allow_same_account_retry = true;
                while allow_same_account_retry {
                    allow_same_account_retry = false;
                    if cancel.is_cancelled() {
                        return Err(LlmError::StreamCancelled);
                    }
                    if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                        set_root_error(
                            &mut last_root_error,
                            LlmError::RetryCapExceeded { attempts },
                        );
                        break 'candidates;
                    }

                    let mut candidate_req = req.clone();
                    candidate_req.model_id = candidate.model_id.clone();
                    let mut spend_guard = match self.reserve_spend_leg(
                        &req,
                        candidate,
                        &candidate_req,
                        is_free_local,
                        attempts,
                        &mut last_root_error,
                    ) {
                        Ok(g) => g,
                        Err(ReserveAction::BreakRotations) => {
                            spend_cap_tripped = true;
                            break 'rotations;
                        }
                        Err(ReserveAction::Fatal(err)) => return Err(err),
                    };
                    attempts = attempts.saturating_add(1);

                    let mut upstream_rx = match transport
                        .stream(&account, candidate_req.clone(), cancel.clone())
                        .await
                    {
                        Ok(rx) => rx,
                        Err(err) => {
                            drop(spend_guard);
                            match self
                                .handle_attempt_error(
                                    err,
                                    candidate,
                                    &account,
                                    &acct_quota_key,
                                    &mut refreshed_accounts,
                                    attempts,
                                    &mut quota_pack_exhausted,
                                    &mut last_root_error,
                                )
                                .await?
                            {
                                AttemptErrorAction::RetrySameAccount => {
                                    allow_same_account_retry = true;
                                }
                                AttemptErrorAction::BreakRotations => break 'rotations,
                                AttemptErrorAction::NextAccount => {}
                            }
                            continue;
                        }
                    };

                    let mut tracker = StreamCommitTracker::new();
                    let mut pre_commit_chunks: Vec<StreamChunk> = Vec::new();
                    let mut usage = LlmUsage {
                        input_tokens: 0,
                        cached_input_tokens: 0,
                        cache_creation_input_tokens: 0,
                        output_tokens: 0,
                        cache_miss_reason: None,
                        estimated_usd_micros: 0,
                    };
                    let mut prev_seq: Option<u64> = None;
                    let mut pre_commit_err: Option<LlmError> = None;

                    let commit_chunk = loop {
                        match upstream_rx.recv().await {
                            Some(Ok(chunk)) => {
                                if let Some(prev) = prev_seq
                                    && chunk.seq <= prev
                                {
                                    pre_commit_err = Some(LlmError::TransportFailed {
                                        detail: "non-monotonic stream chunk sequence".to_owned(),
                                    });
                                    break None;
                                }
                                prev_seq = Some(chunk.seq);
                                if let Some(ref u) = chunk.usage {
                                    crate::sse::merge_stream_usage(&mut usage, u);
                                }
                                tracker.observe_chunk(&chunk);
                                if tracker.is_committed() || chunk.done {
                                    break Some(chunk);
                                }
                                if pre_commit_chunks.len() >= MAX_PRE_COMMIT_META_CHUNKS {
                                    pre_commit_err = Some(LlmError::TransportFailed {
                                        detail: "too many metadata-only chunks before first byte"
                                            .to_owned(),
                                    });
                                    break None;
                                }
                                pre_commit_chunks.push(chunk);
                            }
                            Some(Err(err)) => {
                                pre_commit_err = Some(err);
                                break None;
                            }
                            None => {
                                pre_commit_err = Some(LlmError::TransportFailed {
                                    detail: "stream closed before first byte".to_owned(),
                                });
                                break None;
                            }
                        }
                    };

                    if let Some(first_commit_chunk) = commit_chunk {
                        self.record_cache_attribution(
                            &req,
                            &candidate.provider,
                            &account,
                            &mut usage,
                        );
                        let initial_usage = usage.clone();
                        let (out_tx, out_rx) = mpsc::channel::<Result<StreamChunk, LlmError>>(64);
                        let catalog = Arc::clone(&self.catalog);
                        let pool = Arc::clone(&self.pool);
                        let quota = Arc::clone(&self.quota);
                        let now_ns_fn = Arc::clone(&self.now_ns_fn);
                        let provider_owned = candidate.provider.clone();
                        let model_id_owned = candidate.model_id.clone();
                        let acct_quota_key_owned = acct_quota_key.clone();
                        let account_owned = account.clone();
                        let messages_json_len = candidate_req.messages_json.len();
                        let is_free_local_owned = is_free_local;
                        if tracker.is_committed() {
                            spend_guard.mark_output();
                        }
                        let mut task_spend_guard = Some(spend_guard);

                        tokio::spawn(async move {
                            let _hold_account = account_guard;
                            let mut saw_done = first_commit_chunk.done;
                            let mut downstream_closed = false;
                            let mut stream_err: Option<LlmError> = None;

                            for meta in pre_commit_chunks {
                                if out_tx.send(Ok(meta)).await.is_err() {
                                    downstream_closed = true;
                                    break;
                                }
                            }
                            if !downstream_closed
                                && out_tx.send(Ok(first_commit_chunk)).await.is_err()
                            {
                                downstream_closed = true;
                            }

                            if !saw_done && !downstream_closed {
                                while let Some(item) = upstream_rx.recv().await {
                                    match item {
                                        Ok(chunk) => {
                                            if saw_done {
                                                stream_err = Some(LlmError::TransportFailed {
                                                    detail:
                                                        "stream chunk received after done marker"
                                                            .to_owned(),
                                                });
                                                break;
                                            }
                                            if let Some(prev) = prev_seq
                                                && chunk.seq <= prev
                                            {
                                                stream_err = Some(LlmError::TransportFailed {
                                                    detail: "non-monotonic stream chunk sequence"
                                                        .to_owned(),
                                                });
                                                break;
                                            }
                                            prev_seq = Some(chunk.seq);
                                            saw_done = chunk.done;
                                            if let Some(ref u) = chunk.usage {
                                                crate::sse::merge_stream_usage(&mut usage, u);
                                            }
                                            tracker.observe_chunk(&chunk);
                                            if tracker.is_committed()
                                                && let Some(guard) = task_spend_guard.as_mut()
                                            {
                                                guard.mark_output();
                                            }
                                            if out_tx.send(Ok(chunk)).await.is_err() {
                                                downstream_closed = true;
                                                break;
                                            }
                                        }
                                        Err(err) => {
                                            stream_err = Some(err);
                                            break;
                                        }
                                    }
                                }
                            }

                            let now_ns = (now_ns_fn)();
                            if stream_err.is_none() && saw_done && !downstream_closed {
                                let (settled_micros, was_estimated) = if is_free_local_owned {
                                    (0, false)
                                } else {
                                    let est = usage.estimated_usd_micros == 0;
                                    if est {
                                        usage.estimated_usd_micros =
                                            estimate_cost_micros_for_provider(
                                                catalog.as_ref(),
                                                &provider_owned,
                                                &model_id_owned,
                                                usage.input_tokens,
                                                usage.cached_input_tokens,
                                                usage.cache_creation_input_tokens,
                                                usage.output_tokens,
                                            );
                                    }
                                    (usage.estimated_usd_micros, est)
                                };
                                if let Some(guard) = task_spend_guard.take() {
                                    let _ = guard.settle(settled_micros, was_estimated, now_ns);
                                }
                                let total_tokens = u64::from(usage.input_tokens)
                                    .saturating_add(u64::from(usage.output_tokens));
                                quota.charge_local_tokens_at(&provider_owned, total_tokens, now_ns);
                                quota.charge_local_tokens_at(
                                    &acct_quota_key_owned,
                                    total_tokens,
                                    now_ns,
                                );
                                apply_soft_cap_hysteresis(
                                    pool.as_ref(),
                                    quota.as_ref(),
                                    &account_owned,
                                    &acct_quota_key_owned,
                                    now_ns,
                                );
                                let _ = pool.report_status(&account_owned, 200, None).await;
                            } else {
                                settle_partial_stream_usage_and_spend(
                                    catalog.as_ref(),
                                    quota.as_ref(),
                                    &provider_owned,
                                    &acct_quota_key_owned,
                                    &model_id_owned,
                                    messages_json_len,
                                    is_free_local_owned,
                                    &tracker,
                                    &mut usage,
                                    &mut task_spend_guard,
                                    now_ns,
                                );
                            }

                            if let Some(err) = stream_err {
                                let _ = out_tx.send(Err(err)).await;
                            }
                            drop(out_tx);
                        });

                        return Ok(RouteOutcome {
                            value: out_rx,
                            usage: initial_usage,
                            provider: candidate.provider.clone(),
                            model_id: candidate.model_id.clone(),
                            account,
                            attempts,
                        });
                    }

                    drop(spend_guard);
                    if let Some(err) = pre_commit_err {
                        match self
                            .handle_attempt_error(
                                err,
                                candidate,
                                &account,
                                &acct_quota_key,
                                &mut refreshed_accounts,
                                attempts,
                                &mut quota_pack_exhausted,
                                &mut last_root_error,
                            )
                            .await?
                        {
                            AttemptErrorAction::RetrySameAccount => {
                                allow_same_account_retry = true;
                            }
                            AttemptErrorAction::BreakRotations => break 'rotations,
                            AttemptErrorAction::NextAccount => {}
                        }
                    }
                }
            }
        }

        Err(last_root_error.unwrap_or(LlmError::NoEligibleCandidate {
            intent: effective_intent,
        }))
    }

    fn resolve_sorted_candidates(
        &self,
        req: &LlmRequest,
        author_family: Option<&str>,
    ) -> Result<(AirgapLlmGate, ModelIntent, Vec<RouteCandidate>), LlmError> {
        let gate = AirgapLlmGate::new(self.egress_tier);
        let effective_intent = gate.route_intent(req.intent);
        let inferred_family = author_family
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                if req.intent == ModelIntent::Verify {
                    crate::StaticModelCatalog::new().family_for_model(&req.model_id)
                } else {
                    None
                }
            });
        let mut candidates = self
            .ladder
            .resolve(req.intent, self.egress_tier, inferred_family)?;
        let has_local = candidates.iter().any(|c| c.is_local);
        let any_local_offload = has_local
            && candidates.iter().any(|c| {
                !c.is_local
                    && self
                        .backpressure
                        .should_route_intent_locally(&c.provider, effective_intent)
            });
        candidates.sort_by_key(|c| {
            if c.is_local {
                u8::from(!any_local_offload)
            } else {
                match self.backpressure.state_of(&c.provider) {
                    srx_proto::QuotaBackpressureState::Red => 3,
                    srx_proto::QuotaBackpressureState::Amber if any_local_offload => 2,
                    _ => 1,
                }
            }
        });
        Ok((gate, effective_intent, candidates))
    }

    fn reserve_spend_leg(
        &self,
        req: &LlmRequest,
        candidate: &RouteCandidate,
        candidate_req: &LlmRequest,
        is_free_local: bool,
        attempts: u8,
        last_root_error: &mut Option<LlmError>,
    ) -> Result<SpendReservationGuard, ReserveAction> {
        let req_id_hex = hex_lower_bytes(&req.idempotency_key.0);
        let now_ns = (self.now_ns_fn)();
        let leg_id = spend_leg_id(&req_id_hex, attempts.saturating_add(1), now_ns);

        if is_free_local {
            let (lease_id, target_id) = match self.spend_lease.as_ref() {
                Some(ledger) => (
                    ledger.lease().lease_id.as_str(),
                    format!("spend-lease:{}", ledger.lease().lease_id),
                ),
                None => (
                    "unleased-local",
                    format!("local:{}:{}", candidate.provider, candidate.model_id),
                ),
            };
            let expires_ns = now_ns.saturating_add(DEFAULT_SPEND_RESERVATION_TTL_NS);
            return SpendReservationGuard::reserve_direct(
                Arc::clone(&self.spend_sink),
                &leg_id,
                lease_id,
                &req_id_hex,
                &target_id,
                0,
                expires_ns,
                now_ns,
            )
            .map_err(ReserveAction::Fatal);
        }

        if let Some(ledger) = self.spend_lease.as_ref() {
            let est_micros = match estimate_max_request_cost_micros(
                self.catalog.as_ref(),
                &candidate.provider,
                &candidate.model_id,
                candidate_req.messages_json.len(),
                candidate_req.max_output_tokens,
            ) {
                Ok(v) => v,
                Err(err) => {
                    if req.intent == ModelIntent::Verify || !ledger.allow_local_fallback() {
                        return Err(ReserveAction::Fatal(err));
                    }
                    set_root_error(last_root_error, err);
                    return Err(ReserveAction::BreakRotations);
                }
            };
            let target_id = format!("spend-lease:{}", ledger.lease().lease_id);
            return match ledger.reserve_with_fallback_sink(
                &leg_id,
                &req_id_hex,
                &target_id,
                est_micros,
                now_ns,
                &self.spend_sink,
            ) {
                Ok(guard) => Ok(guard),
                Err(
                    err
                    @ (LlmError::SpendLeaseExceeded { .. } | LlmError::SpendLeaseExpired { .. }),
                ) => {
                    if req.intent == ModelIntent::Verify || !ledger.allow_local_fallback() {
                        return Err(ReserveAction::Fatal(err));
                    }
                    set_root_error(last_root_error, err);
                    Err(ReserveAction::BreakRotations)
                }
                Err(other) => Err(ReserveAction::Fatal(other)),
            };
        }

        let est_micros = estimate_max_request_cost_micros(
            self.catalog.as_ref(),
            &candidate.provider,
            &candidate.model_id,
            candidate_req.messages_json.len(),
            candidate_req.max_output_tokens,
        )
        .unwrap_or(0);
        let target_id = format!("provider:{}:{}", candidate.provider, candidate.model_id);
        let expires_ns = now_ns.saturating_add(DEFAULT_SPEND_RESERVATION_TTL_NS);
        SpendReservationGuard::reserve_direct(
            Arc::clone(&self.spend_sink),
            &leg_id,
            "unleased",
            &req_id_hex,
            &target_id,
            est_micros,
            expires_ns,
            now_ns,
        )
        .map_err(ReserveAction::Fatal)
    }

    #[allow(clippy::too_many_arguments)]
    async fn handle_attempt_error(
        &self,
        err: LlmError,
        candidate: &RouteCandidate,
        account: &AccountHandle,
        acct_quota_key: &str,
        refreshed_accounts: &mut HashSet<String>,
        attempts: u8,
        quota_pack_exhausted: &mut bool,
        last_root_error: &mut Option<LlmError>,
    ) -> Result<AttemptErrorAction, LlmError> {
        match err {
            err @ (LlmError::GrammarRejected | LlmError::StreamCancelled) => Err(err),
            LlmError::PermissionDenied { status: 401 } => {
                let _ = self.pool.report_status(account, 401, None).await;
                if refreshed_accounts.insert(account.0.clone())
                    && self.pool.refresh_once(account).await.is_ok()
                    && attempts < MAX_ROUTE_ATTEMPTS as u8
                {
                    return Ok(AttemptErrorAction::RetrySameAccount);
                }
                set_root_error(last_root_error, LlmError::PermissionDenied { status: 401 });
                Ok(AttemptErrorAction::NextAccount)
            }
            LlmError::PermissionDenied { status: 403 } => {
                let _ = self.pool.report_status(account, 403, None).await;
                set_root_error(last_root_error, LlmError::PermissionDenied { status: 403 });
                Ok(AttemptErrorAction::NextAccount)
            }
            LlmError::BillingExhausted => {
                let _ = self.pool.report_status(account, 402, None).await;
                set_root_error(last_root_error, LlmError::BillingExhausted);
                Ok(AttemptErrorAction::NextAccount)
            }
            LlmError::QuotaWindowExhausted {
                window,
                reset_at_ns,
            } => {
                let now_ns = (self.now_ns_fn)();
                let reset_after_ms = ((reset_at_ns.saturating_sub(now_ns).max(1) as u128)
                    .div_ceil(1_000_000))
                .min(u128::from(u64::MAX)) as u64;
                let _ = self
                    .pool
                    .report_quota_window_exhausted(account, window, reset_after_ms)
                    .await;
                if candidate.billing_class == BillingClass::QuotaPack {
                    *quota_pack_exhausted = true;
                }
                set_root_error(
                    last_root_error,
                    LlmError::QuotaWindowExhausted {
                        window,
                        reset_at_ns,
                    },
                );
                Ok(AttemptErrorAction::NextAccount)
            }
            LlmError::RateLimited { retry_after_ms } => {
                let _ = self
                    .pool
                    .report_status(account, 429, Some(retry_after_ms))
                    .await;
                self.quota
                    .record_retry_after(acct_quota_key, retry_after_ms);
                set_root_error(last_root_error, LlmError::RateLimited { retry_after_ms });
                Ok(AttemptErrorAction::NextAccount)
            }
            LlmError::AirgapBlocked => {
                set_root_error(last_root_error, LlmError::AirgapBlocked);
                Ok(AttemptErrorAction::BreakRotations)
            }
            err @ LlmError::RouteAttestationInvalid { .. } => Err(err),
            other => {
                set_root_error(last_root_error, other);
                Ok(AttemptErrorAction::NextAccount)
            }
        }
    }

    async fn route_inner(
        &self,
        req: LlmRequest,
        author_family: Option<&str>,
        is_stream: bool,
        cancel: CancelToken,
        is_bulk_wave: bool,
    ) -> Result<RouteOutcome<RouteResult>, LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        let (gate, effective_intent, candidates) =
            self.resolve_sorted_candidates(&req, author_family)?;

        let mut last_root_error: Option<LlmError> = None;
        let mut attempts: u8 = 0;
        let mut wall_waited_ms: u64 = 0;
        let mut refreshed_accounts: HashSet<String> = HashSet::new();
        let mut quota_pack_exhausted = false;
        let mut spend_cap_tripped = false;

        'candidates: for candidate in &candidates {
            let is_free_local =
                candidate.is_local && candidate.billing_class == BillingClass::LocalFree;
            if spend_cap_tripped && !is_free_local {
                continue;
            }
            if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                set_root_error(
                    &mut last_root_error,
                    LlmError::RetryCapExceeded { attempts },
                );
                break;
            }
            if quota_pack_exhausted
                && !self.allow_paid_spillover
                && matches!(
                    candidate.billing_class,
                    BillingClass::MeteredPayg | BillingClass::ByokDirect
                )
            {
                continue;
            }
            if let Err(err) =
                crate::check_pack_bulk_admission(candidate.billing_class, is_bulk_wave)
            {
                set_root_error(&mut last_root_error, err);
                continue;
            }
            if has_dynamic_aggregator_suffix(&candidate.model_id)
                && !candidate.allow_dynamic_routing
            {
                set_root_error(
                    &mut last_root_error,
                    LlmError::DynamicAggregatorSuffixBlocked {
                        model_id: candidate.model_id.clone(),
                    },
                );
                continue;
            }
            let class = candidate.is_local.then_some(RuntimeClass::SupervisedAirgap);
            if let Err(err) =
                gate.check_remote_allowed(effective_intent, class, MeshPrivateScope::LocalOnly)
            {
                set_root_error(&mut last_root_error, err);
                continue;
            }

            if !self
                .handle_quota_decision(
                    &candidate.provider,
                    &mut wall_waited_ms,
                    &mut last_root_error,
                    &cancel,
                )
                .await?
                || !self
                    .handle_local_rate_limit(
                        &candidate.provider,
                        &mut wall_waited_ms,
                        &mut last_root_error,
                        &cancel,
                    )
                    .await?
            {
                continue;
            }

            let transport = if candidate.is_local {
                if let Some(local) = self.local_transport.as_deref() {
                    local
                } else if self.egress_tier == EgressTier::AirgapLocal
                    || effective_intent == ModelIntent::LocalPrivate
                {
                    set_root_error(&mut last_root_error, LlmError::AirgapBlocked);
                    continue;
                } else {
                    self.transport.as_ref()
                }
            } else {
                self.transport.as_ref()
            };

            let mut tried_accounts: HashSet<String> = HashSet::new();

            'rotations: for _rot in 0..MAX_POOL_ROTATIONS_PER_CANDIDATE {
                if cancel.is_cancelled() {
                    return Err(LlmError::StreamCancelled);
                }
                if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                    set_root_error(
                        &mut last_root_error,
                        LlmError::RetryCapExceeded { attempts },
                    );
                    break 'candidates;
                }

                let account_guard = match self
                    .pool
                    .select(&candidate.provider, candidate.strategy, req.prefix_hash)
                    .await
                {
                    Ok(acct) => acct,
                    Err(err) => {
                        set_root_error(&mut last_root_error, err);
                        break;
                    }
                };
                let account = account_guard.handle().clone();

                if !tried_accounts.insert(account.0.clone()) {
                    // Pool handed back an account already tried in this candidate loop.
                    break;
                }

                let acct_quota_key = quota_key(&candidate.provider, &account);
                if !self
                    .handle_quota_decision(
                        &acct_quota_key,
                        &mut wall_waited_ms,
                        &mut last_root_error,
                        &cancel,
                    )
                    .await?
                    || !self
                        .handle_local_rate_limit(
                            &acct_quota_key,
                            &mut wall_waited_ms,
                            &mut last_root_error,
                            &cancel,
                        )
                        .await?
                {
                    continue;
                }

                let mut allow_same_account_retry = true;
                while allow_same_account_retry {
                    allow_same_account_retry = false;
                    if cancel.is_cancelled() {
                        return Err(LlmError::StreamCancelled);
                    }
                    if attempts >= MAX_ROUTE_ATTEMPTS as u8 {
                        set_root_error(
                            &mut last_root_error,
                            LlmError::RetryCapExceeded { attempts },
                        );
                        break 'candidates;
                    }

                    let mut candidate_req = req.clone();
                    candidate_req.model_id = candidate.model_id.clone();
                    let mut spend_guard = match self.reserve_spend_leg(
                        &req,
                        candidate,
                        &candidate_req,
                        is_free_local,
                        attempts,
                        &mut last_root_error,
                    ) {
                        Ok(guard) => Some(guard),
                        Err(ReserveAction::BreakRotations) => {
                            spend_cap_tripped = true;
                            break 'rotations;
                        }
                        Err(ReserveAction::Fatal(err)) => return Err(err),
                    };
                    attempts = attempts.saturating_add(1);

                    let call_result = if is_stream {
                        match transport
                            .stream(&account, candidate_req.clone(), cancel.clone())
                            .await
                        {
                            Ok(mut rx) => {
                                let mut chunks = Vec::new();
                                let mut tracker = StreamCommitTracker::new();
                                let mut usage = LlmUsage {
                                    input_tokens: 0,
                                    cached_input_tokens: 0,
                                    cache_creation_input_tokens: 0,
                                    output_tokens: 0,
                                    cache_miss_reason: None,
                                    estimated_usd_micros: 0,
                                };
                                let mut stream_err = None;
                                while let Some(item) = rx.recv().await {
                                    match item {
                                        Ok(chunk) => {
                                            if let Some(u) = chunk.usage.clone() {
                                                crate::sse::merge_stream_usage(&mut usage, &u);
                                            }
                                            tracker.observe_chunk(&chunk);
                                            if tracker.is_committed()
                                                && let Some(guard) = spend_guard.as_mut()
                                            {
                                                guard.mark_output();
                                            }
                                            chunks.push(chunk);
                                        }
                                        Err(e) => {
                                            stream_err = Some(e);
                                            break;
                                        }
                                    }
                                }
                                match stream_err {
                                    Some(e) if !tracker.can_failover() => {
                                        settle_partial_stream_usage_and_spend(
                                            self.catalog.as_ref(),
                                            self.quota.as_ref(),
                                            &candidate.provider,
                                            &acct_quota_key,
                                            &candidate.model_id,
                                            candidate_req.messages_json.len(),
                                            is_free_local,
                                            &tracker,
                                            &mut usage,
                                            &mut spend_guard,
                                            (self.now_ns_fn)(),
                                        );
                                        return Err(e);
                                    }
                                    Some(e) => Err(e),
                                    None => Ok(RouteResult::Stream(chunks, usage)),
                                }
                            }
                            Err(e) => Err(e),
                        }
                    } else {
                        transport
                            .complete(&account, candidate_req.clone())
                            .await
                            .map(|(text, usage)| RouteResult::Complete(text, usage))
                    };

                    match call_result {
                        Ok(payload) => {
                            let mut usage = match &payload {
                                RouteResult::Complete(_, u) => u.clone(),
                                RouteResult::Stream(_, u) => u.clone(),
                            };
                            let (settled_micros, was_estimated) = if is_free_local {
                                (0, false)
                            } else {
                                let est = usage.estimated_usd_micros == 0;
                                if est {
                                    usage.estimated_usd_micros = estimate_cost_micros_for_provider(
                                        self.catalog.as_ref(),
                                        &candidate.provider,
                                        &candidate.model_id,
                                        usage.input_tokens,
                                        usage.cached_input_tokens,
                                        usage.cache_creation_input_tokens,
                                        usage.output_tokens,
                                    );
                                }
                                (usage.estimated_usd_micros, est)
                            };
                            if let Some(guard) = spend_guard.take() {
                                guard.settle(settled_micros, was_estimated, (self.now_ns_fn)())?;
                            }
                            let now_ns = (self.now_ns_fn)();
                            let total_tokens = u64::from(usage.input_tokens)
                                .saturating_add(u64::from(usage.output_tokens));
                            self.quota.charge_local_tokens_at(
                                &candidate.provider,
                                total_tokens,
                                now_ns,
                            );
                            self.quota.charge_local_tokens_at(
                                &acct_quota_key,
                                total_tokens,
                                now_ns,
                            );
                            apply_soft_cap_hysteresis(
                                self.pool.as_ref(),
                                self.quota.as_ref(),
                                &account,
                                &acct_quota_key,
                                now_ns,
                            );
                            match &payload {
                                RouteResult::Complete(text, _) => {
                                    GrammarValidator::validate(&candidate_req.grammar, text)?;
                                }
                                RouteResult::Stream(chunks, _) => {
                                    let combined = concat_monotonic_chunks(chunks)?;
                                    GrammarValidator::validate(&candidate_req.grammar, &combined)?;
                                }
                            }

                            let _ = self.pool.report_status(&account, 200, None).await;
                            self.record_cache_attribution(
                                &req,
                                &candidate.provider,
                                &account,
                                &mut usage,
                            );

                            return Ok(RouteOutcome {
                                value: payload,
                                usage,
                                provider: candidate.provider.clone(),
                                model_id: candidate.model_id.clone(),
                                account,
                                attempts,
                            });
                        }
                        Err(err @ (LlmError::GrammarRejected | LlmError::StreamCancelled)) => {
                            return Err(err);
                        }
                        Err(LlmError::PermissionDenied { status: 401 }) => {
                            let _ = self.pool.report_status(&account, 401, None).await;
                            if refreshed_accounts.insert(account.0.clone())
                                && self.pool.refresh_once(&account).await.is_ok()
                                && attempts < MAX_ROUTE_ATTEMPTS as u8
                            {
                                allow_same_account_retry = true;
                                continue;
                            }
                            set_root_error(
                                &mut last_root_error,
                                LlmError::PermissionDenied { status: 401 },
                            );
                        }
                        Err(LlmError::PermissionDenied { status: 403 }) => {
                            let _ = self.pool.report_status(&account, 403, None).await;
                            set_root_error(
                                &mut last_root_error,
                                LlmError::PermissionDenied { status: 403 },
                            );
                        }
                        Err(LlmError::BillingExhausted) => {
                            let _ = self.pool.report_status(&account, 402, None).await;
                            set_root_error(&mut last_root_error, LlmError::BillingExhausted);
                        }
                        Err(LlmError::QuotaWindowExhausted {
                            window,
                            reset_at_ns,
                        }) => {
                            let now_ns = (self.now_ns_fn)();
                            let reset_after_ms =
                                ((reset_at_ns.saturating_sub(now_ns).max(1) as u128)
                                    .div_ceil(1_000_000))
                                .min(u128::from(u64::MAX)) as u64;
                            let _ = self
                                .pool
                                .report_quota_window_exhausted(&account, window, reset_after_ms)
                                .await;
                            if candidate.billing_class == BillingClass::QuotaPack {
                                quota_pack_exhausted = true;
                            }
                            set_root_error(
                                &mut last_root_error,
                                LlmError::QuotaWindowExhausted {
                                    window,
                                    reset_at_ns,
                                },
                            );
                        }
                        Err(LlmError::RateLimited { retry_after_ms }) => {
                            let _ = self
                                .pool
                                .report_status(&account, 429, Some(retry_after_ms))
                                .await;
                            self.quota
                                .record_retry_after(&acct_quota_key, retry_after_ms);
                            set_root_error(
                                &mut last_root_error,
                                LlmError::RateLimited { retry_after_ms },
                            );
                        }
                        Err(LlmError::AirgapBlocked) => {
                            set_root_error(&mut last_root_error, LlmError::AirgapBlocked);
                            break;
                        }
                        Err(err @ LlmError::RouteAttestationInvalid { .. }) => {
                            return Err(err);
                        }
                        Err(other) => {
                            set_root_error(&mut last_root_error, other);
                        }
                    }
                }
            }
        }

        Err(last_root_error.unwrap_or(LlmError::NoEligibleCandidate {
            intent: effective_intent,
        }))
    }

    async fn handle_local_rate_limit(
        &self,
        key: &str,
        wall_waited_ms: &mut u64,
        last_root_error: &mut Option<LlmError>,
        cancel: &CancelToken,
    ) -> Result<bool, LlmError> {
        match self
            .quota
            .admit_local_rate_limit_at(key, (self.now_ns_fn)())
        {
            QuotaDecision::Allow => Ok(true),
            QuotaDecision::Pause { wait_ms, .. } => {
                if wall_waited_ms.saturating_add(wait_ms) > MAX_RETRY_WALL_MS {
                    set_root_error(
                        last_root_error,
                        LlmError::RateLimited {
                            retry_after_ms: wait_ms,
                        },
                    );
                    return Ok(false);
                }
                if wait_ms > 0 {
                    tokio::select! {
                        _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
                        _ = tokio::time::sleep(Duration::from_millis(wait_ms)) => {}
                    }
                    *wall_waited_ms = wall_waited_ms.saturating_add(wait_ms);
                }
                match self
                    .quota
                    .admit_local_rate_limit_at(key, (self.now_ns_fn)())
                {
                    QuotaDecision::Allow => Ok(true),
                    QuotaDecision::Pause { wait_ms: retry, .. } => {
                        set_root_error(
                            last_root_error,
                            LlmError::RateLimited {
                                retry_after_ms: retry,
                            },
                        );
                        Ok(false)
                    }
                    QuotaDecision::Fallback { wait_ms: retry, .. } => {
                        set_root_error(
                            last_root_error,
                            LlmError::RateLimited {
                                retry_after_ms: retry.unwrap_or(0),
                            },
                        );
                        Ok(false)
                    }
                }
            }
            QuotaDecision::Fallback { wait_ms, .. } => {
                set_root_error(
                    last_root_error,
                    LlmError::RateLimited {
                        retry_after_ms: wait_ms.unwrap_or(0),
                    },
                );
                Ok(false)
            }
        }
    }

    async fn handle_quota_decision(
        &self,
        key: &str,
        wall_waited_ms: &mut u64,
        last_root_error: &mut Option<LlmError>,
        cancel: &CancelToken,
    ) -> Result<bool, LlmError> {
        match self.quota.evaluate(key) {
            QuotaDecision::Allow => Ok(true),
            QuotaDecision::Pause { wait_ms, .. } => {
                if wall_waited_ms.saturating_add(wait_ms) > MAX_RETRY_WALL_MS {
                    set_root_error(
                        last_root_error,
                        LlmError::RateLimited {
                            retry_after_ms: wait_ms,
                        },
                    );
                    return Ok(false);
                }
                if wait_ms > 0 {
                    tokio::select! {
                        _ = cancel.cancelled() => return Err(LlmError::StreamCancelled),
                        _ = tokio::time::sleep(Duration::from_millis(wait_ms)) => {}
                    }
                    *wall_waited_ms = wall_waited_ms.saturating_add(wait_ms);
                }
                Ok(true)
            }
            QuotaDecision::Fallback { wait_ms, .. } => {
                set_root_error(
                    last_root_error,
                    LlmError::RateLimited {
                        retry_after_ms: wait_ms.unwrap_or(0),
                    },
                );
                Ok(false)
            }
        }
    }

    fn record_cache_attribution(
        &self,
        req: &LlmRequest,
        provider: &str,
        account: &AccountHandle,
        usage: &mut LlmUsage,
    ) {
        let now_ns = (self.now_ns_fn)();
        let mut table = self.affinity.lock().unwrap_or_else(|e| e.into_inner());
        let prev = table.get(&req.session.0).cloned();

        let reason = if req.cache_retention == CacheRetention::None {
            Some(CacheMissReason::CacheRetentionNone)
        } else if let Some(prev_entry) = &prev {
            if prev_entry.prefix_hash != req.prefix_hash {
                Some(CacheMissReason::PrefixChanged)
            } else if prev_entry.provider != provider || prev_entry.account != *account {
                Some(CacheMissReason::AccountRotated)
            } else if now_ns.saturating_sub(prev_entry.last_used_ns) >= self.cache_ttl_ns {
                Some(CacheMissReason::TtlExpired)
            } else if usage.input_tokens > 0 && usage.cached_input_tokens == 0 {
                Some(CacheMissReason::ProviderEvicted)
            } else {
                usage.cache_miss_reason
            }
        } else {
            usage.cache_miss_reason
        };
        usage.cache_miss_reason = reason;

        // Transient CacheRetention::None calls must not overwrite warm-cache affinity.
        if req.cache_retention == CacheRetention::None {
            return;
        }

        if !table.contains_key(&req.session.0) {
            while table.len() >= MAX_TRACKED_SESSIONS {
                let oldest = table
                    .iter()
                    .min_by_key(|(sid, entry)| (entry.last_used_ns, *sid))
                    .map(|(sid, _)| *sid);
                let Some(evict_id) = oldest else {
                    break;
                };
                table.remove(&evict_id);
            }
        }
        table.insert(
            req.session.0,
            SessionAffinity {
                prefix_hash: req.prefix_hash,
                provider: provider.to_owned(),
                account: account.clone(),
                last_used_ns: now_ns,
            },
        );
    }
}

/// Estimates request cost in micro-USD with integer ceiling division.
pub fn estimate_cost_micros(
    catalog: &dyn ModelCatalog,
    model_id: &str,
    input_tokens: u32,
    cached_input_tokens: u32,
    output_tokens: u32,
) -> u64 {
    estimate_cost_micros_with_cache_write(
        catalog,
        model_id,
        input_tokens,
        cached_input_tokens,
        0,
        output_tokens,
    )
}

/// Estimates request cost in micro-USD including cache-write surcharge (`1.25x`).
///
/// Handles both OpenAI-style inclusive `input_tokens` (`cached + write <= input`) and
/// Anthropic-style exclusive `input_tokens` when `cached + write > input`.
pub fn estimate_cost_micros_with_cache_write(
    catalog: &dyn ModelCatalog,
    model_id: &str,
    input_tokens: u32,
    cached_input_tokens: u32,
    cache_creation_input_tokens: u32,
    output_tokens: u32,
) -> u64 {
    compute_cost_micros_with_semantics(
        catalog,
        model_id,
        input_tokens,
        cached_input_tokens,
        cache_creation_input_tokens,
        output_tokens,
        false,
    )
}

/// Estimates request cost in micro-USD using provider-specific `input_tokens` semantics.
///
/// Anthropic and AWS Bedrock Converse report `input_tokens` exclusively of cached read
/// and cache write tokens, even when `cached + write <= input`.
pub fn estimate_cost_micros_for_provider(
    catalog: &dyn ModelCatalog,
    provider: &str,
    model_id: &str,
    input_tokens: u32,
    cached_input_tokens: u32,
    cache_creation_input_tokens: u32,
    output_tokens: u32,
) -> u64 {
    let exclusive_input = provider.eq_ignore_ascii_case("anthropic")
        || provider.eq_ignore_ascii_case("amazon-bedrock")
        || provider.eq_ignore_ascii_case("bedrock");
    compute_cost_micros_with_semantics(
        catalog,
        model_id,
        input_tokens,
        cached_input_tokens,
        cache_creation_input_tokens,
        output_tokens,
        exclusive_input,
    )
}

fn compute_cost_micros_with_semantics(
    catalog: &dyn ModelCatalog,
    model_id: &str,
    input_tokens: u32,
    cached_input_tokens: u32,
    cache_creation_input_tokens: u32,
    output_tokens: u32,
    exclusive_input: bool,
) -> u64 {
    let Some((in_price, out_price)) = catalog.price_micros_per_mtok(model_id) else {
        return 0;
    };
    if in_price == 0 && out_price == 0 {
        return 0;
    }
    let total_cache =
        u64::from(cached_input_tokens).saturating_add(u64::from(cache_creation_input_tokens));
    let (uncached, cached, write) = if exclusive_input || total_cache > u64::from(input_tokens) {
        (
            u128::from(input_tokens),
            u128::from(cached_input_tokens),
            u128::from(cache_creation_input_tokens),
        )
    } else {
        let c = u128::from(cached_input_tokens);
        let w = u128::from(cache_creation_input_tokens);
        let u = u128::from(input_tokens).saturating_sub(c.saturating_add(w));
        (u, c, w)
    };
    let in_p = u128::from(in_price);
    let out_p = u128::from(out_price);
    let scaled = cached
        .saturating_mul(in_p)
        .saturating_mul(u128::from(DEFAULT_CACHED_INPUT_DISCOUNT_BPS))
        .saturating_add(
            write
                .saturating_mul(in_p)
                .saturating_mul(u128::from(DEFAULT_CACHE_WRITE_SURCHARGE_BPS)),
        )
        .saturating_add(uncached.saturating_mul(in_p).saturating_mul(10_000))
        .saturating_add(
            u128::from(output_tokens)
                .saturating_mul(out_p)
                .saturating_mul(10_000),
        );
    let micros = ceil_scaled_to_micros(scaled);
    micros.min(u128::from(u64::MAX)) as u64
}

fn concat_monotonic_chunks(chunks: &[StreamChunk]) -> Result<String, LlmError> {
    let mut prev_seq: Option<u64> = None;
    let mut saw_done = false;
    let mut out = String::new();
    for chunk in chunks {
        if saw_done {
            return Err(LlmError::TransportFailed {
                detail: "stream chunk received after done marker".to_owned(),
            });
        }
        if let Some(prev) = prev_seq
            && chunk.seq <= prev
        {
            return Err(LlmError::TransportFailed {
                detail: "non-monotonic stream chunk sequence".to_owned(),
            });
        }
        prev_seq = Some(chunk.seq);
        saw_done = chunk.done;
        out.push_str(&chunk.text_delta);
    }
    Ok(out)
}

fn error_rank(err: &LlmError) -> u8 {
    match err {
        LlmError::AirgapBlocked | LlmError::RouteAttestationInvalid { .. } => 5,
        LlmError::BillingExhausted => 4,
        LlmError::PermissionDenied { .. } => 3,
        LlmError::RateLimited { .. } => 2,
        LlmError::PoolExhausted { .. } => 0,
        _ => 1,
    }
}

fn set_root_error(slot: &mut Option<LlmError>, next: LlmError) {
    if let Some(existing) = slot.as_ref()
        && error_rank(existing) >= error_rank(&next)
    {
        return;
    }
    *slot = Some(next);
}

fn ceil_div(num: u128, den: u128) -> u128 {
    if num == 0 || den == 0 {
        return 0;
    }
    (num.saturating_add(den - 1)) / den
}

fn ceil_scaled_to_micros(scaled: u128) -> u128 {
    ceil_div(scaled, SCALE_PER_MTOK_BPS)
}

enum ReserveAction {
    BreakRotations,
    Fatal(LlmError),
}

enum AttemptErrorAction {
    RetrySameAccount,
    BreakRotations,
    NextAccount,
}

const fn estimate_tokens_from_bytes(bytes: usize) -> u32 {
    if bytes == 0 {
        return 0;
    }
    let est = (bytes as u64).div_ceil(4);
    if est > u32::MAX as u64 {
        u32::MAX
    } else {
        est as u32
    }
}

#[allow(clippy::too_many_arguments)]
fn settle_partial_stream_usage_and_spend(
    catalog: &dyn ModelCatalog,
    quota: &QuotaTracker,
    provider: &str,
    acct_quota_key: &str,
    model_id: &str,
    messages_json_len: usize,
    is_free_local: bool,
    tracker: &StreamCommitTracker,
    usage: &mut LlmUsage,
    spend_guard: &mut Option<SpendReservationGuard>,
    now_ns: i64,
) {
    if tracker.can_failover() {
        return;
    }
    if usage.output_tokens == 0 {
        usage.output_tokens = tracker.estimated_output_tokens();
    }
    if usage.input_tokens == 0 {
        usage.input_tokens = estimate_tokens_from_bytes(messages_json_len);
    }
    let (settled_micros, settled_est) = if is_free_local {
        (0, false)
    } else {
        if usage.estimated_usd_micros == 0 {
            usage.estimated_usd_micros = estimate_cost_micros_for_provider(
                catalog,
                provider,
                model_id,
                usage.input_tokens,
                usage.cached_input_tokens,
                usage.cache_creation_input_tokens,
                usage.output_tokens,
            );
        }
        (usage.estimated_usd_micros, true)
    };
    if let Some(guard) = spend_guard.take() {
        let _ = guard.settle(settled_micros, settled_est, now_ns);
    }
    let total_tokens = u64::from(usage.input_tokens).saturating_add(u64::from(usage.output_tokens));
    quota.charge_local_tokens_at(provider, total_tokens, now_ns);
    quota.charge_local_tokens_at(acct_quota_key, total_tokens, now_ns);
}

fn apply_soft_cap_hysteresis(
    pool: &dyn CredentialPool,
    quota: &QuotaTracker,
    account: &AccountHandle,
    acct_quota_key: &str,
    now_ns: i64,
) {
    match quota.evaluate_soft_cap_at(acct_quota_key, now_ns) {
        SoftCapTransition::EnterDraining => {
            let _ = pool.apply_soft_cap_draining(account, true);
        }
        SoftCapTransition::ExitDraining => {
            let _ = pool.apply_soft_cap_draining(account, false);
        }
        SoftCapTransition::Hold => {}
    }
}
