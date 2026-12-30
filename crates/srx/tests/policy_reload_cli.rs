//! CLI checks for `srx policy reload` that need no running `srxd`.

#[cfg(unix)]
mod unix_tests {
    use std::path::{Path, PathBuf};
    use std::process::{Command, Output};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const DIGEST: &str = "0000000000000000000000000000000000000000000000000000000000000000";

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Result<Self, std::io::Error> {
            let dir = std::env::temp_dir().join(format!("srx-pr-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir)?;
            Ok(Self(dir))
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn reload(dir: &Path, bundle: &Path) -> Result<Output, std::io::Error> {
        Command::new(env!("CARGO_BIN_EXE_srx"))
            .args(["policy", "reload", "--bundle"])
            .arg(bundle)
            .args(["--sha256", DIGEST, "--state-dir"])
            .arg(dir)
            .output()
    }

    #[test]
    fn reload_requires_a_digest_pin() -> TestResult {
        let out = Command::new(env!("CARGO_BIN_EXE_srx"))
            .args(["policy", "reload", "--bundle", "bundle.cedar"])
            .output()?;
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("--sha256"), "{stderr}");
        Ok(())
    }

    #[test]
    fn reload_without_daemon_fails_closed() -> TestResult {
        let dir = TempDir::new("nodaemon")?;
        let bundle = dir.0.join("bundle.cedar");
        std::fs::write(&bundle, "forbid (principal, action, resource);\n")?;
        let out = reload(&dir.0, &bundle)?;
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("cannot connect to srxd"), "{stderr}");
        Ok(())
    }

    #[test]
    fn reload_rejects_a_symlinked_bundle() -> TestResult {
        let dir = TempDir::new("symlink")?;
        let target = dir.0.join("target.cedar");
        std::fs::write(&target, "forbid (principal, action, resource);\n")?;
        let link = dir.0.join("link.cedar");
        std::os::unix::fs::symlink(&target, &link)?;
        let out = reload(&dir.0, &link)?;
        assert!(!out.status.success());
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            stderr.contains("--bundle") && !stderr.contains("cannot connect"),
            "{stderr}"
        );
        Ok(())
    }
}
