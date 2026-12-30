# Sharbh Native GPUI Desktop Workbench (Single-Authority Design)

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Implemented (Single Desktop Shell Authority; Waves 1–7)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Brand Design](../brand/DESIGN.md) | [Iconography](../brand/ICONOGRAPHY.md) | [Icons Spec](./icons.md) | [Morph Spec](./morph.md) | [Shell Pointer](./shell.md) | [Antigravity Pointer](./antigravity.md) | [OpenCode Surfaces](./opencode.md) | [T3 Code Parity](./t3code.md) | [Zed Parity](./zed.md) | [Sublime Parity](./sublime.md) | [Surfaces Spec](../specs/surfaces.md) | [Protocol Spec](../specs/proto.md) | [Feature Freeze](../features/freeze.md) | [ADR-0001](../adr/0001-ui.md) | [ADR-0005](../adr/0005-vt.md) | [Rune Dossier](../dossiers/opencode-rune/README.md) | [Rex Dossier](../dossiers/rex/README.md) | [Antigravity Dossier](../dossiers/google-antigravity/README.md) | [Design Index](./README.md)

---

## Glossary and Invariants

| Term or ID | Definition |
| :--- | :--- |
| `INV-SURF-02` | Blocks untrusted repository configs from enabling egress, ACP paths, or theme/font overrides. |
| `INV-SURF-10` | Locks `--kiosk-tv` to read-only `TvWallboardView` (`<= 2 Hz`, `5%` overscan, zero gestures). |
| `VER-SURF-27` | Keeps active `SafetyCapsule` opaque, `Esc`-immune, and guarded by `500 ms` dwell. |
| `SafetyCapsule` | Zone-0 approval prompt bound to server-side `payload_blake3` for `Allow` or `Deny` decisions. |
| `Zone-0` | Highest-priority opaque optical layer that never blurs, dims, or yields to drawers. |
| `Tier-3 Cedar` | High-risk command or file-mutation policy tier that requires explicit user approval. |
| `AirgapLocal` | Default `EgressTier` that allows only local loopback traffic and blocks internet egress. |
| `EgressTier` | User-global network policy (`AirgapLocal`, cloud proxy tiers, or `OrgMdm` enterprise cap). |
| `CAS` | Content-addressed local blob store indexed by `ContentDigest` for large prompts and tool outputs. |
| `BYO` | Bring-your-own external subscription or CLI authenticated outside Sharbh. |
| `ACP` | Agent Client Protocol (`JSON-RPC` over confined stdio) for external CLI agents. |
| `Interop` | Optional external runtime target invoked behind confinement and provenance labels. |
| `ByoExecutionTier` | Execution provenance tag for turns handled by an external `BYO` `ACP` process. |
| `ChangeId` | Immutable content hash identity for a workspace diff revision or checkpoint. |
| `ChatNodeRecord` | Persisted turn record stored in daemon SQLite with sequence, provenance, and `CAS` refs. |
| `.srxcap` | Local secret-scrubbed diagnostic trace bundle format for session troubleshooting. |
| `StranglerSeam` | Trait boundary isolating legacy views from Track B replacement modules. |
| `Track A` / `Track B` | Track A is the pure-Rust GPUI host; Track B is the `Prangri` GUI toolkit submodule. |
| `Prangri` | Separate Sharbh GUI toolkit (`./prangri`) outside the Track A build graph. |
| `Checkpoint 0D` | First multi-surface desktop readiness gate before docking or custom window chrome. |
| `3-Lane RPC` | Priority IPC split: Lane 0 (`SafetyInput`), Lane 1 (control), Lane 2 (bulk reads). |
| `Dormant0Hz` | Idle render state with zero frame ticks and zero wakeups per minute. |
| `CUA` | Common User Access keyboard chord mode for editor actions (`Cmd+K` / `Ctrl+K` leader). |
| `PTY Raw Lock` | Terminal focus mode that forwards keys and wheel gestures to the child shell. |
| `CVD` / `DeltaE_OK` | Color-vision-deficiency mode and minimum OKLab perceptual separation (`>= 0.12`). |
| `CIA` | Command-injection attack delivered through terminal control sequences or crafted clipboard text. |
| `ttft_ms` | Time to first streamed response token in milliseconds. |
| `mode` | Chat execution profile selected in the composer (`Agent`, `Plan`, or `Fast`). |

---

## Overview

This document is the single authority for Sharbh Desktop (`srx-ui`). It replaces Waves 1–3 of `design/workbench.md` in place. It reconciles conflicting chrome, shortcut, and layout rules across `design/opencode.md`, `design/t3code.md`, `design/zed.md`, `design/shell.md`, `design/antigravity.md`, and `specs/surfaces.md`.

The goal is a calm, native GPUI daily-driver workspace for full-time software work. The resting layout uses OpenCode's low-chrome quiet, Antigravity's on-demand drawers and artifacts, and Rex's configurable vertical or horizontal auto-hiding session strip with sidebar gestures. Behind one off-thread daemon stream, out-of-process workers execute local models, OS-keychain cloud APIs, and confined `BYO` `ACP` agents.

---

## The Problem

Sharbh Desktop currently contains visual clutter and incomplete daily workflows. Five root causes block full-time adoption:

1. **Additive chrome across competing specs:** `srx-ui` accumulated four overlapping chat models, 16 desktop tabs, 8 inspector tabs, and four local state files. The top bar packs duplicate `Files`, `Review`/`Diff`, and `Terminal` buttons. The thread view stacks a `Mission Control` header, a six-button Delta toolbar, an artifacts strip, and a redundant `< Workbench / Chat` wrapper.
2. **Broken multiline input and code corruption:** Plain-text input and paste pass through HTML tag removal, which deletes text between `<` and `>`. Generics (`Vec<T>`, `Result<T, E>`), JSX, and comparison operators break silently. Shaping and hit-testing stop at line zero, selection stays collapsed at the end, OS input-method popups anchor at the top-left corner, and the composer caps input far below daemon limits.
3. **Mock chat and unfinished live backends:** The thread view submits prompts to in-memory mock cards. The daemon chat handler returns a placeholder string instead of dispatching to worker processes. The daemon forbids LLM and TLS linkage, the cloud proxy lacks full provider headers and timeout errors, keychain storage lacks an audited FFI leaf, and UI chat helpers call the daemon synchronously on the render thread.
4. **Unvirtualized plain-text timeline and missing visual gates:** Messages paint as raw unformatted text in an unvirtualized column with no Markdown parser, syntax highlighting, or collapsible thinking and tool rows. Desktop tests lack headless geometric layout assertions, multi-theme contrast audits, and live streaming end-to-end tests.
5. **Cold-start dead end and state sprawl:** Under fail-closed `AirgapLocal` with zero backends configured, a fresh user hits an immediate error on the first prompt. Four overlapping state files duplicate desktop layout and quota panel settings.

---

## Goals

* **Quiet resting shell:** Show a minimal top bar (`<= 40 px`), a centered `760 px` reading column, and a bottom composer. Keep Diff review, Files, Artifacts, and the Terminal dock closed at rest.
* **Delete dead chrome:** Remove the mock Antigravity chat model, the legacy Zed agent model, the `Mission Control` header, the six-button Delta toolbar, the artifacts strip, duplicate top-bar pills, and the `< Workbench / Chat` wrapper. Move secondary views (`Board`, `Roadmap`, `Proposals`, `Debug`, `Tests`, `Notebooks`, `Plugins`, `Schedules`, `Pairing`, `Report`) to the command palette and Settings.
* **Configurable session strip and gestures:** Provide a sessions-first strip (`Project -> Worktree -> Session`). Share the active worktree on `+ New Session`, and offer an explicit `New Worktree Session` action for Git isolation. Support vertical sidebar and horizontal integrated top-bar orientations, auto-hide overlay reveal in both orientations, a 2-finger trackpad swipe gesture, edge hover reveal, and `Cmd+B` / `Ctrl+B`.
* **Multiline composer and safe paste:** Restrict HTML stripping strictly to HTML clipboard payloads. Preserve `<` and `>` on plain text, anchor OS input-method popups to the real composer bounds, support up to `256 KiB` prompts, add `@file` and `/` completions, and expose a live `Stop` button.
* **Virtualized Markdown timeline:** Parse Markdown with `pulldown-cmark` into immutable sealed blocks plus one mutable streaming tail block. Virtualize rows with variable-height list layout, highlight fenced code blocks, sanitize links and BiDi controls, and collapse thinking and tool outputs.
* **Three live backend families in Phase 1:** Ship one canonical off-thread push stream backed by supervised workers for local loopback engines (`Ollama`, `MLX`, `llama.cpp`, `mistral.rs`), direct OS-keychain cloud APIs (`Anthropic`, `OpenAI`, `Google`, `OpenRouter`), and confined `BYO` `ACP` agents (`Claude Code`, `Codex`, `Gemini CLI`, `OpenCode`). Keep daemon idle memory under `50 MiB` with zero LLM and zero TLS linkage.
* **No vendor GPUI edits in Phase 1:** Keep GPUI `0.3.0` unmodified inside `vendor/gpui_platform_apple/`. Solve gesture, hover, IME, and tab geometry requirements with public GPUI events and first-party Sharbh code.
* **Stable layout persistence:** Keep `workbench-layout.v2.json` unchanged on disk for per-repository geometry. Store the four user-global preferences in `~/.config/srx/config.toml`. Retire `quota-panel.v1.json`.
* **Hard quality gates:** Meet `< 100 ms` Frame 0, `<= 180 MiB` idle PSS for the UI process, `Dormant0Hz` at rest, `INV-SURF-10` kiosk isolation, `VER-SURF-27` `Esc`-immune approvals, `INV-SURF-02` workspace config isolation, and automated geometry, contrast, live E2E, and linkage gates.

---

## Non-Goals

* This design does not create a fifth standalone desktop RFC or a `workbench-layout.v3.json` file.
* This design does not link LLM SDKs, `rustls`, HTTP clients, or WebViews into `srxd` or `srx-ui`.
* This design does not link the 22-crate `anomalyco/rune` workspace alongside GPUI `0.3.0`, add a second GPU renderer, or embed JavaScript runtimes.
* This design does not patch `vendor/gpui_platform_apple/` or port `rune-motion`, `rune-justify`, or AppKit 3-finger swipe hooks in Phase 1.
* This design does not alter `srx-mobile`'s frozen C-ABI, `srx-web`'s zero-storage boundary, or Track B `Prangri` isolation.
* This design does not add arbitrary recursive N-pane docking, multi-window drag-out tabs, or custom Linux and Windows window decorations before Checkpoint `0D`.

---

## Open Questions

None.

---

## Critical User Journeys (CUJs)

### CUJ 1: Cold-Start Onboarding Under `AirgapLocal`

* **Given:** A developer launches Sharbh Desktop in a Git repository with zero API keys, no cloud allowlist, and default `AirgapLocal` policy.
* **When:** The window opens or the developer submits a first prompt.
* **Then:** Frame 0 paints in `< 100 ms` with all drawers closed. The `760 px` reading column shows an inline setup card that probes local loopback engines and installed `ACP` CLIs with zero external network calls. The developer selects one of three paths: connect a local model, add a cloud API key with explicit egress opt-in, or attach an external `ACP` CLI. Unsent composer text stays intact across setup.

### CUJ 2: Daily Coding Conversation and Multiline Composition

* **Given:** An active session connects to a local, cloud, or `ACP` backend under any of the 22 built-in themes and 44 `CVD`-safe states.
* **When:** The developer types or pastes a multiline prompt containing Rust generics (`Result<Vec<T>, E>`), stack traces up to `256 KiB`, and IME input, then presses `Enter` (`Shift+Enter` inserts a newline).
* **Then:** Characters between `<` and `>` stay intact. OS IME popups anchor directly at the caret. Paste guards strip terminal escape hazards and flag detected secrets. Streamed tokens coalesce off the UI thread at `<= 60 Hz` into sealed Markdown blocks and one tail block. Fenced code blocks show syntax colors and a copy button. Thinking and tool outputs collapse cleanly with a live `Stop` button. Pacing drops to `Dormant0Hz` when the turn ends.

### CUJ 3: Vertical or Horizontal Session Strip, Auto-Hide, and Swipe Reveal

* **Given:** The developer works across sessions grouped as `Project -> Worktree -> Session`.
* **When:** The developer creates a session, switches between vertical sidebar and horizontal integrated top-bar tabs, enables auto-hide, and triggers a 2-finger trackpad swipe, edge hover, or `Cmd+B` / `Ctrl+B`.
* **Then:** `+ New Session` shares the active worktree without creating Git state; `New Worktree Session` creates an isolated worktree. In auto-hide mode, reveal paints as a matte overlay sheet without shifting the `760 px` reading column. Reveal avoids macOS traffic lights and the drag corridor, avoids hijacking horizontal scroll inside code blocks, diffs, or terminals, and respects `reduced_motion`. Preferences persist in `~/.config/srx/config.toml`.

### CUJ 4: On-Demand Diff Review, Files, Terminal Dock, and Approval Beacon

* **Given:** The developer works in the quiet resting shell while an agent edits files and requests a `Tier-3 Cedar` approval in the active or a background session.
* **When:** The Approval Beacon appears in the top bar, the developer presses `Alt+A` or clicks the beacon, presses `Esc`, selects `Allow` or `Deny`, and then opens Diff review, Files (`Cmd+P`), and Terminal (`Cmd+J`).
* **Then:** Clicking the beacon opens a non-destructive queue popover with a session jump link and preserves reading focus. An active `SafetyCapsule` blocks `Esc`, displays `Allow`, `Deny`, and `Alt+A` hints, applies the `500 ms` dwell guard, and blocks auto-hide and drawer toggles. Diff review shows canonical hunk hashes with apply and revert actions. Files opens in the main stage. Terminal restores composer focus on close.

### CUJ 5: Multi-Backend Switching and Error Recovery

* **Given:** Local, cloud API, and `BYO` `ACP` backends are configured.
* **When:** The developer switches backends or hits an error (locked keychain, `AirgapLocal` deny, HTTP 401 or 429, offline local server, SSE timeout, or crashed `ACP` child).
* **Then:** The composer and session header display the active trust tier (`Local`, `Cloud`, or `Interop / BYO`). Each error displays a plain-English inline banner with one recovery button (`Unlock Keychain`, `Allow Cloud Egress`, `Check Local Server`, `Re-authenticate CLI`, `Retry`, or `Switch Model`). Partial streamed text and composer drafts stay intact, and a secret-scrubbed trace ID records to `.srxcap`.

### CUJ 6: TV Kiosk Isolation and Safe Layout Upgrade

* **Given:** A user holds an existing `workbench-layout.v2.json` file or launches `--kiosk-tv`.
* **When:** The updated desktop binary starts on a workstation or TV display, or rolls back to an earlier release.
* **Then:** Desktop loads `workbench-layout.v2.json` directly for per-repository geometry and stores the four new global preferences in `~/.config/srx/config.toml`. Legacy `quota-panel.v1.json` stops receiving writes. Dead mock chat models (`self.ag` and `self.zed_agent`) are absent; `self.zed_delta` remains strictly as a non-resting Diff provenance adapter; `self.oc` is the sole chat model. TV kiosk mounts read-only `TvWallboardView` with gestures, composer, and drawer mutations disabled.

---

## Technical Plan (Architecture)

```mermaid
flowchart LR
  subgraph UIProc["srx-ui Process (GPUI 0.3.0, Unmodified Vendor)"]
    Shell["DesktopShell + 6 PartRegion Slots"]
    Entities["Child Entities: Timeline / Composer / TerminalDock"]
    Worker["DaemonWorker (3-Lane RPC + 1 Push Thread)"]
    Shell <--> Entities
    Shell <--> Worker
  end

  subgraph OutOfProc["Out-of-Process Control Plane and Workers"]
    Daemon["srxd (Zero-LLM / Zero-TLS, SQLite + CAS + Cedar)"]
    Agent["srx-agent (AgentLoopRunner + ACP Adapter)"]
    Llm["srx-llm serve (Loopback Local Engines)"]
    Proxy["srx-proxy (rustls + Keychain Sole Owner)"]
    Acp["BYO ACP CLIs (Confined via srx-sandbox-sys)"]
  end

  Worker <-->|"Client Socket max 64 KiB"| Daemon
  Daemon <-->|"Worker Socket 0x0350..=0x0353"| Agent
  Agent -->|"AirgapLocal HTTP/1.1"| Llm
  Agent -->|"Loopback HTTP + Signed Receipt"| Proxy
  UIProc -->|"Private stdin pipe: --keychain-set / --keychain-delete"| Proxy
  Agent -->|"Confined stdio JSON-RPC"| Acp
```

### 1. System Topology and Secrets Boundary

`srxd` remains a zero-LLM, zero-TLS control plane (`< 50 MiB` idle RSS). All inference, keychain access, TLS egress, and `ACP` subprocesses run out of process.

* **Audited keychain leaf (`srx-sandbox-sys::keychain`):** `crates/srx-sys/src/lib.rs` enforces `#![forbid(unsafe_code)]`, so native `SecItem*` and `DPAPI` FFI cannot live there. Add a feature-gated `keychain` module inside `crates/srx-sandbox-sys` (`#![deny(unsafe_code)]`, `undocumented_unsafe_blocks = "deny"`, `libc`, `windows-sys`). Do not add `tokio` or unconditional keychain dependencies to `srx-sys`, `srx-ui`, or `srxd`.
* **Sole keychain owner (`srx-proxy`):** `srx-proxy` is the only binary that reads, writes, or deletes OS keychain secrets. This prevents macOS Keychain ACL prompts across multiple binaries and keeps raw secrets out of `srxd`. `srx-ui` sends new or deleted secrets directly to `srx-proxy --keychain-set` or `--keychain-delete` over a private stdin pipe. `srx-ui` then registers only the opaque URI (`keychain://<service>/<account>`) with `srxd` via existing `CMD_AUTH_PROVIDER` (`0x0094`). Unify all keychain references on `keychain://` to match `crates/srx-sandbox/src/broker.rs`. Drop `0x00D9`.
* **Direct cloud egress (`srx-proxy`):** Require explicit user-global `EgressTier != AirgapLocal` (never settable from repo `.srx/config.toml` per `INV-SURF-02`). Add a per-provider route, hostname, and header table inside `crates/srx-sandbox/src/proxy_server.rs` and `crates/srx-sandbox/src/bin/srx_proxy.rs`:

| Provider | Allowed Host | Auth Header | Required Extra Header or Policy |
| :--- | :--- | :--- | :--- |
| `Anthropic` | `api.anthropic.com` | `x-api-key` | `anthropic-version: 2023-06-01` |
| `OpenAI` | `api.openai.com` | `Authorization: Bearer` | Standard JSON SSE streaming |
| `Google` | `generativelanguage.googleapis.com` | `x-goog-api-key` | Standard SSE streaming (`alt=sse`) |
| `OpenRouter` | `openrouter.ai` | `Authorization: Bearer` | `AggregatorGuardPolicy` (`provider.data_collection = "deny"`) |

* **Receipt binding, reload, and timeouts:** Authenticate every `srx-agent -> srx-proxy` loopback request with a signed `X-Srx-Declassification-Receipt` that binds `credential_slot` and `target_host`. When `srx-proxy --keychain-set` or `--keychain-delete` finishes, `srxd::sup` triggers a clean `srx-proxy` reload or restart so `BrokerSecretResolver` (`keychain://`) serves updated keys without stale `InMemoryBrokerResolver` boot snapshots. Emit an explicit SSE error frame (`TurnFailed` with `SseIdleTimeout` or `SseMaxDuration`) on `60 s` idle or `300 s` max timeout instead of exiting cleanly with zero error.
* **Confined `BYO` `ACP` workers (`srx-agent` -> `srx-sandbox-sys`):** Depend directly on `srx-sandbox-sys` (not `srx-sandbox`) in `crates/srx-agent/Cargo.toml` with tokio feature `"process"`. Spawn each `ACP` CLI via `srx_sandbox_sys::spawn_confined_process` and `scrub_child_env` after `srx_sys::resolve_helper_bin` validation:
  * **Filesystem:** Read-write strictly inside the active Git worktree; read-only or denied elsewhere.
  * **Allowlist:** Per-CLI executable, credential-file, and outbound host allowlists for `claude`, `codex`, `gemini`, and `opencode`.
  * **Approval mediation:** Map every `ACP` `session/request_permission` call to a `SafetyCapsule` approval request (`VER-SURF-27`).
  * **Lifecycle:** Spawn workers lazily (`0 B` boot RSS). Cap concurrent `ACP` children at `2` per session. Reap idle workers after `60 s` via `srx_sandbox_sys::terminate_process_group`.

### 2. Canonical Wire Protocol and Off-Thread Push Streaming

Reuse existing opcodes and add only one client opcode (`0x00F3`) plus one capability flag (`CapFlags::CHAT_STREAM_V1 = 1 << 48` after `BROWSER_VIEWPORT_V1 = 1 << 47`). Mirror all new opcodes in `rpc_kind` inside `crates/srx-proto/src/version.rs`. Carry `EXT_TAG_TRACE_CTX` (`0x0001`, 24 bytes) solely in `RpcEnvelope::ext_bytes` (never duplicated inside DTO payloads).

#### Client-Plane Opcodes (`SocketPlane::Client`)

| Opcode | Name | Direction | SocketPlane | Status | Body Codec and Purpose |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `0x0087` | `CMD_CHAT_PROMPT` | `Client -> srxd` | `Client` | Reused | JSON. Starts a turn. Inline UTF-8 prompt `<= 48 KiB`; prompts `> 48 KiB` store a local `CAS` blob and pass `ContentDigest`. Returns `turn_id`. |
| `0x0089` | `CMD_CHAT_INTERRUPT` | `Client -> srxd` | `Client` | Reused | JSON. Cancels an active `turn_id` and interrupts the worker or `ACP` child. |
| `0x0094` | `CMD_AUTH_PROVIDER` | `Client -> srxd` | `Client` | Reused | JSON. Registers or removes an opaque `keychain://<service>/<account>` URI. Never carries raw secrets. |
| `0x00CE` | `CMD_EVENTS_SUBSCRIBE` | `Client -> srxd` | `Client` | Reused | JSON. Subscribes to `"chat"` and `"approval"` topics on one push reader thread with a `256`-event replay ring and `SnapshotReset` resync. |
| `0x00F3` | `CMD_CHAT_BACKEND_LIST` | `Client -> srxd` | `Client` | New | JSON. Lists local loopback models, registered `keychain://` profiles, and allowlisted `ACP` binaries. |

* **`64 KiB` client cap rule:** `SocketPlane::Client` rejects payloads above `64 KiB` (`INLINE_PAYLOAD_CAP`). `srx-ui` sends prompts `<= 48 KiB` inline inside `CMD_CHAT_PROMPT`. For prompts `> 48 KiB` and `<= 256 KiB`, `srx-ui` writes the UTF-8 payload to the local `CAS` store and transmits the `ContentDigest` handle.
* **`CMD_CHAT_BACKEND_LIST` safety:** `srxd` makes zero HTTP requests and executes zero external binaries before consent. It uses `srx_sys::LoopbackPortScanner` plus `listener_pid_for_port` UID verification within a `150 ms` deadline, and `srx_sys::resolve_helper_bin` path checks only.
* **Push stream backpressure:** One dedicated push-reader socket thread inside `crates/srx-ui/src/daemon.rs` handles `"chat"` and `"approval"` frames so long turns never block Lane 0 (`SafetyInput`) approvals or PTY writes. Bound the `srxd` per-session replay ring to `256` events (`<= 48 KiB` per frame). When a subscriber lags past the ring head, emit `SnapshotReset` so the UI re-reads authoritative state from SQLite.

#### Worker-Plane Opcodes (`SocketPlane::Worker`, `WORKER_ID_CHAT_AGENT`)

| Opcode | Name | Direction | Codec and Purpose |
| :--- | :--- | :--- | :--- |
| `0x0350` | `CMD_CHAT_WORKER_REGISTER` | `srx-agent -> srxd` | JSON. Registers `WORKER_ID_CHAT_AGENT` capabilities and session scope. |
| `0x0351` | `CMD_CHAT_WORKER_TURN_START` | `srxd -> srx-agent` | JSON. Dispatches `session_id`, `turn_id`, `prompt_or_digest`, `backend_profile`, `mode`, `egress_tier`. |
| `0x0352` | `CMD_CHAT_WORKER_CANCEL` | `srxd -> srx-agent` | JSON. Cancels `turn_id` and terminates any active `ACP` turn child group. |
| `0x0353` | `CMD_CHAT_WORKER_EVENT` | `srx-agent -> srxd` | `postcard` or JSON frame (`<= 48 KiB`) carrying `ChatStreamEventKind` (`TextDelta`, `ReasoningDelta`, `ToolCallStart`, `ToolCallOutput`, `ToolCallDone`, `ApprovalRequired`, `TurnCompleted`, `TurnFailed`, `TurnCancelled`). |

#### Closed `ChatErrorCode` Taxonomy

| `ChatErrorCode` | Cause | Recovery Action Button |
| :--- | :--- | :--- |
| `AirgapDenied` | Request targets cloud host under `AirgapLocal` | `Allow Cloud Egress` |
| `KeychainLocked` | OS keychain requires unlock or user consent | `Unlock Keychain` |
| `KeyMissing` | `keychain://` reference has no stored secret | `Add Cloud API Key` |
| `AuthRejected` | Upstream returned HTTP `401` or `403` | `Update API Key` |
| `RateLimited` | Upstream returned HTTP `429` | `Retry` |
| `LocalOffline` | Loopback inference server is unreachable | `Check Local Server` |
| `LocalOom` | Local runtime ran out of memory | `Switch Model` |
| `AcpMissing` | Allowlisted `ACP` binary is missing | `Install or Switch` |
| `AcpAuthRequired` | `BYO` `ACP` CLI session expired | `Re-authenticate CLI` |
| `AcpCrashed` | `ACP` subprocess exited abnormally | `Retry` |
| `SseIdleTimeout` | `srx-proxy` idle timer (`60 s`) expired | `Retry` |
| `SseMaxDuration` | `srx-proxy` turn cap (`300 s`) expired | `Retry` |
| `StreamReset` | Replay ring overflow triggered `SnapshotReset` | `Reload Session` |
| `PolicyBlocked` | `Cedar` or `OrgMdm` denied the action | `Switch Model` |
| `CapabilityMissing` | Older `srxd` lacks `CapFlags::CHAT_STREAM_V1` | `Upgrade Daemon` |

### 3. Resting Shell, Integrated Titlebar Tabs, Auto-Hide, and Input Precedence

Keep `DesktopShell` (`crates/srx-ui/src/shell.rs`) as the desktop host over six `PartRegion` slots: `TopBar`, `WorkspaceRail`, `MainStage`, `DiffDrawer` (`PartRegion::TOOL_DRAWER`), `TerminalDock`, and `StatusBar`. Isolate hot rendering paths into three child GPUI entities (`Entity<TimelineView>`, `Entity<ComposerView>`, `Entity<TerminalDockView>`) so streaming tokens, typing, and PTY output do not re-render `SharbhDesktopView` or sibling slots.

* **Legacy model disposition:**
  * Delete `self.ag` mock chat (`thread_cards`, `chat_composer`, `submit_chat_composer()`). Move `view.ag.usage` to Settings/Command Palette.
  * Delete `self.zed_agent`.
  * Keep `self.zed_delta` strictly as a non-resting Diff provenance adapter behind `ToolDrawer`.
  * Keep `self.oc` as the sole chat state model. Keep `provenance` and `thread_forks` accessible through `self.oc` session actions.
  * Collapse `DesktopTab` and `InspectorTab` so primary rest shows only the conversation stage; route secondary tabs (`Board`, `Roadmap`, `Proposals`, `Debug`, `Tests`, `Notebooks`, `Plugins`, `Schedules`, `Pairing`, `Report`) through the command palette and Settings.
* **Resting top bar (`40 px` base, scales to `200%` Dynamic Type):** Show macOS traffic-light clearance (`76 px` windowed, `12 px` fullscreen), repo/branch or integrated horizontal tabs, a dedicated `WindowControlArea::Drag` spacer child (`>= 80 px`), a width-isolated Approval Beacon (visible only when `pending > 0`), exactly three right tool toggles (`Files`, `Diff`, `Terminal`), and one Command/Settings button.
* **Horizontal tab math (integrated inside the `40 px` top bar):**
  * Compute `visible_tabs = floor((bar_width - fixed_chrome_px - 80.0) / min_tab_px)` with `min_tab_px = 120.0`.
  * Reserve a fixed max width slot for the Approval Beacon so pending approvals never reflow tab geometry mid-session.
  * Place `WindowControlArea::Drag` only on a dedicated spacer child element, never on the parent container wrapping tab buttons.
  * When `available_tab_width < 2 * min_tab_px`, collapse horizontal tabs into one active session pill with an overflow picker.
  * Scale top-bar height proportionally up to `200%` Dynamic Type so text never clips.
* **Vertical rail and auto-hide overlay:** Vertical width defaults to `248 px` (`200..=360 px`). Both orientations support `AutoHide`. Reveal renders as a matte `bg_overlay` sheet over the outer margin (below `y = 40 px` for horizontal mode) with zero reading-column shift. Switch to click-outside slide-over whenever `((viewport_width - reading_col_width) / 2.0) < rail_width_px || main_stage_is_split`.
* **Event-driven reveal triggers (zero `vendor/gpui_platform_apple/` edits in Phase 1):**
  * **2-finger trackpad swipe:** Detect horizontal `gpui::ScrollEvent` (`ScrollDelta::Pixels`, `TouchPhase::Started/Moved/Ended`) in `crates/srx-ui/src/gpui/tabs.rs`. Latch only when `scroll_x == 0` at `TouchPhase::Started` and `|dx| > 2 * |dy|`. Ignore momentum tails, reject vertical-dominant pans, reset on window blur, and suppress entirely inside `PTY Raw Lock`.
  * **Edge hot-zone:** Use `MouseMoveEvent` / `.on_hover` on an `8 px` edge strip with one-shot `150 ms` open and `300 ms` close timers. Disable the top `8 px` hot-zone in macOS fullscreen so it does not collide with the OS menu bar reveal.
  * **Keyboard and affordance:** `Cmd+B` / `Ctrl+B` toggles the active strip. Render an unread or approval dot when a hidden session needs attention.
* **Tool routing (`srx_kit::ToolId`):** Align drawer and stage toggles to `srx_kit::ToolId::{OpenFile, Review, Terminal, Browser, Media, Plugins, BackgroundTasks}`. `Files` (`OpenFile`, `Cmd+P`) mounts in `MainStage` (split alongside chat at `>= 1024 px`, swap below `1024 px`). `Diff` (`Review`) and Artifacts mount in `PartRegion::DiffDrawer` (`TOOL_DRAWER`). `Terminal` (`Cmd+J`) mounts in `PartRegion::TerminalDock` with `ResizeHandle::TerminalDock` (`120..=640 px`) and restores composer focus on close. `Browser`, `Media`, `Plugins`, and `BackgroundTasks` open lazily in `TOOL_DRAWER` from the command palette.
* **Keyboard precedence (`specs/surfaces.md` §3.7 reconciliation):**
  * `Cmd+Shift+P` / `Ctrl+Shift+P` always opens the Command Palette in every context.
  * `Cmd+K` / `Ctrl+K` opens the Command Palette outside `Editor` chord contexts and enters `CUA` two-stroke chords inside active `Editor` buffers.
  * `Alt+A` toggles the Approval Beacon popover (or minimizes/focuses active `SafetyCapsule`). `Esc` never dismisses `SafetyCapsule` (`VER-SURF-27`).
  * `Shift+Esc` exits `PTY Raw Lock`. Mac uses `Cmd+*` shell chords; Linux and Windows use `Ctrl+Shift+*`.
  * External palette summon (`srx palette`) and flag-safe deep-link ingress (`srx open-link -- <uri>`, `Open`/`Stage`/`Confirm`/`Deny` evaluated in `srxd`) follow [switchblade.md](./switchblade.md).

### 4. Multiline Composer, `DropPasteGuard`, and Virtualized Markdown

* **Plain-text paste safety (`crates/srx-ui/src/security.rs`, `crates/srx-ui/src/gpui/input.rs`):** Split `DropPasteGuard` into `sanitize_plain_text` returning `PlainTextSanitizeResult` and `sanitize_html_clipboard`. Prefer `text/plain` over `text/html` on mixed clipboards. Restrict `strip_html_tags` strictly to `text/html`. On plain text, preserve `<` and `>`, strip ANSI C0/C1 sequences, `\x1b[200~`, `\x1b[201~`, and Trojan Source BiDi controls, and collapse large pastes into inspectable chips. Update the existing unit test at `crates/srx-ui/src/gpui/input.rs:568`.
* **Secret override policy:** Allow user override of a detected secret warning strictly for `AirgapLocal` local models. Forbid unredacted secret override under `Cloud`, `Interop`, and `OrgMdm` tiers. Re-scan the complete prompt at submit time against the active target `EgressTier`.
* **Multiline editor and IME anchor (`crates/srx-ui/src/gpui/composer.rs`):** Back the composer with concrete `srx_editor::RopeBuffer` and `EditorSession` (not trait `TextBuffer`) capped at `256 KiB`. Shape every wrapped visual line for `bounds_for_range` and `character_index_for_point`. Attach `window.handle_input` to the composer's painted `Bounds<Pixels>` and delete the `0×0` dummy canvas at `gpui_app.rs:13049-13054`. Block `Enter` submission during active `ImePreedit`.
* **Virtualized Markdown (`crates/srx-ui/src/gpui/markdown.rs`):** Add `pulldown-cmark` (`MIT`, `default-features = false`) to `crates/srx-ui/Cargo.toml`. Parse each turn into immutable sealed blocks plus one mutable streaming tail block. Render blocks with `gpui::list` (`ListState`, `ListAlignment::Bottom`). Do not use `gpui::uniform_list` and do not build a parallel `HeightIndex`.
* **Syntax highlighting and tool spill:** Add a synthetic fence-tag-to-extension mapper (`"rust" -> ".rs"`, `"typescript" -> ".ts"`, and similar) before calling `crate::syntax::tokenize_line`. Sanitize links with `Osc8LinkGuard` and strip BiDi controls. Declare `TOOL_OUTPUT_CAS_SPILL_BYTES: usize = 4_096` in `crates/srx-proto/src/daemon_rpc.rs` and expand spilled tool rows on demand via existing `CAS` blob fetch RPC.

### 5. Configuration, Layout State, and Four-Layer Spec Authority

Keep `workbench-layout.v2.json` unchanged on disk for per-repository geometry. Do not create `workbench-layout.v3.json` or `v2 -> v3` migration code.

* **Per-repository geometry (`workbench-layout.v2.json`):** Normalize tool values to `srx_kit::ToolId`. Remove dead always-false `drawer_open` and `terminal_drawer_open` persistence writes; force drawers closed on cold start. Persist atomically with `0o600`, `O_NOFOLLOW`, `create_new`, `sync_all`, and `rename` (no `flock`/`LockFileEx` claim). Reconcile the duplicate `WorkbenchLayoutV2` definitions in `crates/srx-kit/src/shell.rs:264` and `crates/srx-ui/src/state.rs:825`.
* **User-global preferences (`~/.config/srx/config.toml`):** Store `UserSurfaceConfig` with four fields: `tabs_orientation` (`"vertical"` | `"horizontal"`), `tabs_auto_hide` (`bool`), `send_on_enter` (`bool`), and `gestures_enabled` (`bool`).
* **Retired sidecar:** Stop writing `quota-panel.v1.json` and remove its re-exports in `crates/srx-ui/src/lib.rs:84-99`.
* **Four-layer documentation map:**
  1. Visual grammar: [brand/DESIGN.md](../brand/DESIGN.md) and `brand/tokens.toml`.
  2. Cross-surface normative specs: [specs/surfaces.md](../specs/surfaces.md) and [specs/proto.md](../specs/proto.md).
  3. Desktop shell authority: `design/workbench.md` (this file).
  4. Domain parity and pointer docs: [design/opencode.md](./opencode.md), [design/t3code.md](./t3code.md), [design/zed.md](./zed.md), [design/shell.md](./shell.md), [design/antigravity.md](./antigravity.md), [design/sublime.md](./sublime.md), and [design/README.md](./README.md).
  Add a `srx-docgen` retired-token lint rejecting `workbench-layout.v3.json`, `shell-layout.v2.json`, `quota-panel.v1.json`, and `0x00D9` in active normative docs.

### 6. Cold-Start Onboarding, Error Recovery, Pacing, and Observability

* **Zero-backend state:** Show an inline setup card in the `760 px` column when `CMD_CHAT_BACKEND_LIST` returns zero usable backends. Keep composer text intact across setup.
* **Unified `Dormant0Hz` pacing:** Drive repaints strictly from dirty-frame arrival (`active_chat_stream_count > 0 || pty_dirty_frame_pending`), never `|| terminal_drawer_open`. Cap the live turn elapsed-time label to `<= 1 Hz` only while the window is unoccluded. Drop immediately to `Dormant0Hz` when idle or occluded. Use `srx_ui::daemon::WorkerWakeupFn` (do not expose private `WakeupFlag` from `gpui_app.rs:403-439`).
* **Traceability:** Generate a 24-byte `EXT_TAG_TRACE_CTX` in `RpcEnvelope::ext_bytes` across `srx-ui -> srxd -> srx-agent -> worker`. Log secret-scrubbed `backend_kind`, `provider_id`, `model_id`, `ttft_ms`, `tokens_in`, `tokens_out`, `tool_calls`, and `egress_tier` in `.srxcap`.

---

## Alternatives Considered

* **Fifth standalone desktop RFC or Wave 4 append:** Rejected because append-only stacking across multiple RFCs caused the current chrome duplication and spec drift.
* **Visual restyle only:** Rejected because keeping 14+ titlebar controls, the `Mission Control` header, Delta toolbar, and mock chat blocks daily work.
* **Keep `self.ag` behind a feature flag:** Rejected because retaining four overlapping chat models keeps dead maintenance paths inside `gpui_app.rs`.
* **Run cloud TLS inside `srxd`:** Rejected because `srxd` forbids LLM and TLS linkage (`< 50 MiB` idle RSS) and `srx-proxy` already owns `rustls` and `PinnedAllowRule`.
* **Add `srx-sys/src/keychain.rs` or route raw secrets via `0x00D9`:** Rejected because `srx-sys` enforces `#![forbid(unsafe_code)]`, routing raw secrets through `srxd` breaks zero-secret isolation, and multi-binary Keychain access triggers repeated macOS ACL prompts.
* **Create `workbench-layout.v3.json` with migration code:** Rejected because moving four user-global fields to `~/.config/srx/config.toml` leaves zero new per-repository layout fields and preserves `workbench-layout.v2.json` unchanged.
* **Mint five new opcodes `0x00F3..=0x00F7`:** Rejected because `0x0087`, `0x0089`, `0x0094`, and `0x00CE` already cover prompt, interrupt, auth ref, and push subscribe; only `CMD_CHAT_BACKEND_LIST` (`0x00F3`) is missing.
* **Use `gpui::uniform_list` or a parallel `HeightIndex`:** Rejected because `uniform_list` clips variable-height Markdown blocks, and `gpui::list` (`ListState`) already manages variable heights natively.
* **Link the 22-crate `anomalyco/rune` workspace or port `rune-motion`/`rune-justify`:** Rejected because `deny.toml` denies unknown git dependencies, fat-LTO builds cost excessive time and RAM, and Phase 1 requires zero speculative motion or justification ports.
* **Dedicated `32 px` horizontal tab sub-strip:** Rejected because integrated horizontal tabs inside the `40 px` top bar save vertical viewport height while keeping a `>= 80 px` drag corridor.
* **Patch `vendor/gpui_platform_apple/` for 3-finger AppKit swipe:** Rejected for Phase 1 because public GPUI 2-finger `ScrollEvent`, edge hover, and `Cmd+B` deliver the reveal workflow with zero vendor fork debt.
* **Auto-create a Git worktree on every `+ New Session`:** Rejected because sharing the active worktree avoids disk churn for quick chats while `New Worktree Session` offers explicit isolation.

---

## Non-Functional Requirements

### Multi-Process PSS Budget Table

| Process | Startup Mode | Idle PSS Budget | Active PSS Budget | Idle Reap TTL |
| :--- | :--- | :--- | :--- | :--- |
| `srx-ui` | Immediate | `<= 180 MiB` | `<= 320 MiB` | N/A |
| `srxd` | Immediate | `< 50 MiB` RSS | `< 80 MiB` RSS | N/A |
| `srx-agent` | Lazy on first turn | `0 B` at boot | `<= 64 MiB` (excl. child) | `60 s` |
| `srx-proxy` | Lazy on cloud opt-in | `0 B` at boot | `<= 24 MiB` | `60 s` |
| `srx-llm serve` | Lazy on local turn | `0 B` at boot | Model-dependent | `60 s` |

### Performance, Security, and Accessibility

* **Latency:** Frame 0 paints in `< 100 ms`. Warm session switch stays `< 16 ms` (`< 4 ms` inside the 4-entry LRU). Keystroke-to-glass stays `< 8 ms`.
* **Memory caps:** Enforce `2,000`-line terminal scrollback, `4_096`-byte `CAS` tool output spill, `256 KiB` composer cap, `256`-event replay ring, and `<= 32 MiB` raster decode LRU.
* **Security:** Fail closed in `AirgapLocal`. Enforce `INV-SURF-02`, `VER-SURF-27` (`500 ms` dwell, `Esc`-immune, `payload_blake3` TOCTOU check), `Osc8LinkGuard`, BiDi stripping, and `keychain://` sole ownership in `srx-proxy`.
* **Accessibility:** Bind all tokens to [brand/DESIGN.md](../brand/DESIGN.md) (`22` themes, `44` `CVD`-safe states, `4 px` grid, `hc-*` contrast `>= 7.0:1`, `DeltaE_OK >= 0.12`, `200%` Dynamic Type scaling on the top bar). Extract `RovingTabIndex` outside `#[cfg(feature = "editor")]`.
* **Multi-surface walls:** Preserve `srx-mobile` frozen C-ABI (`SRX_MOBILE_ABI_VERSION = 1`), `srx-web` `0 B` JS storage, `INV-SURF-10` TV kiosk, Track B `Prangri` isolation, and zero WebView or `libssl` linkage.

---

## Risks, STRIDE, and FMEA

| Risk or Threat | STRIDE / Class | Failure Mode | Mitigation |
| :--- | :--- | :--- | :--- |
| `srx-agent` or `ACP` worker crash | Availability / Reliability | Orphaned child holds worktree lock or leaves spinner stuck | `srxd::sup` runs `terminate_process_group`, marks turn `TurnFailed(AcpCrashed)`, preserves partial output, drops to `Dormant0Hz`. |
| Cancel races with `Tier-3` edit | Tampering / Race | `CMD_CHAT_INTERRUPT` arrives after edit approval executes | Daemon serializes turn cancel and `payload_blake3` approval commit under one transaction; stale approvals return error and show actual diff. |
| Approval popover-to-capsule transition | Spoofing / UX | `Esc` or `Alt+A` dismisses an active approval accidentally | Popover closes on `Esc`; promoted `SafetyCapsule` ignores `Esc`, binds `Alt+A` strictly to minimize without deciding, enforces `500 ms` dwell. |
| Local process abuses `srx-proxy` | Elevation of Privilege | Rogue loopback client reads `keychain://` API key | Require signed `X-Srx-Declassification-Receipt` binding `credential_slot` and `target_host` on every `srx-proxy` egress request. |
| Mixed MIME or ANSI clipboard paste | Tampering / `CIA` | Crafted HTML or escape codes corrupt code or inject shell commands | Prefer `text/plain`, limit HTML stripping to `text/html`, strip ANSI C0/C1, `\x1b[200~`/`\x1b[201~`, and BiDi controls. |
| Secret paste sent to cloud model | Information Disclosure | User overrides secret warning on a cloud or `Interop` session | Allow override only under `AirgapLocal`; re-scan full prompt at submit time against active `EgressTier`. |
| Spec drift reintroduces old chrome | Governance / FMEA | Companion docs cite retired `v3`, `quota-panel.v1.json`, or `0x00D9` | `srx-docgen` retired-token lint fails CI when banned tokens appear in active normative docs. |

---

## History (Superseded Waves 1–3)

* **Wave 1 (2026-12-25):** Decomposed initial `7,800`-line `gpui_app.rs` prototype into `crates/srx-ui/src/gpui/*`, added `alacritty_terminal` batched rendering, `srx-icons` SVG assets, and `workbench-layout.v1.json`.
* **Wave 2 (2026-12-26):** Added six `PartRegion` slots, `SafetyCapsule` beacon, `FileIconResolver`, `ChangeId` provenance, and `TvWallboardView`.
* **Wave 3 (2026-12-26):** Established `workbench-layout.v2.json`, zero-WebView boundary, `CapFlags::SHELL_DRAWER_V1 = 1 << 29`, opcodes `0x00C2..=0x00CD`, and 3-lane `DaemonWorker` IPC. Superseded in place by this document.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This Document |
| :--- | :--- | :--- | :--- |
| [`10.1145/1073204.1073303`](https://doi.org/10.1145/1073204.1073303) | `baseline` | [editor](../research/editor.md) | Loop-Blinn curves guide crisp GPU glyph and vector rendering. |
| [`10.1145/344949.344959`](https://doi.org/10.1145/344949.344959) | `counterpoint` | [editor](../research/editor.md) | UI toolkit survey documents maintenance costs in bespoke widget stacks. |
| [`10.1145/1476589.1476628`](https://doi.org/10.1145/1476589.1476628) | `adopt` | [editor](../research/editor.md) | `100 ms` response threshold motivates off-UI-thread daemon IPC. |
| [`2412.06090v1`](https://arxiv.org/abs/2412.06090v1) | `threat` | [terminal](../research/terminal.md) | Terminal `CSI` and escape-sequence `CIA` risks require `DropPasteGuard` sanitization. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Trojan Source BiDi risks require stripping BiDi and control characters. |

---

## Detailed Implementation Plan

Milestone 1 freezes the wire contract, mock echo seam, and `BackendDriver` trait. UI Milestones 3–5 run in parallel against the mock seam while Milestone 2 implements out-of-process backends.

### Target Files to Create or Modify

#### Milestone 1: Wire Protocol Freeze, Mock Seam, and Audited Keychain Leaf

1. [crates/srx-proto/src/version.rs](../crates/srx-proto/src/version.rs) (Modify)
   * Add `CapFlags::CHAT_STREAM_V1 = 1 << 48` after `BROWSER_VIEWPORT_V1 = 1 << 47`.
   * Mirror `CMD_CHAT_BACKEND_LIST` (`0x00F3`) and worker opcodes `0x0350..=0x0353` in `rpc_kind`.
2. [crates/srx-proto/src/daemon_rpc.rs](../crates/srx-proto/src/daemon_rpc.rs) (Modify)
   * Reuse `0x0087`, `0x0089`, `0x0094`, and `0x00CE`; add only `CMD_CHAT_BACKEND_LIST` (`0x00F3`).
   * Add worker opcodes `0x0350..=0x0353` for `WORKER_ID_CHAT_AGENT`.
   * Define `TOOL_OUTPUT_CAS_SPILL_BYTES: usize = 4_096` and closed `ChatErrorCode` enum.
   * Keep `EXT_TAG_TRACE_CTX` solely in `RpcEnvelope::ext_bytes`.
3. [crates/srx-sandbox-sys/Cargo.toml](../crates/srx-sandbox-sys/Cargo.toml) (Modify), `crates/srx-sandbox-sys/src/keychain.rs` (Create), and [crates/srx-sandbox-sys/src/lib.rs](../crates/srx-sandbox-sys/src/lib.rs) (Modify)
   * Add feature-gated `keychain` leaf under `#![deny(unsafe_code)]` and `undocumented_unsafe_blocks = "deny"`.
   * Expose `KeychainRef` (`keychain://<service>/<account>`) and `KeychainStore` returning `Zeroizing<String>`.
4. [crates/srx-ui/src/daemon.rs](../crates/srx-ui/src/daemon.rs) (Modify)
   * Define `BackendDriver` trait and deterministic mock echo seam so UI Milestones 3–5 compile independently.
   * Reuse exported `WorkerWakeupFn` for push-thread wakeups.

#### Milestone 2: Out-of-Process Live Backends (`srx-sandbox`, `srx-agent`, `srxd`; `srx-llm` Reused Unchanged)

5. [crates/srx-sandbox/Cargo.toml](../crates/srx-sandbox/Cargo.toml), [crates/srx-sandbox/src/broker.rs](../crates/srx-sandbox/src/broker.rs), [crates/srx-sandbox/src/proxy_server.rs](../crates/srx-sandbox/src/proxy_server.rs), and [crates/srx-sandbox/src/bin/srx_proxy.rs](../crates/srx-sandbox/src/bin/srx_proxy.rs) (Modify)
   * Enable `srx-sandbox-sys/keychain` behind the `proxy` feature.
   * Implement `--keychain-set` and `--keychain-delete` over a private stdin pipe.
   * Wire `BrokerSecretResolver` to `keychain://` with signed `X-Srx-Declassification-Receipt` `credential_slot` binding.
   * Add Anthropic (`anthropic-version`), OpenAI, Google (`x-goog-api-key`), and OpenRouter (`provider.data_collection = "deny"`) routes.
   * Emit explicit SSE timeout and truncation error frames (`SseIdleTimeout`, `SseMaxDuration`).
6. [crates/srx-agent/Cargo.toml](../crates/srx-agent/Cargo.toml), `crates/srx-agent/src/acp_worker.rs` (Create; coexists alongside Wave 1B `acp_client.rs`), [crates/srx-agent/src/lib.rs](../crates/srx-agent/src/lib.rs), and [crates/srx-agent/src/main.rs](../crates/srx-agent/src/main.rs) (Modify)
   * Depend directly on `srx-sandbox-sys` (not `srx-sandbox`) and enable tokio feature `"process"`.
   * Execute native turns against unchanged `srx-llm serve` (`AirgapLocal`) or `srx-proxy` (cloud APIs).
   * Spill tool outputs above `4_096` bytes to local `CAS`.
   * Confine `ACP` children to worktree RW with per-CLI allowlists, `session/request_permission -> SafetyCapsule`, max `2` children, and `60 s` reap via `terminate_process_group`.
7. [crates/srxd/src/lib.rs](../crates/srxd/src/lib.rs), [crates/srxd/src/server.rs](../crates/srxd/src/server.rs), [crates/srxd/src/rpc_lanes.rs](../crates/srxd/src/rpc_lanes.rs), [crates/srxd/src/sup.rs](../crates/srxd/src/sup.rs), and [crates/srxd/src/opencode.rs](../crates/srxd/src/opencode.rs) (Modify)
   * Register `0x00F3` and worker opcodes `0x0350..=0x0353` in `server.rs` and `rpc_lanes.rs`.
   * Supervise lazy `srx-agent`, `srx-proxy`, and `srx-llm` workers with `60 s` idle reap and key-reload restarts.
   * Implement `CMD_CHAT_BACKEND_LIST` using `LoopbackPortScanner`, `listener_pid_for_port` UID checks (`<= 150 ms`), and `resolve_helper_bin`.
   * Back `CMD_EVENTS_SUBSCRIBE` (`0x00CE`) with a `256`-event replay ring and `SnapshotReset`.
   * Persist `ChatNodeRecord` and `ChangeId` entries in SQLite with zero raw secrets.

#### Milestone 3: Headless `srx-kit` Tab Geometry and Existing `v2` Layout Hygiene

8. `crates/srx-kit/src/tabs.rs` (Create), [crates/srx-kit/src/part.rs](../crates/srx-kit/src/part.rs), [crates/srx-kit/src/shell.rs](../crates/srx-kit/src/shell.rs), [crates/srx-kit/src/morph.rs](../crates/srx-kit/src/morph.rs), and [crates/srx-kit/src/lib.rs](../crates/srx-kit/src/lib.rs) (Modify)
   * Extract `RovingTabIndex` out of `#[cfg(feature = "editor")]` so `--no-default-features --features std` compiles.
   * Add pure-geometry `TabStripState` and `ChromeLayoutSolver` (zero `Instant::now` or `SystemTime::now` per `check_kit_clock_hygiene`).
   * Enforce `visible_tabs`, pill collapse (`< 2 * min_tab_px`), `80 px` drag corridor, geometric slide-over predicate, and kiosk clamps.
   * Reconcile duplicate `WorkbenchLayoutV2` definitions in `crates/srx-kit/src/shell.rs:264` and `crates/srx-ui/src/state.rs:825`.
9. [crates/srx-ui/src/state.rs](../crates/srx-ui/src/state.rs) and [crates/srx-ui/src/lib.rs](../crates/srx-ui/src/lib.rs) (Modify)
   * Keep `workbench-layout.v2.json` unchanged on disk; drop always-false `drawer_open` and `terminal_drawer_open` writes.
   * Add `UserSurfaceConfig` in `~/.config/srx/config.toml` for `tabs_orientation`, `tabs_auto_hide`, `send_on_enter`, and `gestures_enabled`.
   * Retire `quota-panel.v1.json` writes and remove its re-exports at `crates/srx-ui/src/lib.rs:84-99`.

#### Milestone 4: Multiline Composer, `DropPasteGuard`, and Virtualized Markdown

10. [Cargo.toml](../Cargo.toml), [crates/srx-ui/Cargo.toml](../crates/srx-ui/Cargo.toml), [deny.toml](../deny.toml), and [NOTICE](../NOTICE) (Modify)
    * Add `pulldown-cmark` (`MIT`, `default-features = false`) to `crates/srx-ui/Cargo.toml`.
    * Record `MIT` attribution for `pulldown-cmark` only in `NOTICE`.
11. [crates/srx-ui/src/security.rs](../crates/srx-ui/src/security.rs) and [crates/srx-ui/src/gpui/input.rs](../crates/srx-ui/src/gpui/input.rs) (Modify)
    * Split `DropPasteGuard` into `sanitize_plain_text` (`PlainTextSanitizeResult`) and `sanitize_html_clipboard`.
    * Prefer `text/plain` over `text/html`; strip ANSI C0/C1, `\x1b[200~`, `\x1b[201~`, and BiDi controls on plain text.
    * Allow secret override only in `AirgapLocal` and re-scan at submit time against active `EgressTier`.
    * Update `crates/srx-ui/src/gpui/input.rs:568` unit test.
    * Upgrade input to `srx_editor::RopeBuffer` and `EditorSession` (`256 KiB` cap) with painted `Bounds<Pixels>` IME anchor.
12. `crates/srx-ui/src/gpui/composer.rs` (Create) and `crates/srx-ui/src/gpui/markdown.rs` (Create)
    * Build `ComposerView` child entity with IME-safe `Enter` / `Shift+Enter`, grouped backend picker, `@file`/`/` completions, and `Stop` button.
    * Build `TimelineView` with `pulldown-cmark` sealed blocks, one tail block, and `gpui::list` (`ListState`, `ListAlignment::Bottom`).
    * Map fence info strings to synthetic extensions for `crate::syntax::tokenize_line`.
    * Sanitize links with `Osc8LinkGuard` and collapse thinking and tool outputs above `4_096` bytes.

#### Milestone 5: Quiet Shell Purge, Off-Thread Streaming, Tabs, and Drawers

13. `crates/srx-ui/src/gpui/chat_stream.rs` (Create) and [crates/srx-ui/src/daemon.rs](../crates/srx-ui/src/daemon.rs) (Modify)
    * Subscribe to `"chat"` and `"approval"` on one push thread (`0x00CE`) with `256`-event ring resync.
    * Coalesce deltas at `16–33 ms` (`<= 60 Hz`) via `WorkerWakeupFn`.
    * Drive `Dormant0Hz` strictly on dirty-frame arrival and cap elapsed timer at `<= 1 Hz` unoccluded.
    * Enforce `set_strict_main_thread_ipc_guard(true)` in debug and test builds.
14. `crates/srx-ui/src/gpui/tabs.rs` (Create), [crates/srx-ui/src/gpui/chrome.rs](../crates/srx-ui/src/gpui/chrome.rs), [crates/srx-ui/src/gpui/rail.rs](../crates/srx-ui/src/gpui/rail.rs), [crates/srx-ui/src/gpui/thread.rs](../crates/srx-ui/src/gpui/thread.rs), [crates/srx-ui/src/gpui/splits.rs](../crates/srx-ui/src/gpui/splits.rs), [crates/srx-ui/src/gpui/inspector.rs](../crates/srx-ui/src/gpui/inspector.rs), [crates/srx-ui/src/gpui/capsule.rs](../crates/srx-ui/src/gpui/capsule.rs), [crates/srx-ui/src/gpui/palette.rs](../crates/srx-ui/src/gpui/palette.rs), and [crates/srx-ui/src/gpui/mod.rs](../crates/srx-ui/src/gpui/mod.rs) (Modify)
    * Render integrated `40 px` top bar with dedicated `WindowControlArea::Drag` spacer, pill collapse, width-isolated Approval Beacon, and `Files`, `Diff`, `Terminal` toggles.
    * Add 2-finger `ScrollEvent` swipe detector, `8 px` hover hot-zone (`150 ms`/`300 ms`, disabled in macOS fullscreen), and `Cmd+B` toggle in `tabs.rs`.
    * Delete `Mission Control` header, six-button Delta toolbar, artifacts strip, and mock card rendering from `thread.rs`.
    * Wire `Cmd+Shift+P` vs `Cmd+K` precedence in `palette.rs`.
    * Scope `PartRegion::DiffDrawer` (`TOOL_DRAWER`) to `srx_kit::ToolId` and add `ResizeHandle::TerminalDock` with composer focus return.
    * Enforce `SafetyCapsule` `Esc`-immunity and `Allow`/`Deny`/`Alt+A` hints in `capsule.rs`.
15. [crates/srx-ui/src/gpui_app.rs](../crates/srx-ui/src/gpui_app.rs), [crates/srx-ui/src/opencode_desk.rs](../crates/srx-ui/src/opencode_desk.rs), [crates/srx-ui/src/antigravity.rs](../crates/srx-ui/src/antigravity.rs), [crates/srx-ui/src/shell.rs](../crates/srx-ui/src/shell.rs), and [crates/srx-ui/src/main.rs](../crates/srx-ui/src/main.rs) (Modify)
    * Delete `self.ag` mock chat, `self.zed_agent`, `< Workbench / Chat` wrapper, and `0×0` dummy IME canvas (`gpui_app.rs:13049-13054`).
    * Keep `self.zed_delta` as a non-resting Diff provenance adapter and `self.oc` as the sole chat model.
    * Mount `TimelineView`, `ComposerView`, and `TerminalDockView` as child GPUI entities.
    * Remove synchronous UI-thread `DesktopDaemonClient` calls from `opencode_desk.rs` and `gpui_app.rs`.

#### Milestone 6: Spec Consolidation and Verification Suites

16. [design/opencode.md](./opencode.md), [design/t3code.md](./t3code.md), [design/zed.md](./zed.md), [design/shell.md](./shell.md), [design/antigravity.md](./antigravity.md), [specs/surfaces.md](../specs/surfaces.md), [specs/proto.md](../specs/proto.md), and [design/README.md](./README.md) (Modify)
    * Remove contradictory `shell-layout.v2.json`, stale opcodes, and conflicting rail rules from companion docs.
    * Reconcile `specs/surfaces.md` §3.7 `Cmd+K` precedence and remove duplicate §6.5/§6.6 headings.
    * Register `CMD_CHAT_BACKEND_LIST` (`0x00F3`), `CapFlags::CHAT_STREAM_V1`, and `0x0350..=0x0353` in `specs/proto.md`.
    * Add `srx-docgen` retired-token lint rules and update [design/README.md](./README.md).
17. [crates/srx-ui/src/gpui/tests.rs](../crates/srx-ui/src/gpui/tests.rs), [crates/srx-ui/tests/live_desktop.rs](../crates/srx-ui/tests/live_desktop.rs), [crates/srx-drive/Cargo.toml](../crates/srx-drive/Cargo.toml), [crates/srx-drive/src/lib.rs](../crates/srx-drive/src/lib.rs), and [crates/srx-drive/tests/drive.rs](../crates/srx-drive/tests/drive.rs) (Modify)
    * Update stale selector tests while keeping all `INV-SURF-10`, `VER-SURF-27`, `INV-SURF-02`, and `Dormant0Hz` assertions.
    * Add paste fixtures for `Vec<T>`, `a < b && c > d`, HTML comments, ANSI escapes, BiDi controls, and mixed MIME clipboards.
    * Add `VisualTestContext` bounds checks for top bar, pill collapse, `760 px` column, `200%` Dynamic Type, and multiline IME anchor.
    * Extend `srx-drive` (screenshot and contrast harness owner) for `sharbh-dark`, `sharbh-light`, `shunya-dark`, and `hc-dark` contact sheets.
    * Keep `srx-xtask` as the owner of static hygiene, docs, linkage, and `gui wall` checks.
    * Add live loopback E2E coverage inside `tests/live_desktop.rs` against pre-built worker binaries.

---

### Verification Plan

Run each command separately and confirm zero errors:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo check -p srx-kit --no-default-features --features std`
4. `cargo check -p srx-mobile`
5. `cargo build -p srx-web --target wasm32-unknown-unknown --release --no-default-features`
6. `cargo tree -p srxd --no-default-features`
7. `cargo deny --config deny.toml check`
8. `cargo deny --config deny.toml --manifest-path crates/srx-ui/Cargo.toml --features gpui-native check`
9. `cargo xtask gui wall`
10. `cargo test -p srx-proto -p srx-sandbox-sys -p srx-kit -p srx-sandbox -p srx-agent -p srxd`
11. `cargo test -p srx-ui --features gpui-headless`
12. `cargo test --release -p srx-drive --features gpui-native --test drive`
13. `cargo build -p srxd -p srx-agent -p srx-sandbox --features srx-sandbox/proxy`
14. `cargo test -p srx-ui --features gpui-headless --test live_desktop`
15. `cargo build -p srx-ui --features gpui-native`
16. `cargo xtask gui linked-libs target/debug/srx-ui`
17. `cargo run -p srx-ui --features gpui-native -- --headless-bench`
18. `cargo xtask docs sync && cargo xtask docs check`
19. `cargo xtask research check`
20. `cargo xtask track check`

* **Benchmark note:** `crates/srx-ui/src/main.rs` `--headless-bench` currently runs `HeadlessDesktopBackend` and prints `rss_bytes`. Extend it in Milestone 6 to report GPUI Frame 0 latency, PSS, and `Dormant0Hz` idle wakeup counts.
* **`cargo xtask track check`:** Confirms Track A crates hold zero build or runtime dependency on Track B (`./prangri` or `./shulni`).
