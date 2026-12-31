//! Guard process that ends a confined process group when its owner dies.
//!
//! A `Drop` impl does not run when a signal kills the owner, and third-party
//! servers take no parent flag. So a small helper joins the process group of the
//! server. It kills that group once the owner is no longer its parent. The group
//! ID cannot be reused while the helper is a member.
//!
//! Windows needs no helper, because the kill-on-close Job Object covers the tree.

use crate::{ChildProcessHandle, SandboxSysError};
use std::convert::Infallible;
use std::path::Path;

/// Line that the guard prints once it watches its owner.
#[cfg(unix)]
const ARMED: &str = "armed";

/// Time between two owner checks.
#[cfg(unix)]
const POLL_PERIOD: std::time::Duration = std::time::Duration::from_millis(250);

/// Running guard. A drop stops and reaps it, but leaves the rest of the group.
#[cfg(unix)]
#[derive(Debug)]
pub(crate) struct GroupGuard(std::process::Child);

#[cfg(unix)]
impl Drop for GroupGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Ties the process group of `handle` to the life of the calling process.
///
/// `guard_bin` is `srx-jail`. The call returns after the guard watches its owner.
/// It does nothing on Windows.
///
/// # Errors
///
/// Returns an error if the guard does not start or does not report that it is
/// armed. The caller must then stop the process tree.
pub fn guard_process_group(
    handle: &mut ChildProcessHandle,
    guard_bin: &Path,
) -> Result<(), SandboxSysError> {
    #[cfg(unix)]
    {
        use std::io::{BufRead, BufReader};
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};

        if handle.pgid <= 1 {
            return Err(SandboxSysError::SpawnFailed(
                "invalid process group id".into(),
            ));
        }
        let mut child = Command::new(guard_bin)
            .arg("--reap-guard")
            .arg(std::process::id().to_string())
            .process_group(handle.pgid)
            .current_dir("/")
            .env_clear()
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| SandboxSysError::SpawnFailed(format!("start reap guard: {e}")))?;
        let stdout = child.stdout.take();
        let guard = GroupGuard(child);
        let mut line = String::new();
        if let Some(out) = stdout {
            BufReader::new(out)
                .read_line(&mut line)
                .map_err(|e| SandboxSysError::SpawnFailed(format!("read reap guard: {e}")))?;
        }
        if line.trim_end() != ARMED {
            return Err(SandboxSysError::SpawnFailed(
                "reap guard did not arm".into(),
            ));
        }
        handle.guard = Some(guard);
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = (handle, guard_bin);
        Ok(())
    }
}

/// Body of `srx-jail --reap-guard <owner-pid>`. It does not return on success.
///
/// The caller must be a member, but not the leader, of a process group that its
/// parent is not in. This rule stops a manual run from killing the caller's own
/// shell job.
///
/// # Errors
///
/// Returns an error for a bad owner PID, for a process group that breaks the rule
/// above, or off Unix.
pub fn run_group_guard(owner_pid: u32) -> Result<Infallible, SandboxSysError> {
    #[cfg(unix)]
    {
        use std::io::Write;

        if owner_pid == 0 {
            return Err(SandboxSysError::SpawnFailed("owner PID must be > 0".into()));
        }
        // SAFETY: These calls read process IDs only. `getpgid` of a dead or
        // foreign parent returns -1, which never equals a live group ID.
        #[allow(unsafe_code)]
        let (group, pid, parent_group) = unsafe {
            (
                libc::getpgrp(),
                libc::getpid(),
                libc::getpgid(libc::getppid()),
            )
        };
        if group == pid || group == parent_group {
            return Err(SandboxSysError::SpawnFailed(
                "reap guard must join the process group that it guards".into(),
            ));
        }
        // SAFETY: `SIG_IGN` is a valid disposition for these signals. A group
        // stop sends `SIGTERM`, and the guard must outlive a server that traps it.
        #[allow(unsafe_code)]
        unsafe {
            libc::signal(libc::SIGTERM, libc::SIG_IGN);
            libc::signal(libc::SIGINT, libc::SIG_IGN);
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
        }
        // A failed write means that the owner is gone. The loop then ends at once.
        let mut out = std::io::stdout();
        let _ = writeln!(out, "{ARMED}").and_then(|()| out.flush());
        while std::os::unix::process::parent_id() == owner_pid {
            std::thread::sleep(POLL_PERIOD);
        }
        // SAFETY: PID 0 targets the caller's own group, checked above to be the
        // guarded group. `SIGKILL` also ends the guard.
        #[allow(unsafe_code)]
        unsafe {
            libc::kill(0, libc::SIGKILL);
        }
        Err(SandboxSysError::SpawnFailed(format!(
            "group kill failed: {}",
            std::io::Error::last_os_error()
        )))
    }
    #[cfg(not(unix))]
    {
        let _ = owner_pid;
        Err(SandboxSysError::Unsupported("reap guard needs Unix".into()))
    }
}
