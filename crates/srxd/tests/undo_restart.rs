//! Chat `/undo` restores a durable Restore Point after a `srxd` restart (`C-04`).

use srx_proto::{ChatRevertReq, RevertPhaseDto};
use srxd::{DaemonConfig, DaemonRuntime};
use std::fs;
use std::path::PathBuf;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn temp_dir(label: &str) -> Result<PathBuf, std::io::Error> {
    let dir = std::env::temp_dir().join(format!(
        "srxd-undo-{label}-{}",
        uuid::Uuid::now_v7().simple()
    ));
    fs::create_dir_all(&dir)?;
    fs::canonicalize(&dir)
}

fn digest(text: &str) -> String {
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

#[test]
fn chat_undo_restores_pre_images_after_daemon_restart() -> TestResult {
    let workspace = temp_dir("ws")?;
    let state = temp_dir("state")?;
    let session = uuid::Uuid::now_v7().to_string();
    let config = || DaemonConfig::zero_config(state.clone(), workspace.clone());

    drop(DaemonRuntime::open(config())?);

    // The on-disk layout that a live agent turn leaves behind.
    let points = state.join("restore-points");
    let pre = points.join(format!("{session}-1.pre"));
    fs::create_dir_all(&pre)?;
    fs::write(pre.join("a.txt"), "before\r\n")?;
    let manifest = serde_json::json!({
        "schema": "sharbh.restore-point/v1",
        "pre_cas": { "a.txt": digest("before\r\n") },
        "created_paths": ["new.txt"],
    });
    fs::write(
        points.join(format!("{session}-1.json")),
        manifest.to_string(),
    )?;
    let post = serde_json::json!({
        "a.txt": digest("after\n"),
        "new.txt": digest("created\n"),
    });
    fs::write(points.join(format!("{session}-1.post")), post.to_string())?;
    fs::write(workspace.join("a.txt"), "after\n")?;
    fs::write(workspace.join("new.txt"), "created\n")?;

    let restarted = DaemonRuntime::open(config())?;
    restarted.handle_chat_revert(&ChatRevertReq {
        session_id: session.clone(),
        phase: RevertPhaseDto::Undo,
        target_node_id: None,
        expected_worktree_digest: None,
    })?;

    assert_eq!(fs::read(workspace.join("a.txt"))?, b"before\r\n");
    assert!(!workspace.join("new.txt").exists());
    Ok(())
}
