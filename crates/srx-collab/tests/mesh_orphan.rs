#![cfg(all(unix, feature = "compute-mesh"))]
#![forbid(unsafe_code)]

//! A serving `srx-mesh` must not survive the parent that `--parent-pid` names.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Stands in for `srxd`. It removes the worker and its tree on a failed assert.
struct Fixture {
    parent: Child,
    worker: u32,
    base: std::path::PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.parent.kill();
        let _ = self.parent.wait();
        if is_alive(self.worker) {
            let _ = Command::new("kill")
                .args(["-KILL", &self.worker.to_string()])
                .status();
        }
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn is_alive(pid: u32) -> bool {
    let out = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .unwrap_or_else(|e| panic!("run ps: {e}"));
    let stat = String::from_utf8_lossy(&out.stdout);
    let stat = stat.trim();
    !stat.is_empty() && !stat.starts_with('Z')
}

#[test]
fn serving_mesh_exits_when_its_parent_is_killed() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let base = std::env::temp_dir().join(format!("srx-mesh-orphan-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap_or_else(|e| panic!("mkdir: {e}"));

    // The shell starts the worker, then becomes `sleep` with the same PID.
    let mut parent = Command::new("sh")
        .args([
            "-c",
            r#"bin=$1; shift; "$bin" "$@" --parent-pid $$ & echo $!; exec sleep 60"#,
            "sh",
            env!("CARGO_BIN_EXE_srx-mesh"),
            "--egress",
            "lan-vpn-mesh",
        ])
        .arg("--store-dir")
        .arg(base.join("store"))
        .arg("--data-dir")
        .arg(base.join("data"))
        .arg("--staging-dir")
        .arg(base.join("staging"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn parent: {e}"));
    let stdout = parent.stdout.take().unwrap_or_else(|| panic!("no stdout"));
    let mut fixture = Fixture {
        parent,
        worker: 0,
        base,
    };
    // The reader lives to the end, so that the worker can print without a broken pipe.
    let mut reader = BufReader::new(stdout);
    let mut first = String::new();
    reader
        .read_line(&mut first)
        .unwrap_or_else(|e| panic!("read pid: {e}"));
    fixture.worker = first
        .trim()
        .parse()
        .unwrap_or_else(|e| panic!("pid from '{first}': {e}"));

    std::thread::sleep(Duration::from_secs(2));
    assert!(is_alive(fixture.worker), "mesh must run under its parent");

    fixture
        .parent
        .kill()
        .unwrap_or_else(|e| panic!("kill parent: {e}"));
    let _ = fixture.parent.wait();
    let deadline = Instant::now() + Duration::from_secs(10);
    while is_alive(fixture.worker) {
        assert!(
            Instant::now() < deadline,
            "srx-mesh {} survived its parent",
            fixture.worker
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}
