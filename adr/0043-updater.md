# ADR-0043: Release Code Signatures and Updater Rollback Architecture

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-30`
* **Scope:** OS release trust roots, `ReleaseTrustBundle`, `UpdateState`, `Boot Watchdog`, `UpdateRelease` Cedar policy, and non-rewindable SQLite rollback replay (`srx-proto`, `srx-policy`, `srx-store`, `srx-sys`, `srx-sandbox`, `srx`, `srxd`)

## Context

The updater in `crates/srx/src/update.rs` checks detached `SSHSIG` signatures over `SHA256SUMS`. It has no expiry check, no monotonic epoch, no `N-1` backup slot for `bin/srx`, and no automatic recovery after a bad upgrade.

Rolling back a SQLite backup directly would rewind security state such as plugin revocations and consumed receipts. Sharbh needs a pure-Rust, zero-idle-RSS upgrade and rollback design that preserves all existing workspace boundaries (`44` active Track A crates, zero-dependency `tools/srx-xtask`, and unchanged `srx-audit.db` DDL).

See [design/updater.md](../design/updater.md) for the full RFC, threat model, and phased plan.

## Decision

1. **Disjoint Release Root and `ReleaseTrustBundle`:** Wrap `StaticHubSnapshot` with `root_chain` (`<= 16` sequential `v -> v+1` root-rotation links) in `srx-proto`. Embed optional `ReleaseTargetMetadata` inside `HubTargetDigest::release` so Hub catalog snapshots stay unchanged. Pin `DEFAULT_RELEASE_TUF_ROOT_JSON` (`threshold: 2` of `3`) separately from `DEFAULT_TRINITY_TUF_ROOT_JSON` (`threshold: 1`, [ADR-0014](./0014-platforms.md)).
2. **Unified Key Revocation and Split Clock Policy:** Check `TufRevocationMetadata::revoked_key_ids` by key ID and raw Ed25519 public-key SHA-256 hex across all roles and `allowed_ssh_key_sha256s`. Online fetches enforce `generated_utc_secs <= effective_now + 300` and per-role max TTLs (`timestamp` `7 d`, `snapshot` `30 d`, `targets` `90 d`, `root` `365 d`). Offline `--from-dir` warns on stale `timestamp` but rejects monotonic regressions.
3. **`OrgMdm` `UpdateRelease` Cedar Action:** Add `action UpdateRelease` with `belowMinSemver`, `updateChannel`, `updateMirrorOrigin`, and `updateFromDir` in `crates/srx-policy/schema/srx.cedarschema` and `baseline.cedar`. Match mirror origins by exact parsed `(scheme, host, port)` and path `/` boundary.
4. **Prefix-Scoped Sidecar State and Transient `Boot Watchdog`:** Keep monotonic release state in `<prefix>/.srx-update-state.toml` (`0600`, atomic writes via `srx-sys::update_state`). Guard `.prev` promotion so only `Committed && boot_healthy` releases enter the `N-1` slot. Exclude `--once-ready-print`, `--version`, and `--help` from `boot_attempts`. Roll back after `3` failed daemon starts inside `60 s`.
5. **Five-Table Non-Rewindable SQLite Rollback Replay:** Do not bump `KERNEL_SCHEMA_VERSION` or modify `srx-audit.db`. Before swapping a schema backup, acquire `DbCustodyLock`, truncate WAL, write and `fsync` `security-rollback-journal.bin` (`0600`, `<= 16 MiB`), swap the verified read-only backup, replay `plugin_revocations`, `plugin_taps`, `consumed_receipts`, `org_policy_state`, and `paired_devices.revoked` with monotonic lattice joins on a raw no-migration connection, then clear the journal. Refuse `KernelStore::open_at` while the journal exists. Exempt the active `N-1` backup from `24 h` GC.
6. **Split `client-fetch` Transport:** Split a minimal `client-fetch` feature off `proxy` in `srx-sandbox` so `srx` routes downloads through `hub_download.rs` without pulling `argon2`, `rcgen`, or `hyper/server`, and `srxd` stays free of `rustls` and `hyper`.

## Consequences

* Release signing keys stay isolated from Hub catalog keys ([ADR-0014](./0014-platforms.md)).
* Rollbacks never rewind plugin revocations ([ADR-0015](./0015-plugin.md)), air-gap receipts ([ADR-0017](./0017-airgap.md)), org policy epochs, or revoked paired devices.
* Operators keep `0 B` idle updater memory and `AirgapLocal` fail-closed defaults ([ADR-0034](./0034-rings.md)).
* `srx-policy::sigstore::OfflineSigstoreBundle` remains available for opt-in or `OrgMdm`-required provenance checks.

## Research Evidence Base

| Paper | Relation | Domain | Application |
| :--- | :--- | :--- | :--- |
| [`W2967772953`](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Grounds offline step-layout and attestation verification via `OfflineSigstoreBundle`. |
| [`RFC9162`](https://www.rfc-editor.org/rfc/rfc9162) | `adopt` | [security](../research/security.md) | Grounds fail-closed rejection of unsigned artifacts and append-only audit receipts. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds `OrgMdm` `forbid`-only `UpdateRelease` policies for channels, mirrors, and floors. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Requires BiDi and control-character checks on paths, mirrors, and `.srx-update-state.toml`. |
