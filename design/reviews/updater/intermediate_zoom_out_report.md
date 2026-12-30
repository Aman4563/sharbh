# Stage 8 Intermediate Zoom Out Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Review Record
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md) (remediated draft vs. [zoom_out_report.md](./zoom_out_report.md))

---

## Verdict

**Zero Blockers.** After remediation of the 1 Major and 3 Nits below, all Stage 5 findings are closed without over-engineering, new Track A crates, or scope creep.

## Stage 5 Resolution Verification

* **Zero-dep `tools/srx-xtask` & `StaticHubSnapshot` reuse:** Resolved. Signing runs via `srx update sign-release`; `tools/srx-xtask/Cargo.toml` stays empty-dependency.
* **Sidecar state vs. `KERNEL_V17`:** Resolved. Eliminates `KERNEL_V17`; keeps `KERNEL_SCHEMA_VERSION = 16` and `srx-audit.db` unchanged; puts monotonic release `TUF` state in `<prefix>/.srx-update-state.toml`.
* **`hub_download.rs` reuse & archive extraction:** Resolved after Major #1 Cargo feature split (`client-fetch` in `srx-sandbox`, enabled by `srx`).
* **Disjoint `2-of-3` Release Root:** Resolved. Keeps `DEFAULT_TRINITY_TUF_ROOT_JSON` (`threshold: 1`) untouched; reuses `verify_dsse_threshold` and `OfflineSigstoreBundle`.
* **Deferred `ocpatch-v1`:** Resolved. Deferred to `v0.3.0` alongside pure-Rust `zstd`.
* **macOS/Windows baseline:** Resolved. Matches `macos.rs` (`dmg_path` stapled) and `windows.rs` (`.exe`-only).
* **Transient `N-1` `Boot Watchdog`:** Resolved. Serialized on `.srx-update.lock` with `srxd.trial.lock` and loader-crash floor.
* **Cedar / `OrgMdm` reuse:** Resolved. Reuses `OrgMdmEnvelopeV2`, `srx.cedarschema`, `engine.rs`, and `baseline.cedar`.

## Findings & Disposition

| ID | Severity | Finding | Disposition |
| :--- | :--- | :--- | :--- |
| S8-1 | Major | Missing Cargo feature wiring (`srx-sandbox::hub_download` sits behind `feature = "proxy"`, pulling `argon2`/`rcgen`/`keychain`/`hyper-util/server`). | **Fixed:** Split minimal `client-fetch` feature in Wave B item 7 (`srx-sandbox/Cargo.toml`, `srx-sandbox/src/lib.rs`, `srx/Cargo.toml`) with one-shot `tokio` wrapper. |
| S8-2 | Nit | `allowed_ssh_key_sha256s` wording mismatch between §1 and Wave A item 1; Hub catalog `deny_unknown_fields` note. | **Fixed:** Placed `allowed_ssh_key_sha256s` strictly inside signed `ReleaseTargetMetadata`; noted Hub catalogs leave `HubTargetDigest::release` unset. |
| S8-3 | Nit | `KernelStore` error type named `StoreError` instead of `KernelError`. | **Fixed:** Replaced `StoreError` with `KernelError` in Wave A item 3. |
| S8-4 | Nit | Clarify `.srx-update.lock` serialization between transient `N-1` parent and `srxd`. | **Fixed:** Stated parent handles pre-`main()` aborts and `srxd` handles post-`main()` restarts under `.srx-update.lock`. |
