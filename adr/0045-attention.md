# ADR-0045: Lexicographic HAVO, Lane 0 Checkers-First, and Future-Cost Badges

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Date:** `2026-12-31`
* **Scope:** `KERNEL_V21_DDL` (`94` tables), `EXT_CAP_HAVO_V1`, `HAVO_RANGE` (`0x0DF0..=0x0DF5`), `srx_havo_v1` audit `ext_jcs`, `inv-havo-1..3`, `Lane 0` `Checkers-First`, `FocusTimer`, CLI (`--delivery-mode`, `srx taste`), and `Web 0 B JS` review badges (`srx-proto`, `srx-kernel`, `srx-policy`, `srx-store`, `srx-agent`, `srx-verify`, `srx-vcs`, `srx-telemetry`, `srx-kit`, `srxd`, `srx`, `srx-web`)

## Context

Calendar `human_wait_ms` mixes idle pauses with active review time. One scalar attention score can reward weaker checks (`P-04`) and fewer approvals (`P-03`).

Sharbh also needed deterministic `taste_priors` with explicit reset epochs, `Scratch` versus `Verified` delivery modes, and unweighted future-cost review badges. All changes had to stay inside the `44` frozen Track A crates (`Apache-2.0` only, zero upward edges, frozen `srx-audit.db` v1, and frozen `SRX_MOBILE_ABI_VERSION = 1`).

Multica claimed `KERNEL_V20_USER_VERSION = 20` (`91` tables), `CapFlags::WORKFLOW_PARITY_V1 = 1 << 51`, and `adr/0044-multica.md` ([ADR-0044](./0044-multica.md)). `RFC-H1` therefore takes `KERNEL_V21_USER_VERSION = 21` (`94` tables) and `ADR-0045`.

See [design/attention.md](../design/attention.md) for the full design, threat boundaries, and deferred follow-up RFCs (`RFC-H1B`, `RFC-H1C`).

## Decision

1. **Storage (`KERNEL_V21_DDL`, `94` tables):** Add `3` `STRICT` `NonRewindable` tables (`havo_attention_rollups`, `taste_priors`, `taste_event_dedup`) plus trigger `trg_org_policy_state_taste_monotonic` on `org_policy_state`. Keep `taste_diff_events` unchanged and read-only. Keep `srx-store` free of `srx-policy`.
2. **Wire Surface (`EXT_CAP_HAVO_V1`):** Negotiate `"havo_v1"` inside `EXT_TAG_CAP_EXT_V2` (`0x0009`) with zero primary `CapFlags` bits (bits `52..=63` stay free). Register `6` opcodes in `0x0DF0..=0x0DF5`: reads (`0x0DF0`, `0x0DF2`) on `Lane::Review` and writes (`0x0DF1`, `0x0DF3..=0x0DF5`) on `Lane::Serial`. Return `ReviewProofGetV2Resp` on `0x0DD9` only when peers negotiate `EXT_CAP_HAVO_V1`.
3. **Audit `ext_jcs` (`srx_havo_v1`):** Define `HavoExtV1` and collision-rejecting `merge_namespaced_ext_jcs` with `parse_json_no_duplicate_keys` (`MAX_JSON_DEPTH`). Keep `srx-audit.db` frozen at `user_version = 1`.
4. **Cedar Policy (`inv-havo-1..3`):** Add `4` `SecurityContext` attributes (`actorPlane`, `sessionTainted`, `isReadonlyPeer`, `decisionReversibility`) and `6` actions (`ReadHavoSummary`, `ReportHavoSample`, `BackfillHavoEscape`, `ListTastePriors`, `RecordTasteEvent`, `MutateTastePrior`). Append the `4` write actions to `inv-9-plan-explore-readonly` for `Srx::Agent`. Keep `Forget` and `ResetAll` exempt from `sessions.tainted == 0`.
5. **Runtime Logic and Telemetry:** Add reversibility classification, `UndoToast`, `MAX_REVERSIBILITY_PROMPT_BATCH = 5`, and one-way `Scratch -> Verified` locking in `srx-agent`. Enforce `Lane 0` `Checkers-First` in `srx-verify`. Add bounded `GixVcsReader::files_churn_30d` and `TIER01_LEAF_CONFLICTS_TOTAL` in `srx-vcs`. Add `HavoSpanMetrics` (`srx.havo.*` OTLP `intValue`) in `srx-telemetry` and `FocusTimer` (`30_000 ms` idle cutoff) in `srx-kit`.
6. **CLI and `Web 0 B JS` Surfaces:** Add `--delivery-mode` (`scratch|verified`, default `verified`), extend `--safe-mode`, and add `srx taste show|reset` plus V2 review badges in `srx`. Render future-cost badges (`Partial code index` beside `reverse_fan_out` only) and zero-JS CSRF-protected `POST /review/taste/pin` and `POST /review/taste/forget` forms in `srx-web`. Emit `HavoSurface::WebZeroJs` (`surface_measured = 0`) inside `handle_review_decide`.

## Consequences

* Silent defaults apply only to server-derived `FormatOnly` and `DocsOnly` choices with `>= 3` accepts and `0` rejects.
* `PinRule` fails closed on tainted sessions, missing `session_nodes`, or `UntrustedExternal` inputs, and writes `.srx/taste.md` atomically with `O_NOFOLLOW`.
* `Web 0 B JS` never reports fabricated focus medians (`median_active_review_ms` stays `None`).
* Deferred subsystems (`RFC-H1B` speculative drafts, `RFC-H1C` `.wasm` checker lifecycle, `RFC-H2`–`RFC-H4`) remain outside `RFC-H1`.
* Track A stays at `44` crates with zero upward edges and zero new `srx-mobile` exports.

## Verification

* `cargo test -p srx-proto -p srx-kernel -p srx-policy -p srx-store` (`kernel_v21`, `taste_priors`, `havo_wire`, `havo_policy`).
* `cargo test -p srx-agent --lib decision` and `cargo test -p srxd --test havo_rpc --test handshake_caps --test review_proof_rpc_e2e`.
* `cargo test -p srx-verify --test checkers_first`, `cargo test -p srx-vcs --lib`, `cargo test -p srx-telemetry --test havo_otlp`, and `cargo test -p srx-kit --lib focus`.
* `cargo test -p srx --bins` and `cargo test -p srx-web --test review_web_e2e --test t3code_parity`.
* `cargo xtask arch check --strict`, `cargo xtask docs check`, and `cargo xtask research check`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | Grounds strict `Cedar` validation and `inv-havo-1..3` write isolation rules. |
| [`2612.18011v1`](https://arxiv.org/abs/2612.18011v1) | `threat` | [orchestration](../research/orchestration.md) | Grounds atomic `Lane::Serial` mutations and `O_NOFOLLOW` temp-fsync-rename updates. |
| [`2612.09306v1`](https://arxiv.org/abs/2612.09306v1) | `counterpoint` | [orchestration](../research/orchestration.md) | Motivates bounded prompt batching (`<= 5`), `UndoToast`, and lexicographic safety limits before attention costs. |
