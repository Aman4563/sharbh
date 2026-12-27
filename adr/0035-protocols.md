# ADR-0035: Live Multi-Protocol Runtime, Crate Walls, and Wave Staging

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-27`
* **Amends:** [ADR-0006](./0006-transport.md), [ADR-0015](./0015-plugin.md), [ADR-0029](./0029-ptc.md), [ADR-0032](./0032-codemode.md)
* **Scope:** `CapFlags::PROTOCOL_WAVE1_V1` (`1 << 39`), `CapFlags::PROTOCOL_WAVE2_V1` (`1 << 40`), disjoint `rpc_kind` protocol ranges, `SandboxProvider::spawn_piped`, clean-room `srx-mcp` (retiring `rmcp`), `srx-proxy` sole TLS/OAuth/OTLP egress wall, unified `srx-llm` `WireProtocol`, pure-Rust OTLP/HTTP JSON, `agent-client-protocol-schema` and `lsp-types` gated on `cargo deny check`, and Wave 0/1A/1B/2A/2B staging under `ADR-0034`.

## Context

Sharbh needs wire-conformant live implementations for ACP, MCP (`2025-11-25`), LSP (`3.18`/`3.17`), DAP, SCIP, opt-in OTLP/SARIF, and modern LLM dialects inside the existing `44` workspace crates.

Seven Goldfish reviews found critical gaps:

* `srx acp` (`crates/srx/src/acp.rs`) and `srxd::opencode::handle_chat_prompt` both return echo stubs on custom schemas.
* `srxd/src/mcp_diag.rs` and `srx-index/src/lsp_client.rs` spawn child processes via raw `Command::new` outside `srx-sandbox`.
* `srx-mcp` lacks Streamable HTTP clients, while `specs/compute.md` still names `rmcp` (which pulls `reqwest`, banned in `deny.toml`) and `opentelemetry-otlp` (`grpc-tonic`).
* `srx-llm` already implements OpenAI Responses and Anthropic caching/thinking but drops `LlmRequestExtras` and `StreamChunk` deltas, while `srx-agent` keeps a duplicate `LoopbackProxyTransport`.
* On `origin/main`, `ADR-0031`–`ADR-0034` and `CapFlags` bits `0..=38` are already assigned.

## Decision

1. **Zero-TLS `srxd` and `srx-proxy` egress wall:** Keep `srxd`, `srx-mcp` (`default = []`), `srx-telemetry` (`default = []`), and `srx-agent` free of TLS and heavy HTTP clients. Route all outbound HTTPS, Streamable HTTP MCP, OAuth 2.1 PKCE `S256` / RFC 9728 token custody, and opt-in OTLP/HTTP JSON export through lazily spawned `srx-proxy` (`srx-sandbox --features proxy`) with per-protocol pools and semaphores.
2. **Clean-room `srx-mcp` and sole `srx-llm` dialect owner:** Retire `rmcp 3.15.x` from normative specs in favor of clean-room pure-Rust `srx-mcp` (`default = []`, negotiating `"2025-11-25"` with `"2025-03-26"` fallback). Retire `opencode-ai` from the default cloud path and delete duplicate HTTP/SSE dialect code in `srx-agent/src/types.rs` so `srx-llm` owns every `WireProtocol` codec (`openai-responses`, `openai-chat`, `anthropic-messages`, `google-gemini`, `aws-bedrock-converse`, `srx-loopback`).
3. **Selective permissive schema reuse:** Adopt pure-data `Apache-2.0`/`MIT` crates `agent-client-protocol-schema` and `lsp-types` behind Sharbh wrapper traits after passing `cargo deny check`. Keep MCP, DAP, OTLP, and SARIF wire structs first-party.
4. **Uniform sandboxed spawns and TOFU pinning:** Add `SandboxProvider::spawn_piped` in `srx-sandbox` so MCP, LSP, DAP, and external ACP subprocesses run inside `Tier2OsSandbox` (`srx-jail`) with `16 KiB` `StderrRingBuffer` capture, timeouts, and `ProcessReapRecord`. Canonicalize symlinks at registration time (`resolve-then-pin`), auto-pin operator-owned read-only air-gapped tools in `$XDG_STATE_HOME/srx/bin-locks.toml`, and keep repo-declared, network, and mutating servers fail-closed.
5. **Disjoint `srx-proto` contracts and `ADR-0034` compliance:** Allocate `CapFlags::PROTOCOL_WAVE1_V1 = 1 << 39` and `CapFlags::PROTOCOL_WAVE2_V1 = 1 << 40`. Reserve disjoint `rpc_kind` ranges: `0x0346..=0x034F` (MCP), `0x0355..=0x036F` (ACP), `0x0370..=0x037F` (DAP), `0x0830..=0x083F` (LSP), `0x0840..=0x084F` (SCIP), and `0x0930..=0x093F` (Telemetry). Add `Lane::Lsp`, `Lane::Debug`, and `Lane::Agent` in `srxd/src/rpc_lanes.rs`. Keep `srx-proto` `#![no_std]` plus `alloc` with unit `PositionEncoding` and `WireProtocol` enums. Reuse `srx-proto::unicode` and `srx-sys` open flags (`ADR-0034`).
6. **Lean phased wave staging:**
   * **Wave 0 (prep):** Consolidate `NdjsonFramer`, `ContentLengthFramer`, `SseParser`, binary SHA-256 verification, `spawn_piped`, and `srx-agent` codec cleanup.
   * **Wave 1A (`v0.1.0`):** Ship official-schema `srx acp` server (live `srxd` + `srx-agent` turns), client-initiated MCP `2025-11-25` (static `srx-proxy` auth, `UiSlotTree` fallback), and async LSP `3.18`/`3.17` via `srx-index` IPC.
   * **Wave 1B (`v0.2.0`):** Ship outbound ACP client, full `srx mcp serve` (building on `ADR-0032` `srxd::ptc_mcp`), `srx-proxy` OAuth 2.1 PKCE `S256` / RFC 9728, MCP reverse-RPCs (`Tasks`, `Elicitation`, `Sampling`, `Resource Subscriptions`), and `srx-webview` HTML `ui://` frames (preserving `ADR-0015`, `ADR-0029`, and `ADR-0032`).
   * **Wave 2A:** Ship lazy `srx-debug` worker (`lldb-dap`, `debugpy`) with crash-safe probe recovery, and upgrade `srx-index/src/scip.rs` to workspace `tree-sitter`. Defer binary `.scip` protobuf ingestion and cross-repo nav to `v0.2.0` (`FF-017`).
   * **Wave 2B:** Fix `srx-llm` `LlmRequestExtras`, `StreamChunk`, Anthropic `x-api-key` + thinking signatures, and OpenAI Responses `store: false` / `output_item` events. Replace `opentelemetry-otlp`/`grpc-tonic` in `specs/compute.md` with opt-in pure-Rust OTLP/HTTP JSON via loopback `srx-proxy` (preserving `v0.4.0` `srx-telemetry` partition) and full SARIF `2.1.0` round-trip parity.
7. **Observability and two-tier offline proof bar:** Propagate W3C `traceparent` and `EXT_TAG_TRACE_CTX` across every protocol hop from ACP to `srx-proxy`. Verify frames against pinned license-verified upstream JSON Schemas (`Apache-2.0`/`MIT`) and pure-Rust hermetic loopback/pipe peers in mandatory CI; gate installed external toolchains behind `SRX_CONFORMANCE_REAL_PEERS=1`.

## Consequences

### Positive

* Preserves `srxd < 50 MiB` idle RSS, zero-TLS core crates, `deny.toml` bans, and `ADR-0034` `L0`–`L4` monotonic layering.
* Eliminates both echo stubs, unsandboxed `Command::new` spawns, duplicate LLM wire codecs, and `rmcp`/`reqwest`/`tonic`/`protoc` bloat.
* Keeps `v0.1.0` focused on core live interoperability without breaking `ADR-0015`, `ADR-0029`, or `ADR-0032` staging.

### Negative

* Adds one loopback IPC hop and 20–50 ms cold start for the first proxied remote call.
* Defers outbound ACP client, OAuth 2.1 PKCE, MCP reverse-RPCs, HTML `ui://` frames, and binary `.scip` protobuf ingestion to `v0.2.0`.
* Requires curated read-only toolchain mount profiles inside `Tier2OsSandbox` for language servers and debug adapters.

## Alternatives Considered

* **Use `rmcp 3.15.x`:** Rejected because it pulls `reqwest` (banned in `deny.toml`) and conflicts with `srx-mcp` permits and `srxd`'s zero-HTTP wall.
* **Use `opentelemetry-otlp` + `tonic` + `prost` gRPC:** Rejected because it pulls over 100 crates for an opt-in export path.
* **Use `prost-build` + `protoc` in Wave 2A:** Rejected because it adds a C++ build tool into air-gapped CI.
* **Put `serde_json::Value` protocol DTOs in `srx-proto`:** Rejected because it breaks `#![no_std]` plus `alloc` builds.
* **Ship Wave 1B features inside `v0.1.0`:** Rejected to avoid pipe-buffer deadlocks, spec-churn rewrites, and conflicts with `ADR-0015`/`ADR-0029`/`ADR-0032`.

## Exit Trigger

Revisit this ADR when:

* Wave 1A and Wave 2A/2B conformance suites pass and `v0.2.0` opens Wave 1B (`srx mcp serve`, OAuth 2.1, HTML `ui://`, binary `.scip`).
* `cargo deny check` rejects transitive dependencies from `agent-client-protocol-schema` or `lsp-types` (triggering first-party schema structs).
* `wasmtime >= 48.0.12` LTS `WASI 0.3` AOT (`ADR-0007`) enters `v0.4.0`.

## Research Evidence Base

| Paper | Relation | Domain | Grounding in This ADR |
| :--- | :--- | :--- | :--- |
| [`10.1145/3649835`](https://doi.org/10.1145/3649835) | `adopt` | [security](../research/security.md) | `Cedar` gates MCP tools, sampling, elicitation, and `ui://` bridge calls. |
| [`2503.18813v2`](https://arxiv.org/abs/2503.18813v2) | `adopt` | [security](../research/security.md) | `CaMeL` backs `TrustRank` taint isolation across remote MCP, ACP, and LSP inputs. |
| [`2111.00169v2`](https://arxiv.org/abs/2111.00169v2) | `threat` | [editor](../research/editor.md) | Drives canonical `srx-proto::unicode` checks across every protocol boundary. |
| [`2403.19708v3`](https://arxiv.org/abs/2403.19708v3) | `adopt` | [decoding](../research/decoding.md) | `CachedAttention` grounds frozen Zone 0 and post-prefix diagnostic/MCP deltas. |
| [`2609.08371v1`](https://arxiv.org/abs/2609.08371v1) | `adopt` | [security](../research/security.md) | Capability handles govern `srx-proxy` OAuth slots and `spawn_piped` confinement. |

## Cross-References

* [Multi-Protocol Live Runtime Design](../design/protocols.md)
* [ADR Index](./README.md)
* [ADR-0006](./0006-transport.md) | [ADR-0015](./0015-plugin.md) | [ADR-0029](./0029-ptc.md) | [ADR-0032](./0032-codemode.md) | [ADR-0034](./0034-rings.md)
* [Proto Spec](../specs/proto.md) | [Compute Spec](../specs/compute.md) | [Agent Spec](../specs/agent.md) | [Sandbox Spec](../specs/sandbox.md)
