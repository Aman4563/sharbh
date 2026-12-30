# Stage 9 Implementation Readiness, Codebase Details, and Style Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Review Record
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md) `DetailedRange` (lines 255–330)

---

## Implementation Readiness (`egm-implementation-readiness`) & Codebase Details (`egm-codebase-details`)

### Blockers

1. **Non-existent path `schema/srx.cedarschema` (line 264):** Actual path is `crates/srx-policy/schema/srx.cedarschema` (embedded by `crates/srx-policy/src/engine.rs:25`), with baseline rules in `crates/srx-policy/policies/baseline.cedar`. Actions share `context: SecurityContext` (no standalone action attributes).
2. **Non-existent free function `srx-sys::write_atomic_under` (line 271):** `write_atomic_under` is a trait method on `OsFs` (`crates/srx-sys/src/lib.rs:138–143`), implemented by `NativeFs` taking `(&ConfinedDir, rel_path: &str, bytes: &[u8])` (`crates/srx-sys/src/fs.rs:424`).
3. **Broken leaf-binary boundary & watchdog placement (lines 269–279):** `srx` and `srxd` are separate leaf binaries (`srxd` cannot import `srx::update`). Place shared `UpdateState`, path resolution, and `rollback_standalone_slot` inside a shared library crate (`srx-sys` or `srx-kernel`). `srx/src/client.rs` is short-lived and cannot run a `10 s` timer; run the healthy-commit timer inside `srxd`'s `serve_daemon` task. Explicitly exclude `--once-ready-print`, `--version`, and `--help` from `boot_attempts`. Specify how `srx update` discovers `state_dir` and how `srxd` infers `<prefix>`.
4. **Zero-dep `tools/srx-xtask` cannot sign `TUF`/`DSSE` or encode `ocpatch-v1` (line 286):** `tools/srx-xtask/Cargo.toml` has empty `[dependencies]`. Invoke a workspace binary subcommand (e.g., `srx release-sign` or `Tantrh/hub` signer) from `release.yml`, keeping `tools/srx-xtask` pure zero-dep orchestration. Output a single `StaticHubSnapshot` envelope rather than 5 separate JSON files.
5. **Wave D `--require-signed`, `.msi` signing, and `environment: release` gaps (lines 289–292):**
   - `tools/srx-xtask/src/package/mod.rs` (`PackageOpts`) and `tools/srx-xtask/src/release.rs` (`cargo xtask release dist`, invoked by `release.yml`) lack `--require-signed`.
   - `.github/workflows/release.yml` build jobs (`build-macos`, `build-windows-x64`, `build-windows-arm64`) do **not** declare `environment: release` or pass signing secrets (`build-windows-arm64` was omitted from Wave D and CUJ 4).
   - `tools/srx-xtask/src/package/macos.rs:629–631` **already** runs `xcrun stapler staple` on `dmg_path`; missing items are `.pkg`/`Sharbh.app` notarization, `spctl --assess --type execute`, and `--require-signed`.
   - `tools/srx-xtask/src/package/windows.rs:246–278` signs `.exe` only and **never** signs `.msi` or `.msix`, silently skips when `signtool` is absent, and lacks HSM support.
6. **Unresolved Wave A #1 enum vs. DTO fork & `TufTargetsMetadata` incompatibility (line 261):** `TufTargetsMetadata` uses `#[serde(deny_unknown_fields)]` with `manifests: BTreeMap<String, HubTargetDigest>` and has no `custom` field. Choose one exact contract (`ReleaseTargetMetadata` or `HubArtifactClass::ReleaseBinary` + cross-repo `Tantrh/hub` note) and define exact field types.

### Majors

7. **`srx-policy/src/hub.rs` delta & wrong owning crate for `TufRootMetadata` (line 262):** `TufRootMetadata` lives in `crates/srx-proto/src/hub.rs:183`. `verify_static_hub_snapshot` already runs `verify_dsse_threshold` and checks `revoked_key_ids` on `timestamp`/`snapshot`/`targets`/`manifest`. Remaining gaps: GA `threshold >= 2-of-3` floor on a **disjoint** release root, `root_chain` `N -> N+1` stepping, release-scoped `300 s` skew, and root/revocation key revocation checks. Reuse `srx-policy::quorum` (`OrgMdmEnvelopeV2`) and `srx-policy::sigstore` (`OfflineSigstoreBundle`).
8. **Missing `KERNEL_V17` constants/visibility/non-rewindable tables (lines 263, 280):** Include `org_policy_state`, `consumed_receipts`, and `paired_devices.revoked`. `KernelStore::conn` is `pub(crate)`; expose public `KernelStore` methods rather than raw `conn` functions. Define full `STRICT` DDL/triggers and `lib.rs` re-exports—or avoid `KERNEL_V17` altogether via a schema-independent `0600` monotonic sidecar file (recommended by Stage 5).
9. **Incomplete `Cedar` contract (line 264):** Specify `action UpdateRelease` in `crates/srx-policy/schema/srx.cedarschema`, `policies/baseline.cedar`, and `engine.rs`, using pre-computed `belowMinSemver: Bool` from Rust.
10. **Missed caller `crates/srx/src/main.rs` & inaccurate `apply_standalone_archive` baseline (lines 270–272):** `AgentCommands::Update(update::UpdateArgs)` in `crates/srx/src/main.rs:647` needs `Option<UpdateSubcommand>`. `apply_standalone_archive` does not back up `bin/srx` on Unix and uses `{name}.old` (not `.sharbh-old-*`) on flat/Windows layouts.
11. **Incomplete `ocpatch-v1` offline helper & `manifests.rs` artifact classification (lines 284–286):** Note `IdentityDecompressor` rejects `Zstd`; specify `classify_artifact`/`scan_artifacts` updates relative to `SHA256SUMS`; specify offline `--from-dir` seam.
12. **Verification commands (lines 294–300):** Add `cargo xtask docs sync`, `cargo xtask arch check --strict`, and `cargo xtask validate`. Mark `adr/0042-updater.md` `(new)` and list `adr/README.md`.

### Nits

13. Add explicit `Create`/`Modify` markers on every file in Waves A–D.
14. Note `serde_json` is dev-dep / optional (`ed25519`) in `srx-proto`; keep round-trip tests in `#[cfg(test)]`.
15. Clarify `scripts/sharbh.wxs` is used only when `has_desktop_crates(repo_root)` is true; note `resolve_online_tag` calls `gh` before `curl`.

### Verified Accurate Baseline Facts
- `Cargo.toml`: `44` active Track A members, `17` excluded `tools/*` crates.
- `srx-store`: `KERNEL_V16_USER_VERSION = 16`, `KERNEL_V16_TABLE_COUNT = 85`; `srx-audit.db` has `7` tables / `14` triggers (`PRAGMA synchronous = FULL;`).
- `crates/srx-sandbox/Cargo.toml` already depends on `srx-policy`; `crates/srx/Cargo.toml` already depends on `srx-sandbox`.
- `scripts/sharbh.wxs`, `specs/proto.md`, `specs/kernel.md`, `cargo xtask docs check`, `cargo xtask research audit-citations` all exist.

---

## ASD-STE100 Style Review (`egm-style`, lines 255–330)

- **Baseline passes:** 0 banned filler words (`seamless`, `robust`, `ensure`, `leverage`, `utilize`); 0 contractions; 0 plain unlinked arXiv IDs.
- **Blockers (5):** Wrong path `schema/srx.cedarschema` (line 264); procedural sentences over 20 words / chained multi-instruction sentences (lines 278, 280, 285, 292).
- **Majors (11):** Procedural sentences over 20 words (lines 262, 279, 290, 291); `-ing` verb forms (`creating`, `executing`, `referencing`, `signing`, `failing`, line 263/265/291); two-instruction sentences (`Wire... and persist...`, `Refuse...; route...`, lines 273–274); 4-word noun cluster (line 275); nested passive participles (line 316); existing repo files written as plain backticks instead of clickable relative Markdown links (lines 261–292).
- **Nits (6):** Unresolved fork on line 261; nominalization on line 270; `-ing` nouns in headings (`Tightening`, `Wiring`, `Code Signing`, lines 259, 282, 288); minor wordiness and long noun stacks (lines 284, 286, 311, 318, 329).
