# Stage 6 Comprehension Report — `design/updater.md`

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-30
* **Version:** `0.0.1`
* **Status:** Review Record
* **Standard:** ASD-STE100 Issue 9
* **Target:** [design/updater.md](../../updater.md) (read standalone, zero external context)

---

## What This Document Proposes

This draft RFC defines the `v0.2.0+` release code-signing, update verification, and rollback architecture for Sharbh across the existing `44` active Track A crates and `17` excluded `tools/*` crates without adding a new crate or daemon. It pairs the existing `SSHSIG` release signature check with `ADR-0014` `TUF`/`DSSE v1 PAE` metadata (including `M-of-N` root rotation, expiration, revocation, and monotonic `tuf_release_state`) and `OrgMdm` `Cedar` policy tightening. It also wires opt-in `ocpatch-v1` delta updates, retains an `N-1` rollback slot with `srx update rollback` and a 3-crash/`60 s` `Boot Watchdog`, reconciles non-rewindable SQLite security tables across schema rollbacks, and enforces mandatory macOS and Windows native code signing on non-draft GA release tags in `.github/workflows/release.yml`.

## How It Works End to End

During a GA release tag build, `.github/workflows/release.yml` signs macOS binaries inside-out (with notarization, stapling, and `spctl` checks), Authenticode-signs Windows `.exe`/`.msi` artifacts with RFC 3161 timestamps, emits `SSHSIG v1` signatures, `TUF`/`DSSE v1 PAE` metadata (`root`, `targets`, `snapshot`, `timestamp`, `revocation`), optional `ocpatch-v1` deltas, and GitHub `in-toto` provenance. On explicit `srx update` (or offline `--from-dir`), the client fetches through loopback `srx-proxy` (or reads symlink-free local media), verifies `SSHSIG`, `TUF`/`DSSE` monotonicity against `tuf_release_state`, `OrgMdm` rules, and native platform signatures, optionally applies a verified `ocpatch-v1` delta with full-archive fallback, stages binaries into slot `N` while preserving `N-1` (`.prev`), and writes `update_state.toml` (`0600`). While `pending_trial == true`, startup tracks `boot_attempts`; after `10 s` of healthy `srxd` runtime it commits `boot_healthy = true`, whereas three crashes inside `60 s` (or manual `srx update rollback`) restore `N-1` and the `FF-250` `.pre-v<N>.bak` SQLite backup, re-apply non-rewindable security rows (`plugin_revocations`, `plugin_taps`, `tuf_release_state`) inside one `BEGIN IMMEDIATE` transaction, leave `srx-audit.db` untouched, and emit a `FULL`-sync audit receipt.

---

## Findings

1. **Blocker — `Boot Watchdog` double-increment, window expiry, and self-swap mechanics** (lines 20, 76, 129–131, 143, 277–278): Both `srxd` and `srx` wrapper increment `boot_attempts`, causing rollback after 2 launches instead of 3. Window rollover after `60 s`, launcher identity, `srx` crash-before-spawn, and Windows locked-`.exe` self-swap are unspecified.
2. **Blocker — `srx-proxy` vs. `AirgapLocal` and zero-daemon footprint** (lines 23, 45, 54, 69, 99, 119, 215, 274): Undefined how loopback `srx-proxy` reaches GitHub Releases under `AirgapLocal`, how it starts without a daemon, and which flag/config enables outbound update egress.
3. **Blocker — Schema-rollback reconciliation mismatches and missing failure paths** (lines 41, 110, 151–155, 263, 278): §4 references `epoch` and `crl_epoch` (absent from `tuf_release_state`), omits `max()` rules for non-integer fields, and omits behavior when `active_schema_version == previous_schema_version`, when `.pre-v<N>.bak` expired, or when a crash occurs mid-swap with the `0600` recovery journal.
4. **Major — Pure-Rust archive extraction missing from Wave C tasks** (lines 45, 120, 274, 282–286): Wave C heading promises pure-Rust extraction, yet items 9–11 omit it.
5. **Major — `libexec/sharbh` directory swap and post-rollback lifecycle** (lines 21, 76, 138–141, 270, 276): Directory rename semantics, `srxd` location, whether failed `N` is retained, and stopping running `srxd` before manual rollback are unstated.
6. **Major — Contradictory milestones for `ocpatch-v1` and `in-toto` verification** (lines 53, 69–71, 83, 101, 117, 163, 244, 282–286, 292): `CUJ 1`/§2 say `v0.2.0` while `GTM`/`Wave C` say `v0.2.x`; `in-toto` flips between mandatory and optional `--verify-provenance` with no assigned Wave task.
7. **Major — Windows PE verification fallback and trust-root bootstrapping** (lines 109, 161–162, 228): Unspecified depth of PE fallback, `OrgMdm` rule when `signtool` is absent, and storage/bootstrap location for pinned Apple `Team ID` and initial `TUF` root keys.
8. **Major — Undefined project-specific terms and unlinked paths**: `plugin_taps`, `FF-250`, `Track B`/`./prangri`/`./shulni`, `srx-kernel.db`, `srx-audit.db`, `FULL`-sync receipt, `AuditCategory`, `CRL tombstone`, `BundleDigest`, `Dormant`/`Revoked`, `InstallOrigin`, `ConfigWeakenDenied`, `Tier 1 test`, `Stage 8 split item`, `srx-sys::write_atomic_under`, `srx-wasm`, `forbid`-only `Cedar` policies, and `adr/0042-updater.md` (new vs. existing).
9. **Major — Clock-skew policy conflates monotonic and wall clocks** (lines 111, 235): Monotonic clocks reset on reboot and cannot compare against UTC `expires_utc_secs`.
10. **Nit — `SSHSIG` requirement in `v0.3.0+`** (line 108): Clarify online vs. offline status.
11. **Nit — `srx update --yes` opt-in semantics** (lines 70, 116): Clarify delta opt-in vs. confirmation skip and default behavior without `--yes`.
12. **Nit — `24 h` cleanup of `.rolled-back-v<V_new>-<ts>` without a daemon** (line 152): State what triggers deletion after `24 h`.
13. **Nit — Minor terminology gaps**: Briefly define each `TUF` role, `IdentityDecompressor`, `BiDi`, macOS verify `--deep` distinction, `scripts/sharbh.wxs` link, Wave A #1 single type choice, size-cap rationale, and `in-toto` receipt filename.
