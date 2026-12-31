//! Every routed provider call reserves spend before dispatch and settles or releases after it.

use async_trait::async_trait;
use srx_llm::{
    AccountHandle, AccountLeaseGuard, BillingClass, BlobDigest, CacheRetention, CancelToken,
    CredentialPool, FallbackLadder, GrammarConstraint, LlmError, LlmRequest, LlmRouter,
    LlmTransport, LlmUsage, ModelCatalog, ModelIntent, QuarantineState, QuotaTracker,
    RotationStrategy, RouteCandidate, SpendLeaseLedger, SpendReservationSink, StreamChunk,
};
use srx_proto::{
    ContentDigest, EgressTier, IdempotencyKey, OrgKeySig, SPEND_LEASE_V1_SCHEMA_VER, SessionId,
    SpendLeaseV1,
};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Leg {
    Reserved(u64),
    Settled(u64, bool),
    Released,
}

/// Mirrors `spend_reservations`: unique legs that finalize exactly once.
#[derive(Default)]
struct StrictSink {
    legs: Mutex<BTreeMap<String, Leg>>,
    violations: Mutex<Vec<String>>,
    down: AtomicBool,
}

impl StrictSink {
    fn states(&self) -> Vec<Leg> {
        let legs = self.legs.lock().unwrap_or_else(|e| e.into_inner());
        legs.values().copied().collect()
    }

    fn open(&self) -> usize {
        self.states()
            .iter()
            .filter(|l| matches!(l, Leg::Reserved(_)))
            .count()
    }

    fn assert_clean(&self) {
        let violations = self.violations.lock().unwrap_or_else(|e| e.into_inner());
        assert!(violations.is_empty(), "ledger violations: {violations:?}");
        assert_eq!(self.open(), 0, "leaked reservation: {:?}", self.states());
    }

    fn finalize(&self, leg_id: &str, next: Leg) -> Result<(), String> {
        let mut legs = self.legs.lock().unwrap_or_else(|e| e.into_inner());
        match legs.get_mut(leg_id) {
            Some(slot @ Leg::Reserved(_)) => {
                *slot = next;
                Ok(())
            }
            other => {
                let msg = format!("finalize {leg_id} from {other:?}");
                self.violations
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(msg.clone());
                Err(msg)
            }
        }
    }
}

impl SpendReservationSink for StrictSink {
    fn reserve(
        &self,
        leg_id: &str,
        _lease_id: &str,
        _request_id: &str,
        _target_id: &str,
        reserved_micro_usd: u64,
        _expires_ns: i64,
        _now_ns: i64,
    ) -> Result<(), String> {
        if self.down.load(Ordering::SeqCst) {
            return Err("store unavailable".to_owned());
        }
        let mut legs = self.legs.lock().unwrap_or_else(|e| e.into_inner());
        if legs.contains_key(leg_id) {
            return Err(format!("duplicate leg {leg_id}"));
        }
        legs.insert(leg_id.to_owned(), Leg::Reserved(reserved_micro_usd));
        Ok(())
    }

    fn settle(&self, leg_id: &str, micro: u64, estimated: bool, _now: i64) -> Result<(), String> {
        self.finalize(leg_id, Leg::Settled(micro, estimated))
    }

    fn release(&self, leg_id: &str, _now_ns: i64) -> Result<(), String> {
        self.finalize(leg_id, Leg::Released)
    }
}

enum Step {
    Reply,
    Fail(LlmError),
    /// Never returns.
    Hang,
    /// Sends one text chunk, then stays open without a done marker.
    TextThenIdle,
    /// Sends one text chunk and a done chunk.
    TextThenDone,
}

struct Scripted {
    sink: Arc<StrictSink>,
    steps: Mutex<VecDeque<Step>>,
    /// Open reservations observed at each dispatch.
    open_at_dispatch: Mutex<Vec<usize>>,
    idle: Mutex<Vec<mpsc::Sender<Result<StreamChunk, LlmError>>>>,
}

impl Scripted {
    fn new(sink: &Arc<StrictSink>, steps: Vec<Step>) -> Arc<Self> {
        Arc::new(Self {
            sink: Arc::clone(sink),
            steps: Mutex::new(steps.into()),
            open_at_dispatch: Mutex::new(Vec::new()),
            idle: Mutex::new(Vec::new()),
        })
    }

    fn next(&self) -> Step {
        self.open_at_dispatch
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(self.sink.open());
        self.steps
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop_front()
            .unwrap_or(Step::Reply)
    }

    fn dispatches(&self) -> Vec<usize> {
        self.open_at_dispatch
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }
}

fn usage(micros: u64) -> LlmUsage {
    LlmUsage {
        input_tokens: 100,
        cached_input_tokens: 0,
        cache_creation_input_tokens: 0,
        output_tokens: 50,
        cache_miss_reason: None,
        estimated_usd_micros: micros,
    }
}

fn chunk(seq: u64, text: &str, done: bool) -> StreamChunk {
    StreamChunk {
        seq,
        text_delta: text.to_owned(),
        done,
        usage: done.then(|| usage(1_500)),
    }
}

#[async_trait]
impl LlmTransport for Scripted {
    async fn complete(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        match self.next() {
            Step::Fail(err) => Err(err),
            Step::Hang => std::future::pending().await,
            _ => Ok(("ok".to_owned(), usage(1_500))),
        }
    }

    async fn stream(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
        _cancel: CancelToken,
    ) -> Result<mpsc::Receiver<Result<StreamChunk, LlmError>>, LlmError> {
        let (tx, rx) = mpsc::channel(8);
        let step = self.next();
        match step {
            Step::Fail(err) => return Err(err),
            Step::Hang => std::future::pending::<()>().await,
            Step::TextThenIdle => {
                let _ = tx.send(Ok(chunk(1, "partial", false))).await;
                self.idle.lock().unwrap_or_else(|e| e.into_inner()).push(tx);
            }
            Step::Reply | Step::TextThenDone => {
                let _ = tx.send(Ok(chunk(1, "ok", false))).await;
                let _ = tx.send(Ok(chunk(2, "", true))).await;
            }
        }
        Ok(rx)
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}

struct Pool(Arc<AtomicU32>, AtomicU32);

#[async_trait]
impl CredentialPool for Pool {
    async fn select(
        &self,
        provider: &str,
        _strategy: RotationStrategy,
        _prefix_hash: BlobDigest,
    ) -> Result<AccountLeaseGuard, LlmError> {
        let n = self.1.fetch_add(1, Ordering::SeqCst);
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(AccountLeaseGuard::new(
            AccountHandle(format!("{provider}-{n}")),
            Arc::clone(&self.0),
        ))
    }
    async fn report_status(&self, _a: &AccountHandle, _s: u16, _r: Option<u64>) -> QuarantineState {
        QuarantineState::Active
    }
    async fn refresh_once(&self, _account: &AccountHandle) -> Result<(), LlmError> {
        Ok(())
    }
}

struct Catalog;

impl ModelCatalog for Catalog {
    fn context_window(&self, _model_id: &str) -> Option<u32> {
        Some(128_000)
    }
    fn price_micros_per_mtok(&self, _model_id: &str) -> Option<(u64, u64)> {
        Some((10_000_000, 10_000_000))
    }
    fn provider_count(&self) -> usize {
        1
    }
    fn catalog_digest(&self) -> BlobDigest {
        BlobDigest(ContentDigest([0u8; 32]))
    }
}

fn paid() -> RouteCandidate {
    RouteCandidate::new("openai", "gpt-5", "openai", false)
        .with_billing_class(BillingClass::ByokDirect)
}

fn free_local() -> RouteCandidate {
    RouteCandidate::new("local", "qwen-local", "qwen", true)
        .with_billing_class(BillingClass::LocalFree)
}

fn router(
    sink: &Arc<StrictSink>,
    transport: &Arc<Scripted>,
    candidates: Vec<RouteCandidate>,
) -> LlmRouter {
    LlmRouter::new(
        Arc::new(Catalog),
        Arc::new(Pool(Arc::new(AtomicU32::new(0)), AtomicU32::new(0))),
        Arc::clone(transport) as Arc<dyn LlmTransport>,
        Arc::new(QuotaTracker::default()),
        FallbackLadder::default_ladder().with_candidates(ModelIntent::Standard, candidates),
        EgressTier::InternetRelay,
        Arc::clone(sink) as Arc<dyn SpendReservationSink>,
    )
    .with_clock(Arc::new(|| 1_500_000_000_000))
}

fn req() -> LlmRequest {
    LlmRequest {
        session: SessionId([1u8; 16]),
        idempotency_key: IdempotencyKey([3u8; 16]),
        prefix_hash: BlobDigest(ContentDigest([2u8; 32])),
        model_id: "gpt-5".to_owned(),
        intent: ModelIntent::Standard,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 100,
        messages_json: r#"[{"role":"user","content":"hello world"}]"#.to_owned(),
        declassification_receipt_b64: None,
        upstream_host: None,
        upstream_scheme: None,
        upstream_path: None,
        wire_protocol: None,
        trace_ctx: None,
    }
}

fn lease(expires_ns: i64) -> SpendLeaseV1 {
    SpendLeaseV1 {
        schema_ver: SPEND_LEASE_V1_SCHEMA_VER,
        lease_id: "01950000-0000-7000-8000-000000000001".to_owned(),
        org_scope: "acme".to_owned(),
        signer_set_epoch: 1,
        cost_center: None,
        principal_scope: "agent:test".to_owned(),
        budget_micro_usd: 1_000_000,
        max_request_micro_usd: None,
        issued_ns: 1,
        expires_ns,
        allow_local_fallback: true,
        signature: OrgKeySig {
            key_id: "k1".to_owned(),
            signature_hex: "00".repeat(64),
        },
    }
}

async fn until_closed(sink: &StrictSink) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(2);
    while sink.open() != 0 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[tokio::test]
async fn free_local_call_reserves_zero_before_dispatch() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::Reply]);
    let router = router(&sink, &transport, vec![free_local()]);

    router.route_complete(req(), None).await?;

    assert_eq!(transport.dispatches(), vec![1]);
    assert_eq!(sink.states(), vec![Leg::Settled(0, false)]);
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn paid_call_without_lease_reserves_estimate_then_settles_actual() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::Reply]);
    let router = router(&sink, &transport, vec![paid()]);

    router.route_complete(req(), None).await?;

    assert_eq!(transport.dispatches(), vec![1]);
    assert_eq!(sink.states(), vec![Leg::Settled(1_500, false)]);
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn unavailable_store_fails_closed_before_dispatch() {
    for candidate in [paid(), free_local()] {
        let sink = Arc::new(StrictSink::default());
        sink.down.store(true, Ordering::SeqCst);
        let transport = Scripted::new(&sink, Vec::new());
        let router = router(&sink, &transport, vec![candidate]);

        let complete = router.route_complete(req(), None).await;
        let stream = router.route_stream(req(), None, CancelToken::new()).await;
        let live = router
            .route_stream_live(req(), None, CancelToken::new())
            .await;

        assert!(matches!(
            complete,
            Err(LlmError::SpendLeaseStoreFailed { .. })
        ));
        assert!(matches!(
            stream,
            Err(LlmError::SpendLeaseStoreFailed { .. })
        ));
        assert!(matches!(live, Err(LlmError::SpendLeaseStoreFailed { .. })));
        assert!(
            transport.dispatches().is_empty(),
            "dispatched without a row"
        );
    }
}

#[tokio::test]
async fn repeated_idempotency_key_reserves_a_distinct_leg() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::Reply, Step::Reply]);
    let router = router(&sink, &transport, vec![paid()]);

    router.route_complete(req(), None).await?;
    router.route_complete(req(), None).await?;

    assert_eq!(sink.states().len(), 2);
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn retries_and_failover_release_failed_legs_and_settle_once() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(
        &sink,
        vec![
            Step::Fail(LlmError::PermissionDenied { status: 401 }),
            Step::Fail(LlmError::RateLimited { retry_after_ms: 1 }),
            Step::Reply,
        ],
    );
    let router = router(&sink, &transport, vec![paid()]);

    router.route_complete(req(), None).await?;

    // Each attempt holds exactly one reservation while it runs.
    assert_eq!(transport.dispatches(), vec![1, 1, 1]);
    let states = sink.states();
    assert_eq!(states.iter().filter(|l| **l == Leg::Released).count(), 2);
    assert_eq!(
        states
            .iter()
            .filter(|l| matches!(l, Leg::Settled(..)))
            .count(),
        1
    );
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn streams_settle_exactly_once() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::TextThenDone, Step::TextThenDone]);
    let router = router(&sink, &transport, vec![paid()]);

    router.route_stream(req(), None, CancelToken::new()).await?;
    let mut live = router
        .route_stream_live(req(), None, CancelToken::new())
        .await?;
    while live.value.recv().await.is_some() {}

    assert_eq!(transport.dispatches(), vec![1, 1]);
    assert_eq!(
        sink.states(),
        vec![Leg::Settled(1_500, false), Leg::Settled(1_500, false)]
    );
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn dropped_call_before_output_releases_the_leg() {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::Hang, Step::Hang, Step::Hang]);
    let router = router(&sink, &transport, vec![paid()]);
    let limit = Duration::from_millis(20);

    let complete = tokio::time::timeout(limit, router.route_complete(req(), None)).await;
    let stream =
        tokio::time::timeout(limit, router.route_stream(req(), None, CancelToken::new())).await;
    let live = tokio::time::timeout(
        limit,
        router.route_stream_live(req(), None, CancelToken::new()),
    )
    .await;

    assert!(complete.is_err() && stream.is_err() && live.is_err());
    assert_eq!(sink.states(), vec![Leg::Released; 3]);
    sink.assert_clean();
}

#[tokio::test]
async fn dropped_stream_after_output_charges_the_reservation() {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::TextThenIdle]);
    let router = router(&sink, &transport, vec![paid()]);

    let dropped = tokio::time::timeout(
        Duration::from_millis(20),
        router.route_stream(req(), None, CancelToken::new()),
    )
    .await;

    assert!(dropped.is_err());
    // Upper bound: the provider produced output and usage is unknown.
    assert!(matches!(
        sink.states().as_slice(),
        [Leg::Settled(n, true)] if *n > 0
    ));
    sink.assert_clean();
}

#[tokio::test]
async fn dropped_live_receiver_settles_while_upstream_is_idle() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::TextThenIdle]);
    let router = router(&sink, &transport, vec![paid()]);

    let live = router
        .route_stream_live(req(), None, CancelToken::new())
        .await?;
    drop(live);
    until_closed(&sink).await;

    assert!(matches!(
        sink.states().as_slice(),
        [Leg::Settled(n, true)] if *n > 0
    ));
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn cancel_before_dispatch_reserves_nothing() {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, Vec::new());
    let router = router(&sink, &transport, vec![paid()]);
    let cancel = CancelToken::new();
    cancel.cancel();

    let out = router.route_stream_live(req(), None, cancel).await;

    assert!(matches!(out, Err(LlmError::StreamCancelled)));
    assert!(sink.states().is_empty());
}

#[tokio::test]
async fn expired_lease_still_records_the_free_local_fallback() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::Reply]);
    let ledger = Arc::new(SpendLeaseLedger::new(lease(1_000), 0)?);
    let router = router(&sink, &transport, vec![paid(), free_local()]).with_spend_lease(ledger);

    let out = router.route_complete(req(), None).await?;

    assert_eq!(out.provider, "local");
    assert_eq!(sink.states(), vec![Leg::Settled(0, false)]);
    sink.assert_clean();
    Ok(())
}

#[tokio::test]
async fn dropped_stream_after_output_stays_charged_to_the_lease() -> Result<(), LlmError> {
    let sink = Arc::new(StrictSink::default());
    let transport = Scripted::new(&sink, vec![Step::TextThenIdle]);
    let ledger = Arc::new(SpendLeaseLedger::new(lease(1 + 3_600_000_000_000), 0)?);
    let router = router(&sink, &transport, vec![paid()]).with_spend_lease(Arc::clone(&ledger));

    let dropped = tokio::time::timeout(
        Duration::from_millis(20),
        router.route_stream(req(), None, CancelToken::new()),
    )
    .await;

    assert!(dropped.is_err());
    let snap = ledger.snapshot();
    assert_eq!(snap.reserved_micro_usd, 0);
    assert!(snap.settled_micro_usd > 0, "budget not charged: {snap:?}");
    sink.assert_clean();
    Ok(())
}
