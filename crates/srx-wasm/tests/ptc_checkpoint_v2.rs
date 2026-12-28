//! `Tier 1` tests for `ADR-0038` `PtcVmCheckpoint` v2 clock/RNG and LIFO unwind `Degraded` transition.

use srx_proto::ptc::{CMD_PTC_ROLLBACK, PtcWorkerBatchRep, PtcWorkerBatchReq};
use srx_wasm::ptc::checkpoint::{
    PTC_VM_CHECKPOINT_SCHEMA_VERSION, PtcRollbackOutcome, compute_script_sha256,
    decode_and_validate_checkpoint, encode_checkpoint, unwind_lifo_resources,
};
use srx_wasm::ptc::limits::PtcScriptLimits;
use srx_wasm::ptc::{PtcV2Step, PtcVmRunner};
use srx_wasm::{PtcEffectHost, PtcHostError};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

struct SuspendImmediatelyHost;

impl PtcEffectHost for SuspendImmediatelyHost {
    fn dispatch_batch(
        &mut self,
        _req: PtcWorkerBatchReq,
    ) -> Result<PtcWorkerBatchRep, PtcHostError> {
        Err(PtcHostError::SuspendRequested)
    }
}

#[test]
fn checkpoint_v2_round_trips_clock_and_rng_and_rejects_v1() {
    assert_eq!(PTC_VM_CHECKPOINT_SCHEMA_VERSION, 2);
    assert_eq!(CMD_PTC_ROLLBACK, 0x033D);

    let script = r#"
const a = await tools.call("read_file", { path: "a.txt" });
return { a };
"#;
    let limits = PtcScriptLimits::default();
    let sha = compute_script_sha256(script.as_bytes());
    let mut host = SuspendImmediatelyHost;
    let step = PtcVmRunner::run_script_v2(
        42,
        script,
        false,
        &limits,
        None,
        &mut host,
        Arc::new(AtomicBool::new(false)),
        None,
    );
    let suspended = match step {
        PtcV2Step::Suspended(s) => s,
        PtcV2Step::Done(d) => panic!("expected Suspended checkpoint, got Done: {:?}", d.outcome),
    };

    // Decode with generous ops_len (script compiles to well under 1_024 ops).
    let mut ckpt = decode_and_validate_checkpoint(&suspended.checkpoint_bytes, sha, &limits, 1_024)
        .unwrap_or_else(|e| panic!("decode suspended v2: {e}"));
    assert_eq!(ckpt.schema_version, 2);
    assert_eq!(ckpt.virtual_now_ns, 0);
    assert_eq!(ckpt.rng_state, [0u64; 4]);

    // Mutate deterministic clock + RNG fields, re-encode, and verify v2 round-trip.
    ckpt.virtual_now_ns = 1_766_900_000_000_000_000;
    ckpt.rng_state = [11, 22, 33, 44];
    let mutated_bytes = encode_checkpoint(&ckpt).unwrap_or_else(|e| panic!("encode v2: {e}"));
    let decoded = decode_and_validate_checkpoint(&mutated_bytes, sha, &limits, 1_024)
        .unwrap_or_else(|e| panic!("decode mutated v2: {e}"));
    assert_eq!(decoded.virtual_now_ns, 1_766_900_000_000_000_000);
    assert_eq!(decoded.rng_state, [11, 22, 33, 44]);

    // Legacy v1 checkpoint schema must be rejected fail-closed.
    ckpt.schema_version = 1;
    let v1_bytes = encode_checkpoint(&ckpt).unwrap_or_else(|e| panic!("encode v1: {e}"));
    assert!(decode_and_validate_checkpoint(&v1_bytes, sha, &limits, 1_024).is_err());
}

#[test]
fn lifo_unwind_reverts_in_reverse_order_and_halts_degraded_on_failure() {
    let order = Rc::new(RefCell::new(Vec::new()));
    let make_ok = |label: &'static str, o: Rc<RefCell<Vec<&'static str>>>| {
        (
            String::from(label),
            Box::new(move || -> Result<(), String> {
                o.borrow_mut().push(label);
                Ok(())
            }) as Box<dyn FnOnce() -> Result<(), String>>,
        )
    };
    let clean = unwind_lifo_resources(vec![
        make_ok("step_0", Rc::clone(&order)),
        make_ok("step_1", Rc::clone(&order)),
        make_ok("step_2", Rc::clone(&order)),
    ]);
    assert_eq!(clean, PtcRollbackOutcome::Reverted { unwound_steps: 3 });
    assert_eq!(*order.borrow(), vec!["step_2", "step_1", "step_0"]);

    let order2 = Rc::new(RefCell::new(Vec::new()));
    let o_fail = Rc::clone(&order2);
    let degraded = unwind_lifo_resources(vec![
        make_ok("step_0", Rc::clone(&order2)),
        (
            String::from("step_1"),
            Box::new(move || {
                o_fail.borrow_mut().push("step_1_fail");
                Err(String::from("fs restore conflict"))
            }) as Box<dyn FnOnce() -> Result<(), String>>,
        ),
        make_ok("step_2", Rc::clone(&order2)),
    ]);
    assert_eq!(
        degraded,
        PtcRollbackOutcome::Degraded {
            failed_step: 1,
            step_name: String::from("step_1"),
            error: String::from("fs restore conflict"),
            completed_unwinds: 1,
        }
    );
    // Step 0 must NOT execute after step 1 failed.
    assert_eq!(*order2.borrow(), vec!["step_2", "step_1_fail"]);
}
