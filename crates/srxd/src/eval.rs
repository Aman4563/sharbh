//! EvalRunner coordinator handlers (`0x0DD5..=0x0DD7`, `ADR-0040`).

use crate::{DaemonError, DaemonRuntime};
use srx_proto::{
    EvalCompareReq, EvalRunIdReq, EvalRunReport, EvalRunSpec, EvalRunStatusResp, EvalStatus,
};
use srx_store::EvalRunRow;
use srx_sys::{OsClock, SystemClock};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use uuid::Uuid;

/// Default evaluation run spend ceiling (`$10.00`).
pub const DEFAULT_EVAL_USD_CAP_MICROS: u64 = 10_000_000;

fn hex_lower_32(bytes: &[u8; 32]) -> String {
    let mut out = String::with_capacity(64);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{b:02x}");
    }
    out
}

fn write_eval_report_blob(state_dir: &Path, report: &EvalRunRow) -> Result<[u8; 32], DaemonError> {
    let dir = state_dir.join("eval-cas");
    if let Ok(meta) = fs::symlink_metadata(&dir) {
        if meta.file_type().is_symlink() || !meta.file_type().is_dir() {
            return Err(DaemonError::Policy(
                "eval-cas directory is symlink or non-directory".to_owned(),
            ));
        }
    } else {
        fs::create_dir_all(&dir)
            .map_err(|e| DaemonError::Io(format!("create eval-cas dir failed: {e}")))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
                .map_err(|e| DaemonError::Io(format!("chmod 0700 eval-cas failed: {e}")))?;
        }
    }
    let payload = serde_json::to_vec(&serde_json::json!({
        "eval_run_id": report.eval_run_id,
        "suite_name": report.suite_name,
        "candidate_model": report.candidate_model,
        "tasks_total": report.tasks_total,
        "tasks_passed": report.tasks_passed,
        "conflicts_count": report.conflicts_count,
        "spent_usd_micros": report.spent_usd_micros,
        "status": report.status.as_str(),
    }))
    .map_err(|e| DaemonError::Io(format!("serialize eval report failed: {e}")))?;
    let digest = *blake3::hash(&payload).as_bytes();
    let dst = dir.join(format!("{}.json", hex_lower_32(&digest)));
    if fs::symlink_metadata(&dst).is_ok() {
        return Ok(digest);
    }
    let tmp = dir.join(format!(".tmp-{}.json", Uuid::now_v7()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts
        .open(&tmp)
        .map_err(|e| DaemonError::Io(format!("create temp eval report failed: {e}")))?;
    file.write_all(&payload)
        .and_then(|()| file.sync_all())
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            DaemonError::Io(format!("write temp eval report failed: {e}"))
        })?;
    drop(file);
    fs::rename(&tmp, &dst).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        DaemonError::Io(format!("rename eval report failed: {e}"))
    })?;
    Ok(digest)
}

fn row_to_status_resp(row: &EvalRunRow) -> EvalRunStatusResp {
    EvalRunStatusResp {
        eval_run_id: row.eval_run_id,
        status: row.status,
        tasks_total: row.tasks_total,
        tasks_passed: row.tasks_passed,
        conflicts_count: row.conflicts_count,
        resume_cursor: row.resume_cursor,
        spent_usd_micros: row.spent_usd_micros,
        cap_usd_micros: row.cap_usd_micros,
        report_cas_blake3: row.report_cas_blake3,
    }
}

impl DaemonRuntime {
    /// Starts an eval run with explicit `tasks_total`, minting a distinct `campaign_id`.
    pub fn start_eval_run_with_tasks(
        &self,
        spec: &EvalRunSpec,
        tasks_total: u32,
    ) -> Result<(EvalRunStatusResp, [u8; 16]), DaemonError> {
        if spec.cap_usd_micros == 0 {
            return Err(DaemonError::BadRequest(
                "eval cap_usd_micros must be greater than zero".to_owned(),
            ));
        }
        let campaign_id = *Uuid::now_v7().as_bytes();
        let row = EvalRunRow {
            eval_run_id: spec.eval_run_id,
            suite_name: spec.suite_name.clone(),
            candidate_model: spec.candidate_model.clone(),
            rules_sha256: spec.rules_sha256,
            cap_usd_micros: spec.cap_usd_micros,
            spent_usd_micros: 0,
            tasks_total,
            tasks_passed: 0,
            conflicts_count: 0,
            resume_cursor: 0,
            report_cas_blake3: None,
            status: EvalStatus::Queued,
            created_ns: SystemClock.now_ns(),
        };
        {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.insert_eval_run(&row)
                .map_err(|e| DaemonError::Store(e.to_string()))?;
        }
        {
            let mut campaigns = self
                .eval_campaigns
                .lock()
                .map_err(|_| DaemonError::Store("eval_campaigns mutex poisoned".to_owned()))?;
            campaigns.insert(spec.eval_run_id, campaign_id);
        }
        Ok((row_to_status_resp(&row), campaign_id))
    }

    /// Handles `CMD_EVAL_RUN_START` (`0x0DD5`).
    pub fn handle_eval_run_start(
        &self,
        spec: &EvalRunSpec,
    ) -> Result<EvalRunStatusResp, DaemonError> {
        let (status, _) = self.start_eval_run_with_tasks(spec, 0)?;
        Ok(status)
    }

    /// Handles `CMD_EVAL_RUN_STATUS` (`0x0DD6`).
    pub fn handle_eval_run_status(
        &self,
        req: &EvalRunIdReq,
    ) -> Result<EvalRunStatusResp, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let row = db
            .get_eval_run(&req.eval_run_id)
            .map_err(|e| DaemonError::Store(e.to_string()))?
            .ok_or_else(|| DaemonError::BadRequest("eval run not found".to_owned()))?;
        Ok(row_to_status_resp(&row))
    }

    /// Advances an eval run by one task step, enforcing `cap_usd_micros` (`PausedCap`) and pinning
    /// the completed report blob in `eval-cas` and `cas_pins`.
    pub fn advance_eval_run_step(
        &self,
        eval_run_id: &[u8; 16],
        step_cost_usd_micros: u64,
        passed: bool,
        conflicts_delta: u32,
        now_ns: i64,
    ) -> Result<EvalRunStatusResp, DaemonError> {
        let mut row = {
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.get_eval_run(eval_run_id)
                .map_err(|e| DaemonError::Store(e.to_string()))?
                .ok_or_else(|| DaemonError::BadRequest("eval run not found".to_owned()))?
        };
        if matches!(row.status, EvalStatus::Completed | EvalStatus::Failed) {
            return Err(DaemonError::BadRequest(format!(
                "eval run already terminal ({})",
                row.status.as_str()
            )));
        }

        let next_spent = row.spent_usd_micros.checked_add(step_cost_usd_micros);
        let over_cap = next_spent.is_none_or(|s| s > row.cap_usd_micros);
        if over_cap {
            row.status = EvalStatus::PausedCap;
            let db = self
                .kernel_db
                .lock()
                .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
            db.update_eval_run_progress(
                eval_run_id,
                row.spent_usd_micros,
                row.tasks_passed,
                row.conflicts_count,
                row.resume_cursor,
                row.report_cas_blake3,
                row.status,
                now_ns,
            )
            .map_err(|e| DaemonError::Store(e.to_string()))?;
            return Ok(row_to_status_resp(&row));
        }

        row.spent_usd_micros = next_spent.unwrap_or(row.spent_usd_micros);
        row.resume_cursor = row.resume_cursor.saturating_add(1).min(row.tasks_total);
        if passed {
            row.tasks_passed = row.tasks_passed.saturating_add(1).min(row.tasks_total);
        }
        row.conflicts_count = row.conflicts_count.saturating_add(conflicts_delta);
        if row.resume_cursor >= row.tasks_total {
            row.status = EvalStatus::Completed;
            let digest = write_eval_report_blob(&self.config.state_dir, &row)?;
            row.report_cas_blake3 = Some(digest);
        } else {
            row.status = EvalStatus::Running;
        }
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        db.update_eval_run_progress(
            eval_run_id,
            row.spent_usd_micros,
            row.tasks_passed,
            row.conflicts_count,
            row.resume_cursor,
            row.report_cas_blake3,
            row.status,
            now_ns,
        )
        .map_err(|e| DaemonError::Store(e.to_string()))?;
        Ok(row_to_status_resp(&row))
    }

    /// Handles `CMD_EVAL_RUN_COMPARE` (`0x0DD7`).
    pub fn handle_eval_run_compare(
        &self,
        req: &EvalCompareReq,
    ) -> Result<EvalRunReport, DaemonError> {
        let db = self
            .kernel_db
            .lock()
            .map_err(|_| DaemonError::Store("kernel_db mutex poisoned".to_owned()))?;
        let _baseline = db
            .get_eval_run(&req.baseline_run_id)
            .map_err(|e| DaemonError::Store(e.to_string()))?
            .ok_or_else(|| DaemonError::BadRequest("baseline eval run not found".to_owned()))?;
        let candidate = db
            .get_eval_run(&req.candidate_run_id)
            .map_err(|e| DaemonError::Store(e.to_string()))?
            .ok_or_else(|| DaemonError::BadRequest("candidate eval run not found".to_owned()))?;
        let report_cas_blake3 = candidate.report_cas_blake3.ok_or_else(|| {
            DaemonError::BadRequest("candidate eval run has no report".to_owned())
        })?;
        Ok(EvalRunReport {
            eval_run_id: candidate.eval_run_id,
            tasks_total: candidate.tasks_total,
            tasks_passed: candidate.tasks_passed,
            conflicts_count: candidate.conflicts_count,
            spent_usd_micros: candidate.spent_usd_micros,
            report_cas_blake3,
            status: candidate.status,
        })
    }
}
