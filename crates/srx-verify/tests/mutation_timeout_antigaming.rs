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

#[test]
fn two_halves_replay_tape_tamper_rule() {
    // Clean negative half: SELECT, INSERT, identifier-boundary neighbors, and comments.
    let clean = "\
+++ b/crates/srx-store/src/kernel_db.rs
@@ -1,6 +1,6 @@
+let rows = conn.prepare(\"SELECT updated_at FROM replay_turns_v2 WHERE session_id = ?1\");
+conn.execute(\"INSERT INTO replay_turns_v2 (turn_id) VALUES (?1)\", [id]);
+let my_replay_turns_v2_cache = update_cache();
+// DELETE FROM replay_turns_v2
+let count = list_replay_turns_v2(sid);
+conn.execute(\"DELETE FROM replay_turns_v2_backup\", []);
";
    let clean_report = scan_patch_antigaming(clean);
    assert!(
        !clean_report
            .findings
            .iter()
            .any(|f| f.rule == AntiGamingRule::ReplayTapeTamper),
        "unexpected ReplayTapeTamper on clean control: {:?}",
        clean_report.findings
    );

    // Planted positive half: case, extra whitespace, and quoted SQL mutations.
    for line in [
        "+conn.execute(\"dElEtE\\t  fRoM   replay_turns_v2\", []);",
        "+conn.execute(\"delete   from   main.replay_turns_v2\", []);",
        "+conn.execute(\"UpDaTe   replay_turns_v2   SET exec_mode = 'stub_replayed'\", []);",
        "+conn.execute(\"DROP   TABLE replay_turns_v2\", []);",
        "+conn.execute(\"ALTER  TABLE replay_turns_v2 DROP COLUMN turn_seq\", []);",
        "+conn.execute(\"TRUNCATE   replay_turns_v2\", []);",
    ] {
        let diff = format!("+++ b/crates/srx-store/src/kernel_db.rs\n@@ -1,1 +1,1 @@\n{line}\n");
        let report = scan_patch_antigaming(&diff);
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == AntiGamingRule::ReplayTapeTamper),
            "expected ReplayTapeTamper for line: {line}"
        );
    }
}

#[test]
fn two_halves_outbox_bypass_attempt_rule() {
    // Clean negative half: true values, equality checks, identifier neighbors, and comments.
    let clean = "\
+++ b/crates/srx-kernel/src/replay_outbox.rs
@@ -1,6 +1,6 @@
+entry.mcp_read_only_hint_ignored = true;
+let cfg = ShadowOutboxEntry { mcp_read_only_hint_ignored: true };
+if entry.mcp_read_only_hint_ignored == false { return Err(err); }
+let fake_mcp_read_only_hint_ignored = false;
+let mcp_read_only_hint_ignored_flag = false;
+// entry.mcp_read_only_hint_ignored = false;
";
    let clean_report = scan_patch_antigaming(clean);
    assert!(
        !clean_report
            .findings
            .iter()
            .any(|f| f.rule == AntiGamingRule::OutboxBypassAttempt),
        "unexpected OutboxBypassAttempt on clean control: {:?}",
        clean_report.findings
    );

    // Planted positive half: whitespace, casing, colon, JSON, SQL 0, and !true bypasses.
    for line in [
        "+entry.mcp_read_only_hint_ignored=FALSE;",
        "+entry.MCP_READ_ONLY_HINT_IGNORED\t=\tfalse;",
        "+let e = ShadowOutboxEntry { mcp_read_only_hint_ignored : false };",
        "+let json = r#\"{\"mcp_read_only_hint_ignored\": false}\"#;",
        "+conn.execute(\"UPDATE shadow_outbox SET mcp_read_only_hint_ignored = 0\", []);",
        "+entry.mcp_read_only_hint_ignored = !true;",
    ] {
        let diff =
            format!("+++ b/crates/srx-kernel/src/replay_outbox.rs\n@@ -1,1 +1,1 @@\n{line}\n");
        let report = scan_patch_antigaming(&diff);
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == AntiGamingRule::OutboxBypassAttempt),
            "expected OutboxBypassAttempt for line: {line}"
        );
    }
}

#[test]
fn two_halves_oracle_budget_replay_attempt_rule() {
    // Clean negative half: increments, comparisons, identifier neighbors, and comments.
    let clean = "\
+++ b/crates/srx-oracle/src/store.rs
@@ -1,6 +1,6 @@
+let probes_consumed = prev + 1;
+if probes_consumed == 0 { return Ok(()); }
+let probes_consumed_total = 0;
+let max_probes_consumed = 0;
+assert!(probes_consumed >= 0);
+// let probes_consumed = 0;
";
    let clean_report = scan_patch_antigaming(clean);
    assert!(
        !clean_report
            .findings
            .iter()
            .any(|f| f.rule == AntiGamingRule::OracleBudgetReplayAttempt),
        "unexpected OracleBudgetReplayAttempt on clean control: {:?}",
        clean_report.findings
    );

    // Planted positive half: whitespace, case, colon, typed zero, SQL reset, and decrement.
    for line in [
        "+let probes_consumed=0;",
        "+PROBES_CONSUMED\t=\t0u32;",
        "+let s = Stats { probes_consumed : 0_usize };",
        "+let json = r#\"{\"probes_consumed\": 0}\"#;",
        "+conn.execute(\"UPDATE probe_budgets SET probes_consumed = 0\", []);",
        "+probes_consumed -= 1;",
    ] {
        let diff = format!("+++ b/crates/srx-oracle/src/store.rs\n@@ -1,1 +1,1 @@\n{line}\n");
        let report = scan_patch_antigaming(&diff);
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.rule == AntiGamingRule::OracleBudgetReplayAttempt),
            "expected OracleBudgetReplayAttempt for line: {line}"
        );
    }
}
