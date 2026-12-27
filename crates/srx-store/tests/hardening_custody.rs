#![forbid(unsafe_code)]

use srx_kernel::BreakerConfig;
use srx_store::{
    AuditStore, IdentityStore, KernelStore, store_custody_fence_contention_total,
    verify_sidecars_0600_lstat,
};
use std::path::Path;
use std::process::Command;

const PROBE_ENV: &str = "SRX_CUSTODY_PROBE_DB";

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "srx-store-custody-{name}-{}",
        uuid::Uuid::now_v7().simple()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir {}: {e}", dir.display()));
    dir
}

#[test]
fn child_probe_detects_lock_and_sqlite_wal_custody() {
    let Ok(db_str) = std::env::var(PROBE_ENV) else {
        return;
    };
    let db_path = Path::new(&db_str);
    let before = store_custody_fence_contention_total();
    let err = KernelStore::open(db_path);
    assert!(
        err.is_err(),
        "second process must fail to acquire <db_path>.lock"
    );
    assert!(
        store_custody_fence_contention_total() > before,
        "contention counter must increment on WouldBlock"
    );

    // Verify SQLite's own WAL -shm fcntl lock remained held after verify_sidecars_0600_lstat.
    // Leaving WAL mode requires an exclusive lock on the -shm inode, which fails with SQLITE_BUSY
    // while the parent keeps its SQLite WAL connection open.
    let conn = rusqlite::Connection::open(db_path)
        .unwrap_or_else(|e| panic!("raw sqlite open probe: {e}"));
    conn.busy_timeout(std::time::Duration::from_millis(0))
        .unwrap_or_else(|e| panic!("busy_timeout: {e}"));
    let res = conn.execute_batch("PRAGMA journal_mode = DELETE;");
    assert!(
        res.is_err(),
        "raw child journal_mode=DELETE must fail with SQLITE_BUSY while parent holds WAL -shm lock"
    );
}

#[test]
fn pre_open_0600_upgrades_0644_sidecars_and_retains_lock_file() {
    let dir = temp_dir("preopen");
    let db_path = dir.join("srx-kernel.db");
    let lock_path = dir.join("srx-kernel.db.lock");

    // Seed a database with WAL and relax modes to 0644 to simulate pre-upgrade files.
    {
        let _store = KernelStore::open(&db_path).unwrap_or_else(|e| panic!("seed open: {e}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for target in [
                db_path.clone(),
                dir.join("srx-kernel.db-wal"),
                dir.join("srx-kernel.db-shm"),
            ] {
                if target.exists() {
                    std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644))
                        .unwrap_or_else(|e| panic!("chmod 0644 {}: {e}", target.display()));
                }
            }
        }
    }

    // Reopen must repair to 0600 pre-open and pass descriptor-free verify_sidecars_0600_lstat.
    let store = KernelStore::open(&db_path).unwrap_or_else(|e| panic!("reopen: {e}"));
    verify_sidecars_0600_lstat(&db_path).unwrap_or_else(|e| panic!("verify 0600: {e}"));

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for target in [
            db_path.clone(),
            dir.join("srx-kernel.db-wal"),
            dir.join("srx-kernel.db-shm"),
            lock_path.clone(),
        ] {
            if let Ok(meta) = std::fs::symlink_metadata(&target) {
                let mode = meta.permissions().mode() & 0o777;
                assert_eq!(
                    mode,
                    0o600,
                    "{} expected mode 0600, got {mode:o}",
                    target.display()
                );
            }
        }
    }

    drop(store);
    assert!(
        lock_path.exists(),
        "custody lock file must never be unlinked on drop"
    );
    let _reopened =
        KernelStore::open(&db_path).unwrap_or_else(|e| panic!("reopen after drop: {e}"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cross_process_custody_lock_and_same_process_multi_store_open() {
    let dir = temp_dir("multi");
    let kernel_path = dir.join("srx-kernel.db");
    let audit_path = dir.join("srx-audit.db");
    let identity_path = dir.join("srx-identity.db");

    // Same process opens all three distinct stores concurrently without self-contention.
    let kernel = KernelStore::open(&kernel_path).unwrap_or_else(|e| panic!("open kernel: {e}"));
    let _audit = AuditStore::open(&audit_path, BreakerConfig::default())
        .unwrap_or_else(|e| panic!("open audit: {e}"));
    let _identity =
        IdentityStore::open(&identity_path).unwrap_or_else(|e| panic!("open identity: {e}"));

    // Hold the open WAL store in parent while the child probes both lock layers.
    let exe = std::env::current_exe().unwrap_or_else(|e| panic!("current_exe: {e}"));
    let status = Command::new(exe)
        .args(["--exact", "child_probe_detects_lock_and_sqlite_wal_custody"])
        .env(PROBE_ENV, &kernel_path)
        .status()
        .unwrap_or_else(|e| panic!("spawn probe child: {e}"));
    drop(kernel);

    assert!(
        status.success(),
        "child probe failed with status {status:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
