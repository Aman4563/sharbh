//! Chat `/undo` restores an encrypted durable Restore Point after a `srxd` restart (`C-04`, `#1685`).

use srx_kernel::KernelError;
use srx_proto::{
    ChatPromptReq, ChatRevertReq, ChatSessionCreateReq, ChatSessionIdReq, InboxDeliveryMode,
    RevertPhaseDto,
};
use srx_sandbox_sys::keychain::InMemoryKeychainStore;
use srx_store::{CheckpointKey, CheckpointKeyStore};
use srxd::restore::KeychainRestoreKeys;
use srxd::{DaemonConfig, DaemonRuntime};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct LockedKeys;

impl CheckpointKeyStore for LockedKeys {
    fn load(&self, _key_id: &str) -> Result<Option<CheckpointKey>, KernelError> {
        Err(KernelError::Storage("keyring locked".to_owned()))
    }

    fn save(&self, _key_id: &str, _key: &CheckpointKey) -> Result<(), KernelError> {
        Err(KernelError::Storage("keyring locked".to_owned()))
    }

    fn delete(&self, _key_id: &str) -> Result<(), KernelError> {
        Err(KernelError::Storage("keyring locked".to_owned()))
    }
}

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

fn dir_contains_bytes(root: &Path, needle: &[u8]) -> bool {
    let Ok(entries) = fs::read_dir(root) else {
        return false;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            if dir_contains_bytes(&p, needle) {
                return true;
            }
        } else if let Ok(data) = fs::read(&p)
            && data.windows(needle.len()).any(|w| w == needle)
        {
            return true;
        }
    }
    false
}

#[test]
fn chat_undo_restores_encrypted_pre_images_after_daemon_restart() -> TestResult {
    let workspace = temp_dir("ws")?;
    let state = temp_dir("state")?;
    let session = uuid::Uuid::now_v7().to_string();
    let config = || DaemonConfig::zero_config(state.clone(), workspace.clone());
    // Shared in-memory keyring simulates the OS keyring surviving daemon restart.
    let shared_keys: Arc<dyn CheckpointKeyStore> =
        Arc::new(KeychainRestoreKeys::new(InMemoryKeychainStore::new()));

    let first = DaemonRuntime::open(config())?.with_restore_keys(Arc::clone(&shared_keys));
    let secret_before = b"SECRET_TOKEN=before-restart\r\n";
    fs::write(workspace.join("a.txt"), secret_before)?;
    let diff = "--- a/a.txt\n+++ b/a.txt\n--- /dev/null\n+++ b/new.txt\n";
    first.cuj1_save_restore_point(&session, &workspace, diff)?;

    // Record post-turn state matching the simulated applied patch.
    let points = state.join("restore-points");
    let prefix = format!("{session}-");
    let stem = fs::read_dir(&points)?
        .flatten()
        .filter_map(|e| e.file_name().to_str().map(str::to_owned))
        .find_map(|n| {
            n.starts_with(&prefix)
                .then(|| n.strip_suffix(".json").map(str::to_owned))
                .flatten()
        })
        .ok_or("missing encrypted restore point manifest")?;
    let post = serde_json::json!({
        "a.txt": digest("after\n"),
        "new.txt": digest("created\n"),
    });
    fs::write(points.join(format!("{stem}.post")), post.to_string())?;
    fs::write(workspace.join("a.txt"), "after\n")?;
    fs::write(workspace.join("new.txt"), "created\n")?;
    drop(first);

    // Confirm zero plaintext pre-image or digest bytes exist on disk.
    assert!(!points.join(format!("{stem}.pre")).exists());
    assert!(!dir_contains_bytes(&state, b"before-restart"));
    assert!(!dir_contains_bytes(&state, b"SECRET_TOKEN"));

    // Locked keyring fails closed without touching workspace files.
    let locked = DaemonRuntime::open(config())?.with_restore_keys(Arc::new(LockedKeys));
    assert!(
        locked
            .handle_chat_revert(&ChatRevertReq {
                session_id: session.clone(),
                phase: RevertPhaseDto::Undo,
                target_node_id: None,
                expected_worktree_digest: None,
            })
            .is_err()
    );
    assert_eq!(fs::read(workspace.join("a.txt"))?, b"after\n");
    assert!(workspace.join("new.txt").exists());
    drop(locked);

    // Restart with the OS keyring available -> exact bytes restored.
    let restarted = DaemonRuntime::open(config())?.with_restore_keys(shared_keys);
    restarted.handle_chat_revert(&ChatRevertReq {
        session_id: session,
        phase: RevertPhaseDto::Undo,
        target_node_id: None,
        expected_worktree_digest: None,
    })?;

    assert_eq!(fs::read(workspace.join("a.txt"))?, secret_before);
    assert!(!workspace.join("new.txt").exists());
    let _ = fs::remove_dir_all(&workspace);
    let _ = fs::remove_dir_all(&state);
    Ok(())
}

#[test]
fn chat_undo_with_locked_keyring_keeps_transcript_nodes() -> TestResult {
    let workspace = temp_dir("ws-lock")?;
    let state = temp_dir("state-lock")?;
    let config = || DaemonConfig::zero_config(state.clone(), workspace.clone());
    let shared_keys: Arc<dyn CheckpointKeyStore> =
        Arc::new(KeychainRestoreKeys::new(InMemoryKeychainStore::new()));

    let first = DaemonRuntime::open(config())?.with_restore_keys(Arc::clone(&shared_keys));
    let sess = first.handle_chat_session_create(&ChatSessionCreateReq {
        title: Some("lock-test".to_owned()),
        repo_id: None,
        parent_session_id: None,
        agent_mode: Some("Build".to_owned()),
    })?;
    let _ = first.handle_chat_prompt(&ChatPromptReq {
        session_id: sess.session_id.clone(),
        prompt: "update secret".to_owned(),
        delivery: InboxDeliveryMode::Steer,
        agent_mode: "Build".to_owned(),
        model_id: None,
        attachments: Vec::new(),
        btw: false,
    })?;
    fs::write(workspace.join("secret.txt"), b"v1-secret\n")?;
    first.cuj1_save_restore_point(
        &sess.session_id,
        &workspace,
        "--- a/secret.txt\n+++ b/secret.txt\n",
    )?;
    fs::write(workspace.join("secret.txt"), b"v2-after\n")?;
    drop(first);

    let locked = DaemonRuntime::open(config())?.with_restore_keys(Arc::new(LockedKeys));
    assert!(
        locked
            .handle_chat_revert(&ChatRevertReq {
                session_id: sess.session_id.clone(),
                phase: RevertPhaseDto::Undo,
                target_node_id: None,
                expected_worktree_digest: None,
            })
            .is_err()
    );
    assert_eq!(fs::read(workspace.join("secret.txt"))?, b"v2-after\n");
    assert_eq!(
        locked
            .handle_chat_session_get(&ChatSessionIdReq {
                session_id: sess.session_id,
            })?
            .nodes
            .len(),
        2
    );

    let _ = fs::remove_dir_all(&workspace);
    let _ = fs::remove_dir_all(&state);
    Ok(())
}
