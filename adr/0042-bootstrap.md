# ADR-0042: Self-Host Bootstrap Verifier Security (Checkpoint 0C)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-31`
* **Scope:** External immutable `N-1` verifier bundle, `ed25519_dalek` `DSSE` v1.0 bootstrap manifests and eval receipts, unified `is_bootstrap_protected_path`, scrubbed Refinery/CI launcher, and zero-dependency tool boundary.

## Context

[design/attention.md](../design/attention.md) (`RFC-H1`) split Checkpoint `0C` self-host bootstrap security into its own specification ([design/bootstrap.md](../design/bootstrap.md)). Five gaps exist on `origin/main`:

1. `tools/srx-flow/src/queue.rs::eval_subset` executes candidate-built `cargo xtask` and repo-supplied `--verify-cmd` inside `stage`, which violates `P-04`.
2. `.github/workflows/ci.yml` (`tdd-replay`) builds `srx-xtask` and `srx-verify` from `MERGE_BASE` without `git verify-commit` against `.srx/allowed_signers` and omits `srx-flow`.
3. `tools/srx-xtask/src/tdd.rs::is_trust_sensitive_path` misses security-critical crates (`srx-policy`, `srx-sandbox`, `srx-store`, `srx-kernel`, `srx-proto`, `srx-sys`, `srx-vcs`, `srxd`, `srx-oracle`, `srx-web`, `srx-flow`, `srx-docgen`, `srx`, `srx-agent`, `srx-llm`, `srx-wasm`, `srx-proxy`), `.githooks/`, `.github/workflows/`, and `.srx/`.
4. `promote_execute` writes an unsigned `Refinery-Attestation: sha256:<hex>` trailer without an `ed25519_dalek` `DSSE` v1.0 proof bundle.
5. Candidate `build.rs` and proc-macros inherit ambient environment variables unless scrubbed and jailed.

## Decision

1. **External immutable `N-1` bundle:** Store pinned `N-1` binaries (`srx-xtask`, `srx-verify`, `srx-flow`, mode `0555`) and `bootstrap-manifest.dsse.json` inside `$SRX_BOOTSTRAP_HOME/n-minus-1/` (`0700`, rejected inside repos or worktrees). Verify `O_NOFOLLOW | O_NONBLOCK`, `(dev, ino)` match, owner UID, and constant-time SHA-256 before `exec`. Track monotonic `min_generation` and `trust_root_version` in `bootstrap-state.toml` (`0600`, `<= 16 KiB`).
2. **`ed25519_dalek`-only `DSSE` v1.0 schemas:** Extend `crates/srx-verify/src/dsse.rs` with `BootstrapManifestPredicate` (`https://sharbh.dev/attestation/bootstrap/v1`) and `BootstrapEvalPredicate` (`https://sharbh.dev/attestation/bootstrap-eval/v1`). Reject `SSHSIG` inside `DSSE` envelopes. Keep Git commits SSH-signed by humans. Keep `tools/srx-flow` and `tools/srx-xtask` strictly zero-dependency (`std`-only) by invoking `n-minus-1/srx-verify` out-of-process.
3. **Unified `is_bootstrap_protected_path`:** Add `crates/srx-policy/src/paths.rs::is_bootstrap_protected_path` as a strict superset over `is_review_protected_path` and mirror it in `srx-xtask` and `srx-flow` with a shared golden parity test. Protected diffs force `N-1` authority, emit `[T1:TRUST]`, set `walkthrough_required = true`, and block auto-clear.
4. **Scrubbed and jailed execution:** Run `N-1` static gates before `cargo`. Clear environment variables via `env_clear()` to an explicit allowlist. Strip `RUSTC_WRAPPER`, `RUSTFLAGS`, `*_RUNNER`, `LD_PRELOAD`, `DYLD_*`, `SSH_AUTH_SOCK`, and `*_KEY`/`*_TOKEN`. Run candidate tests with `--offline` under `srx-jail` and `AirgapLocal`. Record `< 4 KiB` RFC 8785 JCS pointers under `"srx_bootstrap_v1"` in frozen `srx-audit.db` v1 (`verify_receipts.ext_jcs`).
5. **Fallback, freeze, and CI parity:** Retain `n-minus-2/` for human-authorized recovery (`OperatorOverride` audit row). Enforce `$SRX_BOOTSTRAP_HOME/FREEZE` within `< 5 s`. Verify `MERGE_BASE` signatures with `git verify-commit` against `.srx/allowed_signers` in CI `tdd-replay`. Keep zero coupling to Track B `Shulni` Stage-2 C11 bootstrap ([ADR-0009](./0009-shulini.md)).

## Consequences

* **Positive:** Closes candidate self-grade gaps with zero new crates (`44` unchanged) and zero new SQLite tables (`KERNEL_V21_DDL`, `94` tables unchanged). Keeps `srx-audit.db` v1, `CapFlags` (`52/64` used), `rpc_kind`, and `srx-flow`/`srx-xtask` dependencies unchanged.
* **Trade-off:** Maintainers sign one offline Ed25519 `DSSE` manifest per verifier generation (`G -> G+1`). Solo laptops set up `$SRX_BOOTSTRAP_HOME` before `SRX_SELF_HOST=1` runs.
* **Deferred:** Diverse Double-Compiling (`rustc` versus an alternate `Edition 2024` compiler) waits on a future reproducible-build RFC.

## Alternatives Considered

* **Candidate-built verifier inside `stage`:** Rejected; violates `P-04`.
* **Bundling Checkpoint `0C` into `RFC-H1`:** Rejected; couples host bootstrap security to `HAVO` `v19` schema work.
* **Linking `ed25519-dalek` inside `srx-flow`/`srx-xtask`:** Rejected; breaks the zero-dependency `std`-only tool boundary.
* **Storing bootstrap state in `srx-kernel.db` or `SSHSIG` inside `DSSE`:** Rejected; couples trust state to schema migrations and mixes Git transport keys with `in-toto` provenance.

## Exit Trigger

Revisit this ADR when:

* An alternate Rust `Edition 2024` compiler supports the workspace baseline and unlocks Diverse Double-Compiling.
* Multi-maintainer self-host policy requires solo `quorum_m` to rise from `1` to `>= 2`.

## Implementation Receipts

* **Wave 1 (`4f79df316`):** Shared `.srx/bootstrap-protected-paths.golden`, `crates/srx-policy/src/paths.rs::is_bootstrap_protected_path` (`tests/bootstrap_paths.rs`), and `crates/srx-verify/src/dsse.rs` + `main.rs` (`SHARBH_BOOTSTRAP_PREDICATE_V1`, `SHARBH_BOOTSTRAP_EVAL_PREDICATE_V1`, `tests/bootstrap_dsse.rs`).
* **Wave 2A (`7be4016bd`):** `tools/srx-xtask/src/tdd.rs` (`tests/bootstrap_parity.rs`), `tools/srx-flow/src/bootstrap.rs` + `guard.rs` + `queue.rs` + `main.rs` (`tests/bootstrap_launcher.rs`), and `.github/workflows/ci.yml` (`git verify-commit` + `srx-flow` + scrubbed env in `tdd-replay`).
* **Verification:** `bootstrap_paths` (`2/2`), `bootstrap_dsse` (`3/3`), `srx-policy` lib (`70/70`), `bootstrap_parity` (`2/2`), `srx-xtask` `--lib tdd` (`5/5`), `bootstrap_launcher` (`4/4`), `srx-flow` lib (`45/45`), `clippy --all-targets -- -D warnings` (0 warnings across `srx-policy`, `srx-verify`, `srx-xtask`, `srx-flow`), and `cargo xtask arch check --strict`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`in-toto` (`W2967772953`)](https://openalex.org/W2967772953) | `adopt` | [security](../research/security.md) | Cryptographic step layouts and link attestations ground `DSSE` bootstrap manifests and eval receipts. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting risks ground external `N-1` judging and `merge_base + ΔT` isolation. |
| [`2612.06013v1`](https://arxiv.org/abs/2612.06013v1) | `adopt` | [verification](../research/verification.md) | Hardened checker testing grounds dual-generation checks on protected verifier paths. |
| [`10.1145/351240.351266`](https://doi.org/10.1145/351240.351266) | `adopt` | [fuzzing](../research/fuzzing.md) | Property-based testing grounds `proptest` fuzzing of `DSSE` parsers and path canonicalizers. |

## Cross-References

* [Checkpoint 0C Bootstrap Security RFC](../design/bootstrap.md)
* [RFC-H1: Lexicographic HAVO](../design/attention.md)
* [ADR-0009: Two-Track Architecture](./0009-shulini.md)
* [ADR-0028: Trika TDD, Security Hardening, and Staging Verification](./0028-testing.md)
* [ADR-0034: Five-Layer Monotonic Architecture](./0034-rings.md)
* [ADR-0040: Sharbh Vyuha v0.1.0 Convergence Architecture](./0040-convergence.md)
* [ADR-0041: Kernel Schema Ladder](./0041-schema.md)
