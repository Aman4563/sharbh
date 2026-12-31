# RFC-C1: Causal Incident Reproducers and Counterfactual Shadow-Corpus Replay

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Implemented (`929f48c08`, `27d7ebf7b`, `34fc0daba`, `cf9599d30`; `KERNEL_V19_DDL`, `89` tables)
* **Date:** `2026-12-30`
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **Predecessor Brief:** [Closed-Loop Reality-to-Proof ADE](./reality.md)
* **References:** [Design Index](./README.md) | [Review Units (RFC-A)](./review.md) | [Frontier Architecture](./frontier.md) | [Convergence](./convergence.md) | [Air-Gap](./airgap.md) | [Five-Layer Architecture](./rings.md) | [Testing](./testing.md) | [ADR-0008](../adr/0008-microvm.md) | [ADR-0009](../adr/0009-shulini.md) | [ADR-0017](../adr/0017-airgap.md) | [ADR-0033](../adr/0033-mandrh.md) | [ADR-0034](../adr/0034-rings.md) | [ADR-0038](../adr/0038-frontier.md) | [ADR-0040](../adr/0040-convergence.md) | [Workspace Rules](../AGENTS.md)

---

## Executive Summary

This specification defines **`RFC-C1` (`B3-Repro`)**, the third slice of [design/reality.md](./reality.md). It turns failing local or scrubbed offline traces into deterministic, worktree-scoped `Red-First` reproducers. It also attaches **Pillar 4** (Counterfactual Shadow-Corpus Replay and Proof Decay) to the shared `L0` `EvidenceRef::counterfactual_diff_digest` slot shipped in [design/review.md](./review.md).

Developer laptops never hold raw production heap dumps, crash dumps, or live database snapshots. An edge slicer extracts only the causal read-set for one failing `trace_id`. A format-preserving pseudonymizer replaces sensitive values with an ephemeral per-incident key. Bugs that depend on exact literal secret bytes require a signed [`DeclassificationReceipt`](../crates/srx-proto/src/policy.rs).

Reproduction executes offline inside `AirgapLocal` `srx-oracle` over [`ReplayTapeV2`](../crates/srx-verify/src/replay_tape.rs). Divergence checks classify every run into `ReproducedRed`, `FixedGreen`, `TapeDiverged`, `TwinInfraDiverged`, or `NonDeterministicFlaky`. Scrub-broken traces never report false `FixedGreen`.

The design adds `0` new Track A crates (`44` unchanged) and `0` upward `L0`–`L4` edges. `srxd` links zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle` dependencies. Capabilities negotiate through `EXT_CAP_REPRO_V1 = "repro_v1"` inside `EXT_TAG_CAP_EXT_V2 = 0x0009`. Four opcodes occupy the free tail of `FRONTIER_RANGE` (`0x0DBC..=0x0DBF`). `KERNEL_V18_DDL` adds one `STRICT` table (`incident_reproducers`) linked to `replay_turns_v2`. It raises the table count from `87` (`RFC-B`) to `88`. `srx-audit.db` stays frozen at `user_version = 1` with namespaced `ext_jcs` key `"srx_twin_v1"`.

### Key Terms and Acronyms

* **`ADE`:** Agentic Development Environment.
* **`CAS`:** Content-Addressed Storage keyed by BLAKE3 digest.
* **`CSPRNG`:** Cryptographically Secure Pseudorandom Number Generator from the OS kernel.
* **`CSRF`:** Cross-Site Request Forgery token bound to a browser session cookie.
* **`FPP`:** Format-Preserving Pseudonymization keyed by one ephemeral per-incident secret.
* **`JCS`:** RFC 8785 JSON Canonicalization Scheme stored in `audit_events.ext_jcs`.
* **`LRU`:** Least-Recently-Used cache eviction policy.
* **`OID`:** Object Identifier (Git commit hash).
* **`OTLP`:** OpenTelemetry Protocol for trace and span payloads.
* **`PII`:** Personally Identifiable Information stripped or pseudonymized before laptop custody.
* **`PRG`:** Post-Redirect-Get HTTP pattern (`303 See Other`).
* **`Red-First`:** Test workflow that reproduces the target failure before any fix applies.
* **`TLV`:** Tag-Length-Value handshake extension frame.
* **`TTL`:** Time-To-Live retention window before eviction or expiration.
* **`UDS`:** Unix Domain Socket transport between local clients and `srxd`.
* **`XSS`:** Cross-Site Scripting mitigated by HTML and `BiDi` escaping.
* **`BiDi`:** Unicode bidirectional control characters that can spoof displayed code.
* **`ReplayTapeV2`:** SHA-256 tamper-evident tape in `crates/srx-verify/src/replay_tape.rs` (distinct from `ReplayLedgerTapeV2` in `replay.rs`).

## Goals and Non-Goals

### Goals

* Slice only the causal read-set for one failing `trace_id` at the edge before laptop transfer.
* Replace sensitive literals with FPP tokens under an ephemeral per-incident key; erase that key after bundle seal.
* Gate literal-secret reproductions on an action-scoped, digest-pinned `DeclassificationReceipt`.
* Execute deterministic `ReplayTapeV2` replays inside `AirgapLocal` `srx-oracle` with `0` upstream network calls.
* Emit explicit `TapeDiverged` and `TwinInfraDiverged` classifications instead of silent `FixedGreen`.
* Wire Pillar 4 counterfactual shadow-corpus diffs into `EvidenceRef::counterfactual_diff_digest` without wire breaks.
* Emit `ProofDecayed` tombstones via `srx-audit.db` `ext_jcs` (`"srx_twin_v1"`) when live assumptions drift.
* Keep `44` Track A crates, frozen `srx-audit.db` v1, frozen `SRX_MOBILE_ABI_VERSION = 1`, and `srxd` under `50 MiB` RSS.

### Non-Goals

* Do not ingest raw production heap dumps, core dumps, or live database snapshots onto laptops.
* Do not run `Mandrh` `fork_world()` VM twins or live remote `OTLP` sockets in `RFC-C1` (deferred to `RFC-C2`, `v0.4.0+`).
* Do not add Track A crates beyond `44` or create a second SQLite audit database.
* Do not consume primary `u64` `CapFlags` bits (`1 << 50..=63` stay free).
* Do not alter `srx-audit.db` v1 DDL, `AuditCategory`, or `breaker_events.kind`.
* Do not couple `shulni` or `prangri` to incident-reproducer domain logic ([ADR-0009](../adr/0009-shulini.md)).
* Do not claim `10–50` concurrent stateful local twins fit inside a `16 GiB` laptop.

### Open Questions

All design questions from [design/reality.md](./reality.md) are closed. Schema numbering records one live-tree alignment:

* **Current schema baseline:** In the initial spec tree, `KERNEL_SCHEMA_VERSION` was `16` (`85` tables, `RFC-A` landed) and `RFC-B` reserved `KERNEL_V17_DDL` (`contract_batches`, `contract_batch_repos`, `85 -> 87` tables). Before `RFC-C1` merged, commit `371d9e53e` landed `best_effort_acknowledgments` on `KERNEL_V18_DDL` (`88` tables). `RFC-C1` therefore landed cleanly on `KERNEL_V19_DDL` (`incident_reproducers`, `88 -> 89` tables), and `CapFlags::SUMMON_DISPATCH_V1 = 1 << 50` left bits `51..=63` free.
* **Tape module disambiguation:** `crates/srx-verify/src/replay_tape.rs` defines the SHA-256 prefix-stub `ReplayTapeV2`. `crates/srx-verify/src/replay.rs` defines `ReplayLedgerTapeV2` (BLAKE3 plus `shadow_outbox`). `RFC-C1` stores `replay_tape::ReplayTapeV2` digests in `incident_reproducers` and keeps `ReplayLedgerTapeV2` strictly for `shadow_outbox` side-effect checks.

## Critical User Journeys (CUJs)

### CUJ 1: Edge Causal `trace_id` Read-Set Slicing

* **Given:** A service emits a failing trace identified by `trace_id`, plus optional local SQLite rows or fixture files.
* **When:** An operator runs `srx reproduce slice --trace-id <id> --input <path>` (or selects a Tier 0 failing test).
* **Then:** The lazy `srx-verify` worker reads only spans, inputs, and read-set keys reached by that `trace_id`. It rejects raw heap dumps, core files, and full production DB snapshots. It writes a scrubbed `IncidentBundleV1` digest into `CAS` (`<= 2 GiB` LRU quota) and links a row in `incident_reproducers`.

### CUJ 2: Format-Preserving Pseudonymization and `DeclassificationReceipt` Escape Hatch

* **Given:** A causal slice contains email addresses, UUIDs, account IDs, or a literal secret string.
* **When:** `RFC-C1` prepares the reproducer bundle for laptop custody.
* **Then:** `LinearSecretMatcher` scans every field first. An FPP engine derives an ephemeral 256-bit key in RAM for one `repro_id`. It maps each value within its syntax class (UUID, email, integer range, timestamp offset). It zeroizes the key after bundle seal, with zero reverse-map tables on disk. If a bug needs exact literal secret bytes, `RFC-C1` halts with `DeclassificationRequired`. An operator must attach a signed, digest-pinned, single-use `DeclassificationReceipt`.

### CUJ 3: Deterministic `ReplayTapeV2` Reproduction Inside `AirgapLocal` `srx-oracle`

* **Given:** A sealed, scrubbed `IncidentBundleV1` references a `ReplayTapeV2` artifact with `airgap_only = true`.
* **When:** A developer runs `srx reproduce run <repro_id>` (or clicks **Run incident replay**).
* **Then:** `srx-oracle` replays prefix turns (`0..=fork_turn_seq`) as `StubReplayed` and target steps as `ReExecutedLive` under `CANONICAL_TZ = "UTC"`, `CANONICAL_LC_ALL = "C.UTF-8"`, and pinned `SOURCE_DATE_EPOCH`. Zero outbound network calls occur. Every run reports one outcome: `ReproducedRed`, `FixedGreen`, `TapeDiverged`, `TwinInfraDiverged`, or `NonDeterministicFlaky`. When an outbound request or boundary stub diverges, the UI shows the first span divergence point (*"Why Did It Not Fail?"*). Scrub-broken traces emit `TwinInfraDiverged`, never `FixedGreen`.

### CUJ 4: Pillar 4 Counterfactual Shadow-Corpus Replay and Proof Decay

* **Given:** A candidate `ReviewUnit` wave sits in `LocalRefineryQueue` with `base_oid` and `head_oid`, and `CAS` holds a stratified PII-free corpus of historical `ReplayTapeV2` sessions.
* **When:** An operator or refinery gate runs `srx reproduce shadow --base <oid> --head <oid> --review <id>`.
* **Then:** The worker replays the corpus against both `base_oid` and `head_oid`, computes the canonical diff digest of identical versus diverged sessions, and writes that BLAKE3 digest into `EvidenceRef::counterfactual_diff_digest`. Intentional behavior changes require an explicit **Intentional-Delta Mask**. After merge, if an ingested trace violates an exported proof boundary assumption (enum range, schema digest, cardinality bound, or `policy_epoch`), Sharbh appends a `ProofDecayed` record in `srx-audit.db` `ext_jcs` (`"srx_twin_v1"`), mints a blind `srx-oracle` holdout, and opens a pre-incident `Red-First` task.

---

## Technical Plan (Architecture)

### 1. Component Topology and Layer Boundaries

`RFC-C1` preserves `44` Track A crates (`0` new crates) and `0` upward `L0`–`L4` edges ([ADR-0034](../adr/0034-rings.md)). Heavy slicing, pseudonymization, and replay run inside lazy worker processes. `srxd` (`L0`) stays the sole writer to `srx-kernel.db` and links zero `srx-vcs`, `srx-verify`, `srx-index`, or `srx-oracle` dependencies.

| Layer | Crate | Role in `RFC-C1` | Cargo Dependency Constraint |
| :--- | :--- | :--- | :--- |
| `L0` | `srx-proto` | Repro DTOs, `EXT_CAP_REPRO_V1`, `0x0DBC..=0x0DBF` | Zero internal deps above `L0` |
| `L0` | `srx-policy` | `@id("inv-repro-*")` rules and `SecurityContext` fields | `L0`; `ValidationMode::Strict` |
| `L0` | `srx-kernel` | `TwinExtV1` (`"srx_twin_v1"`) validator for `ext_jcs` | `L0`; zero heavy I/O deps |
| `L0` | `srx-store` | `KERNEL_V18_DDL` (`incident_reproducers`), `outbox.rs`, `audit_db.rs` | No `srx-verify`, `srx-index`, or `srx-oracle` |
| `L0` | `srxd` | IPC dispatch, `Lane` rules, `cas_pins` GC, WIP gates | Zero `srx-vcs`, `srx-verify`, `srx-index`, `srx-oracle` |
| `L1` | `srx-verify` | Causal slicer, FPP scrubber, `ReplayTapeV2` runner, shadow diff | Reuses `replay_tape.rs` and `LinearSecretMatcher` |
| `L1` | `srx-oracle` | Isolated `AirgapLocal` replay barrier and blind holdout mint | Reuses `OracleBarrier` (`AuthorView` / `AuditorView`) |
| `L1`–`L4` | `srx`, `srx-web`, `srx-tui`, `srx-ui` | Six-surface Two-Vocabulary clients | Talk to `srxd` over `UDS` only |

```mermaid
flowchart LR
    EDGE["Edge Slicer: causal trace_id read-set (no heap or DB dumps)"]
    QUAR["CaMeL Quarantine: TrustRank UntrustedExternal + FPP scrub"]
    BUNDLE["CAS: IncidentBundleV1 + ReplayTapeV2 (2 GiB LRU)"]
    ORACLE["AirgapLocal srx-oracle: AuthorView and AuditorView"]
    SHADOW["Pillar 4 Shadow Corpus: base_oid vs head_oid diff"]
    SRXD["L0 srxd: sole DB writer (0x0DBC..=0x0DBF)"]
    KERNEL["srx-kernel.db: KERNEL_V18_DDL incident_reproducers"]
    AUDIT["Frozen srx-audit.db v1: ext_jcs srx_twin_v1"]
    REVIEW["RFC-A ReviewUnit: EvidenceRef counterfactual_diff_digest"]

    EDGE --> QUAR
    QUAR --> BUNDLE
    BUNDLE --> ORACLE
    BUNDLE --> SHADOW
    ORACLE --> SRXD
    SHADOW --> REVIEW
    REVIEW --> SRXD
    SRXD --> KERNEL
    KERNEL --> AUDIT
```

Arrows show runtime IPC and storage flow, not Cargo dependencies. Worker timeout or crash fails closed to `TwinInfraDiverged`. `srxd` never holds database mutexes across worker IPC.

### 2. Wire Contract (`EXT_TAG_CAP_EXT_V2` and `FRONTIER_RANGE` `0x0DBC..=0x0DBF`)

**Capability token:** Add `pub const EXT_CAP_REPRO_V1: &str = "repro_v1";` inside `crates/srx-proto/src/version.rs`. Advertise it as a UTF-8 token in `EXT_TAG_CAP_EXT_V2 = 0x0009` (`encode_cap_ext_v2` / `decode_cap_ext_v2`, max `64` tokens, `4 KiB`). Primary `u64` `CapFlags` keeps all `14` free bits (`1 << 50..=63`) untouched. Peers without `"repro_v1"` keep `ADR-0038` `0x0DB0..=0x0DBB` behavior unchanged.

**Opcode allocation (`pub mod rpc_kind` in `crates/srx-proto/src/version.rs`):** `FRONTIER_RANGE` spans `0x0DB0..=0x0DBF`. `ADR-0038` occupies `0x0DB0..=0x0DBB`. `RFC-C1` assigns the four free tail opcodes `0x0DBC..=0x0DBF`. In `crates/srxd/src/rpc_lanes.rs`, `FRONTIER_RANGE` has no catch-all arm, so each opcode adds an explicit match arm in `Lane::for_kind`:

| Opcode | Name | Lane | SocketPlane | Role |
| :--- | :--- | :--- | :--- | :--- |
| `0x0DBC` | `CMD_REPRO_BUNDLE_INGEST` | `Lane::Serial` | `Client` / `Admin` (deny `Worker`) | Quarantine, scrub, pseudonymize, pin `IncidentBundleV1` in `CAS`, and insert `incident_reproducers`. |
| `0x0DBD` | `CMD_REPRO_RUN_OFFLINE` | `Lane::Serial` | `Client` / `Admin` (deny `Worker`) | Acquire verify lease (`<= 2`) and run offline `ReplayTapeV2` replay inside `AirgapLocal` `srx-oracle`. |
| `0x0DBE` | `CMD_REPRO_INSPECT` | `Lane::Control` | `Client` / `Admin` (deny `Worker`) | Read reproducer state, fidelity badge, divergence summary, and `ProofDecayed` flags without blocking on `Serial`. |
| `0x0DBF` | `CMD_REPRO_SHADOW_REPLAY` | `Lane::Review` | `Client` / `Admin` (deny `Worker`) | Replay stratified corpus on `base_oid` vs. `head_oid` and return `counterfactual_diff_digest`. |

**New DTOs (`crates/srx-proto/src/frontier.rs`, `#[serde(deny_unknown_fields)]`):**

* **`ReproOutcome`:** `Pending`, `ReproducedRed`, `FixedGreen`, `TapeDiverged`, `TwinInfraDiverged`, `NonDeterministicFlaky`. Implement `as_str()` and `parse_str()` matching SQLite `CHECK` labels.
* **`ScrubMode`:** `PseudonymizedEphemeral`, `DeclassifiedPinned` (requires valid `DeclassificationReceipt`).
* **`FidelityBadge`:** `{ captured_boundaries: Vec<String>, stubbed_boundaries: Vec<String>, dropped_fields: u32, airgap_only: bool }`.
* **`DivergencePoint`:** `{ turn_seq: u64, span_key: String, reason: String }` (bounded to `<= 256` bytes per text field, no control or `BiDi` chars).
* **`ReproBundleIngestReq`:** `{ trace_id: String, repo_id: String, session_id: [u8; 16], turn_seq: u64, raw_slice_bytes: Vec<u8>, scrub_mode: ScrubMode, declassification_receipt_b64: Option<String>, canary_tokens: Vec<String> }`. Pass `raw_slice_bytes` (`<= 4 MiB`) only over the ephemeral IPC frame so unredacted bytes never touch persistent laptop `CAS`. Reject binary heap or core magic headers.
* **`ReproRunOfflineReq`:** `{ repro_id: [u8; 16], repeat_count: u8 }`. Reject `repeat_count == 0` or `> 10` on decode; the CLI defaults to `3`.
* **`ReproInspectResp`:** `{ repro_id: [u8; 16], trace_id: String, repo_id: String, linked_turn_id: [u8; 16], tape_cas_blake3: [u8; 32], outcome: ReproOutcome, scrub_mode: ScrubMode, fidelity: FidelityBadge, divergence: Option<DivergencePoint>, proof_decayed: bool, created_ns: i64 }`.
* **`ReproShadowReplayReq`:** `{ review_id: [u8; 16], repo_id: String, base_oid: [u8; 32], head_oid: [u8; 32], corpus_tape_digests: Vec<[u8; 32]>, intentional_delta_mask: Option<[u8; 32]> }`. Reject `corpus_tape_digests.len() > 64`. `srxd` requires every digest to exist in `cas_pins` (`owner_kind` in `"incident_reproducer"` or `"shadow_corpus"`) with `airgap_only == true`.
* **`ReproShadowReplayResp`:** `{ review_id: [u8; 16], identical_count: u32, diverged_count: u32, infra_error_count: u32, counterfactual_diff_digest: [u8; 32], diverged_repro_ids: Vec<[u8; 16]> }`.
* **Decode caps:** `MAX_REPRO_TRACE_ID_BYTES = 128`, `MAX_REPRO_SLICE_BYTES = 4 * 1024 * 1024`, `MAX_REPRO_SUMMARY_BYTES = 4 * 1024`, `MAX_SHADOW_CORPUS_TAPES = 64`, `MAX_REPRO_BOUNDARY_ITEMS = 32`.

### 3. Additive `KERNEL_V18_DDL` (`87 -> 88` Tables) and Frozen `srx-audit.db` v1

`RFC-C1` builds on `RFC-B`'s planned `KERNEL_V17_DDL` (`87` tables) and leaves `review_units`, `review_unit_proofs`, and `replay_turns_v2` unchanged for `N-1` readers. `srx-audit.db` stays frozen at `user_version = 1` (`7` `STRICT` tables, `14` `ABORT` triggers).

Add `KERNEL_V18_USER_VERSION = 18`, `KERNEL_V18_TABLE_COUNT = 88`, and `KERNEL_V18_DDL` in `crates/srx-store/src/ddl.rs` (omit `IF NOT EXISTS` to preserve atomic rollback):

```sql
CREATE TABLE incident_reproducers (
    repro_id BLOB PRIMARY KEY CHECK (length(repro_id) = 16),
    repo_id TEXT NOT NULL,
    trace_id TEXT NOT NULL CHECK (length(trace_id) > 0 AND length(trace_id) <= 128),
    linked_turn_id BLOB NOT NULL CHECK (length(linked_turn_id) = 16)
        REFERENCES replay_turns_v2(turn_id) ON DELETE RESTRICT,
    review_id BLOB NULL CHECK (review_id IS NULL OR length(review_id) = 16)
        REFERENCES review_units(review_id) ON DELETE SET NULL,
    bundle_cas_blake3 BLOB NOT NULL CHECK (length(bundle_cas_blake3) = 32),
    tape_cas_blake3 BLOB NOT NULL CHECK (length(tape_cas_blake3) = 32),
    env_canon_sha256 BLOB NOT NULL CHECK (length(env_canon_sha256) = 32),
    counterfactual_diff_digest BLOB NULL
        CHECK (counterfactual_diff_digest IS NULL OR length(counterfactual_diff_digest) = 32),
    scrub_mode TEXT NOT NULL CHECK (scrub_mode IN ('PseudonymizedEphemeral','DeclassifiedPinned')),
    declassification_receipt_id BLOB NULL
        CHECK (declassification_receipt_id IS NULL OR length(declassification_receipt_id) = 16),
    trust_rank INTEGER NOT NULL DEFAULT 0 CHECK (trust_rank = 0),
    outcome TEXT NOT NULL CHECK (outcome IN (
        'Pending','ReproducedRed','FixedGreen','TapeDiverged',
        'TwinInfraDiverged','NonDeterministicFlaky'
    )),
    divergence_span_key TEXT NULL CHECK (divergence_span_key IS NULL OR length(divergence_span_key) <= 256),
    proof_decayed INTEGER NOT NULL DEFAULT 0 CHECK (proof_decayed IN (0, 1)),
    audit_event_id BLOB NULL CHECK (audit_event_id IS NULL OR length(audit_event_id) = 16),
    created_ns INTEGER NOT NULL,
    updated_ns INTEGER NOT NULL,
    CHECK (
        scrub_mode <> 'DeclassifiedPinned'
        OR declassification_receipt_id IS NOT NULL
    )
) STRICT;

CREATE INDEX idx_incident_reproducers_repo_outcome
    ON incident_reproducers(repo_id, outcome, updated_ns);

CREATE INDEX idx_incident_reproducers_trace
    ON incident_reproducers(trace_id);

CREATE INDEX idx_incident_reproducers_turn
    ON incident_reproducers(linked_turn_id);
```

**Post-scrub `CAS` addressing:** `bundle_cas_blake3` and `tape_cas_blake3` address only post-scrub `CAS` blobs. `ReplayTapeV2::verify_integrity()` independently checks embedded SHA-256 `tape_sha256` and `env_canon_sha256`.

**Namespaced `ext_jcs` key `"srx_twin_v1"` (`TwinExtV1`):**

* Add `pub const TWIN_EXT_JCS_KEY: &str = "srx_twin_v1";` and `pub struct TwinExtV1` (`#[serde(deny_unknown_fields)]`, `MAX_TWIN_EXT_JCS_BYTES = 16 KiB`) in `crates/srx-kernel/src/audit.rs`.
* Fields: `schema_ver: u32` (`1`), `action: String` (`"repro_ingest"`, `"repro_run"`, `"shadow_replay"`, `"proof_decayed"`), `repro_id: Option<String>`, `trace_id: Option<String>`, `outcome: Option<String>`, `scrub_mode: Option<String>`, `declassification_receipt_id: Option<String>`, `bundle_blake3: Option<String>`, `counterfactual_diff_digest: Option<String>`, `assumption_id: Option<String>`.
* Extract `"srx_twin_v1"` from `audit_outbox.payload_jcs` in `crates/srx-store/src/outbox.rs` and allowlist `TWIN_EXT_JCS_KEY` in `normalize_ext_jcs` (`crates/srx-store/src/audit_db.rs`). Zero changes to `AuditCategory`, `breaker_events.kind`, or `audit_outbox` DDL.
* **Backup and rollback:** Call `sync_all()` on `.pre-v18.bak` before running `v17 -> v18`. Retain `.pre-v18.bak` for `>= 24 h` (or until explicit `srx store gc-backup`). `srx-store` refuses databases with `user_version > KERNEL_SCHEMA_VERSION`.

### 4. Causal Slicing, FPP Pseudonymization, and `CaMeL` Quarantine

1. **Edge slicing (zero heap or DB dumps):** Reject inputs matching ELF, Mach-O, PE, minidump, `SQLite format 3`, or Postgres custom-dump magic bytes. Slice only JSON/NDJSON `OTLP` spans and structured read-set records sharing the target `trace_id`. Bound raw slice size to `<= 4 MiB` and pre-LLM distilled fault summary to `<= 4 KiB`.
2. **Format-preserving pseudonymization (FPP):** Run `LinearSecretMatcher::scan` and `redact` first. Generate a fresh 32-byte ephemeral key from OS CSPRNG per `repro_id`. Apply keyed SipHash/HMAC format-preserving transforms to emails, UUIDs, IPv4/IPv6 literals, account IDs, and bearer-shaped tokens. Preserve structural shape, nullability, and relative timestamp deltas. Zeroize the key before returning; store zero reverse maps.
3. **`DeclassificationReceipt` escape hatch:** When a caller requests `ScrubMode::DeclassifiedPinned`, verify `srx_policy::verify_declassification_receipt` (`crates/srx-policy/src/engine.rs:416`). Bind it to the exact post-slice `ContentDigest`, `destination_scope = "repro:<repo_id>"`, `expires_ns > now_ns`, and Ed25519 signature. Record `receipt_id = "repro-declass:<uuid>"` and the `96`-character SHA-384 hex digest in `consumed_receipts` (`KERNEL_V6_DDL`) inside the same `IMMEDIATE` transaction to prevent replay. Keep `trust_rank = 0` even after declassification.
4. **`TrustRank::UntrustedExternal` CaMeL quarantine:** Tag every ingested bundle, sliced field, and `incident_reproducers` row `trust_rank = 0` (`TrustRank::UntrustedExternal`) per [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2). Strip control and `BiDi` characters via `is_invisible_or_control`. Block quarantined strings from shell execution, `Cedar` policy changes, writes outside the repro worktree, and `ProofObligation` clearance.

### 5. Deterministic Replay, `TapeDiverged`, and Pillar 4 Integration

* **Isolation inside `srx-oracle`:** Execute `replay_tape_v2_offline` (`crates/srx-verify/src/replay_tape.rs`) inside `AirgapLocal` with `airgap_only = true`, `CANONICAL_TZ = "UTC"`, `CANONICAL_LC_ALL = "C.UTF-8"`, and pinned `SOURCE_DATE_EPOCH`. Reject any tape with `airgap_only == false` or any detected canary match (`VerifyError::SandboxViolation`).
* **Read-only barrier:** Wrap candidate tree inspection with `OracleBarrier` (`AuthorView` / `AuditorView` in `crates/srx-oracle/src/types.rs`). Holdout assertion source and raw stdout never cross back to `srx-agent`.
* **Divergence classification:**
  * `ReproducedRed` — Target failure reproduces identically across all `repeat_count` runs (`0` flips).
  * `FixedGreen` — Clean exit with matching stub sequence and zero broken boundary invariants.
  * `TapeDiverged` — Outbound request, turn sequence, or `env_canon_sha256` diverges from recorded prefix turns (`0..=fork_turn_seq`). Report exact `DivergencePoint { turn_seq, span_key, reason }`.
  * `TwinInfraDiverged` — Pseudonymization broke a syntactic constraint, worker timed out, or required fixture/stub is missing. Never emit `FixedGreen`.
  * `NonDeterministicFlaky` — Outcome flips across `repeat_count` identical offline runs.
* **Pillar 4 counterfactual diff and proof decay:** `CMD_REPRO_SHADOW_REPLAY` replays up to `64` stratified PII-free `ReplayTapeV2` sessions across `base_oid` and `head_oid`. It hashes sorted `(tape_sha256, base_outcome, head_outcome, norm_digest_equal)` tuples with BLAKE3 into `counterfactual_diff_digest` and attaches it to `EvidenceRef` (`crates/srx-proto/src/review.rs`). Intentional shifts pass an `intentional_delta_mask` digest approved in the review record. Post-merge boundary violations append `ProofDecayed` via `"srx_twin_v1"`, mint a blind `srx-oracle` holdout, and open a `Red-First` task.

### 6. Fail-Closed `Cedar` Rules (`@id("inv-repro-*")`)

Declare actions `IngestReproBundle`, `RunReproOffline`, `RunShadowReplay`, and `DeclassifyRepro` plus `SecurityContext` fields `reproTrustRank: Long`, `reproHasHeapDump: Bool`, `reproAirgapOnly: Bool`, and `reproHasDeclassReceipt: Bool` in `crates/srx-policy/schema/srx.cedarschema`. Add rules in `crates/srx-policy/policies/baseline.cedar` (all validated under `ValidationMode::Strict`):

* **`@id("inv-repro-forbid-raw-dump")`:** Forbid `IngestReproBundle` whenever `context.reproHasHeapDump`.
* **`@id("inv-repro-forbid-non-airgap")`:** Forbid `RunReproOffline` whenever `!context.reproAirgapOnly`.
* **`@id("inv-repro-declass-receipt")`:** Forbid `DeclassifyRepro` whenever `!context.reproHasDeclassReceipt || principal is Srx::Agent || principal is Srx::Worker || principal is Srx::Plugin`.
* **`@id("inv-repro-tainted-exec")`:** Forbid `ExecCommand`, `WriteFile`, and `EgressHttp` when `context.reproTrustRank == 0 && !context.humanApproved && !context.declassified` (reinforces `inv-3` and `inv-3b` against prompt injection in telemetry).
* **`@id("inv-repro-kiosk-deny")`:** Forbid `IngestReproBundle`, `RunReproOffline`, `RunShadowReplay`, and `DeclassifyRepro` for `TvKiosk`, `Observer`, and `KioskViewer` roles.

### 7. Hardware, Token, Storage, and Latency Ceilings (`16 GiB` Laptop)

| Resource | Hard Ceiling | Enforcement Point |
| :--- | :--- | :--- |
| **`srxd` idle RSS** | `< 50 MiB` | Zero heavy parser/replay crates linked in `srxd` |
| **Compile/verify leases** | `<= 2` active | `ResourceLeaseBroker` before `CMD_REPRO_RUN_OFFLINE` |
| **Local DB branches** | `1` CoW base, `<= 2` ephemeral (`<= 1.5 GiB`) | SQLite/CoW file snapshot `DbBranchProvider` (`AirgapLocal`) |
| **Active worktrees / CAS** | `<= 4` worktrees; `<= 2 GiB` tape LRU (`7 d` TTL) | `cas_pins` TTL GC inside `srxd` |
| **Distilled LLM summary** | `<= 4 KiB`; `$0.50` cap (`<= 3` tries) | Pre-LLM slicer + `spend_reservations` |
| **Shadow corpus batch** | `<= 64` tapes per `0x0DBF` call | `srx-proto` decode check |

### 8. Two-Vocabulary UX and Six-Surface Parity

| Engine Term (`--verbose` / `--json`) | Developer Term (Default Surfaces) |
| :--- | :--- |
| `IncidentBundleV1` / `ReplayTapeV2` | **incident replay** |
| `PseudonymizedEphemeral` / `ScrubStatus` | **privacy scrub** |
| `TapeDiverged` / `TwinInfraDiverged` | **replay mismatch** / **scrub error** |
| `counterfactual_diff_digest` | **historical regression check** |
| `ProofDecayed` | **assumption changed** |

* **`CLI` (`crates/srx/src/repro.rs`):** `srx reproduce slice`, `srx reproduce run`, `srx reproduce inspect`, `srx reproduce shadow`, and `srx twin diff-divergence` (plus `srx diag incident <id>`). Deterministic non-zero exit codes in non-TTY mode.
* **`Web 0 B JS` (`crates/srx-web/src/repro.rs`):** `GET /repro`, `GET /repro/<id>`, `POST /repro/<id>/run`, `POST /repro/shadow` reuse the `document_headers()` (`script-src 'none'`), `HttpOnly; SameSite=Strict` cookie, CSRF token, and `Host` allowlist rules defined in [design/review.md](./review.md). Escape HTML and `BiDi` characters and return `303 See Other` redirects.
* **`TUI` (`crates/srx-tui`):** `/repro` view route displaying fidelity badge, outcome, and divergence step (`j`/`k` navigate, `r` run offline, `d` inspect divergence).
* **`Desktop GUI` (`crates/srx-ui`):** Native `GPUI` panel showing `Capture -> Reproduce [Red] -> Verify [Green] -> Review & Apply` status, **replay mismatch** timeline, and **historical regression check** summary.
* **`Mobile`:** Frozen `SRX_MOBILE_ABI_VERSION = 1` (`8` exported C-ABI symbols); read-only summary cards travel inside existing `postcard` frames.
* **`TV`:** `TvKioskReadOnly` wallboard shows counts of `ReproducedRed`, `TapeDiverged`, and `ProofDecayed` items; mutations fail closed.

### 9. 3 AM SRE Debuggability and Orphan Recovery

* **`srx diag incident <id>`:** Joins hash-verified `srx-audit.db` `"srx_twin_v1"` rows, `incident_reproducers` state, `FidelityBadge`, `DivergencePoint`, and `counterfactual_diff_digest` into one redacted offline JSON bundle in `< 5 s`.
* **`SIGKILL` recovery:** Track active repro worktrees in `worktree_leases` (`KERNEL_V13_DDL`). On startup, `srxd` reaps dead PIDs and orphan CoW SQLite branches with `0` leaked branches across `100` `SIGKILL` tests.
* **Key-erasure invariant:** If slicing crashes before bundle seal, the ephemeral FPP key lives only in volatile zeroized RAM (`zeroize::ZeroizeOnDrop`), never in swap files or temp dirs.

---

## Non-Functional Requirements

* **Determinism:** `>= 95%` red-first reproduction across `>= 30` seeded faults with `0` flips across `10x` offline `AirgapLocal` replays.
* **Privacy:** `0` planted secret or canary leaks across `IncidentBundleV1` and `ReplayTapeV2` tests. `100%` of scrub-broken traces emit `TwinInfraDiverged`.
* **Performance:** `srxd` stays `< 50 MiB` idle RSS. `CMD_REPRO_INSPECT` and `srx diag incident` finish in `< 5 s`. Proof and tape `CAS` stays `<= 2 GiB`.
* **Security:** `100%` of ingested telemetry carries `TrustRank::UntrustedExternal`. `0` raw heap or DB dumps pass `inv-repro-forbid-raw-dump`. `0` unpinned literal-secret runs pass `inv-repro-declass-receipt`.
* **Compatibility:** `KERNEL_V18_DDL` preserves `N-1` reads of `replay_turns_v2` and `review_units`. `SRX_MOBILE_ABI_VERSION = 1` and `srx-audit.db` v1 stay unchanged.

---

## Strategic Analytical Frameworks

### SWOT Analysis

* **Strengths:** Zero-custody edge slicing avoids GDPR/HIPAA/SOC2 laptop exposure. Pure-Rust offline `ReplayTapeV2` gives deterministic `AirgapLocal` replay inside `44` existing crates. Pillar 4 catches silent regressions missed by unit tests.
* **Weaknesses:** Bugs caused only by exact literal secrets need a signed `DeclassificationReceipt`. External service stubs can drift and emit `TapeDiverged`. `16 GiB` laptops cap concurrent local replays at `2`.
* **Opportunities:** Turns production errors directly into permanent `srx-oracle` holdouts and `ReviewUnit` checks. Differentiates Sharbh from log-pasting agent tools and cloud-only replay platforms.
* **Threats:** Over-aggressive pseudonymization can raise `TwinInfraDiverged` rates. Adversarial text inside telemetry can attempt prompt injection if `CaMeL` quarantine slips.

### STRIDE Threat Model

| Threat | Vector | Mitigation in `RFC-C1` |
| :--- | :--- | :--- |
| **Spoofing** | Forged `DeclassificationReceipt` or spoofed `Worker` caller | Ed25519 signature check on exact `ContentDigest`; deny `SocketPlane::Worker` on `0x0DBC..=0x0DBF`. |
| **Tampering** | Modified `ReplayTapeV2` bytes or forged `counterfactual_diff_digest` | SHA-256 `verify_integrity()` on tapes; BLAKE3 `CAS` pinning; append-only `srx-audit.db` `"srx_twin_v1"`. |
| **Repudiation** | Unaudited literal-secret declassification or silent replay override | Mandatory `"srx_twin_v1"` audit row via `audit_outbox` inside one `IMMEDIATE` transaction. |
| **Information Disclosure** | PII, secrets, or blind holdouts leaking onto laptops or agents | Edge slicing, magic-byte dump reject, `LinearSecretMatcher`, ephemeral FPP key, `AuthorView`/`AuditorView` barrier. |
| **Denial of Service** | Oversized traces, infinite replay loops, or disk exhaustion | `4 MiB` slice cap, `64`-tape batch cap, `<= 2` verify leases, `<= 2 GiB` `CAS` LRU, `Lane::Control` for `0x0DBE`. |
| **Elevation of Privilege** | Prompt injection inside `OTLP` spans triggering shell or policy edits | `TrustRank::UntrustedExternal` (`0`), `is_invisible_or_control` strip, `inv-repro-tainted-exec`. |

### Competitive Positioning and TCO

Commercial replay tools require cloud telemetry custody, recurring per-seat fees, and persistent staging clusters. Naive local-agent workflows paste raw logs into cloud LLM prompts (`50K–500K` tokens per incident) and leak PII. `RFC-C1` runs locally under `Apache-2.0` with `<= 4 KiB` distilled summaries and a `$0.50` per-incident token cap. Teams avoid permanent staging DB hosting and compliance audit overhead for laptop dumps.

### Jobs-to-be-Done, Personas, and Switching Costs

* **Personas:** On-call SREs (need fast `< 5 s` triage and safe offline repros), Backend Engineers (need deterministic `Red-First` cases without prod access), and Security/Compliance Leads (require zero raw PII/secret custody).
* **Core Job:** *"Turn a failing trace into a repeatable local failing test without leaking customer data or guessing why a replay went green."*
* **Switching Costs:** Low at Tier 0 (reads local failing tests, `curl`, or SQLite fixtures with zero infrastructure). Medium at Tier 1–2 (requires exporting scrubbed `OTLP` JSON/NDJSON slices).

### Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Mitigation |
| :--- | :--- | :--- | :--- |
| **Pseudonymization breaks syntax, causing false `FixedGreen`** | High | Medium | Emit `TwinInfraDiverged` when boundary checks fail; never map broken traces to `FixedGreen`. |
| **Raw binary dump slips past filename check** | Critical | Low | Sniff ELF/Mach-O/PE/SQLite/PG magic bytes in slicer plus `inv-repro-forbid-raw-dump`. |
| **Stale `ReplayTapeV2` yields silent pass** | High | Medium | Require `ReproducedRed` check before fix and emit `TapeDiverged` with `DivergencePoint`. |
| **Crash orphans CoW DB branch or temp files** | Medium | Medium | Reap via `worktree_leases` on startup; store zero reverse FPP maps on disk. |
| **Shadow corpus slows `LocalRefineryQueue`** | Medium | Medium | Cap corpus at `64` tapes, enforce `<= 2` verify leases, run stratified sample. |
| **Unnoticed assumption drift after merge** | High | Medium | Post-merge `ProofDecayed` tombstone mints blind `srx-oracle` holdout and `Red-First` task. |

### Go-to-Market (GTM) Strategy

* **Rollout phases:** `Manual` (Tier 0 local fixtures) -> `Advisory Red-First` (attach `ReproducedRed` / `TapeDiverged` badges) -> `Gated Pre-Fix` (require `Red-First` plus Pillar 4 shadow check on high-risk repos).
* **Adoption wedge:** Zero-config Tier 0 reproduction from existing failing tests and pasted traces drives adoption before teams wire remote `OTLP` slicers.
* **Proof bar before `Gated Pre-Fix`:** `>= 95%` red-first reproduction across `>= 30` seeded faults, `0` flips across `10x` offline replays, `0` secret/canary leaks, `0` orphaned branches across `100` `SIGKILL` tests, and `srxd < 50 MiB` RSS.

---

## Alternatives Considered

* **Copy raw production crash dumps and live DB snapshots to laptops:** Rejected because binary heaps defeat linear secret scrubbing, violate privacy mandates, and expose laptops to indirect prompt injection.
* **Store a reversible pseudonymization key table on disk:** Rejected because persisted lookup tables convert pseudonymized bundles back into PII custody. Ephemeral per-incident keys zeroized at seal avoid that risk.
* **Mutate `ReplayTape` v1 or repurpose `ReplayLedgerTapeV2` (`replay.rs`):** Rejected because mutating v1 breaks old verifiers and `ReplayLedgerTapeV2` owns `shadow_outbox` traps, whereas `replay_tape::ReplayTapeV2` owns canonical prefix-stub execution.
* **Add a new `srx-repro` crate or second SQLite audit DB:** Rejected because both violate the `44`-crate ceiling and single-WAL `srx-audit.db` v1 atomicity.
* **Use primary `u64` `CapFlags` bits or allocate `0x0DF0..=0x0DFF`:** Rejected because `CapFlags` has only `14` free bits left and `FRONTIER_RANGE` already provides `0x0DBC..=0x0DBF`.
* **Build VM-level runtime twins inside `RFC-C1`:** Rejected because OS/VM snapshotting belongs in `Mandrh` `fork_world()` (`RFC-C2`, `v0.4.0+`) per [ADR-0033](../adr/0033-mandrh.md).

---

## Research Evidence Base

*Relation labels:* `adopt` = implement mechanism directly; `threat` = mitigate identified risk; `validate` = align design loop with published result.

| Paper | Relation | Domain | Grounding in This Design |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` enforces deny-wins `@id("inv-repro-*")` gates on raw dumps, non-airgap runs, and declassification. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` backs `TrustRank::UntrustedExternal` quarantine separating telemetry data from control actions. |
| [`2505.06177v2`](https://arxiv.org/abs/2505.06177v2) | `threat` | [fuzzing](../research/fuzzing.md) | Fuzz-harness degradation studies motivate tracking `TapeDiverged` and post-merge `ProofDecayed` alerts. |
| [`2511.16858v3`](https://arxiv.org/abs/2511.16858v3) | `threat` | [agents](../research/agents.md) | Test-overfitting risks drive blind `srx-oracle` holdouts and Pillar 4 historical shadow-corpus replay. |
| [`2511.18397v1`](https://arxiv.org/abs/2511.18397v1) | `threat` | [security](../research/security.md) | Reward-hacking threats forbid reporting scrub-broken traces as `FixedGreen`. |
| [`2512.15374v3`](https://arxiv.org/abs/2512.15374v3) | `validate` | [memory](../research/memory.md) | `SCOPE` supports compiling post-merge `ProofDecayed` traces into permanent `srx-oracle` checks. |

---

## Detailed Implementation Plan

All paths are relative to the repository root. This plan adds `0` new crates (`44` Track A crates unchanged) and starts after `RFC-B` (`KERNEL_V17_DDL`) merges.

### Target Files

1. **[`crates/srx-proto/src/version.rs`](../crates/srx-proto/src/version.rs) & [`crates/srx-proto/src/frontier.rs`](../crates/srx-proto/src/frontier.rs) (Modify):**
   * Add `pub const EXT_CAP_REPRO_V1: &str = "repro_v1";`.
   * Add `CMD_REPRO_BUNDLE_INGEST = 0x0DBC`, `CMD_REPRO_RUN_OFFLINE = 0x0DBD`, `CMD_REPRO_INSPECT = 0x0DBE`, and `CMD_REPRO_SHADOW_REPLAY = 0x0DBF` in `pub mod rpc_kind`.
   * Add `ReproOutcome`, `ScrubMode`, `FidelityBadge`, `DivergencePoint`, `ReproBundleIngestReq`, `ReproRunOfflineReq`, `ReproInspectResp`, `ReproShadowReplayReq`, `ReproShadowReplayResp`, `as_str()`/`parse_str()`, and `MAX_REPRO_*` constants.
2. **[`crates/srx-policy/schema/srx.cedarschema`](../crates/srx-policy/schema/srx.cedarschema), [`crates/srx-policy/policies/baseline.cedar`](../crates/srx-policy/policies/baseline.cedar), & [`crates/srx-policy/src/engine.rs`](../crates/srx-policy/src/engine.rs) (Modify):**
   * Add `IngestReproBundle`, `RunReproOffline`, `RunShadowReplay`, and `DeclassifyRepro` actions plus `repro*` `SecurityContext` fields.
   * Add `@id("inv-repro-*")` `forbid` rules passing `ValidationMode::Strict`.
3. **[`crates/srx-kernel/src/audit.rs`](../crates/srx-kernel/src/audit.rs) (Modify):**
   * Add `TWIN_EXT_JCS_KEY = "srx_twin_v1"`, `TwinExtV1`, `validate()`, `merge_into_ext_jcs()`, `extract_from_ext_jcs()`, and `extract_from_payload_jcs()`.
4. **[`crates/srx-store/src/ddl.rs`](../crates/srx-store/src/ddl.rs), [`crates/srx-store/src/kernel_db.rs`](../crates/srx-store/src/kernel_db.rs), [`crates/srx-store/src/outbox.rs`](../crates/srx-store/src/outbox.rs), [`crates/srx-store/src/audit_db.rs`](../crates/srx-store/src/audit_db.rs), & [`crates/srx-store/src/lib.rs`](../crates/srx-store/src/lib.rs) (Modify):**
   * Add `KERNEL_V18_USER_VERSION = 18`, `KERNEL_V18_TABLE_COUNT = 88`, and `KERNEL_V18_DDL` (`incident_reproducers` linked to `replay_turns_v2`).
   * Add `sync_all()` pre-DDL `.pre-v18.bak` backup.
   * Extract `TWIN_EXT_JCS_KEY` in `outbox.rs` and allowlist it in `normalize_ext_jcs` (`audit_db.rs`).
5. **[`crates/srx-verify/Cargo.toml`](../crates/srx-verify/Cargo.toml) (Modify), `crates/srx-verify/src/repro.rs` (Create), & [`crates/srx-verify/src/lib.rs`](../crates/srx-verify/src/lib.rs) (Modify):**
   * Add `zeroize.workspace = true` to `crates/srx-verify/Cargo.toml` (already pinned in root `Cargo.toml:160`).
   * Implement `slice_causal_trace_bundle(...)`, binary magic-byte rejection, ephemeral-key FPP scrubber with `ZeroizeOnDrop`, `DeclassificationReceipt` check, `run_repro_offline(...)` over `replay_tape::ReplayTapeV2`, divergence classifier (`ReproducedRed` / `FixedGreen` / `TapeDiverged` / `TwinInfraDiverged` / `NonDeterministicFlaky`), and `compute_shadow_corpus_diff(...)` returning `counterfactual_diff_digest`.
6. **[`crates/srx-oracle/src/types.rs`](../crates/srx-oracle/src/types.rs) & [`crates/srx-oracle/src/lib.rs`](../crates/srx-oracle/src/lib.rs) (Modify):**
   * Add `ReproOracleRunner` wrapper using `OracleBarrier` (`AuthorView` / `AuditorView`) and `AirgapLocal` enforcement; add holdout mint entry point for `ProofDecayed`.
7. **[`crates/srxd/src/rpc_lanes.rs`](../crates/srxd/src/rpc_lanes.rs), `crates/srxd/src/repro.rs` (Create), & [`crates/srxd/src/lib.rs`](../crates/srxd/src/lib.rs) (Modify):**
   * Add explicit `Lane::for_kind` match arms: `0x0DBC | 0x0DBD => Lane::Serial`, `0x0DBE => Lane::Control`, `0x0DBF => Lane::Review`.
   * Enforce `SocketPlane` (deny `Worker`), `EXT_CAP_REPRO_V1` negotiation, `ResourceLeaseBroker` (`<= 2`), `cas_pins` TTL GC (`<= 2 GiB`), `IMMEDIATE` transactions with `audit_outbox` enqueue, and startup `worktree_leases` reaping.
8. **`crates/srx/src/repro.rs` (Create), [`crates/srx/src/main.rs`](../crates/srx/src/main.rs), & [`crates/srx/src/diag.rs`](../crates/srx/src/diag.rs) (Modify):**
   * Add `srx reproduce <slice|run|inspect|shadow>`, `srx twin diff-divergence`, and enrich `srx diag incident <id>` with `"srx_twin_v1"` rows.
9. **`crates/srx-web/src/repro.rs` (Create), [`crates/srx-web/src/lib.rs`](../crates/srx-web/src/lib.rs), & [`crates/srx-web/src/server.rs`](../crates/srx-web/src/server.rs) (Modify):**
   * Serve `GET /repro`, `GET /repro/<id>`, `POST /repro/<id>/run`, and `POST /repro/shadow` under `document_headers()` (`script-src 'none'`), CSRF tokens, `Host` allowlist, and `303 See Other`.
10. **[`crates/srx-tui/src/runtime.rs`](../crates/srx-tui/src/runtime.rs) & [`crates/srx-ui/src/gpui/actions.rs`](../crates/srx-ui/src/gpui/actions.rs) (Modify):**
    * Add `/repro` TUI route and native `GPUI` repro panel with Two-Vocabulary labels and `TvKioskReadOnly` guard.
11. **Tests (Create):**
    * `crates/srx-proto/tests/repro_wire.rs`: Verify `EXT_CAP_REPRO_V1` round-trip, `0x0DBC..=0x0DBF` disjointness, `CapFlags` preservation, and decode caps.
    * `crates/srx-store/tests/kernel_v18.rs`: Verify `v17 -> v18` migration, `.pre-v18.bak`, `CHECK` constraints, `replay_turns_v2` foreign key, `trust_rank = 0`, `consumed_receipts` replay block, `TWIN_EXT_JCS_KEY` outbox relay, and frozen `srx-audit.db` v1.
    * `crates/srx-verify/tests/repro_slice_and_shadow.rs`: Verify heap/DB magic rejection, zero secret/canary leaks, ephemeral FPP key erasure, `DeclassificationReceipt` checks, `TapeDiverged` / `TwinInfraDiverged` / `NonDeterministicFlaky`, and deterministic `counterfactual_diff_digest`.
    * `crates/srxd/tests/repro_rpc_e2e.rs`: Verify `Lane::for_kind`, `Worker` denial, `AirgapLocal` isolation, `SIGKILL` orphan cleanup, `<= 2 GiB` `CAS` GC, and `< 5 s` `srx diag incident`.
    * `crates/srx-web/tests/repro_web_e2e.rs`: Verify `DOCUMENT_CSP` headers, XSS/`BiDi` escaping, `401`/`403`, and `303` PRG redirects.

### Verification Plan

* **Architecture and Docs:** `cargo xtask arch check --strict`, `cargo xtask docs check`, `cargo xtask research check`.
* **Test Suites:**
  * `cargo test -p srx-proto --test repro_wire`
  * `cargo test -p srx-policy --lib`
  * `cargo test -p srx-kernel --lib audit`
  * `cargo test -p srx-store --test kernel_v18 --test schema_freeze`
  * `cargo test -p srx-verify --test repro_slice_and_shadow`
  * `cargo test -p srx-oracle --lib`
  * `cargo test -p srxd --test repro_rpc_e2e`
  * `cargo test -p srx --bin srx reproduce`
  * `cargo test -p srx-web --test repro_web_e2e`
* **Lint:** `cargo clippy --no-deps -p srx-proto -p srx-policy -p srx-kernel -p srx-store -p srx-verify -p srx-oracle -p srxd -p srx -p srx-web --all-targets -- -D warnings`.
* **Exit Gate:** `>= 95%` red-first reproduction across `>= 30` seeded faults, `0` flips across `10x` offline replays, `0` secret/canary leaks, `100%` of scrub-broken traces classified `TwinInfraDiverged`, `0` orphaned DB branches across `100` `SIGKILL` tests, and `srxd < 50 MiB` idle RSS.

---

<!-- Provenance: RFC-C1 design drafted from design/reality.md and verified against live source tree. -->
