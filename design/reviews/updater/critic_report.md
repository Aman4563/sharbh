# Stage 7 Critic Review Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Review Record
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md) `FeatureRange` (lines 1–254)

---

## Design Critique (`egm-design`)

### Blocker

1. **Broken `TUF` `N -> N+1` root rotation chain, stale-root verification, and missing cross-envelope binding** (lines 108–110): `StaticHubSnapshot` holds only one `root_envelope` and `tuf_release_state` omits full verified `TufRootMetadata`. Anchor rotation at `max(compiled_root, persisted_active_root)` using bounded `root_chain: Vec<HubDsseEnvelope>`. Enforce exact cross-envelope equality (`SHA256SUMS` == feed JSON == `TUF` `targets` == `ocpatch-v1` manifest hash, plus `version`, `channel`, `target`).
2. **Root trust separation violation, unguarded `--signers` override, and SSH-to-TUF revocation gap** (lines 16–18, 44, 108–112): Mandate a disjoint release `TUF` root (`threshold >= 2-of-3`, separate keys from `DEFAULT_TRINITY_TUF_ROOT_JSON`). Forbid `--signers` and custom `TUF` roots under `OrgMdm`. Match revoked keys by raw Ed25519 public key SHA-256 hex digest across both `TUF` and `SSHSIG`.
3. **`ocpatch-v1` archive mismatch, offline `--from-dir` conflict, and `srx-proxy` lifecycle gap** (lines 42, 45, 52, 54, 71, 81, 114–120, 251): `apply_ocpatch_v1` operates on a single `<= 128 MiB` buffer (up to `512 MiB` peak heap), rejects non-loopback URLs (breaking `--from-dir`), and `UpdaterPolicy::default()` uses rejected port `0`. Defer `ocpatch-v1` or define target granularity, offline seam, revocation check, and `512 MiB` heap ceiling. Specify ephemeral transport/TLS/redirect allowlist (`objects.githubusercontent.com`).
4. **`Boot Watchdog` concurrency races, double-increment bug, and split-brain swap window** (lines 20, 50, 75–77, 122–145): Guard `update_state.toml` and swaps with `AdvisoryFileLock`. Only the daemon starter increments `boot_attempts`. Persist crash-safe phase (`Staging -> Swapping -> Trial -> Committing -> Committed | RollingBack -> RolledBack | RollbackFailed`). Stop `srxd`/workers before rollback, define `60 s` rollover semantics, and require IPC + DB sanity probe before committing `boot_healthy = true`.
5. **Non-atomic SQLite rollback misses existing non-rewindable tables and risks WAL corruption** (lines 22, 41, 75–77, 147–155): Acquire `DbCustodyLock`, checkpoint/remove `-wal`/`-shm`/`-journal`, include `org_policy_state`, `consumed_receipts`, and `paired_devices.revoked`, `fsync` a `pending_reapply = true` recovery journal before swap (blocking DB open until replayed), exempt active `.pre-v<N>.bak` from `24 h` GC, fail closed on buffer cap overflow, and store `tuf_release_state` outside evolving `srx-kernel.db` schema (or halt on incompatible table additions).

### Major

6. **Windows file-locking, partial swaps, and missing DACLs** (lines 137–142, 162, 252): Stop `srxd`, add `ERROR_SHARING_VIOLATION` retry backoff, track all replaced files/DLLs/subdirs in `update_state.toml`, and specify per-user Windows DACLs alongside POSIX `0600`/`0700`.
7. **Client-side native signature verification gaps** (lines 43, 52, 81, 89, 157–163): Bare Mach-O CLI binaries cannot be stapled (only `.app`/`.dmg`/`.pkg`). End-user Windows lacks `signtool.exe`. Reconcile `in-toto` optional vs. mandatory status. Verify native signatures **before** executing `staged_srx --version`.
8. **Archive extraction hazards (`tar` symlink escape, Windows `Expand-Archive`, gzip bombs, `gh` bypass)** (lines 45, 119–120, 251): Add `MAX_EXTRACTED_TOTAL_BYTES`, validate tar entries pre-extract (and Windows zip entries), remove `gh release list` bypass in `resolve_online_tag`, use `subtle::ConstantTimeEq` for digest comparisons, and apply `O_NOFOLLOW` + `fstat` to feed JSON reads.
9. **Clock-skew ambiguity, missing role TTL caps, and future-clock poisoning** (line 111): Separate `generated_utc_secs <= effective_now + 300` from strict `expires_utc_secs > effective_now` (`effective_now = max(system_utc, last_verified_utc_secs)`). Enforce per-role max TTLs and define operator recovery from erroneous future-clock poisoning.
10. **`Boot Watchdog` vs. `min_allowed_semver` conflict** (lines 110, 112, 143): Halt automatic rollback across a security-floor bump with explicit diagnostic; defer `min_allowed_semver` commit until `boot_healthy = true`.
11. **`OrgMdm` offline access, mirror boundary confusion, and repo-config isolation** (lines 112, 119): Load `OrgMdm` directly and fail closed when `srxd` is offline; enforce parsed origin + path-segment `/` match on mirror prefixes; exclude repo `.srx/config.toml` during `srx update`.

### Nit

12. Remove `<` angle bracket from Mermaid Diagram 2 edge label (line 131).
13. Fix `AirgapLocal` wording in CUJ 1 (line 69: outbound release-feed egress vs. loopback).
14. Align `Rollback Slot` glossary wording (line 21: sibling `.prev` files/dirs vs. backup directory).
15. Add `#[serde(deny_unknown_fields)]`, `<= 64 KiB` cap, `O_NOFOLLOW`+`fstat`, BiDi check, and `last_backup_path` containment on `update_state.toml`.
16. Open `.pre-v<V_new>.bak` with `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NOFOLLOW` and check `0600` before swap.
17. Bound macOS/Windows OCSP/CRL checks under `< 500 ms` target (`AirgapLocal` offline mode).
18. Define fallback when `srx-audit.db` is busy during watchdog rollback (stage pending audit receipt sidecar).
19. Clarify WiX `.msi` `InstallOrigin::SystemPackage` vs. `Standalone` and `namespaces="file,git"` key note.

---

## Structural Review (`egm-structural`)

### Passed Checks
- Complete header metadata (`# Title`, `Author`, `Date`, `Version`, `Status`, `Standard`, `References`).
- Single H1 with sequential H2 -> H3 hierarchy; all 4 tables balanced; both Mermaid fences use valid flowchart types; all 6 mandatory strategic frameworks present; `design/updater.md` registered in `design/README.md`.

### Findings
- **Blocker (line 131):** Angle bracket `<` inside Mermaid edge label (`"crash (attempts < 3 in 60 s)"`). Replace with `"crash (attempts below 3 in 60 s)"`.
- **Major (lines 95, 101):** Mermaid Diagram 1 `Native` node is a disconnected terminal, and `in-toto` provenance has no producing node. Wire both into `Verify`.
- **Nits:** Wrap derived version/counts in `srx:sync` markers (note: doc-specific prose counts need no unbuilt generator IDs); balance Windows slot layout bullets (line 142); avoid conflating `boot_attempts = 0` inside `TrialN` and manual rollback inside `Watchdog` (lines 128, 133); add bold labels in `### 3. Competitive Positioning and TCO` and RPN column in FMEA (lines 221–239); use `> [!NOTE]` instead of bare `Note:` (line 165); link `ADR-0015`/`ADR-0034` inline (line 191); mirror `M-of-N` and `OrgMdm` explicitly in `G-1`–`G-6`; add key identifiers to Glossary.

---

## ASD-STE100 Style Review (`egm-style`, lines 1–254)

- **Baseline passes:** 0 contractions; 0 exact `.srx/ste-glossary.toml` banned filler words (`ensure`, `leverage`, `utilize`, `prior to`, etc.).
- **Major (16 findings):** Replace banned promotional word `seamless` (line 173); calibrate absolute `Guarantee` (line 51); shorten descriptive sentences over 25 words (lines 41, 43, 71, 77, 144, 221) and procedural sentences over 20 words (lines 49, 52, 53, 109, 112, 118, 151, 153, 155, 243); replace `-ing` verb forms outside declared Technical Names (`rolling`, `reconciling`, `signing`, `stapling`, `retaining`, `committing`, `tightening`, `replacing`, `using`, `matching`); fix passive clauses (`is demoted`).
- **Nit (12 findings):** Clean remaining `-ing` modifiers, informal/non-STE phrasing (`per`, `originated as`, `right after`, `today`, `via`, `ad hoc`), decorative adverbs (`strictly`), uncalibrated adjectives (`fast`, `instant`), and target-label `< 500 ms` / `< 2 s` NFRs as design targets.
