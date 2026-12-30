# Stage 5 Initial Zoom Out and Inventive Catalyst Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Review Record
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md) (lines 1–330)

---

## Zoom Out Findings (`egm-zoom-out`)

### Blocker

1. **Zero-dep `tools/srx-xtask` cannot sign `TUF`/`DSSE` or encode `ocpatch-v1`; 5-file layout duplicates `StaticHubSnapshot`** (lines 286, 292). `tools/srx-xtask/Cargo.toml` has empty `[dependencies]`. Reuse `StaticHubSnapshot` (`< 2 MiB` single signed envelope) and execute signing in a workspace binary/subcommand invoked by `release.yml`, keeping `tools/srx-xtask` zero-dep orchestration.
2. **`KERNEL_V17` `tuf_release_state` duplicates `plugin_taps` / `TufClientState` and breaks `V17 -> V16` rollback** (lines 41, 77, 110, 149–155, 263). `plugin_taps`, `org_policy_state`, and `TufClientState` already exist. Restoring a `V16` DB deletes `tuf_release_state`. Persist release `TUF` counters in a dedicated `0600` monotonic sidecar file (schema-independent) or reuse `plugin_taps` under a reserved `tap_id`.
3. **Transport and unpacking contradictions** (lines 45, 119–120, 274, 282). `crates/srx/Cargo.toml` uses `srx-sandbox = { default-features = false }` (no HTTP/TLS). Reuse `srx-sandbox/hub_download.rs` behind an explicit one-shot opt-in fetch adapter (removing `gh release list` bypass in `resolve_online_tag`). Either specify exact pure-Rust archive crates or defer subprocess-free unpacking cleanly out of `v0.2.0` scope.

### Major

4. **Over-stacked verification ignores existing `srx-policy::hub` and `srx-policy::sigstore` helpers** (lines 52, 108–111, 162, 262, 271–273). `hub.rs` already has `verify_dsse_threshold`, `revoked_key_ids`, and root rotation; `sigstore.rs` already has `OfflineSigstoreBundle` (matching `actions/attest-build-provenance@v4`). Scope `>= 2-of-3` strictly to the disjoint release root, add `N -> N+1` stepping and clock skew, and reconcile `DEFAULT_ALLOWED_SIGNERS` (3 keys) vs. `DEFAULT_TRINITY_TUF_ROOT_JSON` (5 keys).
5. **YAGNI: `ocpatch-v1` with `IdentityDecompressor` adds zero compression savings** (lines 42, 52, 116–118, 244, 284–286). Defer `ocpatch-v1` wiring to `v0.3.0` alongside the pure-Rust `zstd` `DeltaDecompressor`; ship `v0.2.0` with signed full archives only.
6. **Inaccurate macOS/Windows signing baseline** (lines 43, 290–291). `macos.rs` already runs `xcrun stapler staple` on `dmg_path` (missing `.pkg`/`Sharbh.app` notarization, `spctl --assess`, `--require-signed`); `windows.rs` signs `.exe` only and never signs `.msi`.
7. **Boot Watchdog and `update_state.toml` structural gaps** (lines 137–145, 276–279). Scope `update_state.toml` per install prefix, increment `boot_attempts` solely inside `srxd` startup (not arbitrary `srx` CLI calls), note loader-level crashes require manual `srx.prev`, and exempt the retained `N-1` `.pre-v<N>.bak` backup from `24 h` GC.
8. **Incomplete `Cedar` / `OrgMdm` reuse contract** (lines 112, 264). Reuse `crates/srx-policy/src/quorum.rs` (`OrgMdmEnvelopeV2`), target `crates/srx-policy/schema/srx.cedarschema`, `engine.rs`, and `policies/baseline.cedar`, and pass pre-evaluated `belowMinSemver: Bool` from Rust.

### Nit

9. Pick one wire type in Wave A item 1 (`ReleaseTargetMetadata` DTO vs. `HubArtifactClass::ReleaseBinary`).
10. Delegate Windows Authenticode verification to OS `signtool verify /pa /all` / PowerShell `Get-AuthenticodeSignature` / `WinVerifyTrust` instead of hand-rolling PE PKCS#7 in pure Rust.
11. Align `CUJ 1` delta target version with `GTM` / `Wave C`.
12. Mark `adr/0042-updater.md` as `(new)` and note why macOS client verify uses `--verify` flags distinctly from signing.

---

## Inventive Catalyst Contradictions (`egm-inventive-catalyst`)

### Blocker

1. **Non-rewindable security tables vs. schema rollback (`V17 -> V16`):** Extract monotonic security state (`tuf_release_state`, `plugin_revocations`, `plugin_taps`, `org_policy_state`, `consumed_receipts`, `paired_devices.revoked`) into a schema-independent `0600` monotonic sidecar journal replayed with monotonic lattice join guards on any DB restore.
2. **Zero-daemon `0 B` RSS vs. autonomous `Boot Watchdog`:** Invert trial supervision into the already-known-good `N-1` binary strictly as a *transient* parent during `srx update --yes` (`10–60 s` only, then `0 B` idle RSS), plus gate `srxd` retries on a single `srxd.trial.lock` (never concurrent `srx` CLI invocations).

### Major

3. **`AirgapLocal` `--from-dir` vs. short `TUF` `timestamp` expiry & clock conflation:** Split freshness policy by transport mode (strict short TTL + `300 s` skew online; dedicated staleness warning anchored on strictly advancing versions offline). Separate persisted UTC `last_verified_utc_secs` from intra-process monotonic `Instant`.
4. **Mandatory `SSHSIG` AND `TUF`/`DSSE` vs. rotation/revocation agility:** Make `TUF`/`DSSE` the single authoritative root in `v0.2.0+` clients (binding allowed/revoked `ssh-ed25519` key fingerprints inside `TUF` while still emitting `SHA256SUMS.sig` for `v0.1.x` compatibility).
5. **Loopback `srx-proxy` vs. recovery when `srxd` is down:** Provide an ephemeral one-shot in-process `rustls` fetch adapter reusing `srx-sandbox/hub_download.rs` policy checks when `srxd` is unreachable.
6. **Third signer list (`UpdaterPolicy::pinned_verifying_keys`):** Populate `pinned_verifying_keys` ephemerally from the verified `TUF` target key(s), eliminating a third static key store.
7. **`OrgMdm` `min_allowed_semver` floor vs. rollback of a broken floor-bumping release:** Advance revocation epochs immediately on install, but defer committing `min_allowed_semver` until `boot_healthy = true` after the `10 s` trial.

### Nit

8. Guard `active -> .prev` slot promotion on `pending_trial == false && boot_healthy == true` so a hotfix during a broken trial does not overwrite the last healthy `N-1` binary.
9. Run `spctl --assess` online in CI only; on clients verify local stapled ticket + `codesign --verify --strict` + Team ID pin offline to honor `AirgapLocal`.
10. Use a bounded write timeout + `0600` pending-audit sidecar if `srx-audit.db` is contended during watchdog recovery, and align `CUJ 1` delta version with `Wave C`.
