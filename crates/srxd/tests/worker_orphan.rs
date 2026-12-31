#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! No `srxd` worker process may survive its daemon.
//!
//! Each test starts a real `srxd`, makes it spawn the lazy `srx-webview` workers
//! and `srx-llm serve`,
//! signals the daemon, and fails if any daemon child stays alive. It then starts a
//! second daemon on the same state directory, which must get a working worker.
//! Build the workers first:
//! `cargo build -p srx-webview -p srx-llm --bin srx-webview --bin srx-llm`.

#[cfg(unix)]
mod unix_tests {
    use srx_proto::rpc_kind::CMD_LLM_DOCTOR_LOCAL;
    use srx_proto::{
        BrowserOpenReq, CMD_BROWSER_OPEN, CMD_MEDIA_RENDER_PREVIEW, LocalRpcClient,
        MediaRenderPreviewReq, MediaRenderPreviewResp, SocketPlane,
    };
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const DEADLINE: Duration = Duration::from_secs(10);
    const POLL: Duration = Duration::from_millis(25);

    /// Temporary daemon tree. It also removes any worker that a failed test leaves.
    struct Tree {
        base: PathBuf,
        state_dir: PathBuf,
        ws_dir: PathBuf,
        workers: Vec<u32>,
    }

    impl Tree {
        fn new(tag: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() % 1_000_000_000)
                .unwrap_or(0);
            // A short root keeps socket paths below the macOS `SUN_LEN` limit.
            let base = PathBuf::from(format!("/tmp/srxo-{tag}-{}-{nanos}", std::process::id()));
            let state_dir = base.join("s");
            let ws_dir = base.join("w");
            std::fs::create_dir_all(&state_dir).unwrap_or_else(|e| panic!("mkdir state: {e}"));
            std::fs::create_dir_all(&ws_dir).unwrap_or_else(|e| panic!("mkdir workspace: {e}"));
            std::fs::write(
                ws_dir.join("ok.svg"),
                br##"<svg width="16" height="16"><rect width="16" height="16" fill="#00aa55"/></svg>"##,
            )
            .unwrap_or_else(|e| panic!("write svg: {e}"));
            Self {
                base,
                state_dir,
                ws_dir,
                workers: Vec::new(),
            }
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            for pid in self.workers.iter().filter(|pid| is_alive(**pid)) {
                signal(*pid, "-KILL");
            }
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }

    struct Daemon(Child);

    impl Drop for Daemon {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn signal(pid: u32, flag: &str) {
        let _ = Command::new("kill")
            .args([flag, &pid.to_string()])
            .stderr(Stdio::null())
            .status();
    }

    /// A zombie counts as dead: it runs no code and holds no socket.
    fn is_alive(pid: u32) -> bool {
        let out = Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .unwrap_or_else(|e| panic!("run ps: {e}"));
        let stat = String::from_utf8_lossy(&out.stdout);
        let stat = stat.trim();
        !stat.is_empty() && !stat.starts_with('Z')
    }

    fn children_of(parent: u32) -> Vec<u32> {
        let out = Command::new("ps")
            .args(["-A", "-o", "pid=,ppid=,stat="])
            .output()
            .unwrap_or_else(|e| panic!("run ps: {e}"));
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| {
                let mut cols = line.split_whitespace();
                let pid: u32 = cols.next()?.parse().ok()?;
                let ppid: u32 = cols.next()?.parse().ok()?;
                let stat = cols.next()?;
                (ppid == parent && !stat.starts_with('Z')).then_some(pid)
            })
            .collect()
    }

    fn assert_llm_serve_among(workers: &[u32]) {
        let commands: Vec<String> = workers
            .iter()
            .map(|pid| {
                let out = Command::new("ps")
                    .args(["-ww", "-o", "command=", "-p", &pid.to_string()])
                    .output()
                    .unwrap_or_else(|e| panic!("run ps: {e}"));
                String::from_utf8_lossy(&out.stdout).into_owned()
            })
            .collect();
        assert!(
            commands.iter().any(|c| c.contains("srx-llm serve")),
            "srx-llm serve did not start: {commands:?}"
        );
    }

    fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + DEADLINE;
        while !done() {
            assert!(Instant::now() < deadline, "timed out: {what}");
            std::thread::sleep(POLL);
        }
    }

    fn require_sibling_bin(name: &str) {
        let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
        assert!(
            exe.ancestors().any(|dir| dir.join(name).is_file()),
            "missing {name} binary near test exe (build it first)"
        );
    }

    fn call_json<Req: serde::Serialize, Resp: serde::de::DeserializeOwned>(
        client: &mut LocalRpcClient,
        kind: u16,
        req: &Req,
    ) -> Resp {
        let body = serde_json::to_vec(req).unwrap_or_else(|e| panic!("encode request: {e}"));
        let raw = client
            .call_raw(kind, body)
            .unwrap_or_else(|e| panic!("rpc {kind:#06x}: {e}"));
        serde_json::from_slice(&raw).unwrap_or_else(|e| panic!("decode response: {e}"))
    }

    fn start_daemon(state_dir: &Path, ws_dir: &Path) -> (Daemon, LocalRpcClient) {
        require_sibling_bin("srx-webview");
        require_sibling_bin("srx-llm");
        // A private `HOME` keeps worker state out of the real user directory.
        let home = state_dir.with_file_name("h");
        std::fs::create_dir_all(&home).unwrap_or_else(|e| panic!("mkdir home: {e}"));
        let daemon = Daemon(
            Command::new(env!("CARGO_BIN_EXE_srxd"))
                .arg("--state-dir")
                .arg(state_dir)
                .arg("--workspace")
                .arg(ws_dir)
                .env("HOME", &home)
                .env_remove("XDG_CONFIG_HOME")
                .env_remove("XDG_DATA_HOME")
                .env_remove("XDG_STATE_HOME")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn srxd: {e}")),
        );
        let client_sock = state_dir.join("client.sock");
        let mut client = None;
        wait_for("srxd client.sock accepts a connection", || {
            client = LocalRpcClient::connect_with_caps(&client_sock, SocketPlane::Client, 0).ok();
            client.is_some()
        });
        let client = client.unwrap_or_else(|| panic!("connect srxd"));
        (daemon, client)
    }

    /// Makes `srxd` use one browser worker, one media worker and `srx-llm serve`.
    fn use_all_workers(client: &mut LocalRpcClient) {
        let _: serde_json::Value = call_json(client, CMD_LLM_DOCTOR_LOCAL, &serde_json::json!({}));
        let _: serde_json::Value = call_json(
            client,
            CMD_BROWSER_OPEN,
            &BrowserOpenReq {
                profile: "default".to_owned(),
                user_agent_override: None,
                preview_proxy_only: true,
                allow_downloads: false,
            },
        );
        let _: MediaRenderPreviewResp = call_json(
            client,
            CMD_MEDIA_RENDER_PREVIEW,
            &MediaRenderPreviewReq {
                worktree_id: String::new(),
                rel_path: "ok.svg".to_owned(),
                max_width: 16,
                max_height: 16,
                page_index: 0,
            },
        );
    }

    fn assert_no_worker_survives(tag: &str, signal_flag: &str) {
        let mut tree = Tree::new(tag);
        let (mut daemon, mut client) = start_daemon(&tree.state_dir, &tree.ws_dir);
        use_all_workers(&mut client);
        tree.workers = children_of(daemon.0.id());
        assert!(
            tree.workers.len() >= 3,
            "expected browser, media and llm workers, got {:?}",
            tree.workers
        );

        assert_llm_serve_among(&tree.workers);

        signal(daemon.0.id(), signal_flag);
        wait_for("srxd exits", || {
            daemon
                .0
                .try_wait()
                .unwrap_or_else(|e| panic!("wait srxd: {e}"))
                .is_some()
        });

        let deadline = Instant::now() + DEADLINE;
        let survivors = loop {
            let alive: Vec<u32> = tree
                .workers
                .iter()
                .copied()
                .filter(|pid| is_alive(*pid))
                .collect();
            if alive.is_empty() || Instant::now() >= deadline {
                break alive;
            }
            std::thread::sleep(POLL);
        };
        assert!(
            survivors.is_empty(),
            "workers {survivors:?} survived srxd after kill {signal_flag}"
        );

        // A socket that the dead daemon left must not block the next daemon.
        let (next, mut client) = start_daemon(&tree.state_dir, &tree.ws_dir);
        use_all_workers(&mut client);
        tree.workers = children_of(next.0.id());
        assert!(
            tree.workers.len() >= 3,
            "next daemon did not get new workers, got {:?}",
            tree.workers
        );
        drop(next);
        wait_for("workers of the next daemon exit", || {
            !tree.workers.iter().any(|pid| is_alive(*pid))
        });
    }

    #[test]
    fn workers_exit_when_srxd_is_killed() {
        assert_no_worker_survives("kill", "-KILL");
    }

    #[test]
    fn workers_exit_when_srxd_is_terminated() {
        assert_no_worker_survives("term", "-TERM");
    }

    #[test]
    fn workers_exit_when_srxd_is_interrupted() {
        assert_no_worker_survives("int", "-INT");
    }
}
