#![forbid(unsafe_code)]

use async_trait::async_trait;
use srx_agent::{
    AbortPhase, AccountHandle, BlobDigest, CANCELLED_BY_USER_STEER_STATUS, CacheRetention,
    CancelToken, CommittedToolCall, FinishReason, GrammarConstraint, HardAbortController,
    KvZoneLayout, LlmError, LlmRequest, LlmTransport, LlmUsage, ModelIntent, StreamChunk,
    StreamEvent, UsageSource,
};
use srx_proto::{ContentDigest, IdempotencyKey, SessionId};

struct MockStreamTransport {
    chunks: Vec<StreamChunk>,
    usage: LlmUsage,
}

#[async_trait]
impl LlmTransport for MockStreamTransport {
    async fn complete(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
    ) -> Result<(String, LlmUsage), LlmError> {
        Ok(("ok".to_owned(), self.usage.clone()))
    }

    async fn stream(
        &self,
        _account: &AccountHandle,
        _req: LlmRequest,
        cancel: CancelToken,
    ) -> Result<(Vec<StreamChunk>, LlmUsage), LlmError> {
        if cancel.is_cancelled() {
            return Err(LlmError::StreamCancelled);
        }
        Ok((self.chunks.clone(), self.usage.clone()))
    }

    async fn soft_unload(&self, _timeout_ms: u64) -> Result<(), LlmError> {
        Ok(())
    }
}

fn sample_req() -> LlmRequest {
    LlmRequest {
        session: SessionId([1; 16]),
        idempotency_key: IdempotencyKey([2; 16]),
        prefix_hash: BlobDigest(ContentDigest([3; 32])),
        model_id: "local".to_owned(),
        intent: ModelIntent::Quick,
        cache_retention: CacheRetention::Default,
        grammar: GrammarConstraint::None,
        max_output_tokens: 32,
        messages_json: r#"[{"role":"user","content":"hi"}]"#.to_owned(),
        tools_json: None,
        trace_ctx: Some([0x24; 24]),
    }
}

#[test]
fn hard_abort_mid_text_and_partial_tool_emits_zero_orphan_tool_results() {
    let mut ctrl = HardAbortController::new();
    let e0 = ctrl.worktree_epoch();
    ctrl.begin_text_stream();
    ctrl.push_zone_c_delta("partial output");
    let out1 = ctrl.abort_hard("user pressed Esc");
    assert_eq!(out1.dropped_zone_c_bytes, "partial output".len());
    assert!(out1.synthetic_results.is_empty());
    assert!(out1.rollback_note.is_none());
    assert_eq!(out1.new_worktree_epoch, e0 + 1);
    assert!(!ctrl.is_epoch_current(e0));
    assert_eq!(ctrl.phase(), AbortPhase::Idle);

    ctrl.begin_text_stream();
    ctrl.begin_partial_tool_args();
    ctrl.push_zone_c_delta(r#"{"path":"a.rs""#);
    let out2 = ctrl.abort_hard("ctrl-c");
    assert!(out2.synthetic_results.is_empty());
    assert!(out2.dropped_zone_c_bytes > 0);
    assert_eq!(out2.new_worktree_epoch, e0 + 2);
}

#[test]
fn hard_abort_during_tool_execution_closes_only_unfinished_committed_ids() {
    let mut ctrl = HardAbortController::new();
    ctrl.begin_text_stream();
    let old_epoch = ctrl.worktree_epoch();
    ctrl.commit_tool_calls(vec![
        CommittedToolCall {
            tool_use_id: "call-1".to_owned(),
            tool_name: "read_file".to_owned(),
            has_result: false,
        },
        CommittedToolCall {
            tool_use_id: "call-2".to_owned(),
            tool_name: "edit_file".to_owned(),
            has_result: false,
        },
        CommittedToolCall {
            tool_use_id: "call-3".to_owned(),
            tool_name: "run_test".to_owned(),
            has_result: false,
        },
        CommittedToolCall {
            tool_use_id: "call-2".to_owned(),
            tool_name: "edit_file".to_owned(),
            has_result: false,
        },
    ]);
    ctrl.record_tool_result("call-1");

    let outcome = ctrl.abort_hard("/stop");
    assert!(!ctrl.is_epoch_current(old_epoch));
    assert_eq!(outcome.synthetic_results.len(), 2);
    let ids: Vec<&str> = outcome
        .synthetic_results
        .iter()
        .map(|r| r.tool_use_id.as_str())
        .collect();
    assert_eq!(ids, vec!["call-2", "call-3"]);
    for res in &outcome.synthetic_results {
        assert_eq!(res.status, CANCELLED_BY_USER_STEER_STATUS);
        assert!(res.rollback_note.contains("worktree_epoch="));
    }
    assert!(outcome.rollback_note.is_some());
}

#[tokio::test]
async fn stream_events_default_bridge_and_cancel_handle_deliver_bounded_events() {
    let usage = LlmUsage {
        input_tokens: 50,
        cached_input_tokens: 40,
        cache_creation_input_tokens: 0,
        output_tokens: 10,
        cache_miss_reason: None,
        estimated_usd_micros: 120,
    };
    let transport = MockStreamTransport {
        chunks: vec![
            StreamChunk {
                seq: 1,
                text_delta: "hel".to_owned(),
                done: false,
                usage: None,
            },
            StreamChunk {
                seq: 2,
                text_delta: "lo".to_owned(),
                done: true,
                usage: Some(usage.clone()),
            },
        ],
        usage: usage.clone(),
    };
    let mut handle = transport
        .stream_events(
            &AccountHandle("acct".to_owned()),
            sample_req(),
            CancelToken::new(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream_events: {e}"));

    assert!(matches!(handle.recv().await, Some(Ok(StreamEvent::Delta(c))) if c.seq == 1));
    assert!(matches!(handle.recv().await, Some(Ok(StreamEvent::Delta(c))) if c.seq == 2));
    assert!(matches!(
        handle.recv().await,
        Some(Ok(StreamEvent::Usage(u, UsageSource::ProviderExact))) if u == usage
    ));
    assert!(matches!(
        handle.recv().await,
        Some(Ok(StreamEvent::Done(FinishReason::Stop)))
    ));
    assert!(handle.recv().await.is_none());

    let cancel = CancelToken::new();
    let mut cancelled_handle = transport
        .stream_events(
            &AccountHandle("acct".to_owned()),
            sample_req(),
            cancel.clone(),
        )
        .await
        .unwrap_or_else(|e| panic!("stream_events cancel: {e}"));
    cancelled_handle.cancel();
    assert!(cancelled_handle.is_cancelled());
    assert!(matches!(
        cancelled_handle.recv().await,
        Some(Err(LlmError::StreamCancelled))
    ));
}

#[test]
fn kv_zone_layout_enforces_breakpoint_thresholds_and_taint_isolation() {
    let small = KvZoneLayout {
        zone_a_tokens: 512,
        zone_b_tokens: 256,
        zone_c_tokens: 128,
        tainted_or_isolated: false,
    };
    let p_small = small.plan_cache(1_024, false);
    assert!(p_small.cache_enabled);
    assert!(!p_small.breakpoint_after_zone_b);
    assert_eq!(p_small.zone_a_b_immutable_tokens, 768);

    let big = KvZoneLayout {
        zone_a_tokens: 1_024,
        zone_b_tokens: 512,
        zone_c_tokens: 64,
        tainted_or_isolated: false,
    };
    let p_big = big.plan_cache(1_024, false);
    assert!(p_big.cache_enabled);
    assert!(p_big.breakpoint_after_zone_b);

    let tainted = KvZoneLayout {
        tainted_or_isolated: true,
        ..big
    };
    let p_tainted_shared = tainted.plan_cache(1_024, false);
    assert!(!p_tainted_shared.cache_enabled);
    assert!(!p_tainted_shared.breakpoint_after_zone_b);

    let p_tainted_iso = tainted.plan_cache(1_024, true);
    assert!(p_tainted_iso.cache_enabled);
    assert!(p_tainted_iso.breakpoint_after_zone_b);
}
