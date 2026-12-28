# Sharbh v0.1.0 Security and Protocol Fixes

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Date:** 2026-12-27
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)
* **References:** [kernel.md](../specs/kernel.md) | [collab.md](../specs/collab.md) | [pty.md](../specs/pty.md) | [proto.md](../specs/proto.md) | [sandbox.md](../specs/sandbox.md) | [surfaces.md](../specs/surfaces.md) | [freeze.md](../features/freeze.md) | [roadmap.md](./roadmap.md)

---

## Overview

This design defines security and correctness fixes for current Sharbh crates in `v0.1.0`. It covers `srx-store`, `srxd`, `srx-pty`, `srx-relay`, `srx-proto`, `srx-kit`, `srx-sandbox`, `srx-tui`, `srx-web`, and `srx-mobile`. The `v0.1.0` release contains `38` crates in the `44`-crate workspace. This design adds zero new crates, zero new workspace dependencies, and zero new user features.

A clean-room audit of [Porabuild/Poracode](https://github.com/Porabuild/Poracode) (`Apache-2.0`) and the Sharbh workspace found five active defects. This design fixes those defects and aligns seven stale documentation items before the `v0.1.0` freeze.

---

## The Problem

Five active defects affect data integrity, replay defense, mobile reliability, terminal accuracy, and browser isolation:

1. **SQLite WAL lock drops and absent writer fences:**
   * `KernelStore::init`, `AuditStore::open`, `IdentityStore::open`, and `OrchestrationStore::open` alter sidecar modes after `PRAGMA journal_mode = WAL`.
   * When the same process opens and closes `-wal`, `-shm`, or `.db` descriptors, POSIX releases `fcntl` locks on that inode.
   * `open_db_nofollow` and `open_db_read_only_nofollow` also open and close temporary `.db` descriptors.
   * Direct CLI opens lack a per-database writer lock outside `srxd.lock`.

2. **Silent drop of active replay and write guards:**
   * `srx-pty` drops old `seen_keys` entries with `pop_front()` when its `128`-entry buffer fills.
   * `srx-relay` drops old P-256 nonces with `pop_front()` when a device buffer fills at `1_024` entries.
   * Unexpired entries can vanish under burst load, so duplicate writes or replays succeed.
   * The current `srx-approve-v1` signature carries no timestamp or expiry field, so time-based removal permits post-expiry replays.

3. **Gateway memory spikes, cellular timeouts, SVG TOCTOU, and duplicate SSE work:**
   * `srx-relay` reads up to `4 MiB` onto the heap per media transfer under one `5 s` timeout.
   * At `128` concurrent clients, non-SVG media buffers can reach `512 MiB`.
   * Valid `4 MiB` range requests fail on `256 KiB/s` cellular links.
   * SVG checks load up to `1 MiB` (`128 MiB` at `128` clients) and then read the file again from disk.
   * `handle_sse` bypasses `SseFanoutHub`, polls `srxd` per subscriber, and encodes JSON per subscriber.

4. **Silent terminal gaps, split UTF-8 corruption, and restart stalls:**
   * `SessionBuffer::read_after` skips dropped chunks silently when a client lags behind the `4 MiB` ring.
   * `LivePtyManager::read` converts raw `4,096 B` reads with `String::from_utf8_lossy`, which breaks multi-byte UTF-8 into `U+FFFD`.
   * `SessionReadResp` carries no `generation` epoch, so a restart can stall a client whose `after_seq` exceeds `next_seq`.

5. **Weak entropy and reclaimable local preview origins:**
   * `LoopbackPreviewProxy` uses `RandomState`, PID, and clock time instead of OS CSPRNG (`getrandom`).
   * `daemon_nonce` in `crates/srxd/src/lib.rs` hashes `RandomState`, PID, and UUIDv7 bytes.
   * `format_loopback_host` omits a per-lease `forward_uuid`, so a recreated worktree reclaims the old `.localhost` origin.
   * `ssrf.rs` omits `x-forwarded-*`, `forwarded`, and `service-worker-allowed`, and `proxy_server.rs` permits restricted response headers and `__Host-srx_preview` cookies.

---

## Goals

* **Eliminate unmanaged descriptor opens (`K-INV-22`):** Maintain `.db`, `-wal`, and `-shm` at mode `0600` with zero post-open descriptor churn in four `srxd` stores.
* **Fence each database store:** Keep `state_dir/srxd.lock` as daemon lease and lock each database with `std::fs::File::try_lock()`.
* **Stop silent guard drops:** Retire `srx-pty` `seen_keys` by monotonic `session.seq_id` after write checks. Refuse excess P-256 nonces with HTTP `429`.
* **Cap gateway memory and protect cellular links (`RLY-06`):** Keep non-SVG and SVG buffers at `<= 8 MiB` each for `128` clients. Remove SVG double-read TOCTOU. Apply separate timeouts. Run `SseFanoutHub` inside `GatewayRuntimeState`.
* **Deliver lossless UTF-8 and restart-safe reads (`PTY-25`):** Add stack UTF-8 carry in `SessionBuffer`. Add `CMD_SESSION_READ_V2` (`0x0046`) behind `CapFlags::PTY_CURSOR_V1` (`1u64 << 45`) while `N-1` to `N-4` peers keep `0x0043`.
* **Isolate local preview origins (`V-33`):** Use `getrandom::fill` for `secret_key`, `forward_uuid`, and `daemon_nonce`. Strip restricted headers in `ssrf.rs` and `proxy_server.rs`. Record the wildcard HTTPS rule for `v0.4.0` in `specs/sandbox.md`.
* **Keep `v0.1.0` minimal:** Add zero new crates, zero new workspace dependencies, zero ABI breaks, and zero speculative wire tags.
* **Align seven stale items:** Update `specs/surfaces.md`, `specs/kernel.md`, `specs/collab.md`, `specs/pty.md`, `specs/proto.md`, `specs/sandbox.md`, and `crates/srx-tui/src/daemon.rs`.

---

## Non-Goals

* This design adds zero new crates, zero new workspace dependencies, and zero new user features to `v0.1.0`.
* This design does not migrate `srx-oracle.db` or `srx-index.db`; a post-`v0.1.0` task covers those two stores.
* This design does not move SQLite files into `state_dir/db/` or lock `state_dir.parent()`.
* This design does not call process-global `umask(0o077)`.
* This design does not add `ControlMutationDedup` or `EXT_TAG_IDEMPOTENCY_KEY` because zero clients emit that tag.
* This design does not change `srx-approve-v1` to add signed timestamps or a challenge round-trip.
* This design does not add HTTP frame tags (`res-open`, `res-chunk`, `res-end`) to the blind WAN relay (`sni.rs` and `iroh`).
* This design does not add a `9`-rule statechart, `watch_id`, `baseline_snapshot`, or UTF-16 rules to `srx-proto`.
* This design does not add an OS keyring dependency or a pool handle to `preview.rs`.
* This design does not build remote browser port forwards (`FF-003`, deferred to `v0.4.0`) or macOS lock-screen unlock.
* This design does not create a `host-control.json` secret file on disk with mode `0600`. UDS with OS peer credentials and inherited `socketpair` descriptors remain mandatory.
* This design does not change `PackedViewportFrameV1` SHM layout or `SRX_MOBILE_ABI_VERSION = 1` (`8` C-ABI symbols).

---

## Open Questions

None. All architectural choices appear in the table under Technical Plan.

---

## Critical User Journeys (CUJs)

### CUJ 1: Single-Owner WAL Custody Across Four Stores

* **Given:** `srxd` opens `KernelStore`, `AuditStore`, `IdentityStore`, and `OrchestrationStore` in one `state_dir` with mode `0644` sidecars.
* **When:** `srxd` repairs file modes before open and starts WAL while a second CLI calls `KernelStore::open`.
* **Then:** All `.db`, `-wal`, and `-shm` files end at mode `0600` with zero post-open descriptor churn. SQLite keeps its `-shm` `fcntl` locks. The second CLI hits `<db_path>.lock` contention and increments `store_custody_fence_contention_total`.

### CUJ 2: High-Rate Writes and Replay-Safe Approval Limits

* **Given:** A developer types at high rate in `srx-pty`, and a mobile device fills `MAX_P256_NONCES_PER_DEVICE` (`256`).
* **When:** The session processes monotonic `expected_seq_id` writes, and a caller sends a new nonce before `srxd` settles unsettled approvals.
* **Then:** `srx-pty` retires old `seen_keys` entries with zero throttle on normal input. `srx-relay` returns HTTP `429` with `Retry-After: 5`, increments `dedup_capacity_refusals_total`, and protects active nonces.

### CUJ 3: Cellular Media Delivery, SVG Safety, and Shared SSE Fanout

* **Given:** `32` healthy clients subscribe to `srx-relay` SSE while one stalls. A mobile link at `256 KiB/s` requests a `4 MiB` range, and another hits a read error.
* **When:** Events broadcast and media moves in `64 KiB` slices.
* **Then:** The cellular transfer returns HTTP `200` or `206` with exact byte count and zero timeout. The faulted transfer drops the TCP socket without a clean EOF. SVG responses serve slices from memory under the `8`-permit gate. The stalled SSE client drops at `256 KiB`, and healthy clients share one JSON encode.

### CUJ 4: Lossless UTF-8 Reads and Non-Reclaimable Preview Origins

* **Given:** A PTY sends `4`-byte emoji across `4,096 B` reads, wraps `4 MiB`, and restarts. Separately, a developer deletes and recreates a worktree with identical slug and ID.
* **When:** Clients call `CMD_SESSION_READ_V2` (`0x0046`) or legacy `CMD_SESSION_READ` (`0x0043`), and the developer allocates a preview host.
* **Then:** Both `v1` and `v2` return zero split-codepoint `U+FFFD` errors. Clients on `v2` detect `truncated` or a new `generation` and reset through `TerminalCursorTracker`. Legacy `N-1` to `N-4` peers decode `SessionReadResp` without error. The recreated worktree receives a new `.localhost` origin, and the shared filter strips restricted headers.

---

## Technical Plan (Architecture)

### System Topology

The diagram shows all six Sharbh surfaces, both terminal planes, both relay planes, custody locks, and the shared header filter boundary. `ssrf.rs` and `proxy_server.rs` (`ScopedReverseProxy`) form a shared header filter boundary; `proxy_server.rs` is not a preview HTTP listener.

```mermaid
flowchart LR
  subgraph Terminal["Two Terminal Planes"]
    Pty["srx-pty (Raw ReplayBuffer)"]
    Mgr["srxd/pty_mgr (SessionBuffer + 4B UTF-8 Carry)"]
    Shm["Plane A: PackedViewportFrameV1 SHM"]
    ReadV2["Plane B: CMD_SESSION_READ_V2 (0x0046)"]
    Pty --> Shm
    Mgr --> ReadV2
  end

  subgraph Relay["Two Relay Planes"]
    Wan["Blind WAN: sni.rs TLS-SNI + iroh QUIC"]
    Gw["GatewayRuntimeState (SseFanoutHub + P-256 429)"]
    Media["/api/v1/media (64 KiB Slice + 8-SVG Gate)"]
    ReadV2 --> Gw
    Gw --> Media
  end

  subgraph Surfaces["Six Native Surfaces"]
    Cli["srx CLI and srx-tui"]
    Ui["srx-ui Desktop GPU"]
    Web["srx-web (wasm32)"]
    Mob["srx-mobile (Phone, Tablet, TV)"]
    Kit["srx-kit::TerminalCursorTracker"]
    Shm --> Ui
    ReadV2 --> Cli
    Gw --> Web
    Gw --> Mob
    Kit -.-> Cli
    Kit -.-> Web
    Kit -.-> Mob
  end

  subgraph Custody["SQLite Custody (Four Core Stores)"]
    Lease["state_dir/srxd.lock"]
    DbLock["Per-DB db_path.lock (File::try_lock)"]
    Dbs["kernel, audit, identity, orchestration DBs"]
    Lease --> Dbs
    DbLock --> Dbs
  end

  subgraph Preview["Local Preview and Shared Filter"]
    Prev["preview.rs (getrandom + forward_uuid)"]
    Filter["ssrf.rs + proxy_server.rs (Shared Filter Boundary)"]
    Prev -.-> Filter
  end

  Wan -.-> Mob
  Wan -.-> Web
```

### Resolved Architectural Decisions

| ID | Decision Question | Resolution |
| :--- | :--- | :--- |
| `OQ-1` | Where does cursor reset logic live? | Place a 30-line `TerminalCursorTracker` in `srx-kit`. Keep `srx-proto` DTO-only. |
| `OQ-2` | Where do daemon and database locks live? | Keep `state_dir/srxd.lock` as daemon lease. Lock each database via `<db_path>.lock` with `std::fs::File::try_lock()`. |
| `OQ-3` | How does `v2` cursor data cross IPC without harm to `N-1` to `N-4` peers? | Add `CMD_SESSION_READ_V2 = 0x0046` behind `CapFlags::PTY_CURSOR_V1 = 1u64 << 45` with `max_bytes: Option<u32>`. Avoid bits `1 << 32..=40` (already allocated on `main`), `1 << 41..=44` (reserved by `design/frontier.md`), and `design/workbench.md` (`0x00D5`). |

---

### Pillar 1: Per-Database SQLite Custody and Pre-Open Mode `0600` (`K-INV-22`)

1. **Daemon lease and per-database writer locks:**
   * Keep `state_dir/srxd.lock` as the daemon lease inside mode `0700` `state_dir`. This works under read-only parent directories.
   * Each of the four `srxd` stores opens `<db_path>.lock` with `O_NOFOLLOW | O_NONBLOCK` and `mode(0o600)`.
   * Call stdlib `std::fs::File::try_lock()` on `<db_path>.lock`.
   * Reject symlink lock paths with `symlink_metadata()` before open. Never unlink `.lock` files on drop or shutdown.
   * Four databases use four lock files, so `srxd` avoids self-contention and `srx-store` adds zero new dependencies.
   * Increment `store_custody_fence_contention_total` when `try_lock()` returns `WouldBlock`.
   * Declare `conn: Mutex<Connection>` before `_custody_lock: Option<DbCustodyLock>` in `KernelStore`, `AuditStore`, `IdentityStore`, and `OrchestrationStore`. Rust then closes SQLite before lock release.
   * Acquire `DbCustodyLock` inside `KernelStore::open_at` (called by `KernelStore::open`), `AuditStore::open`, `IdentityStore::open`, and `OrchestrationStore::open`. Set `_custody_lock: None` in `open_in_memory()` and `open_read_only()`.

2. **Pre-open mode `0600` repair (zero `umask` change):**
   * Remove process-global `umask(0o077)` from the design.
   * Zero SQLite `fcntl` locks exist before `Connection::open` runs under `<db_path>.lock`.
   * Reject symlinks with `symlink_metadata()` before `Connection::open`.
   * Create an absent `.db` with `create_new(true).mode(0o600)`.
   * For present `.db`, `-wal`, `-shm`, and `-journal` files whose mode differs from `0600`, open with `O_NOFOLLOW | O_NONBLOCK`.
   * Call `fchmod` (`file.set_permissions`) before `Connection::open` to avoid symlink-follow TOCTOU.
   * Keep `#[cfg(not(unix))]` stubs for `prepare_db_and_sidecars_0600` and `verify_sidecars_0600_lstat`.
   * In `open_db_nofollow` and `open_db_read_only_nofollow`, remove temporary `std::fs::File` opens on present `.db` files.
   * SQLite Unix VFS copies mode `0600` from `.db` onto new `-wal` and `-shm` files.
   * After `PRAGMA journal_mode = WAL`, call descriptor-free `verify_sidecars_0600_lstat`. Allow `ErrorKind::NotFound` on `-wal`, `-shm`, and `-journal`.
   * Re-export `DbCustodyLock`, `open_db_nofollow`, `prepare_db_and_sidecars_0600`, and `verify_sidecars_0600_lstat` from `crates/srx-store/src/lib.rs` (since `mod ddl` is private).
   * Route `OrchestrationStore::open` (`crates/srxd/src/orchestration.rs:387-452`) through those exports and map `KernelError` to `DaemonError::Store`.
   * Owner processes must never open, `fstat`, copy, or hash live `.db`, `-wal`, or `-shm` inodes via unmanaged descriptors. Use `VACUUM INTO` or the online backup API of SQLite for backups.

---

### Pillar 2: Replay Safety and Backpressure

1. **`srx-pty` watermark retirement (zero wall-clock TTL):**
   * Store `written_seq_id = req.expected_seq_id` with `(idempotency_key, payload_sha256, byte_len)` in `seen_keys`.
   * Execute this exact order in `crates/srx-pty/src/server.rs` (`lines 240-261`):
     1. Look up a duplicate entry in `seen_keys`.
     2. Run `evaluate_fenced_write` and confirm `Written` (this proves `req.expected_seq_id == session.seq_id`).
     3. Retire entries where `written_seq_id < session.seq_id`.
     4. If `seen_keys.len() >= 128`, return `FencedWriteOutcome::BackpressureLimit` and increment `dedup_capacity_refusals_total`.
     5. Run `session.actor.advance()` and insert the new entry.
   * Gate retirement on validated `session.seq_id` so an arbitrary `expected_seq_id = u64::MAX` cannot wipe `seen_keys`.

2. **`srx-relay` P-256 approval nonce protection:**
   * Keep the `srx-approve-v1` signature format unchanged. The single-use `approval_id` state machine of `srxd` remains the root replay guard.
   * Move `p256_seen_nonces` and `p256_pinned_keys` out of process-global `OnceLock` statics into `GatewayRuntimeState`.
   * Thread `Arc<GatewayRuntimeState>` through `handle_client`, `handle_sse`, and `handle_media_request`.
   * Remove revoked devices with the `CMD_PAIR_LIST` result already fetched in `POST /api/v1/approvals/decide-signed`.
   * Fetch `CMD_APPROVAL_LIST` before any nonce insert. Never hold `std::sync::Mutex` across `.await` (`clippy::await_holding_lock = "deny"`).
   * Reject an unknown `approval_id` with HTTP `404 Not Found` before any nonce insert.
   * Reject a settled `approval_id` with HTTP `409 Conflict` before any nonce insert.
   * Pass the active `"pending"` `approval_id` set into `verify_p256_approval`.
   * Lower `MAX_P256_NONCES_PER_DEVICE` from `1_024` (`gateway.rs:1906`) to `256`.
   * When a device reaches `256` entries, lazily remove nonces absent from the active `"pending"` set and drop empty device maps.
   * Replace `pop_front()` with `P256VerifyError { Invalid(&'static str), Replayed(&'static str), CapacityExceeded(&'static str) }`.
   * Map `Invalid` to HTTP `403`, `Replayed` to HTTP `403`, and `CapacityExceeded` to HTTP `429` with `Retry-After: 5`.
   * Increment `dedup_capacity_refusals_total` on HTTP `429`.
   * On transient `CMD_APPROVAL_DECIDE` failure (`502 Bad Gateway`), remove the newly inserted nonce under a brief synchronous lock.
   * Follow the prune-then-refuse pattern of `verify_proxy_receipt` in `crates/srx-sandbox/src/proxy_server.rs`.

---

### Pillar 3: Gateway Media Transfer and In-Place `SseFanoutHub` (`RLY-06`)

1. **Blind WAN relay remains unchanged:**
   * `crates/srx-relay/src/sni.rs` and `iroh` QUIC streams remain ciphertext-only with zero HTTP frame format.

2. **Single-buffer `64 KiB` media transfer and bounded SVG checks:**
   * Set `MEDIA_STREAM_SLICE_BYTES = 65_536` (`64 KiB`). Reuse one `64 KiB` `Vec<u8>` buffer per active non-SVG transfer (`<= 8 MiB` at `128` clients).
   * Use `std::os::unix::fs::FileExt::read_at` on Unix. Loop on legal short reads where `0 < n < want`.
   * Use `std::os::windows::fs::FileExt::seek_read` on Windows.
   * Move `(Arc<std::fs::File>, buf)` into `tokio::task::spawn_blocking` only for the short `read_at` or `seek_read` call.
   * On disconnect, schedule zero new slices and drop the descriptor handle.
   * Gate SVG checks (`<= 1 MiB`) behind a `Semaphore` with `MAX_CONCURRENT_SVG_VALIDATIONS = 8` (`<= 8 MiB`).
   * Bound `acquire()` by `HTTP_PRE_HEADER_TIMEOUT = 10 s` and return HTTP `503 Service Unavailable` on timeout.
   * Shrink `full_svg` to only the requested byte range after checks pass, and serve directly from memory.
   * Hold the permit until the SVG buffer drops.
   * Define explicit timeouts:
     * `HTTP_PRE_HEADER_TIMEOUT = 10 s` (path checks, SVG permit wait and scan, header flush).
     * `HTTP_CHUNK_IDLE_TIMEOUT = 10 s` (re-arm after each `64 KiB` write completes).
     * `HTTP_SVG_MAX_DURATION = 30 s` (caps permit hold time on `<= 1 MiB` SVGs).
     * `HTTP_MEDIA_MAX_DURATION = 120 s` (caps Slowloris slot hold time on larger media).
   * After headers flush, treat `n == 0` while `remaining > 0`, read errors, write errors, or timeouts as mid-body faults.
   * Increment `relay_midbody_teardowns_total` and drop the TCP stream without `shutdown()`. Clients detect truncation against `Content-Length`.

3. **In-place `SseFanoutHub` evolution inside `GatewayRuntimeState`:**
   * Keep `GatewayConfig` free of runtime state (`PartialEq, Eq`). Host `SseFanoutHub` inside `GatewayRuntimeState`.
   * Evolve `crates/srx-relay/src/push.rs::SseFanoutHub` with:
     * `broadcast_event(event_name, payload) -> u64` that assigns a unified monotonic SSE `id: u64`.
     * Replay ring caps of `MAX_SSE_RING_FRAMES = 256` and `MAX_SSE_RING_BYTES = 1_048_576` (`1 MiB`).
     * Exclude `heartbeat` from the replay ring. Store only the latest `snapshot` separately so neither evicts `swarm` events.
     * `pub fn latest_seq_rx(&self) -> tokio::sync::watch::Receiver<u64>` for async wakeup in `handle_sse`.
     * Per-subscriber cap of `256 KiB` mapped to `RLY-02` and `relay_slow_consumer_drops_total`.
   * Parse `Last-Event-ID` as `Option<u64>`.
   * For `None`, start at tail with an initial `snapshot` and emit no `resync_required`.
   * For `Some(id)` with `id < oldest_seq`, emit `event: resync_required` with `{"reason":"evicted","latest_seq":<u64>}`.
   * For `Some(id)` with `id > latest_seq`, emit `event: resync_required` with `{"reason":"restarted","latest_seq":<u64>}`.
   * Use one persistent producer task parked on `tokio::sync::Notify` while subscriber count is `0`.
   * Attach an RAII `SseSubscriptionGuard` whose `Drop` calls `hub.unsubscribe(sub_id)`.
   * Keep initial `snapshot` delivery and periodic `authorize_token` checks inside `handle_sse`.

---

### Pillar 4: Minimal Terminal Cursor Reads (`PTY-25`) and Preview Isolation (`V-33`)

1. **DTO-only `srx-proto` contract (zero `workbench.md` collision):**
   * Allocate `CapFlags::PTY_CURSOR_V1 = 1u64 << 45` in `crates/srx-proto/src/version.rs`.
   * Allocate `CMD_SESSION_READ_V2 = 0x0046` in `crates/srx-proto/src/daemon_rpc.rs` and re-export in `version.rs::rpc_kind`.
   * Keep `CMD_SESSION_READ = 0x0043` and `SessionReadReq`/`SessionReadResp` unchanged for `N-1` to `N-4` peers.
   * Keep chunk-index sequence semantics (`next_seq += 1` per chunk) and fixed-width wire integers (`Option<u32>`):

```rust
pub struct SessionReadV2Req {
    pub session_id: String,
    pub after_seq: u64,
    pub expected_generation: Option<u64>,
    pub max_bytes: Option<u32>,
}

pub struct SessionReadV2Resp {
    pub session_id: String,
    pub generation: u64,
    pub next_seq: u64,
    pub oldest_available_seq: u64,
    pub truncated: bool,
    pub data_utf8: String,
    pub alive: bool,
    pub exit_code: Option<i32>,
}
```

   * Add `CapFlags::PTY_CURSOR_V1` to `DaemonRuntime::DAEMON_SUPPORTED_CAPS`, handle `CMD_SESSION_READ_V2` in `handle_rpc`, and re-export it from `crates/srxd/src/lib.rs`.
   * Map `CMD_SESSION_READ_V2` to `Lane::Pty` (`8` permits) in `crates/srxd/src/rpc_lanes.rs`.
   * Keep `LocalRpcClient::connect(socket_path, plane)` in `crates/srx-proto/src/ipc.rs` (`line 384`), delegating `client_caps = 0` to `connect_with_caps(socket_path, plane, client_caps: u64)`. Expose `negotiated_caps(&self) -> u64`.
   * Expose `POST /api/v2/sessions/read` and opt-in `?protocol=v2` on `GET /api/v1/sessions/ws`.
   * Reject unknown `?protocol=` query values with HTTP `400 Bad Request`.
   * In `handle_ws` `?protocol=v2`, track `expected_generation` and `exit_emitted: bool`. Emit JSON only when `!resp.data_utf8.is_empty() || resp.truncated || resp.generation != prev_gen || (!resp.alive && !exit_emitted)`.

2. **Stack UTF-8 carry and `srx-kit::TerminalCursorTracker`:**
   * Replace `SessionBuffer::default()` in `crates/srxd/src/pty_mgr.rs` with `SessionBuffer::try_new() -> Result<Self, DaemonError>` seeded via `getrandom::fill` (map `0` to `1`).
   * Add `oldest_available_seq: u64` and stack `[u8; 4]` plus `carry_len: u8` normalized on `push`.
   * Emit valid UTF-8 chunks, hold `1..=3` incomplete final bytes, and replace invalid bytes with `U+FFFD`. Increment `pty_utf8_carry_flushes_total` on invalid flush or EOF flush.
   * Call `flush_carry_eof()` under the same `SessionBuffer` mutex lock that sets `alive = false` and `exit_code`.
   * Enforce inline-safe `CMD_SESSION_READ_V2` sizes: default `max_bytes = 16_384`, clamp `64..=32_768`, and stop appending chunks before JSON exceeds `MAX_CLIENT_INLINE_PAGE_BYTES = 49_152` (`48 KiB`), below `INLINE_PAYLOAD_CAP = 65_536`.
   * Apply exact `read_v2` cursor rules:
     * If `req.expected_generation` differs from `buf.generation` or `req.after_seq > buf.next_seq`, read from `buf.oldest_available_seq`. Return `next_seq` after the last included chunk (or `buf.oldest_available_seq` if empty).
     * If generation matches and `req.after_seq < buf.oldest_available_seq`, set `truncated = true` and read from `buf.oldest_available_seq`.
   * Keep `crates/srx-pty/src/actor.rs::ReplayBuffer` raw-byte. Wire `getrandom.workspace = true` into `crates/srx-pty/Cargo.toml`.
   * Add `ReplayV2Slice` and `replay_after_v2(&self, after_seq: u64, expected_generation: Option<u64>, max_bytes: usize) -> ReplayV2Slice` while `replay_after` stays unchanged.
   * Add a 30-line `TerminalCursorTracker` in `crates/srx-kit/src/terminal_cursor.rs` with `#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]`. Store plain `resync_count: u64` (no `AtomicU64` field).
   * Increment crate-level `static PTY_CURSOR_RESYNC_TOTAL: AtomicU64` on `CursorUpdate::Reset`, exported via `pty_cursor_resync_total() -> u64` from `crates/srx-kit/src/lib.rs`.
   * Define `CursorUpdate { Append, Reset(CursorResetReason), StateChange, Idle }` and `CursorResetReason { GenerationChanged, Truncated, CursorAheadOfTail }`.
   * Expose `apply(&mut self, resp: &SessionReadV2Resp) -> CursorUpdate`, `after_seq(&self) -> u64`, `expected_generation(&self) -> Option<u64>`, and `resync_count(&self) -> u64`.
   * Adopt `resp.generation` without `Reset` when `expected_generation` is `None`.
   * Apply precedence `GenerationChanged > Truncated > CursorAheadOfTail`. Emit `StateChange` when `alive` or `exit_code` changes with empty `data_utf8`.
   * Compose `TerminalCursorTracker` inside:
     * `crates/srx-tui/src/daemon.rs` (`DaemonBridge::read_session_v2`, `connect_with_caps`, `v1` projection fallback, `#[cfg(not(unix))]` stub).
     * `crates/srx-web/src/wasm_client.rs` (`GlyphGrid::clear()`, cursor write helpers, `WebClientRuntime::apply_terminal_read_v2`).
     * `crates/srx-mobile/src/companion.rs` (`PredictiveTerminalState::apply_session_read_v2`, zeroize `confirmed` and `speculative` before clear on `Reset`, keep `64 KiB` cap and `SRX_MOBILE_ABI_VERSION = 1`).

3. **Local preview entropy and shared header filter (`V-33`):**
   * Add `getrandom.workspace = true` to `crates/srx-sandbox/Cargo.toml` (already in root `Cargo.toml:138`).
   * Add `SandboxError::EntropyUnavailable(String)` in `crates/srx-sandbox/src/types.rs` and `forward_uuid: [u8; 16]` on `PreviewRoute`.
   * Add `pub fn generate_forward_uuid() -> Result<[u8; 16], SandboxError>` backed by `getrandom::fill` (reject all-zero).
   * Replace `LoopbackPreviewProxy::new()`/`Default` (`preview.rs:29-61`) with `LoopbackPreviewProxy::try_new() -> Result<Self, SandboxError>` backed by `getrandom::fill`.
   * Change `format_loopback_host` to take `&self`: `pub fn format_loopback_host(&self, branch_slug: &str, worktree_id: &str, forward_uuid: &[u8; 16]) -> String`.
   * Hash `blake3::keyed_hash(&self.secret_key, ...)` over domain `"srx-preview-host-v1"` and length-prefixed inputs.
   * Cap the sanitized prefix at `<= 50` characters, trim end `-` after the cap (fallback `"wt"`), and append `-{12hex}.localhost`.
   * In `register_route`: reject `forward_uuid == [0u8; 16]`, verify `route.loopback_host == self.format_loopback_host(...)`, and include `route.forward_uuid` in `cookie_token` `blake3::keyed_hash` input.
   * Replace `RandomState`, PID, and UUIDv7 in `daemon_nonce` (`crates/srxd/src/lib.rs:2173-2185`) with `getrandom::fill` (`DaemonError::Io` on error).
   * Extend `strip_anti_spoof_headers` in `crates/srx-sandbox/src/ssrf.rs` (`lines 681-688`, already strips `x-srx-*`, `srx.policy_applied`, `srx.telemetry_role`) to strip `x-forwarded-*`, `forwarded`, and `service-worker-allowed`.
   * Extend `is_blocked_upstream_response_header` in `crates/srx-sandbox/src/proxy_server.rs` (`#[cfg(feature = "proxy")]`) for `service-worker-allowed`, `x-srx-*`, `x-forwarded-*`, and `forwarded`.
   * Add value-aware `is_blocked_upstream_set_cookie(val: &hyper::header::HeaderValue) -> bool` (return `true` on non-UTF-8/non-ASCII; match case-insensitive `__Host-srx_preview` before `=`). Call it in both SSE (`lines 1249-1261` / `1322-1334`) and buffered (`lines 1397-1406` / `1467-1476`) response loops.
   * Do not add a pool handle to `preview.rs`; document a rule against cross-route keep-alive pools in `specs/sandbox.md`.
   * Record the `v0.4.0` policy invariant in `specs/sandbox.md`. Remote browser port forwards (`FF-003`) require wildcard HTTPS isolation with zero branch or workspace names in DNS or Certificate Transparency logs. When wildcard HTTPS isolation is absent, `FF-003` disables itself.

---

### Observability Counters (`K-INV-12` Scrubbed)

All counters use crate-local `AtomicU64` values with `pub fn <name>() -> u64` re-exported from each owner crate root (`lib.rs`). All counters pass `K-INV-12` checks (zero secrets, tokens, paths, or payloads). `srx-proto` owns zero counters.

| Counter | Owner Crate | Trigger |
| :--- | :--- | :--- |
| `store_custody_fence_contention_total` | `srx-store` | `try_lock()` returns `WouldBlock` on `<db_path>.lock`. |
| `dedup_capacity_refusals_total` | `srx-pty`, `srx-relay` | `seen_keys` full after retirement, or P-256 HTTP `429`. |
| `relay_midbody_teardowns_total` | `srx-relay` | Error, timeout, or `n == 0` after media headers flush. |
| `relay_slow_consumer_drops_total` | `srx-relay` | `SseFanoutHub` drops a subscriber at `256 KiB`. |
| `pty_cursor_resync_total` | `srx-kit` | `TerminalCursorTracker` returns `CursorUpdate::Reset`. |
| `pty_utf8_carry_flushes_total` | `srxd` | `SessionBuffer` flushes invalid UTF-8 or EOF carry. |

---

### Spec-to-Code Drift Reconciliations (`7` Items)

1. `specs/surfaces.md` (§2.6, §6.8): change stale `srx-web` `v0.3.0` labels to `v0.1.0` (`FF-106`, `roadmap.md` Checkpoint `0I`).
2. `specs/kernel.md` (§3.5, §3.10, §6): align lock name `srxd.lock`. Document `<db_path>.lock` and `K-INV-22`. Align schema note to `KERNEL_SCHEMA_VERSION` (`KERNEL_V13_USER_VERSION`).
3. `specs/collab.md` (§6.3): record `RLY-06`, `SseFanoutHub` inside `GatewayRuntimeState`, and `MAX_CONCURRENT_SVG_VALIDATIONS = 8`.
4. `specs/pty.md`: document Plane A (`PackedViewportFrameV1`) and Plane B (`CMD_SESSION_READ_V2 = 0x0046`), `srx-pty` retirement, and `PTY-25`.
5. `specs/proto.md`: document `CapFlags::PTY_CURSOR_V1 = 1u64 << 45`, `CMD_SESSION_READ_V2 = 0x0046`, and `LocalRpcClient::connect_with_caps`.
6. `specs/sandbox.md`: align `V-33`, `try_new`, `forward_uuid`, `ssrf.rs` and `proxy_server.rs` header rules, no-pool rule, and `v0.4.0` wildcard HTTPS policy.
7. `crates/srx-tui/src/daemon.rs` (`lines 1314-1391`): fix all `7` shifted opcode doc comments (`0x0040`, `0x0043`, `0x0042`, `0x0045`, `0x0051`, `0x003B`, `0x003A`).

---

## Alternatives Considered

### Alternative 1: Nested `state_dir/db/` Directory with Two-Tier `LOCK_SH`/`LOCK_EX` Locks

* **Pros:** Allows atomic swap of `state_dir/db/` and keeps lock files inside `state_dir`.
* **Cons:** Breaks current SQLite paths across tools and tests. Violates binary-only rollback.
* **Reason for Rejection:** `v0.1.0` uses `VACUUM INTO` backups under `srxd.lock`. Per-DB `<db_path>.lock` files prevent self-deadlock with zero path move.

### Alternative 2: Canonical Sibling Locks in `state_dir.parent()`

* **Pros:** Places locks outside `state_dir` without env-var changes.
* **Cons:** Fails on read-only `state_dir.parent()` under systemd, Docker, or Kubernetes PVCs. Predictable names permit local DoS.
* **Reason for Rejection:** `state_dir/srxd.lock` and `<db_path>.lock` stay inside mode `0700` `state_dir` and work under read-only parents.

### Alternative 3: Process-Global `umask(0o077)`

* **Pros:** New SQLite sidecars inherit mode `0600`.
* **Cons:** Leaks `0600`/`0700` into child shells and builds, races parallel tests, hits `#![forbid(unsafe_code)]`, and ignores old `0644` sidecars.
* **Reason for Rejection:** Pre-open `fchmod` before `Connection::open` plus SQLite mode copy fixes both new and old sidecars with zero global mutation.

### Alternative 4: `ControlMutationDedup` and `EXT_TAG_IDEMPOTENCY_KEY = 0x0007`

* **Pros:** Adds generic RPC dedup for `CMD_WORKTREE_CREATE`, `CMD_RUN_CREATE`, and `CMD_SESSION_SPAWN`.
* **Cons:** Zero clients emit `0x0007`. A shared `64`-slot table creates a DoS vector on `SocketPlane::Client`.
* **Reason for Rejection:** `srx-kernel` tracks `TaskSubmission.idempotency_key` and SQLite enforces unique slugs. Defer generic dedup until a client retries.

### Alternative 5: `srx-pty` `60 s` TTL Deduplication

* **Pros:** Reuses a common time-based expiry pattern.
* **Cons:** Caps `CMD_FENCED_WRITE` at `2.13` writes/s across `128` slots, halts fast input, and breaks on NTP steps.
* **Reason for Rejection:** Monotonic `session.seq_id` retirement keeps memory bounded at unlimited input speed with zero clock dependence.

### Alternative 6: `srx-approve-v2` Signed Expiry or Challenge Round-Trip

* **Pros:** Gives P-256 signatures built-in expiry without server state.
* **Cons:** Needs wire changes, clock-skew logic, dual parsers, and mobile updates.
* **Reason for Rejection:** `srxd` enforces single-use `approval_id` state. Lazy nonce removal against active `"pending"` approvals plus HTTP `429` closes replay with zero wire churn.

### Alternative 7: `9`-Rule `TerminalCursorReconciler` in `srx-proto` with `0x00D5` and `1 << 32`

* **Pros:** Mirrors the client state machine in Poracode across surfaces.
* **Cons:** Collides with `design/workbench.md` (`1 << 32`, `0x00D5`). Leaks a `200 KiB` buffer and UTF-16 rules into `srx-proto`. Duplicates `PredictiveTerminalState`.
* **Reason for Rejection:** DTO-only `srx-proto` (`0x0046`, `1 << 45`, `Option<u32>`), UTF-8 carry in `SessionBuffer`, and a 30-line `srx-kit` helper fix every terminal cursor defect without duplicate buffers or opcode collision.

### Alternative 8: Media Ping-Pong Double Buffer

* **Pros:** Overlaps disk `read_at` with socket writes.
* **Cons:** Uses `128 KiB` per client (`16 MiB` at `128` clients), which breaks the `<= 8 MiB` ceiling.
* **Reason for Rejection:** Cellular links are socket-bound, not SSD-bound. One reused `64 KiB` buffer meets the `<= 8 MiB` budget.

### Alternative 9: HTTP Frame Format on Blind WAN Relay

* **Pros:** Moves HTTP responses over one relay control link.
* **Cons:** Exposes HTTP headers and bodies to the relay and duplicates QUIC streams.
* **Reason for Rejection:** Breaks blind-TLS E2EE privacy in `specs/collab.md` §4 #6 and #9.

### Alternative 10: OS Keyring Secret and Pool Handle in `LoopbackPreviewProxy`

* **Pros:** Keeps one host secret across restarts and ties pool teardown to routes.
* **Cons:** Breaks headless Linux and CI without a keyring. `preview.rs` has no HTTP pool (`proxy_server.rs` dials per request).
* **Reason for Rejection:** CSPRNG `secret_key` plus `forward_uuid` prevents deterministic `.localhost` origin reclamation without keyring integration.

### Alternative 11: Remote Wildcard HTTPS Port Forward or Shared-Origin Fallback in `v0.1.0`

* **Pros:** Enables remote dev-server previews earlier.
* **Cons:** Breaks the `v0.1.0` freeze (`FF-003` is `v0.4.0`), or leaks cookies and Service Workers across apps.
* **Reason for Rejection:** Only the fail-closed policy invariant belongs in `v0.1.0`.

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| External process unlinks `<db_path>.lock` | Split-brain write access | Mode `0700` `state_dir` blocks other UIDs; `srx-store` and `srxd` forbid lock unlink on drop. |
| Pre-open mode `0600` blocks an unprivileged backup reader | Backup read failure | Run backup jobs under the owner UID or use `VACUUM INTO`. |
| Out-of-band Desktop/TUI/CLI settlements leak nonces to `429` | Permanent device lockout | Query `CMD_APPROVAL_LIST` before insert and lazily remove nonces absent from `"pending"` at `256`. |
| Burst of unsettled approvals hits HTTP `429` (`256`) | Temporary mobile delay | Return `Retry-After: 5` and remove revoked devices with `CMD_PAIR_LIST`. |
| Eight slow clients hold SVG permits for `30 s` | Temporary SVG starvation | Enforce `HTTP_SVG_MAX_DURATION = 30 s`, shrink `full_svg` to slice, return `503` after `10 s` wait. |
| Large `snapshot` frames evict `swarm` events in SSE ring | Missed swarm events | Cap ring at `1 MiB`, exclude `heartbeat`, store only latest `snapshot` separately. |
| Gateway restart resets SSE `seq` below client `Last-Event-ID` | Stalled SSE reconnect | Emit `event: resync_required` with `reason: "restarted"` when `id > latest_seq`. |
| Slowloris media clients fill all `128` gateway slots | Relay availability drop | Enforce `HTTP_MEDIA_MAX_DURATION = 120 s` and `HTTP_CHUNK_IDLE_TIMEOUT = 10 s`. |
| Restarted session emits repeat `CursorUpdate::Reset` | Client poll loop | Seed `generation` as a non-zero `64`-bit random value and apply bounded client backoff. |
| `getrandom` fails on broken OS entropy source | Startup or lease failure | Return `SandboxError::EntropyUnavailable` or `DaemonError::Io`. Never fall back to PID or clock hashes. |
| WebKit rejects `Secure` cookies on `http://*.localhost` | Safari preview friction | Document the WebKit exception in `specs/sandbox.md`; keep `__Host-srx_preview` intact on HTTPS. |

---

## Non-Functional Requirements

### Security and Privacy

* Owner processes perform zero unmanaged descriptor opens on live `.db`, `-wal`, or `-shm` inodes (`K-INV-22`, four `srxd` stores).
* All SQLite `.db`, `-wal`, and `-shm` files in those four stores carry mode `0600` on Unix.
* All preview secrets, `forward_uuid` values, `generation` seeds, and `daemon_nonce` values come from `getrandom::fill`.
* All six observability counters pass `K-INV-12` checks and emit zero tokens, nonces, paths, or payloads.

### Performance and Memory

* RAM for non-SVG media slice buffers stays `<= 64 KiB` per transfer (`<= 8 MiB` across `128` clients).
* RAM for SVG validation buffers stays `<= 8 MiB` (`8` concurrent `1 MiB` permits).
* Pre-open `0600` checks and `symlink_metadata()` add zero forks and keep `srxd` cold start `< 150 ms`.
* `SseFanoutHub` encodes each event once per sequence ID across subscribers and parks the producer when idle.

### Rollout and Backward Compatibility

* This design adds zero new crates and zero new workspace Cargo dependencies.
* `SRX_MOBILE_ABI_VERSION = 1` (`8` C-ABI symbols) and `PackedViewportFrameV1` SHM remain unchanged.
* `CMD_SESSION_READ` (`0x0043`) and `SessionReadReq`/`SessionReadResp` remain unchanged for `N-1` to `N-4` peers.
* For rollback, stop `srxd` and start the previous binary. Rollback requires no SQLite schema migration.

---

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/224056.224075`](https://doi.org/10.1145/224056.224075) | `adopt` | [orchestration](../research/orchestration.md) | Liedtke (1995) supports minimal `srxd` surface area with zero new crates or RPC layers. |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | *Cedar* anchors fail-closed custody, replay refusal, and header-filter policy checks. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Boucher and Anderson (2021) support control-character and BiDi rejection on database and preview paths. |

---

## Additional Resources

* Sharbh specs: [kernel.md](../specs/kernel.md), [collab.md](../specs/collab.md), [pty.md](../specs/pty.md), [proto.md](../specs/proto.md), [sandbox.md](../specs/sandbox.md), and [surfaces.md](../specs/surfaces.md).
* Freeze and roadmap: [freeze.md](../features/freeze.md) and [roadmap.md](./roadmap.md).
* Prune-then-refuse reference: `crates/srx-sandbox/src/proxy_server.rs` (`verify_proxy_receipt`).
* External clean-room reference (`Apache-2.0`): [Porabuild/Poracode](https://github.com/Porabuild/Poracode).

---

## Future Improvements

* **Completed follow-ups:** `srx-oracle` and `srx-index` use `DbCustodyLock` and pre-open mode `0600`. The dossier [dossiers/poracode/README.md](../dossiers/poracode/README.md) exists on `main`.
* **Completed `FF-003` policy:** `srx-remote::forward` and `srx-relay::sni` enforce fail-closed wildcard HTTPS port forwarding with opaque DNS labels.
* **Completed experiments:** `srx-kernel::experiment` and `srx-oracle::experiment` support bounded parallel agent experiments with deterministic blind-oracle ranking.
* **Completed UX parity:** `srx-mcp::app_control`, `srx-remote::env_sync`, and `srx-computer::overlay` provide app-control MCP, SSH environment sync, and visual overlays.

---

## Detailed Implementation Plan

Execute phases in order. Run each checkpoint command after its phase.

### Phase 1: Wire Contracts and Cursor Helper (`srx-proto`, `srx-kit`)

1. **`crates/srx-proto/src/version.rs` (Modify):**
   * Allocate `CapFlags::PTY_CURSOR_V1 = 1u64 << 45`.
   * Re-export `CMD_SESSION_READ_V2` inside `pub mod rpc_kind`.
   * Update the PTY opcode range comment.

2. **`crates/srx-proto/src/daemon_rpc.rs` (Modify):**
   * Allocate `CMD_SESSION_READ_V2: u16 = 0x0046`.
   * Add `SessionReadV2Req` (`max_bytes: Option<u32>`) and `SessionReadV2Resp` with `#[serde(deny_unknown_fields)]`.
   * Keep `CMD_SESSION_READ = 0x0043` and `SessionReadReq`/`SessionReadResp` unchanged.

3. **`crates/srx-proto/src/ipc.rs` (Modify):**
   * Keep `connect(socket_path, plane)` (`line 384`) delegating `0` to `connect_with_caps(socket_path, plane, client_caps: u64)`.
   * Store `server_hello.session_caps` on `LocalRpcClient` and expose `pub fn negotiated_caps(&self) -> u64`.

4. **`crates/srx-kit/src/terminal_cursor.rs` (Create):**
   * Define `CursorResetReason` (`GenerationChanged`, `Truncated`, `CursorAheadOfTail`).
   * Define `CursorUpdate` (`Append`, `Reset(CursorResetReason)`, `StateChange`, `Idle`).
   * Define `#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)] pub struct TerminalCursorTracker` with plain `resync_count: u64`.
   * Add `static PTY_CURSOR_RESYNC_TOTAL: AtomicU64` and `pub fn pty_cursor_resync_total() -> u64`.
   * Implement `apply`, `after_seq`, `expected_generation`, and `resync_count` with `None` adoption and `GenerationChanged > Truncated > CursorAheadOfTail`.

5. **`crates/srx-kit/src/lib.rs` (Modify):**
   * Declare `pub mod terminal_cursor;`.
   * Re-export `TerminalCursorTracker`, `CursorUpdate`, `CursorResetReason`, and `pty_cursor_resync_total`.

6. **`crates/srx-proto/tests/hardening.rs` (Modify):**
   * Assert `CapFlags::PTY_CURSOR_V1.bits() == 1u64 << 45` and `CMD_SESSION_READ_V2 == 0x0046`.
   * Test `SessionReadV2Req`/`Resp` round-trip and legacy `N-1` to `N-4` `SessionReadResp` decode.

* **Checkpoint 1:** `cargo test -p srx-proto -p srx-kit && cargo check -p srx-proto --no-default-features && cargo check -p srx-kit --target wasm32-unknown-unknown`

### Phase 2: Per-Database SQLite Custody and Pre-Open Mode `0600` (`srx-store`)

7. **`crates/srx-store/src/ddl.rs` (Modify):**
   * Add `DbCustodyLock` for `<db_path>.lock` with `O_NOFOLLOW | O_NONBLOCK`, `mode(0o600)`, and `std::fs::File::try_lock()`.
   * Reject symlink lock paths. Never unlink `<db_path>.lock` on drop.
   * Increment `store_custody_fence_contention_total` on `WouldBlock`.
   * Replace `chmod_sidecars_0600_nofollow` with `prepare_db_and_sidecars_0600` (open with `O_NOFOLLOW | O_NONBLOCK` and call `fchmod` before `Connection::open`).
   * Add descriptor-free `verify_sidecars_0600_lstat` (`NotFound` allowed on sidecars). Keep `#[cfg(not(unix))]` stubs.
   * Remove temporary `std::fs::File` opens on present `.db` files in `open_db_nofollow` and `open_db_read_only_nofollow`.

8. **`crates/srx-store/src/kernel_db.rs`, `audit_db.rs`, `identity_db.rs` (Modify):**
   * Declare `conn: Mutex<Connection>` before `_custody_lock: Option<DbCustodyLock>` on all three structs.
   * Acquire `DbCustodyLock` in `KernelStore::open_at`, `AuditStore::open`, and `IdentityStore::open`.
   * Set `_custody_lock: None` in `open_in_memory()` and `open_read_only()`.
   * Replace `chmod_sidecars_0600_nofollow` (`kernel_db.rs:1527`, `audit_db.rs:175`, `identity_db.rs:405`) with pre-open repair and post-WAL `verify_sidecars_0600_lstat`.

9. **`crates/srx-store/src/lib.rs` (Modify):**
   * Export `DbCustodyLock`, `open_db_nofollow`, `prepare_db_and_sidecars_0600`, `verify_sidecars_0600_lstat`, and `store_custody_fence_contention_total`.

10. **`crates/srx-store/tests/hardening_custody.rs` (Create):**
    * Test mode `0600` upgrade of old `0644` `.db`, `-wal`, and `-shm` files.
    * Spawn a self-re-exec child probe (`#![forbid(unsafe_code)]`) to assert `SQLITE_BUSY` on `PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE`.
    * Test cross-process `DbCustodyLock` contention, counter delta, and zero same-process contention across distinct DB files.

* **Checkpoint 2:** `cargo test -p srx-store`

### Phase 3: Daemon, Orchestration, and PTY Fixes (`srxd`, `srx-pty`)

11. **`crates/srxd/src/lib.rs` and `crates/srxd/src/rpc_lanes.rs` (Modify):**
    * Add `CapFlags::PTY_CURSOR_V1.bits()` to `DaemonRuntime::DAEMON_SUPPORTED_CAPS`.
    * Add `CMD_SESSION_READ_V2` branch to `handle_rpc` and re-export `CMD_SESSION_READ_V2` and `pty_utf8_carry_flushes_total` from `srxd/src/lib.rs`.
    * Map `CMD_SESSION_READ_V2` to `Lane::Pty` in `rpc_lanes.rs` and assert it in `moved_commands_map_to_their_lanes`.
    * Replace `RandomState`, PID, and UUIDv7 in `daemon_nonce` (`lines 2173-2185`) with `getrandom::fill` (`DaemonError::Io` on error).

12. **`crates/srxd/src/orchestration.rs` (Modify):**
    * Declare `conn` before `_custody_lock: Option<DbCustodyLock>` on `OrchestrationStore`.
    * Route `OrchestrationStore::open` (`lines 387-452`) through crate-root exports from `srx_store` and map `KernelError` to `DaemonError::Store`.
    * Remove the duplicate post-WAL `set_permissions` loop.

13. **`crates/srxd/src/pty_mgr.rs` (Modify):**
    * Replace `Default` with `SessionBuffer::try_new() -> Result<Self, DaemonError>` (seed non-zero `generation` from `getrandom::fill`).
    * Add `oldest_available_seq: u64` and stack `[u8; 4]` plus `carry_len: u8`.
    * Normalize UTF-8 on `push`; increment `pty_utf8_carry_flushes_total` on invalid bytes or EOF.
    * Call `flush_carry_eof()` under the same mutex lock that sets `alive = false` and `exit_code`.
    * Implement `read_v2` with default `16_384`, clamp `64..=32_768`, `MAX_CLIENT_INLINE_PAGE_BYTES = 49_152`, and `oldest_available_seq` reset on generation mismatch or `after_seq > next_seq`.
    * Project legacy `read` (`0x0043`) from `read_v2`.

14. **`crates/srx-pty/Cargo.toml` and `crates/srx-pty/src/server.rs` (Modify):**
    * Add `getrandom.workspace = true` to `crates/srx-pty/Cargo.toml`.
    * Export `dedup_capacity_refusals_total` from `crates/srx-pty/src/lib.rs`.
    * Enforce the 5-step `seen_keys` order in `server.rs` (`lines 240-261`): lookup, `evaluate_fenced_write`, retire `written_seq_id < session.seq_id`, check `>= 128`, then `advance()` and insert.

15. **`crates/srx-pty/src/actor.rs` (Modify):**
    * Keep `ReplayBuffer` raw-byte with CSPRNG `generation: u64` and `oldest_available_seq: u64`.
    * Add `ReplayV2Slice` and `replay_after_v2`. Keep `replay_after` unchanged.

16. **`crates/srxd/tests/daemon.rs` and `crates/srx-pty/tests/pty.rs` (Modify):**
    * Test `OrchestrationStore::open` custody fence and mode `0600` repair.
    * Test `daemon_nonce` CSPRNG output (non-zero, distinct).
    * Test split `4`-byte emoji, ring wrap truncation, generation reset, and `48 KiB` inline cap in `read_v2`.
    * Test `ReplayBuffer::replay_after_v2`.
    * Test `seen_keys` high-rate input above `128`, `u64::MAX` spoof resistance, and `BackpressureLimit` counter delta.

* **Checkpoint 3:** `cargo test -p srxd -p srx-pty`

### Phase 4: Relay Media, Nonce Limits, and `SseFanoutHub` (`srx-relay`)

17. **`crates/srx-relay/src/push.rs` (Modify):**
    * Add `broadcast_event(event_name, payload) -> u64` with unified monotonic IDs.
    * Add `MAX_SSE_RING_FRAMES = 256` and `MAX_SSE_RING_BYTES = 1_048_576`.
    * Exclude `heartbeat` from the ring and keep only latest `snapshot` separately.
    * Expose `pub fn latest_seq_rx(&self) -> tokio::sync::watch::Receiver<u64>`.
    * Emit `event: resync_required` with JSON `{"reason":"evicted"|"restarted","latest_seq":<u64>}`.
    * Add `SseSubscriptionGuard` (`Drop` calls `unsubscribe`) and persistent `Notify`-parked producer hook.
    * Track `relay_slow_consumer_drops_total` at `256 KiB`.

18. **`crates/srx-relay/src/gateway.rs` and `crates/srx-relay/src/lib.rs` (Modify):**
    * Create `GatewayRuntimeState` with `config`, `mailbox`, `sse_hub`, `svg_semaphore`, `p256_seen_nonces`, and `p256_pinned_keys`.
    * Thread `Arc<GatewayRuntimeState>` through `handle_client`, `handle_sse` (`lines 2021-2164`), and `handle_media_request` (`lines 3033-3131`).
    * Export `dedup_capacity_refusals_total`, `relay_midbody_teardowns_total`, and `relay_slow_consumer_drops_total` from `srx-relay/src/lib.rs`.
    * In `decide-signed`: remove revoked devices via `CMD_PAIR_LIST`, fetch `CMD_APPROVAL_LIST` before insert (`404`/`409`), lower `MAX_P256_NONCES_PER_DEVICE` to `256` (`line 1906`), lazily remove non-`"pending"` entries at cap, map `P256VerifyError` (`403`/`403`/`429` + `Retry-After: 5`), and roll back nonce on `502`.
    * In `handle_media_request`: use one `64 KiB` buffer, `read_at` short-read loop (Unix) or `seek_read` (Windows), `Semaphore(8)` held until drop (`503` after `10 s` wait), slice-shrunk `full_svg`, `HTTP_CHUNK_IDLE_TIMEOUT = 10 s`, `HTTP_SVG_MAX_DURATION = 30 s`, `HTTP_MEDIA_MAX_DURATION = 120 s`, and TCP drop without `shutdown()`.
    * Add `POST /api/v2/sessions/read` and `?protocol=v2` on `GET /api/v1/sessions/ws` (`exit_emitted: bool`, `400` on unknown `?protocol=`).

19. **`crates/srx-relay/tests/hardening.rs` and `gateway_live.rs` (Modify):**
    * Test `4 MiB` media at `256 KiB/s` (HTTP `200`/`206`, exact bytes, zero timeout).
    * Test mid-body truncation drop and `relay_midbody_teardowns_total` delta.
    * Test SVG `8`-permit cap, `503` timeout, and `30 s` ceiling.
    * Test `SseFanoutHub` single encode across `32` subscribers, `Last-Event-ID` evicted and restarted `resync_required`, `256 KiB` slow drop, and idle park.
    * Test P-256 `404`/`409`/`403`/`429`, out-of-band settlement prune, `502` rollback, and `dedup_capacity_refusals_total` delta.
    * Test `POST /api/v2/sessions/read`, WS `?protocol=v2` single exit frame, and `?protocol=bad` HTTP `400`.

* **Checkpoint 4:** `cargo test -p srx-relay`

### Phase 5: Local Preview Isolation (`srx-sandbox`)

20. **`crates/srx-sandbox/Cargo.toml` (Modify):**
    * Add `getrandom.workspace = true` (already in root `Cargo.toml:138`).

21. **`crates/srx-sandbox/src/types.rs` (Modify):**
    * Add `SandboxError::EntropyUnavailable(String)` and `forward_uuid: [u8; 16]` on `PreviewRoute`.

22. **`crates/srx-sandbox/src/preview.rs` (Modify):**
    * Add `pub fn generate_forward_uuid() -> Result<[u8; 16], SandboxError>` via `getrandom::fill`.
    * Replace `new()`/`Default` (`lines 29-61`) with `try_new() -> Result<Self, SandboxError>` via `getrandom::fill`.
    * Change `format_loopback_host` to `&self` with `blake3::keyed_hash` domain `"srx-preview-host-v1"`, `<= 50`-character cap, end `-` trim, and `-{12hex}.localhost`.
    * In `register_route`, reject zero `forward_uuid`, check exact `loopback_host`, and bind `forward_uuid` into `cookie_token`.

23. **`crates/srx-sandbox/src/ssrf.rs` and `crates/srx-sandbox/src/proxy_server.rs` (Modify):**
    * Extend `ssrf.rs::strip_anti_spoof_headers` (`lines 681-688`) to strip `x-forwarded-*`, `forwarded`, and `service-worker-allowed`.
    * Extend `proxy_server.rs::is_blocked_upstream_response_header` for `service-worker-allowed`, `x-srx-*`, `x-forwarded-*`, and `forwarded`.
    * Add `is_blocked_upstream_set_cookie(val: &HeaderValue) -> bool` (fail-closed on non-UTF-8/non-ASCII; match `__Host-srx_preview`). Call it in both SSE and buffered response loops.

24. **`crates/srx-sandbox/tests/sandbox.rs`, `hardening.rs`, and `preview_hardening.rs` (Modify / Create):**
    * Update `sandbox.rs` and `hardening.rs` for `try_new()`, `&self` `format_loopback_host`, and `forward_uuid`.
    * In `preview_hardening.rs`, test distinct `.localhost` hosts on recreated worktrees, zero UUID rejection, header strip rules, `set-cookie` filter, and `/api/*` and `/ws` pass-through.

* **Checkpoint 5:** `cargo test -p srx-sandbox && cargo test -p srx-sandbox --features proxy`

### Phase 6: Client Surfaces and Spec Reconciliations

25. **`crates/srx-tui/src/daemon.rs` (Modify):**
    * Fix all `7` shifted opcode doc comments (`lines 1314-1391`).
    * Update `DaemonBridge::connect_fresh` to call `LocalRpcClient::connect_with_caps(&sock, SocketPlane::Client, CapFlags::PTY_CURSOR_V1.bits())`.
    * Add `DaemonBridge::read_session_v2(&self, session_id: &str, tracker: &mut TerminalCursorTracker, max_bytes: Option<u32>) -> Result<(SessionReadV2Resp, CursorUpdate), String>` with `v1` fallback and `#[cfg(not(unix))]` stub.

26. **`crates/srx-web/src/wasm_client.rs` (Modify):**
    * Add `GlyphGrid::clear()` and cursor write helpers.
    * Add `TerminalCursorTracker` field and `apply_terminal_read_v2` on `WebClientRuntime` (clear `self.grid` on `Reset`).

27. **`crates/srx-mobile/src/companion.rs` (Modify):**
    * Compose `TerminalCursorTracker` in `PredictiveTerminalState`.
    * Add `apply_session_read_v2(&mut self, resp: &SessionReadV2Resp) -> CursorUpdate`. Zeroize `confirmed` and `speculative` before clear on `Reset`.

28. **Client tests (Modify):**
    * Test `TerminalCursorTracker` precedence, `None` adoption, `StateChange`, and `pty_cursor_resync_total` delta.
    * Test `DaemonBridge::read_session_v2` (`v2` path and `v1` fallback).
    * Test `WebClientRuntime::apply_terminal_read_v2` clear and append.
    * Test `PredictiveTerminalState::apply_session_read_v2` reset and `Zeroize`.

29. **Normative specs and index (Modify):**
    * Update `specs/kernel.md`, `specs/collab.md`, `specs/sandbox.md`, `specs/pty.md`, `specs/proto.md`, and `specs/surfaces.md` for all `7` drift items.
    * Verify `design/README.md:53` matches the finalized title and summary.

* **Checkpoint 6:** `cargo check -p srx-web --target wasm32-unknown-unknown && cargo test -p srx-tui -p srx-web -p srx-mobile && cargo clippy --workspace --all-targets -- -D warnings && cargo deny check && cargo xtask docs sync && cargo xtask docs check`
