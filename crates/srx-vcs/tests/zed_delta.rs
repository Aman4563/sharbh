use srx_proto::ChangeId;
use srx_vcs::{
    DeltaAcpEvent, DeltaAuthorKind, DeltaLog, DeltaOpInput, VcsError,
    build_self_hosted_thread_link, compute_patch_hash,
};

#[test]
fn delta_log_records_causal_ops_acp_events_agent_blame_and_scrubs_secrets() -> Result<(), VcsError>
{
    let mut log = DeltaLog::new([7u8; 32]);
    let change_id = ChangeId([0xAB; 16]);
    let diff = b"@@ -1,1 +1,3 @@ fn main\n+let x = 1;\n";

    let op1 = log.record_op(DeltaOpInput {
        parent_op_ids: Vec::new(),
        thread_id: "thread-1",
        turn_id: 1,
        worktree_id: "vwt-main",
        author: DeltaAuthorKind::Human {
            actor: "sarvex".to_owned(),
        },
        change_id,
        diff_bytes: diff,
        prompt_bytes: b"top secret prompt text",
        file_path: "src/main.rs",
        line_start: 1,
        line_end: 5,
        line_delta: 2,
        summary: "init with sk-secret12345 token",
        timestamp_ns: 100,
    })?;
    assert_eq!(op1, 1);
    assert!(!log.ops()[0].summary.contains("sk-secret12345"));
    assert!(log.ops()[0].summary.contains("[REDACTED:SRX]"));

    let op2 = log.record_acp_event(DeltaAcpEvent {
        source_cli: "agy-acp".to_owned(),
        model: "local-70b".to_owned(),
        profile: "write".to_owned(),
        thread_id: "thread-1".to_owned(),
        turn_id: 2,
        worktree_id: "vwt-main".to_owned(),
        change_id,
        diff_bytes: diff.to_vec(),
        prompt_bytes: b"add error handling".to_vec(),
        file_path: "src/main.rs".to_owned(),
        line_start: 3,
        line_end: 8,
        line_delta: 0,
        summary: "Add error handling".to_owned(),
        timestamp_ns: 200,
    })?;
    assert_eq!(op2, 2);
    assert_eq!(log.ops()[1].parent_op_ids, vec![op1]);

    // Rebase-stable lookups by ChangeId and patch hash.
    assert_eq!(log.lookup_by_change_id(change_id).len(), 2);
    let patch_hash = compute_patch_hash(diff);
    assert_eq!(log.lookup_by_patch_hash(&patch_hash).len(), 2);

    // Line-level Agent Blame returns the latest overlapping op.
    let blame = log.agent_blame("src/main.rs", 4);
    assert_eq!(blame.map(|o| o.op_id), Some(op2));
    assert_eq!(
        log.agent_blame("src/main.rs", 1).map(|o| o.op_id),
        Some(op1)
    );
    assert!(log.agent_blame("src/main.rs", 99).is_none());
    Ok(())
}

#[test]
fn delta_virtual_worktrees_rewind_immutably_and_remap_comments() -> Result<(), VcsError> {
    let mut log = DeltaLog::new([9u8; 32]);
    let change_id = ChangeId([0x11; 16]);
    let op1 = log.record_op(DeltaOpInput {
        parent_op_ids: Vec::new(),
        thread_id: "thread-a",
        turn_id: 1,
        worktree_id: "vwt-main",
        author: DeltaAuthorKind::Human {
            actor: "alice".to_owned(),
        },
        change_id,
        diff_bytes: b"+line1\n",
        prompt_bytes: b"p1",
        file_path: "lib.rs",
        line_start: 1,
        line_end: 10,
        line_delta: 0,
        summary: "Initial",
        timestamp_ns: 1,
    })?;

    let c1 = log.add_anchored_comment("thread-a", "lib.rs", 6, op1, "bob", "Check bounds")?;
    let c2 = log.add_anchored_comment("thread-a", "lib.rs", 2, op1, "bob", "Header note")?;

    // Inserting 4 lines at line 4 shifts c1 (6 -> 10) while keeping c2 at line 2.
    let _op2 = log.record_op(DeltaOpInput {
        parent_op_ids: vec![op1],
        thread_id: "thread-a",
        turn_id: 2,
        worktree_id: "vwt-main",
        author: DeltaAuthorKind::Human {
            actor: "alice".to_owned(),
        },
        change_id,
        diff_bytes: b"+a\n+b\n+c\n+d\n",
        prompt_bytes: b"p2",
        file_path: "lib.rs",
        line_start: 4,
        line_end: 8,
        line_delta: 4,
        summary: "Insert lines",
        timestamp_ns: 2,
    })?;
    assert_eq!(
        log.comments_for_file("lib.rs")
            .iter()
            .find(|c| c.id == c1)
            .map(|c| c.line_1based),
        Some(10)
    );
    assert_eq!(
        log.comments_for_file("lib.rs")
            .iter()
            .find(|c| c.id == c2)
            .map(|c| c.line_1based),
        Some(2)
    );
    log.resolve_comment(c1, true)?;
    assert!(
        log.comments_for_thread("thread-a")
            .iter()
            .any(|c| c.id == c1 && c.resolved)
    );

    // Fork virtual worktree at op1 and rewind without deleting immutable ops.
    let vwt = log.fork_virtual_worktree("alt-approach", op1, "thread-b")?;
    assert_eq!(log.worktrees()[&vwt].base_op_id, op1);
    log.rewind_virtual_worktree("vwt-main", op1)?;
    assert_eq!(log.worktrees()["vwt-main"].head_op_id, op1);
    assert_eq!(log.ops().len(), 2);

    // Self-hosted thread links reject proprietary Zed/Delta Cloud hosts, traversal IDs, SSRF IPs, and invisible chars.
    assert!(build_self_hosted_thread_link("..", "https://relay.example.org").is_err());
    assert!(build_self_hosted_thread_link("a..b", "https://relay.example.org").is_err());
    assert!(build_self_hosted_thread_link(".", "https://relay.example.org").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "https://delta.dev/relay").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "https://zed.dev").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "https://zed.industries").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "http://evil.example/relay").is_err());
    assert!(
        build_self_hosted_thread_link("thread-a", "https://169.254.169.254/latest").is_err()
    );
    assert!(build_self_hosted_thread_link("thread-a", "https://10.0.0.1/relay").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "http://127.0.0.1:8080/relay").is_err());
    assert!(build_self_hosted_thread_link("thread-a", "https://[::1]/relay").is_err());
    assert!(
        build_self_hosted_thread_link("thread-a", "https://user@relay.example.org/relay").is_err()
    );
    assert!(
        build_self_hosted_thread_link("thread-a", "https://relay\u{200B}.example.org").is_err()
    );
    assert_eq!(
        build_self_hosted_thread_link("thread-a", "https://relay.example.org")?,
        "srx://thread/thread-a?relay=https://relay.example.org"
    );
    assert_eq!(
        build_self_hosted_thread_link("thread-a", "wss://relay.example.org:8443/p2p")?,
        "srx://thread/thread-a?relay=wss://relay.example.org:8443/p2p"
    );
    Ok(())
}

#[test]
fn delta_scrubs_bearer_tokens_and_invisible_format_chars() -> Result<(), VcsError> {
    let mut log = DeltaLog::new([5u8; 32]);
    let change_id = ChangeId([0x22; 16]);
    let op_id = log.record_op(DeltaOpInput {
        parent_op_ids: Vec::new(),
        thread_id: "thread-sec",
        turn_id: 1,
        worktree_id: "vwt-main",
        author: DeltaAuthorKind::Human {
            actor: "alice".to_owned(),
        },
        change_id,
        diff_bytes: b"+ok\n",
        prompt_bytes: b"p",
        file_path: "src/lib.rs",
        line_start: 1,
        line_end: 2,
        line_delta: 0,
        summary: "auth\u{200B} \u{202E}Bearer eyJsecret_token_value\u{E0001} ok",
        timestamp_ns: 10,
    })?;
    let summary = &log.ops()[0].summary;
    assert!(!summary.contains("eyJsecret_token_value"));
    assert!(summary.contains("[REDACTED:SRX]"));
    assert!(
        !summary
            .chars()
            .any(|c| matches!(c, '\u{200B}' | '\u{202E}' | '\u{E0001}'))
    );

    let cid = log.add_anchored_comment(
        "thread-sec",
        "src/lib.rs",
        1,
        op_id,
        "bob\u{200B}",
        "note \u{202E}Bearer eyJcomment_token\u{E0001}",
    )?;
    let comment = log
        .comments_for_thread("thread-sec")
        .into_iter()
        .find(|c| c.id == cid);
    assert!(comment.is_some());
    if let Some(c) = comment {
        assert!(!c.body.contains("eyJcomment_token"));
        assert!(c.body.contains("[REDACTED:SRX]"));
        assert!(
            !c.author
                .chars()
                .any(|ch| matches!(ch, '\u{200B}' | '\u{202E}' | '\u{E0001}'))
        );
        assert!(
            !c.body
                .chars()
                .any(|ch| matches!(ch, '\u{200B}' | '\u{202E}' | '\u{E0001}'))
        );
    }
    Ok(())
}
