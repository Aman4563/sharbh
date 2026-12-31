#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! `srx-jail --reap-guard` ends a process group when its daemon dies.

#[cfg(all(unix, feature = "jail"))]
mod unix_tests {
    use srx_sandbox_sys::{
        ChildProcessHandle, JailPlan, guard_process_group, spawn_confined_process,
        terminate_process_group,
    };
    use std::collections::BTreeMap;
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::path::Path;
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant};

    const GUARD_BIN: &str = env!("CARGO_BIN_EXE_srx-jail");
    const DEADLINE: Duration = Duration::from_secs(15);

    /// Kills and reaps the process when a test ends.
    struct Owned(Child);

    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn sleeper(group: i32) -> Owned {
        Owned(
            Command::new("sleep")
                .arg("30")
                .process_group(group)
                .spawn()
                .unwrap_or_else(|e| panic!("spawn sleep: {e}")),
        )
    }

    fn guard(parent_pid: &str, group: Option<i32>) -> Owned {
        let mut cmd = Command::new(GUARD_BIN);
        cmd.args(["--reap-guard", parent_pid])
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(group) = group {
            cmd.process_group(group);
        }
        Owned(cmd.spawn().unwrap_or_else(|e| panic!("spawn guard: {e}")))
    }

    fn first_line(child: &mut Owned) -> String {
        let stdout = child.0.stdout.take().unwrap_or_else(|| panic!("no stdout"));
        let mut line = String::new();
        BufReader::new(stdout)
            .read_line(&mut line)
            .unwrap_or_else(|e| panic!("read guard: {e}"));
        line.trim().to_owned()
    }

    fn exit_status(child: &mut Owned, what: &str) -> std::process::ExitStatus {
        let deadline = Instant::now() + DEADLINE;
        loop {
            if let Ok(Some(status)) = child.0.try_wait() {
                return status;
            }
            assert!(Instant::now() < deadline, "timed out: {what}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn group_exists(pgid: i32) -> bool {
        Command::new("kill")
            .args(["-0", "--", &format!("-{pgid}")])
            .stderr(Stdio::null())
            .status()
            .unwrap_or_else(|e| panic!("run kill: {e}"))
            .success()
    }

    #[test]
    fn guard_kills_its_group_when_the_parent_is_gone() {
        let mut server = sleeper(0);
        let group = i32::try_from(server.0.id()).unwrap_or_else(|e| panic!("pid: {e}"));
        // `u32::MAX` is never the real parent, so the guard sees a dead daemon.
        let mut reaper = guard(&u32::MAX.to_string(), Some(group));

        assert_eq!(exit_status(&mut server, "server ends").signal(), Some(9));
        assert_eq!(exit_status(&mut reaper, "guard ends").signal(), Some(9));
    }

    #[test]
    fn guard_leaves_its_group_alone_while_the_parent_lives() {
        let mut server = sleeper(0);
        let group = i32::try_from(server.0.id()).unwrap_or_else(|e| panic!("pid: {e}"));
        let mut reaper = guard(&std::process::id().to_string(), Some(group));

        assert_eq!(first_line(&mut reaper), "armed");
        std::thread::sleep(Duration::from_millis(600));
        assert!(matches!(server.0.try_wait(), Ok(None)));
        assert!(matches!(reaper.0.try_wait(), Ok(None)));
    }

    #[test]
    fn guard_refuses_a_group_that_it_did_not_join() {
        let own = std::process::id().to_string();
        // Same group as the parent, then a group that the guard leads.
        for group in [None, Some(0)] {
            let mut reaper = guard(&own, group);
            assert_eq!(first_line(&mut reaper), "", "{group:?}");
            assert!(!exit_status(&mut reaper, "guard refuses").success());
        }
        for bad in ["0", "-1", "abc"] {
            let mut reaper = guard(bad, None);
            assert_eq!(first_line(&mut reaper), "", "{bad}");
            assert!(!exit_status(&mut reaper, "guard refuses").success());
        }
    }

    fn confined_sleeper() -> ChildProcessHandle {
        let root = std::env::temp_dir().to_string_lossy().into_owned();
        spawn_confined_process(&JailPlan {
            worktree_root: root,
            read_only_mounts: Vec::new(),
            writable_dirs: Vec::new(),
            command: vec!["sleep".to_owned(), "30".to_owned()],
            clean_env: BTreeMap::from([("PATH".to_owned(), "/bin:/usr/bin".to_owned())]),
            deny_network: false,
            allow_loopback_port: None,
            allow_loopback_bind: false,
            allow_network_bind: false,
            allow_network_inbound: false,
            allow_udp: false,
            allow_unix_socket_dir: None,
            allow_metal: false,
            metal_cache_dir: None,
            restrict_socket_umask: false,
            stdio_piped: false,
            use_seatbelt_if_available: false,
            inherit_handles: Vec::new(),
            allow_debugger: false,
        })
        .unwrap_or_else(|e| panic!("spawn: {e}"))
    }

    #[test]
    fn a_stopped_tree_leaves_no_guard() {
        let mut handle = confined_sleeper();
        let group = handle.pgid;
        guard_process_group(&mut handle, Path::new(GUARD_BIN))
            .unwrap_or_else(|e| panic!("guard: {e}"));

        terminate_process_group(&mut handle, Duration::from_millis(500))
            .unwrap_or_else(|e| panic!("terminate: {e}"));
        drop(handle);
        assert!(!group_exists(group), "a process stays in group {group}");
    }

    #[test]
    fn a_guard_that_cannot_arm_is_an_error() {
        let mut handle = confined_sleeper();
        let result = guard_process_group(&mut handle, Path::new("/usr/bin/true"));
        let _ = terminate_process_group(&mut handle, Duration::from_millis(500));
        assert!(result.is_err());
    }
}
