#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! A supervised `llama-server` must not survive its daemon.
//!
//! `srxd` accepts a spawn request only from its own `srx-llm serve`. So this test
//! runs itself again as a stand-in daemon process. That process uses the real
//! `DaemonRuntime` supervisor and sandbox to start a stub server.
//! Build the guard first: `cargo build -p srx-sandbox --features jail --bin srx-jail`.

#[cfg(unix)]
mod unix_tests {
    use srxd::sup::SupCmd;
    use srxd::{DaemonConfig, DaemonRuntime};
    use std::io::{BufRead, BufReader};
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    use tokio::sync::oneshot;

    /// Set for the stand-in daemon process. Holds its base directory.
    const HOST_ENV: &str = "SRXD_LLAMA_ORPHAN_HOST";
    const READY: &str = "host-ready ";
    const DEADLINE: Duration = Duration::from_secs(15);
    const POLL: Duration = Duration::from_millis(25);

    /// How the stub tells `srxd` that it serves.
    #[derive(Clone, Copy)]
    enum Stub {
        /// Loopback HTTP: prints a URL and writes nothing later.
        Http,
        /// Unix socket: listens on the path that `srxd` passes.
        Uds,
    }

    /// Temporary daemon tree. It also removes any server that a failed test leaves.
    struct Tree {
        base: PathBuf,
        servers: Vec<u32>,
    }

    impl Tree {
        fn new(tag: &str, stub: Stub) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() % 1_000_000_000)
                .unwrap_or(0);
            // A short root keeps socket paths below the macOS `SUN_LEN` limit.
            let base = PathBuf::from(format!("/tmp/srxl-{tag}-{}-{nanos}", std::process::id()));
            for dir in ["s", "w"] {
                std::fs::create_dir_all(base.join(dir))
                    .unwrap_or_else(|e| panic!("mkdir {dir}: {e}"));
            }
            let (usage, serve) = match stub {
                Stub::Http => (
                    "--host HOST --port PORT --api-key-file FILE",
                    "echo 'listening on http://127.0.0.1:49123' >&2\nexec sleep 600",
                ),
                Stub::Uds => (
                    "--socket PATH",
                    "while [ \"$1\" != --socket ]; do shift; done\nexec nc -lkU \"$2\"",
                ),
            };
            let script = format!(
                "#!/bin/sh\n\
                 if [ \"$1\" = --help ]; then echo 'usage: llama-server {usage}'; exit 0; fi\n\
                 echo $$ > \"$TMPDIR/llama.pid\"\n\
                 {serve}\n"
            );
            let bin = base.join("w/llama-server");
            std::fs::write(&bin, script).unwrap_or_else(|e| panic!("write stub: {e}"));
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755))
                .unwrap_or_else(|e| panic!("chmod stub: {e}"));
            std::fs::write(base.join("w/tiny.gguf"), b"GGUF\x03\x00\x00\x00stubweights")
                .unwrap_or_else(|e| panic!("write gguf: {e}"));
            Self {
                base,
                servers: Vec::new(),
            }
        }

        /// PID that the running stub wrote. Removes the file for the next start.
        fn take_server_pid(&mut self) -> u32 {
            let path = self.base.join("s/run/scratch/llama.pid");
            let mut pid = None;
            wait_for("stub writes its PID", || {
                pid = std::fs::read_to_string(&path)
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok());
                pid.is_some()
            });
            let pid = pid.unwrap_or_else(|| panic!("no server PID"));
            std::fs::remove_file(&path).unwrap_or_else(|e| panic!("remove PID file: {e}"));
            self.servers.push(pid);
            pid
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            for pid in self.servers.iter().filter(|pid| is_alive(**pid)) {
                signal(*pid, "-KILL");
            }
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }

    /// The stand-in daemon process. Dropping it sends `SIGKILL`.
    struct Host(Child);

    impl Drop for Host {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    impl Host {
        /// Starts a daemon on `tree` and returns once its server is ready.
        fn start(tree: &Tree) -> Self {
            let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
            let mut child = Command::new(exe)
                .args(["--exact", "unix_tests::host_process", "--nocapture"])
                .env(HOST_ENV, &tree.base)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap_or_else(|e| panic!("spawn host: {e}"));
            let stdout = child.stdout.take().unwrap_or_else(|| panic!("no stdout"));
            let host = Self(child);
            let ready = BufReader::new(stdout)
                .lines()
                .map_while(Result::ok)
                .any(|line| line.contains(READY));
            assert!(ready, "host ended before its server was ready");
            host
        }

        /// `SIGKILL`: no handler and no `Drop` runs in the daemon.
        fn kill(mut self) {
            self.0.kill().unwrap_or_else(|e| panic!("kill host: {e}"));
            let _ = self.0.wait();
        }
    }

    fn signal(pid: u32, flag: &str) {
        let _ = Command::new("kill")
            .args([flag, &pid.to_string()])
            .stderr(Stdio::null())
            .status();
    }

    fn ps(args: &[&str]) -> String {
        let out = Command::new("ps")
            .args(args)
            .output()
            .unwrap_or_else(|e| panic!("run ps: {e}"));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// A zombie counts as dead: it runs no code and holds no socket.
    fn is_alive(pid: u32) -> bool {
        let stat = ps(&["-o", "stat=", "-p", &pid.to_string()]);
        let stat = stat.trim();
        !stat.is_empty() && !stat.starts_with('Z')
    }

    /// Children of `parent` whose command line contains `needle`.
    fn children_of(parent: u32, needle: &str) -> Vec<u32> {
        ps(&["-A", "-ww", "-o", "pid=,ppid=,command="])
            .lines()
            .filter(|line| line.contains(needle))
            .filter_map(|line| {
                let mut cols = line.split_whitespace();
                let pid: u32 = cols.next()?.parse().ok()?;
                let ppid: u32 = cols.next()?.parse().ok()?;
                (ppid == parent).then_some(pid)
            })
            .collect()
    }

    fn wait_for(what: &str, mut done: impl FnMut() -> bool) {
        let deadline = Instant::now() + DEADLINE;
        while !done() {
            assert!(Instant::now() < deadline, "timed out: {what}");
            std::thread::sleep(POLL);
        }
    }

    fn serve_as_daemon(base: &Path) {
        let mut cfg = DaemonConfig::zero_config(base.join("s"), base.join("w"));
        cfg.cli_overrides_jcs = Some(
            serde_json::json!({
                "llm.llama_server_path": base.join("w/llama-server").to_string_lossy(),
            })
            .to_string(),
        );
        let rt = DaemonRuntime::open(cfg).unwrap_or_else(|e| panic!("open runtime: {e}"));
        let (reply, result) = oneshot::channel();
        rt.sup_handle()
            .tx
            .blocking_send(SupCmd::SpawnLlama {
                model_path: base.join("w/tiny.gguf").to_string_lossy().into_owned(),
                reply,
            })
            .unwrap_or_else(|e| panic!("send SpawnLlama: {e}"));
        let resp = result
            .blocking_recv()
            .unwrap_or_else(|e| panic!("recv SpawnLlama: {e}"))
            .unwrap_or_else(|e| panic!("SpawnLlama failed: {e}"));
        println!("{READY}{}", resp.uds_path.unwrap_or_default());
        // Only the parent test ends this process. The bound stops a stray one.
        std::thread::sleep(Duration::from_secs(120));
    }

    /// Entry point of the stand-in daemon. Does nothing in a normal test run.
    #[test]
    fn host_process() {
        if let Some(base) = std::env::var_os(HOST_ENV) {
            serve_as_daemon(Path::new(&base));
        }
    }

    #[test]
    fn llama_server_exits_when_the_daemon_is_killed() {
        let mut tree = Tree::new("kill", Stub::Http);
        let host = Host::start(&tree);
        let server = tree.take_server_pid();
        assert!(is_alive(server), "server must run under its daemon");

        host.kill();
        wait_for("llama-server exits after its daemon is killed", || {
            !is_alive(server)
        });
    }

    #[test]
    fn next_daemon_does_not_adopt_or_collide_with_an_orphan() {
        let mut tree = Tree::new("next", Stub::Uds);
        let host = Host::start(&tree);
        let orphan = tree.take_server_pid();
        // Force an orphan: remove the guard before the daemon dies.
        for guard in children_of(host.0.id(), "--reap-guard") {
            signal(guard, "-KILL");
        }
        host.kill();
        assert!(is_alive(orphan), "this test needs a live orphan");

        let next = Host::start(&tree);
        let server = tree.take_server_pid();
        assert_ne!(server, orphan, "the next daemon adopted the orphan");
        assert!(is_alive(server), "the next daemon has no server");
        assert!(is_alive(orphan), "the orphan must not be needed or touched");
        let sock = tree.base.join("s/run/sock/llama.sock");
        wait_for("the socket accepts a connection", || {
            std::os::unix::net::UnixStream::connect(&sock).is_ok()
        });

        next.kill();
        wait_for("the server of the next daemon exits", || !is_alive(server));
    }
}
