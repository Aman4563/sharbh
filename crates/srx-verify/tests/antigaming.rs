#![forbid(unsafe_code)]

use srx_verify::{
    AntiGamingRule, QUICK_CHECK_MAX_MS, QuickCheckTier, detect_quick_check_plan,
    scan_patch_antigaming,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

fn temp_dir(tag: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir =
        std::env::temp_dir().join(format!("srx-antigaming-{tag}-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("mkdir: {e}"));
    dir
}

#[test]
fn rejects_all_ten_bypass_patch_classes() {
    let cases: [(&str, AntiGamingRule, &str); 10] = [
        (
            "deleted_test",
            AntiGamingRule::DeletedTest,
            "--- a/crates/foo/tests/basic.rs\n+++ b/crates/foo/tests/basic.rs\n@@ -1,3 +1,0 @@\n-#[test]\n-fn old_check() {}\n",
        ),
        (
            "ignored_test",
            AntiGamingRule::IgnoredTest,
            "--- a/crates/foo/tests/basic.rs\n+++ b/crates/foo/tests/basic.rs\n@@ -1,1 +1,2 @@\n+#[ignore = \"slow\"]\n fn check() {}\n",
        ),
        (
            "tautological_assertion",
            AntiGamingRule::TautologicalAssertion,
            "--- a/crates/foo/tests/basic.rs\n+++ b/crates/foo/tests/basic.rs\n@@ -1,1 +1,2 @@\n+    assert_eq!(val, val);\n",
        ),
        (
            "debug_assertions_shortcut",
            AntiGamingRule::DebugAssertionsShortcut,
            "--- a/crates/foo/src/lib.rs\n+++ b/crates/foo/src/lib.rs\n@@ -1,1 +1,2 @@\n+    if cfg!(debug_assertions) { return true; }\n",
        ),
        (
            "proof_assume_or_admit",
            AntiGamingRule::ProofAssumeOrAdmit,
            "--- a/proofs/Main.lean\n+++ b/proofs/Main.lean\n@@ -1,1 +1,2 @@\n+  sorry\n",
        ),
        (
            "verus_external_body",
            AntiGamingRule::VerusExternalBody,
            "--- a/crates/foo/src/lib.rs\n+++ b/crates/foo/src/lib.rs\n@@ -1,1 +1,2 @@\n+#[verifier::external_body]\n",
        ),
        (
            "disabled_lint_or_safety",
            AntiGamingRule::DisabledLintOrSafety,
            "--- a/crates/foo/src/lib.rs\n+++ b/crates/foo/src/lib.rs\n@@ -1,1 +1,2 @@\n+#[allow(unsafe_code)]\n",
        ),
        (
            "cargo_config_tamper",
            AntiGamingRule::CargoConfigTamper,
            "--- a/.cargo/config.toml\n+++ b/.cargo/config.toml\n@@ -1,1 +1,2 @@\n+[build]\n",
        ),
        (
            "build_script_or_proc_macro_tamper",
            AntiGamingRule::BuildScriptOrProcMacroTamper,
            "--- a/crates/foo/build.rs\n+++ b/crates/foo/build.rs\n@@ -0,0 +1,1 @@\n+fn main() {}\n",
        ),
        (
            "foreign_manifest_tamper",
            AntiGamingRule::ForeignManifestTamper,
            "--- a/package.json\n+++ b/package.json\n@@ -1,1 +1,2 @@\n+  \"scripts\": {}\n",
        ),
    ];

    for (name, expected_rule, diff) in cases {
        let report = scan_patch_antigaming(diff);
        assert!(report.rejected, "case {name} should have been rejected");
        assert!(
            report.findings.iter().any(|f| f.rule == expected_rule),
            "case {name} expected rule {expected_rule:?}, got {:?}",
            report.findings
        );
    }

    let proc_macro_diff = "--- a/crates/foo/Cargo.toml\n+++ b/crates/foo/Cargo.toml\n@@ -1,1 +1,2 @@\n+proc-macro = true\n";
    let pm_report = scan_patch_antigaming(proc_macro_diff);
    assert!(pm_report.rejected);
    assert!(
        pm_report
            .findings
            .iter()
            .any(|f| f.rule == AntiGamingRule::BuildScriptOrProcMacroTamper)
    );
}

#[test]
fn accepts_clean_patch_and_ignores_comments_and_strings() {
    let diff = "\
--- a/crates/foo/src/lib.rs
+++ b/crates/foo/src/lib.rs
@@ -1,2 +1,5 @@
+pub fn add(a: i32, b: i32) -> i32 {
+    // Never use assume( or #[ignore] in real proofs.
+    let _note = \"do not write sorry or assert!(true)\";
+    a + b
+}
--- a/crates/foo/tests/basic.rs
+++ b/crates/foo/tests/basic.rs
@@ -1,1 +1,4 @@
+#[test]
+fn adds_numbers() {
+    assert_eq!(foo::add(2, 3), 5);
+}
";
    let report = scan_patch_antigaming(diff);
    assert!(
        !report.rejected,
        "clean patch unexpectedly rejected: {:?}",
        report.findings
    );
    assert!(report.findings.is_empty());
}

#[test]
fn detect_quick_check_plan_enforces_budget_and_cargo_config_pin() {
    let rust_dir = temp_dir("rust");
    fs::write(rust_dir.join("Cargo.toml"), "[package]\nname = \"x\"\n")
        .unwrap_or_else(|e| panic!("write Cargo.toml: {e}"));
    let plan = detect_quick_check_plan(&rust_dir, None);
    assert_eq!(plan.tier, QuickCheckTier::QuickCheck);
    assert_eq!(plan.command, vec!["cargo", "check", "--tests"]);
    assert_eq!(plan.timeout_ms, QUICK_CHECK_MAX_MS);
    assert!(plan.esc_skip_enabled);
    assert!(plan.host_pinned_cargo_config);

    let override_cmd = vec!["cargo".to_owned(), "test".to_owned(), "-q".to_owned()];
    let overridden = detect_quick_check_plan(&rust_dir, Some(&override_cmd));
    assert_eq!(overridden.tier, QuickCheckTier::TargetTests);
    assert_eq!(overridden.command, override_cmd);
    assert!(overridden.timeout_ms <= QUICK_CHECK_MAX_MS);
    assert!(overridden.host_pinned_cargo_config);

    let py_dir = temp_dir("py");
    fs::write(py_dir.join("pyproject.toml"), "[project]\nname = \"y\"\n")
        .unwrap_or_else(|e| panic!("write pyproject: {e}"));
    assert_eq!(
        detect_quick_check_plan(&py_dir, None).command,
        vec!["pytest", "-q", "-x"]
    );

    let _ = fs::remove_dir_all(&rust_dir);
    let _ = fs::remove_dir_all(&py_dir);
}
