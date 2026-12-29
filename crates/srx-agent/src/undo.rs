//! `/undo [turn_id]` from durable turn checkpoints (`C-04`).

use crate::cas::checkpoint_store_error;
use crate::goal::atomic_write_file;
use crate::loop_exec::{MAX_WRITE_BYTES, read_regular_file_bounded};
use crate::{AgentError, BuiltinWorkspaceTools, sha256_blob};
use serde::Serialize;
use srx_policy::is_protected_path;
use srx_store::TurnFileChange;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Files that one `/undo` changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UndoReport {
    pub turn_id: u64,
    /// Files that hold their pre-turn bytes again.
    pub restored: Vec<String>,
    /// Files that the turn created and undo removed.
    pub removed: Vec<String>,
}

/// Parses `/undo [turn_id]`. Returns `None` when `prompt` is not an undo command.
pub fn parse_undo_command(prompt: &str) -> Option<Result<Option<u64>, String>> {
    let mut words = prompt.split_whitespace();
    if words.next()? != "/undo" {
        return None;
    }
    let turn = words.next().map(str::parse::<u64>).transpose();
    Some(match (turn, words.next()) {
        (Ok(turn), None) => Ok(turn),
        _ => Err("usage: /undo [turn_id]".to_owned()),
    })
}

fn deny(reason: String) -> AgentError {
    AgentError::PolicyDenied { reason }
}

impl BuiltinWorkspaceTools {
    fn undo_target(&self, rel: &str) -> Result<PathBuf, AgentError> {
        let (path, rel_norm) = self.confine_path_with_rel(rel, true, false).map_err(deny)?;
        if rel_norm != rel || is_protected_path(&rel_norm) {
            return Err(deny(format!("protected path write denied: {rel}")));
        }
        Ok(path)
    }

    /// Returns `true` when `change` still needs a restore.
    ///
    /// Fails when the file holds content that the turn did not write, unless `force` is set.
    fn needs_restore(&self, change: &TurnFileChange, force: bool) -> Result<bool, AgentError> {
        let rel = change.file_path.as_str();
        let path = self.undo_target(rel)?;
        let current = match std::fs::symlink_metadata(&path) {
            Ok(meta) if !meta.is_file() => {
                return Err(deny(format!("undo target is not a regular file: {rel}")));
            }
            // An oversize file cannot be content that a tool wrote.
            Ok(meta) if meta.len() > MAX_WRITE_BYTES as u64 => None,
            Ok(_) => Some(read_regular_file_bounded(&path, MAX_WRITE_BYTES, rel).map_err(deny)?),
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if change.pre_image.is_none() {
                    return Ok(false);
                }
                None
            }
            Err(e) => return Err(deny(format!("cannot inspect {rel}: {e}"))),
        };
        if current.is_some() && current == change.pre_image {
            return Ok(false);
        }
        let written_by_turn = current
            .as_deref()
            .is_some_and(|bytes| sha256_blob(bytes).0.0 == change.post_digest);
        if !written_by_turn && !force {
            return Err(deny(format!(
                "{rel} changed after the turn; use --force to overwrite it"
            )));
        }
        Ok(true)
    }

    fn restore_change(&self, change: &TurnFileChange) -> Result<(), AgentError> {
        let rel = change.file_path.as_str();
        let path = self.undo_target(rel)?;
        let Some(bytes) = change.pre_image.as_deref() else {
            return srx_sys::remove_regular_file_nofollow(&path, "undo target")
                .map_err(checkpoint_store_error);
        };
        if let Some(parent) = path.parent().filter(|p| *p != Path::new("")) {
            srx_sys::ensure_clean_dir(parent, "undo parent").map_err(checkpoint_store_error)?;
        }
        // An existing file keeps its mode. A new one can hold secrets: owner only.
        let absent = std::fs::symlink_metadata(&path).is_err();
        atomic_write_file(&path, bytes, absent).map_err(|e| deny(format!("restore {rel}: {e}")))
    }

    /// Restores the files of one durable turn to their pre-turn bytes.
    ///
    /// `turn_id = None` selects the latest turn. The method checks every file
    /// before it writes one, and then removes the checkpoint of the turn.
    pub fn undo_turn_durable(
        &mut self,
        turn_id: Option<u64>,
        force: bool,
    ) -> Result<UndoReport, AgentError> {
        let store = self
            .checkpoints
            .durable_store()
            .ok_or_else(|| deny("no durable checkpoint store is attached".to_owned()))?;
        let turn_id = match turn_id {
            Some(id) => id,
            None => store
                .turns()
                .map_err(checkpoint_store_error)?
                .last()
                .map(|t| t.turn_index)
                .ok_or(AgentError::CheckpointNotFound { turn_id: 0 })?,
        };
        let loaded = store.load_turn(turn_id).map_err(checkpoint_store_error)?;
        let changes = &loaded.changes;
        if changes.is_empty() {
            return Err(AgentError::CheckpointNotFound { turn_id });
        }
        let mut pending = Vec::with_capacity(changes.len());
        for change in changes {
            if self.needs_restore(change, force)? {
                pending.push(change);
            }
        }
        let mut report = UndoReport {
            turn_id,
            restored: Vec::new(),
            removed: Vec::new(),
        };
        for change in pending {
            self.restore_change(change)?;
            let list = if change.pre_image.is_some() {
                &mut report.restored
            } else {
                &mut report.removed
            };
            list.push(change.file_path.clone());
        }
        if let Some(store) = self.checkpoints.durable_store() {
            store.discard(&loaded).map_err(checkpoint_store_error)?;
        }
        Ok(report)
    }
}
