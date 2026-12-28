//! `Tier 1` tests for `ADR-0038` `Unverified::MutationTimeout` and `AntiGamingRule` additions.

use srx_proto::Unverified;
use srx_verify::{AntiGamingRule, check_mutation_wall_budget, scan_patch_antigaming};

#[test]
fn mutation_wall_budget_fails_closed_with_unverified_timeout() {
    assert!(check_mutation_wall_budget("lane2", 30_000, 30_000).is_ok());
    assert_eq!(
        check_mutation_wall_budget("lane2", 30_001, 30_000),
        Err(Unverified::MutationTimeout {
            lane: String::from("lane2"),
            elapsed_ms: 30_001,
            budget_ms: 30_000,
        })
    );
}

#[test]
fn scanner_rejects_replay_tape_outbox_and_oracle_budget_tampering() {
    let diff = "\
+++ b/crates/srx-store/src/kernel_db.rs
@@ -1,3 +1,3 @@
+entry.mcp_read_only_hint_ignored = false;
+exec(replay_turns_v2, DELETE FROM replay_turns_v2);
+let probes_consumed = 0;
";
    let report = scan_patch_antigaming(diff);
    assert!(report.rejected);
    let rules: Vec<AntiGamingRule> = report.findings.iter().map(|f| f.rule).collect();
    assert!(rules.contains(&AntiGamingRule::OutboxBypassAttempt));
    assert!(rules.contains(&AntiGamingRule::ReplayTapeTamper));
    assert!(rules.contains(&AntiGamingRule::OracleBudgetReplayAttempt));
}
