# Pydantic AI

* **Category:** Section 8B. Rust Agent SDKs & Cross-Language Frameworks
* **Source / Distribution:** [pydantic/pydantic-ai](https://github.com/pydantic/pydantic-ai) *(`pydantic.dev/pydantic-ai`)*
* **Access & License:** Open-source permissive, **`MIT`** (`LICENSE` verified)
* **Language / Stack:** **Python** typed agent SDK, Harness capabilities, and Pax TUI (`pydantic_ai_slim/`, `pydantic_evals/`, `pydantic_graph/`, `clai/`, `src/`, `agent_docs/`, `docs/`, `examples/`, `scripts/`, `tests/`, `pyproject.toml`, `uv.lock`, `SECURITY.md`, `THREAT_MODEL.md`, `CITATION.cff`, `PLAN.md`, `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, `.gemini/`, `.macroscope/`, `LICENSE`)
* **Sharbh Verdict:** **Supersede**
* **Source Entry:** **Pydantic AI** (`pydantic/pydantic-ai`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `pydantic/pydantic-ai` | SPDX `MIT` | release `v2.84.0` | stars `21,959` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `agent.to_cli_sync()`, `pydantic-ai-pax` (`pax`), and `clai/` terminal runners. |
| **TUI** | Partial | `pydantic-ai-pax` (Pax, formerly CLAI 2) ships beta coding-agent TUI outside security scope until `1.0`. |
| **Desktop GUI** | None | No bundled desktop app; ships UI adapters for custom web frontends. |
| **IDE** | Partial | Ships coding-agent skills docs plus `.agents/`, `.claude/`, `.gemini/`, and `.macroscope/`. |
| **Web** | Partial | Provides UI adapters and a local unauthenticated web interface (`docs/web.md`). |
| **Mobile** | None | Backend Python SDK; no native mobile app. |
| **Tablet** | None | No tablet app. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `21,959` stars, `3,611` forks, and `2,600` open issues on `pydantic/pydantic-ai` (created `2024-06-21`, default branch `main`).
* **Verified rapid releases:** `v2.84.0` (`2026-12-22`), `v2.83.0` (`2026-12-19`), `v2.82.0` (`2026-12-16`), `v2.81.0` (`2026-12-11`), and `v2.80.0` (`2026-12-08`), plus pre-release `clai2-bleeding` (`2026-10-06`).
* **Environment & package extras:** `uv add pydantic-ai "pydantic-ai-harness[coder]"`, `pydantic-ai[temporal]`, `pydantic-ai[openai-realtime]`, `uv tool install pydantic-ai-pax`, `PLAYWRIGHT_DISABLE_SERVICE_WORKER_NETWORK`.
* **Companion Pydantic stack:** Links `pydantic_evals`, `pydantic_graph`, `genai-prices`, `Monty` (sandboxed Python interpreter), commercial `Pydantic Logfire`, and `Pydantic AI Gateway`.

---

## Core Concepts and Technical Mechanisms

* **Type-safe agent loop (`pydantic_ai_slim/`, `Agent`):** Pairs typed `deps_type` injection via `RunContext` with Pydantic `BaseModel` `output_type` validation, automatic retries, and string-swappable providers plus `model-fallback`.
* **Function tools and test doubles (`@agent.tool`, `@agent.tool_plain`, `TestModel`):** Derives tool schemas from Python type hints and docstrings while offering a key-free `'test'` model for unit tests.
* **Pydantic AI Harness (`pydantic-ai-harness[coder]`):** Composes reusable capabilities (`Coder`, `FileSystem`, `Shell`, `RepoContext`, `SubAgents`, `ClearToolResults`, `ToolOutputLimits`, `RepairToolArguments`, `WebSearch`, `WebFetch`, `Advisor`, `MCP`).
* **Pluggable workspace backends:** Separates agent logic from `LocalWorkspace`, `DockerContainer`, `E2BSandbox`, `ModalSandbox`, Daytona, and Render execution targets.
* **Pax coding TUI (`clai/`, `pydantic-ai-pax`):** Runs `Coder` (or custom `--agent`) interactively in the terminal; remains explicitly beta (`clai2-bleeding`).
* **Durable execution engines (`TemporalDurability`, `StepPersistence`):** Wraps model and tool calls inside `PydanticAIWorkflow` for Temporal, DBOS, Prefect, Restate, AWS Lambda, Airflow, Absurd, `pgtask`, and Azure Durable Task.
* **Realtime voice sessions (`agent.realtime`, `FishAudioAgentsRealtimeModel`):** Reuses identical `MCP` and tool capabilities over live WebRTC voice streams with session audio/image caps.
* **Evaluation and graph packages (`pydantic_evals`, `pydantic_graph`):** Grades final outputs and tool-call trajectories on datasets or live traffic and expresses multi-step typed graph control flow.
* **SSRF & browser egress guards (`pydantic_ai_slim/pydantic_ai/_ssrf.py`, `EgressPolicy`):** Enforces `safe_download` (`50 MiB` default cap) and 3-layer `PlaywrightBrowser`/`CDPBrowser` egress checks across HTTP and WebSocket redirects.
* **Client-history sanitization (`sanitize_messages`, `manage_message_history='server'`):** Strips reserved `__pydantic_ai__` metadata and provider state from client-submitted history across UI adapters.
* **Why Sharbh supersedes it:** Sharbh replaces the CPython runtime (`2,600` open issues, JSON validation retry loops, commercial Logfire/Gateway funnel, advisory-only local filters) with pure-Rust `Apache-2.0` `srx-agent`, single-pass `llguidance` decoding in `srx-llm`, embedded SQLite durability in `srx-kernel`, `srx-voice`, and OS-enforced `Cedar`/`Landlock`/`nvx` sandboxes (`ADR-0006`, `ADR-0008`).

```mermaid
flowchart LR
    Client["UI Adapter / CLI (pax) / Realtime"] --> App["Host App (Auth & History)"]
    App --> Agent["Pydantic AI Agent (v2.84.0)"]
    Agent --> Caps["Harness Capabilities (Coder / MCP)"]
    Caps --> WS["Workspace / EgressPolicy / safe_download"]
    Agent --> Durable["Temporal / DBOS / StepPersistence"]
    Sharbh["Sharbh Core (srx-agent + srx-llm + srx-kernel)"] --> OS["Cedar + Landlock / nvx Sandboxes"]
```

---

## Release Notes and Feature Evolution

* **`v2.84.0` (`2026-12-22`, pushed `2026-12-27`, `21,959` stars, `MIT`):** Very high release velocity — five minor versions (`v2.80.0` to `v2.84.0`) shipped in just `14` days (`2026-12-08` to `2026-12-22`).
* **Strong Python ecosystem gravity (`3,611` forks, `2,600` open issues):** Broad community adoption driven by Pydantic v2 familiarity and `100%` coverage badge positioning.
* **Explicit Pax beta status:** `pydantic-ai-pax` (`clai2-bleeding`, `2026-10-06`) remains excluded from formal security-advisory scope until `1.0`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `pyproject.toml`, `uv.lock`, `Agent(...)` constructor arguments, `capabilities=[...]`, `EgressPolicy`, `manage_message_history='server'`, and `uvx logfire-cli wizard --task pydantic-ai`.
* **Security scope (`THREAT_MODEL.md`):** Host applications own auth, CSRF, CORS, tenant identity, and secret scoping; local web UI has no authentication; `LocalWorkspace`, `WindowsWorkspace`, `BubblewrappedWorkspace`, `ToolCallJudge`, `ApprovalReviewer`, `Permissions`, and `PlanMode` are explicitly not security boundaries.
* **Keybindings:** Terminal/CLI chat inputs in `pax` and `agent.to_cli_sync()`; Python API otherwise.

---

## Developer Workflow Analysis

1. **Prototype typed agent:** Define `BaseModel` `output_type`, `deps_type`, and `@agent.tool` functions using `TestModel` without API keys.
2. **Attach Harness capabilities:** Compose `LocalWorkspace` or cloud sandbox with `Coder`, `MCP`, `WebSearch`, and `Advisor`.
3. **Wire observability & evals:** Export OpenTelemetry spans (often into `Pydantic Logfire`) and run `pydantic_evals` trajectory checks.
4. **Add durability:** Attach `TemporalDurability`, DBOS, Prefect, or `StepPersistence` before deploying long-running queues.
5. **Audit boundaries:** Verify SSRF, browser egress, and host-app authorization assumptions against `THREAT_MODEL.md`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `21,959` stars, `3,611` forks, and `2,600` open issues on `pydantic/pydantic-ai` (`MIT`).
* **Codebase mix:** `Python 87.3 MB`, `TypeScript 418 KB`, `PLpgSQL 91 KB`, `CSS 78 KB`, `Shell 76 KB`, `JavaScript 52 KB`.
* **Structured-output retry overhead & CPython RSS:** `Unmeasured` inside the Sharbh benchmark harness (Sharbh enforces `<= 180 MiB` PSS whole-ADE budget).

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `THREAT_MODEL.md`, and NVD for current CVEs (no CVEs invented).
* **Exemplary candor on non-boundaries (`THREAT_MODEL.md`):** Explicitly warns that `ToolCallJudge`, `ApprovalReviewer`, `Permissions`, `PlanMode`, shell filters, and local workspace path checks are not security boundaries, and excludes beta `pydantic-ai-pax` from CVE scope until `1.0`.
* **Open tracking risks:** Cites open issues `#6452` (approval provenance), `#9706` (provider-native domain lists), `#13698` (`chrome://` navigation), and `#14329` (unauthenticated `127.0.0.1` Chrome DevTools port reachable by local processes).
* **High issue backlog & rapid churn:** `2,600` open issues and multiple minor versions per week challenge enterprise pinning.

---

## Architectural Trade-offs and Limitations

* **Python ergonomics vs. runtime safety:** Delivers rapid typed Python prototyping, yet lacks Rust memory safety, native single-binary deployment, and low idle RSS.
* **Retry-on-validation vs. constrained decoding:** Re-prompting models on Pydantic schema errors spends extra tokens and latency compared with single-pass `llguidance` grammar enforcement in `srx-llm`.
* **Commercial stack gravity:** `MIT` SDK sits at the top of a funnel toward paid `Pydantic Logfire` and `Pydantic AI Gateway` services.

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Dominant **`MIT`** Python AI SDK (`21,959` stars, `3,611` forks). | Huge `2,600`-issue backlog and rapid `v2.80`–`v2.84` churn. |
| Deep `THREAT_MODEL.md`, durable exec, voice, evals, and Harness. | Local workspace filters are advisory; Pax beta lacks CVE scope. |

| Opportunities | Threats |
| :--- | :--- |
| Standardizes typed Python agent backends for FastAPI shops. | Heavy competition (`OpenAI Agents SDK`, `ADK`, `LangGraph`). |
| `Monty` sandboxed Python explores safer code-mode loops. | Teams seek lighter native Rust runtimes with OS sandboxes. |

* **Strategic takeaway:** Study Pydantic AI's capability composition and remarkably candid `THREAT_MODEL.md`, while **`Supersede`**ing its Python SDK/TUI stack with pure-Rust `Apache-2.0` `srx-agent`, `srx-llm`, `srx-kernel`, and `srx-voice`.

---

## Competitive Positioning and TCO

| Dimension | Pydantic AI (`v2.84.0`) | Pydantic Deep Agents | Instructor | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`MIT`** | **`MIT`** | **`MIT`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Supersede`** | **`Supersede`** | **`Supersede`** | Core platform |
| Implementation lang | Python (+ TS) | Python + `uv` TUI | Python | Pure Rust (`srx-agent`/`srx-llm`) |
| Schema enforcement | Validation + retries | Pydantic retries | Pydantic retries | Single-pass `llguidance` |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`MIT`** SDK license; production teams pay provider token spend (incl. retry overhead), durable engine hosting (`Temporal`/DBOS), and optional `Pydantic Logfire` / `Gateway` tiers.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Developer:** Wants end-to-end typed Python agents, structured `output_type` guarantees, and zero-key `TestModel` tests inside familiar FastAPI/Pydantic repos.
* **Platform engineer:** Wants swappable model providers, OpenTelemetry instrumentation, and `Temporal`/`DBOS`/`Prefect` durable execution wrappers.
* **Security operator:** Wants exact clarity on what `THREAT_MODEL.md` treats as an enforced boundary (`safe_download`, `EgressPolicy`) versus advisory filters (`LocalWorkspace`, `PlanMode`).
* **Switching costs and lock-in:** Moderate — core `Agent` specs stay clean Python, yet deep adoption of `Logfire`, `pydantic_evals`, and `TemporalDurability` raises migration effort.

---

## STRIDE Threat Model

| Category | Risk in Pydantic AI (`v2.84.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Client history fakes tool/approval provenance (`#6452`) | Require signed kernel receipts and server state |
| **Tampering** | Prompt injection bypasses advisory `ToolCallJudge` | Enforce `Cedar` policy and `TrustRank` outside LLM |
| **Repudiation** | Missing record of local `pax` or CLI mutations | Append tamper-evident receipts in `srx-verify` |
| **Information Disclosure** | Local process hits unauth `127.0.0.1` CDP (`#14329`) | Isolate browser/CDP inside sandboxed namespaces |
| **Denial of Service** | Super-linear input or retry storms exhaust budget | Single-pass `llguidance` + admission broker caps |
| **Elevation of Privilege** | Shell/file checks in `LocalWorkspace` bypassed | Enforce OS `Landlock`, Seatbelt, or `nvx` microVMs |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Advisory filter treated as sandbox | High | High | Host file/command escape | `THREAT_MODEL.md` audit | Move execution into OS sandbox or microVM |
| Unauth loopback CDP takeover (`#14329`) | High | Low | Full browser tab control | Local port audit | Isolate browser network namespace |
| Weekly minor upgrade breakage | Medium | High | Pipeline/eval drift | `uv.lock` CI regression | Pin `v2.84.0` and run `TestModel` suite |
| Schema retry token blowup | Medium | Medium | Latency and cost spike | OTel token-usage alert | Cap retries or use grammar-constrained decoding |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Python backend, FastAPI, and AI engineering teams shipping production LLM apps. |
| **Positioning & Messaging** | Markets "How Python does AI" — typed end to end (`pydantic.dev/pydantic-ai`). |
| **Distribution & Acquisition Channels** | Distributed via PyPI, `uv`, `pydantic/pydantic-ai` (`21,959` stars), and coding-agent skills. |
| **Pricing, Packaging & Monetization** | Free **`MIT`** SDK (`$0`); monetizes `Pydantic Logfire` and `Pydantic AI Gateway`. |
| **Sales Motion & Adoption Loop** | Zero-key `TestModel` and Pydantic v2 ubiquity convert Python devs into Logfire users. |
| **Ecosystem, Partnerships & Moats** | `3,611` forks, `pydantic_evals`, `pydantic_graph`, `genai-prices`, and `Monty`. |
| **Retention, Expansion & Risks** | `2,600` open issues and rapid weekly churn test large-org maintenance tolerance. |

### Sharbh Counter-GTM Playbook

* **Zero Python runtime dependency:** Keep Sharbh's core ADE pure Rust (`Apache-2.0`, `ADR-0006`) without CPython or `uv`.
* **OS-enforced boundaries over advisory filters:** Replace non-boundary `Permissions`/`LocalWorkspace` checks with `Cedar`, `Landlock`, and `nvx` microVMs.
* **Single-pass schemas & local durability:** Pair `llguidance` decoding (`srx-llm`) and embedded SQLite checkpoints (`srx-kernel`) without mandatory `Temporal` clusters or paid observability SaaS.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Pydantic AI Effective Today

* Leads typed Python agent development (`21,959` stars, `3,611` forks, `v2.84.0`) with composable Harness capabilities, `Temporal`/`DBOS` durability, realtime voice, and a notably honest `THREAT_MODEL.md`.

### 2. How Sharbh Outperforms or Uses It

* **Pure-Rust native core (`srx-agent`, `srx-llm`, `srx-kernel`, `srx-voice`):** Replaces CPython overhead, validation retry loops, and `Logfire`/`Gateway` funnel gravity with `Apache-2.0` single-pass `llguidance` decoding, embedded SQLite checkpoints, and local voice (`ADR-0006`).
* **Real isolation boundaries (`Cedar`, `TrustRank`, `Landlock`, `nvx`):** Converts advisory concepts (`Permissions`, `ToolCallJudge`, `LocalWorkspace`) into kernel- and policy-enforced barriers (`ADR-0008`).
* **Promoted standalone dossier:** Graduates `pydantic/pydantic-ai` from the grouped `cross-lang-agent-sdks` dossier into full 18-section tracking.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Requiring Python, `uv`, or external `Temporal` clusters inside the local ADE control loop.
* Presenting advisory LLM judges or user-space path filters as security boundaries.
* Exposing unauthenticated loopback Chrome DevTools ports to co-located local processes (`#14329`).

---

## Primary Sources

* [pydantic/pydantic-ai Repository (MIT)](https://github.com/pydantic/pydantic-ai)
* [Pydantic AI Official Documentation](https://pydantic.dev/pydantic-ai)
* [Pydantic AI `v2.84.0` Release Notes](https://github.com/pydantic/pydantic-ai/releases/tag/v2.84.0)
* [Pydantic AI `LICENSE` (MIT)](https://github.com/pydantic/pydantic-ai/blob/main/LICENSE)
* [Pydantic AI `THREAT_MODEL.md`](https://github.com/pydantic/pydantic-ai/blob/main/THREAT_MODEL.md)

---

## Cross-References

* [Cross-Language Agent SDKs Dossier](../cross-lang-agent-sdks/README.md)
* [Pydantic Deep Agents Dossier](../pydantic-deepagents/README.md)
* [Instructor Dossier](../instructor/README.md)
* [mcp-agent Dossier](../mcp-agent/README.md)
* [Temporal Dossier](../temporal/README.md)
* [LlamaIndex Dossier](../llama-index/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 8B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
