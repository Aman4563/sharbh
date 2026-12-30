# Consolidated EGM Goldfish Review Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Accepted Review Record (Zero Open Blockers)
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md)

---

## Stage Reports

* **Stage 5 (Initial Zoom Out + Inventive Catalyst):** [zoom_out_report.md](./zoom_out_report.md)
* **Stage 6 (Comprehension Test):** [comprehension_report.md](./comprehension_report.md)
* **Stage 7 (Critic Review — Design, Structural, Style):** [critic_report.md](./critic_report.md)
* **Stage 8 (Intermediate Zoom Out Re-Audit):** [intermediate_zoom_out_report.md](./intermediate_zoom_out_report.md)
* **Stage 9 (Implementation Readiness, Codebase Details, Style):** [implementation_readiness_report.md](./implementation_readiness_report.md)

---

## Traceability Matrix and Remediation Summary

| Priority | Theme | Source Stages | Resolution in `design/updater.md` |
| :--- | :--- | :--- | :--- |
| 🔴 Blocker | Zero-dep `tools/srx-xtask` cannot sign `TUF`/`DSSE` or encode `ocpatch-v1`; 5-file layout duplicated `StaticHubSnapshot`. | Stage 5, 9 | Kept `tools/srx-xtask` zero-dep; delegated signing to `srx update sign-release`; reused single `StaticHubSnapshot` inside `ReleaseTrustBundle`. |
| 🔴 Blocker | `KERNEL_V17` `tuf_release_state` duplicated `plugin_taps` and broke `V17 -> V16` rollback. | Stage 5, 6, 7, 9 | Eliminated `KERNEL_V17`; moved release `TUF` monotonic state to prefix-scoped `<prefix>/.srx-update-state.toml` (`0600` / user DACL). |
| 🔴 Blocker | `Boot Watchdog` double-increment, concurrent CLI races, split-brain swap, and `0 B` RSS contradiction. | Stage 5, 6, 7, 9 | Inverted trial supervision into transient `N-1` `srx` parent (`10–60 s`, then `0 B` idle); single `srxd.trial.lock` + `.srx-update.lock`; explicit `UpdatePhase` state machine; excluded `--once-ready-print`, `--version`, `--help`. |
| 🔴 Blocker | Non-atomic SQLite rollback missed `org_policy_state`, `consumed_receipts`, `paired_devices.revoked`, and `-wal`/`-shm` sidecars. | Stage 5, 6, 7, 9 | Added `DbCustodyLock`, WAL checkpoint + sidecar removal, `pending_reapply` `0600` recovery journal before swap, lattice joins for all 5 tables, `24 h` GC exemption for active `N-1` backup, and `srx-store` journal check on open. |
| 🔴 Blocker | Broken `TUF` `N -> N+1` rotation chain, stale-root check, Hub/release root reuse, unguarded `--signers`, and cross-envelope mix-and-match. | Stage 5, 7, 9 | Added disjoint `>= 2-of-3` Release Root, `root_chain: Vec<HubDsseEnvelope>`, persisted full `TufRootMetadata` JSON, cross-envelope equality, raw Ed25519 SHA-256 revocation across `TUF` and `SSHSIG`, and `OrgMdm` override bans. |
| 🔴 Blocker | Non-existent `schema/srx.cedarschema` and free function `srx-sys::write_atomic_under`; leaf-binary import mismatch (`srx` vs `srxd`). | Stage 9 | Fixed paths to `crates/srx-policy/schema/srx.cedarschema`, `engine.rs`, `baseline.cedar`; used `OsFs::write_atomic_under(&NativeFs, ...)`; created shared `crates/srx-sys/src/update_state.rs`. |
| 🔴 Blocker | Wave D lacked `--require-signed`, `.msi` signing, and `environment: release` on build jobs; misstated existing `macos.rs` `stapler`. | Stage 5, 9 | Added `--require-signed` to `PackageOpts` and `release.rs`; added `environment: release` to `build-macos`, `build-windows-x64`, `build-windows-arm64`; fixed `macos.rs` (`.app`/`.pkg` + `spctl`) and `windows.rs` (`.msi` signing + `verify`). |
| 🔴 Blocker | Mermaid edge label contained literal `<` angle bracket. | Stage 7 | Replaced `< 3` with `below 3` in Mermaid Diagram 2; wired `Native` and `OfflineSigstoreBundle` nodes into `Verify` in Diagram 1. |
| 🟡 Major | `srx` -> `srx-sandbox::hub_download` missing Cargo feature split (`proxy` vs `client-fetch`). | Stage 5, 8 | Added minimal `client-fetch` feature split in Wave B item 7 (`srx-sandbox/Cargo.toml`, `srx-sandbox/src/lib.rs`, `srx/Cargo.toml`). |
| 🟡 Major | `ocpatch-v1` `IdentityDecompressor`-only YAGNI; `gh` bypass; missing `MAX_EXTRACTED_TOTAL_BYTES`; Windows `Expand-Archive`. | Stage 5, 6, 7, 9 | Deferred `ocpatch-v1` to `v0.3.0` with pure-Rust `zstd`; removed `gh` and direct `curl`; added `MAX_EXTRACTED_TOTAL_BYTES = 512 MiB` and pre-extract zip/tar checks; scheduled pure-Rust archive crates for `v0.2.x`. |
| 🟡 Major | Clock conflation (`Instant` vs UTC), missing role TTL caps, offline `--from-dir` freeze vs staleness, `min_allowed_semver` conflict. | Stage 5, 6, 7 | Split online/offline freshness policies; persisted `last_verified_utc_secs`; added per-role TTL caps; deferred `min_allowed_semver` commit until `boot_healthy = true`; halted automatic rollback across floor bumps. |
| 🟡 Major | MacOS bare Mach-O stapling, client `spctl` OCSP stall, Windows PE fallback, `in-toto` vs `OfflineSigstoreBundle`, native sig order. | Stage 5, 6, 7, 9 | Restricted stapling to `.app`/`.dmg`/`.pkg`; switched client to offline `codesign` + Team ID pin; delegated Windows verify to `signtool`/PowerShell; reused `OfflineSigstoreBundle`; ordered native sig check before `staged_srx --version`. |
| 🟡 Major | ASD-STE100 sentence lengths, `-ing` verb forms, `seamless`, `Guarantee`, missing links, undefined glossary terms. | Stage 6, 7, 9 | Rewrote prose in ASD-STE100 Issue 9, removed `seamless` and `Guarantee`, expanded glossary, linked all existing repo files, and calibrated NFR targets. |
| 🟢 Nit | `allowed_ssh_key_sha256s` location, `KernelError` name, `.srx-update.lock` caller split, `Create`/`Modify` markers, `RPN` column, `> [!NOTE]`. | Stage 7, 8, 9 | Applied all nits across `design/updater.md`. |
