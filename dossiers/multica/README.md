# Multica

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-29
* **Version:** `0.0.1`
* **Status:** Active Dossier
* **Standard:** ASD-STE100 Issue 9
* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** `https://github.com/multica-ai/multica` (`62,233` GitHub stars, `8,179` forks, `2,423` open issues, verified `2026-12-29`)
* **Access & License:** Source-available (**Apache-2.0** text plus `# Multica License` addendum blocking hosted or embedded third-party use; `SPDX NOASSERTION`; separate proprietary `server/ee/` and `packages/ee/`)
* **Language / Stack:** **Go** API and local daemon, **PostgreSQL**, **Next.js** web app, **Electron** desktop app, **Expo** iOS app, and optional collab server
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `multica-ai/multica` | SPDX `NOASSERTION` | release `v0.19.0` | stars `62,233` | pushed `2026-12-29` | verified `2026-12-29` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `multica setup`, `login`, `daemon`, `issue`, `doc`, `skill`, `quick-action`, `env`, `mcp`, and `update` commands. |
| **TUI** | None | No native terminal UI. |
| **Desktop GUI** | Full | Electron + `electron-vite` on macOS, Windows, and Linux; built-in daemon, workspace tabs, local voice input, and tray/menu bar monitor. |
| **IDE** | None | External MCP and OAuth 2.1 integration only; no native IDE extension. |
| **Web** | Full | Next.js App Router control plane with Board, List, Table, Gantt, Swimlane, Docs, Chat, Autopilots, and Analytics. |
| **Mobile** | Partial | Standalone iOS Expo/React Native source-build only; no App Store binary, no Android app, no 2FA, and build-time baked API URL. |
| **Tablet** | None | No dedicated tablet layout. |
| **TV** | None | No 10-foot wallboard interface. |

### Hidden Flags, Environment Variables, and Wrappers

* **Profile-isolated daemon dirs:** Default profile uses `~/.multica/`; named and Desktop profiles use `~/.multica/profiles/<name>/` (`desktop-<host>` for Desktop).
* **Daemon reload and mirrors:** `MULTICA_DAEMON_AUTO_RELOAD=0`, `--no-auto-reload`, `MULTICA_RELEASE_API_BASE_URL`, `MULTICA_RELEASE_DOWNLOAD_BASE_URL`, and `MULTICA_DAEMON_AUTO_UPDATE=true` control binary follow and release mirrors.
* **Callbacks and public hosts:** `ALLOW_PRIVATE_CLI_CALLBACK=true`, `--callback-host <host>`, and `MULTICA_ENV_PUBLIC_HOST` expose private LAN callbacks and preview links.
* **Telemetry opt-out:** Self-hosted servers send one daily anonymous snapshot unless `DO_NOT_TRACK=1` is set on the API server.
* **Declared environments:** `.multica/environments.toml` declares `start`, `ready`, `stop`, `url`, `label`, and `ttl` (`1m` to `168h`) with ten ports (`MULTICA_PORT`..`MULTICA_PORT+9`).

---

## Core Concepts and Technical Mechanisms

* **Decoupled runtime model:** Separates Workspace, Issue, Agent, Runtime (computer plus CLI), and Run inside a Go API backed by PostgreSQL, Next.js, Electron, Expo, and an optional collab server.
* **31 external coding CLIs:** Auto-detects 31 installed CLIs (`claude`, `codex`, `cursor-agent`, `copilot`, `opencode`, `agy`, `devin`, `droid`, `amp`, `grok`, `hermes`, and others); Gemini CLI was removed.
* **Workflow step binding:** Binds each run to a workflow step separate from its execution ID; stale status transitions return `409 workflow_step_moved` with instructions to comment instead of mutating state.
* **Squads and `.squad` archives:** Assigns issues to a leader agent that delegates by `@`-mention; exports portable `.squad` ZIPs (`SQUAD.md`, prompts, skills) stripped of env vars, MCP configs, and emails.
* **Issue wakeups and loop breakers:** Stores time, reply, field, PR/CI, and non-blocking sub-issue delivery rules on issues. Deduplicates no-op checks as silent checks and pauses loops at 3 autonomous passes or 12 fires/hour.
* **Autopilots (cron and webhook):** Runs `Create issue` or `Run only` playbooks on 5-field IANA cron schedules (with optional jitter) or HMAC/idempotency-key webhooks filtered by event, action, and dot-path JSON conditions (`*` wildcards).
* **Environments and port leases:** Combines 2-scan debounced TCP listener discovery inside run directories with `.multica/environments.toml` 10-port blocks, foreground process-group reaping, and `MULTICA_*` env-var stripping.
* **Workspace docs and doc-to-issue chips:** Splits `Workspace` and `Only me` visibility, supports optional live co-editing up to `65,536` chars, passage comments, comment-linked version history, and checklist/selection-to-issue chips.
* **Multi-user access and transcript redaction:** Defaults agents to `Only me` (admins cannot widen access), intersects triggerer and owner access on private resources, and strips tool inputs/outputs server-side when `Restrict tool details` is enabled.
* **OAuth 2.1 HTTP MCP and context receipts:** Exposes `/w/<workspace-slug>/mcp` (`RFC 9728`/`8414`/`7591`, PKCE `S256`) with 14 curated `mcp:read`/`mcp:write` tools, plus pre-launch skill delivery `Context receipt` logs and saved `Quick Actions`.
* **Daemon lifecycle and steering:** Follows replaced binaries in place on Linux after active runs drain, re-probes upgraded third-party CLIs without restart, switches queued runs between agents, and steers active runs across 10+ CLIs.
* **Source-available license addendum:** Pairs `Apache-2.0` text with `# Multica License` restrictions (`NOASSERTION`) plus separate proprietary `server/ee/` and `packages/ee/` directories.

```mermaid
flowchart LR
    Clients["Web / Electron / iOS / CLI"] --> Api["Go API + Collab (v0.19.0)"]
    Api --> Db["PostgreSQL (Issues, Docs, Wakeups, OAuth 2.1)"]
    Api --> Daemon["multica daemon (Profiles + Auto-Reload)"]
    Daemon --> Clis["31 External CLIs (Unsandboxed Host User)"]
    Clis --> Env["Declared .multica/environments.toml (10-Port Blocks)"]
```

---

## Release Notes and Feature Evolution

* **`v0.19.0` (`pushed 2026-12-29`, `62,233` stars, `8,179` forks, `2,423` open issues):** Adds Desktop (Electron with built-in daemon, workspace tabs, local voice input, menu bar/tray monitor), source-built Expo iOS client, Squads + `.squad` export/import, Workflows (`409 workflow_step_moved`), Issue Wakeups with silent checks and loop breakers, Autopilots with dot-path webhook filters, `.multica/environments.toml`, Workspace Docs co-editing, `Restrict tool details`, Quick Actions, OAuth 2.1 HTTP MCP (14 tools), and 31-CLI support.
* **`v0.17.0`–`v0.18.0` (`2026-12-18` to `2026-12-28`):** Established Go control-plane setup (`--remote` PKCE flow), daemon worker discovery, compounding skills, and iterative provider/workflow polish.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Command / Path | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Cloud / self-host setup** | `multica setup`, `multica setup self-host` | Saves server profile and starts daemon | Local-first `srxd` (`AirgapLocal` default) |
| **Headless remote auth** | `multica login --remote`, `--token` | PKCE 5-min one-time code or 90-day `mul_` PAT | `srx-net` passkey / `iroh` pairing |
| **Daemon profile & reload** | `~/.multica/profiles/<name>/`, `MULTICA_DAEMON_AUTO_RELOAD` | Isolated dir; waits for active runs | Profile dirs (`FF-013`) + graceful drain-restart |
| **Autostart registration** | `multica daemon autostart enable` | Opt-in LaunchAgent, systemd user unit, Run key | Opt-in OS service hook in `srx` |
| **Declared environments** | `.multica/environments.toml` | `start`, `ready`, `stop`, `ttl`, 10-port block | `.srx/tasks.toml` (`FF-152`, `TrustedRepoHead`) |
| **Workspace docs & MCP** | `multica doc`, `/w/<slug>/mcp` | `Workspace` / `Only me`; OAuth 2.1 14 tools | Outliner File Graphs + `srx-relay` `/w/<uuid>/mcp` |
| **Quick actions & skills** | `multica quick-action`, `multica skill` | `--dry-run`; `SKILL.md` (`1 MiB` max) | `Cmd+K` / `/` Quick Actions + `plugin.toml` |

---

## Developer Workflow Analysis

1. **Connect runtime:** Developer installs Desktop (bundled daemon) or runs `multica setup` and `multica daemon start` over SSH (`--remote`).
2. **Assign work and automate:** Developer assigns an issue to an agent or Squad, sets workflow column handoffs, adds Issue Wakeups, or configures cron/webhook Autopilots.
3. **Inspect, steer, and preview:** Developer checks `Context receipt` and live transcripts, steers active runs or switches queued agents, and opens detected or declared `.multica/environments.toml` preview ports.
4. **Review and promote:** Agent posts a comment and PR link and moves the issue to `in_review`; humans review externally on GitHub because Multica includes no in-app diff viewer or task terminal.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** `62,233` GitHub stars, `8,179` forks, `2,423` open issues, `31` supported agent CLIs (`multica-ai/multica`, `v0.19.0`, pushed `2026-12-29`).
* **Runtime footprint:** Go server + PostgreSQL + Electron desktop + Next.js web + optional collab server + polling daemon. Exact idle RSS versus `<50 MB` `srxd` and `<15 MB` `srx-pty` remains `Unmeasured` inside Sharbh CI.

---

## Security Posture, CVEs, and User Pain Points

* **Unsandboxed host execution:** Official docs state the security boundary is the daemon OS user. Runs execute with `--permission-mode bypassPermissions` (Claude Code) and `danger-full-access` (Codex) and inherit real `$HOME` (exposing SSH keys and cloud credentials). Upstream removed Linux `workspace-write` sandboxing because partial write-only sandboxes broke host CLIs without blocking credential exfiltration.
* **License and proprietary split:** Custom `# Multica License` addendum (`NOASSERTION`) blocks third-party hosted or embedded use; `server/ee/` and `packages/ee/` carry separate proprietary terms.
* **Installer and telemetry posture:** Docs promote `curl | bash` and `irm | iex` installers outside signed SBOM checks; self-hosted servers send daily anonymous telemetry unless `DO_NOT_TRACK=1`.
* **Skill and prompt-injection hazard:** Imported skills from GitHub, ClawHub, or Skills.sh lack `TrustRank` provenance or deterministic verification gates before team-wide reuse.
* **Mobile auth gap:** Source-built iOS app does not support 2FA yet and bakes API URLs at build time.

---

## Architectural Trade-offs and Limitations

* **No local-first offline execution:** Core collaboration, wakeups, Docs, and step fencing require a central Go + PostgreSQL service.
* **No workbench or local merge queue:** Explicitly excludes in-app diff viewers, per-task terminals, and local merge queues (`Refinery`).
* **License incompatibility:** `# Multica License` (`NOASSERTION`) and `ee/` code forbid copying code, prompts, templates, or schemas into `Apache-2.0` Sharbh.
* **Heavy client stack:** Electron desktop and Expo iOS carry higher memory overhead than Sharbh's native Rust `gpui` desktop and thin C-ABI mobile core.

---

## SWOT Analysis

* **Strengths:** Polished team workflow model (`workflow_step_moved` fencing, silent-check wakeups, loop breakers, `.squad` portability, OAuth 2.1 14-tool MCP, 10-port env blocks, `Restrict tool details`, 31-CLI reach, and `62,233` stars at `v0.19.0`).
* **Weaknesses:** Explicitly unsandboxed daemon execution (`bypassPermissions`, raw `$HOME`), SPDX `NOASSERTION` `# Multica License` + `ee/` split, mandatory Go/PostgreSQL server, Electron/Expo footprint, no in-app diff/PTY, and `curl | bash` installers.
* **Opportunities:** Clean-room `Apache-2.0` layered parity delivers Sharbh's missing ergonomics (step fencing, silent-check wakeups, 10-port leases, `Context Receipts`, dual-principal `Scoped Detail Blobs`, OAuth 2.1 edge MCP) atop `Cedar`, `srx-proxy`, `Tier1MicroVm`, and `srx-kernel.db`.
* **Threats:** Unsandboxed host CLIs expose developer credentials, unverified skill imports spread poisoned instructions, and upstream `v0.19.0` velocity keeps pulling teams toward central SaaS lock-in.

---

## Competitive Positioning and TCO

| Dimension | Multica (`v0.19.0`) | Sharbh (`Apache-2.0`, `srxd` + `srx-kernel`) |
| --- | --- | --- |
| Primary license | `Apache-2.0` + `# Multica License` (`NOASSERTION`) + `ee/` | Sole clean-room `Apache-2.0` (`ADR-0019`) |
| Idle footprint | Go + Postgres + Electron + daemon (`Unmeasured`) | `srxd` `<50 MB` idle; `srx-pty` `<15 MB` base |
| Sync and offline | Central PostgreSQL server required | Local-first SQLite + Git COBs; opt-in `srx-cluster` fence |
| OS confinement | None (daemon OS user, raw `$HOME`, `bypassPermissions`) | `Cedar` + `srx-proxy` + `Tier1MicroVm`/`Tier2OsSandbox` |
| Skill provenance | Unverified GitHub/ClawHub/Skills.sh imports | `srx-dream` + `TrustRank` + `VerifyLane::Lane0` |
| Workbench reach | Web + Electron + partial iOS (no diff/PTY/TUI/TV) | All 6 native surfaces incl. TUI, diff, PTY, and TV |

* **Compliance and ops TCO:** Sole `Apache-2.0` removes custom-addendum legal review; local-first storage eliminates mandatory PostgreSQL/Docker ops for solo and air-gapped teams.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Engineering manager / team lead:** Wants shared boards, step-fenced agent handoffs, wakeup/autopilot rules, and cost telemetry across teammates.
* **Security / compliance engineer:** Needs `Apache-2.0` tooling without `# Multica License` addenda, `curl | bash` scripts, or raw-`$HOME` unsandboxed CLIs.
* **Solo / air-gapped developer:** Wants local-first tasks, persistent PTYs, in-app diffs, and zero-noise `ThreadFirst` defaults without running Docker or PostgreSQL.
* **Switching costs:** Low for local workflows; clean-room `plugin.toml` presets, `.srx/tasks.toml` environments, and optional `srx-cluster` fences replace Multica without SaaS lock-in.

---

## STRIDE Threat Model

| Category | Risk in Multica (`v0.19.0`) | Mitigation in Sharbh (`design/multica.md`) |
| :--- | :--- | :--- |
| **Spoofing** | Stolen 90-day `mul_` PAT or slug-rename confusion | `iroh` peer identity; `workspace_id` UUIDv7-locked OAuth 2.1 |
| **Tampering** | Poisoned imported skill or stale-step overwrite | `TrustRank` + `VerifyLane::Lane0`; `Step Fence` `CobOp` guards |
| **Repudiation** | Flat `daemon.log` lacks cryptographic integrity | Append-only `srx-audit.db` (`Context Receipts` `ext_jcs`) |
| **Information Disclosure** | Raw `$HOME` reads or leaked tool payloads | `srx-proxy` + allowlist env + `Cedar` `Scoped Detail Blobs` |
| **Denial of Service** | Wakeup storms, webhook floods, or RFC 7591 DCR DoS | Zero-token `Silent Check`, `<= 20/hr` cap, HMAC pre-check, DCR gate |
| **Elevation of Privilege** | `bypassPermissions` / `danger-full-access` on host UID | `Cedar` + `Tier1MicroVm` / `Tier2OsSandbox` + `ByoOAuthEscrow` |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Effect | Severity | Detection | Mitigation |
| :--- | :--- | :--- | :--- | :--- |
| Unsandboxed CLI leaks host secrets | SSH/cloud credential breach | Critical | `srx-proxy` / `K-INV-12` audit | Confined synthetic `$HOME` + allowlist env |
| License addendum contaminates core | `Apache-2.0` allowlist breach | High | SPDX `NOASSERTION` scan | Strict clean-room study; zero copy |
| Poisoned skill spreads across fleet | Repeated flawed agent actions | High | `TrustRank` / `Lane0` gate fail | Require verification before promotion |
| Wakeup or cron loop burns budget | Token/USD exhaustion | High | `wakeup_triage` / `audit_events` | Zero-token `Silent Check` + `<= 20/hr` cap |
| Central PostgreSQL server offline | Board, docs, and runs stall | Medium | Network timeout | Local-first `srx-kernel.db` + Git COBs |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | 3–30 person engineering teams coordinating multiple local coding CLIs through a shared board and run history. |
| **Positioning & Messaging** | Markets a "team workspace for coding agents" (`v0.19.0`, `62,233` stars) turning 31 installed CLIs into assignable teammates. |
| **Distribution & Acquisition Channels** | GitHub (`multica-ai/multica`), Multica Cloud, Electron downloads, self-host Docker images, Homebrew, and `curl | bash` scripts. |
| **Pricing, Packaging & Monetization** | Source-available Go/Next.js stack (`NOASSERTION`) plus proprietary `ee/` directories and Multica Cloud; cloud pricing stays `Undisclosed`. |
| **Sales Motion & Adoption Loop** | PLG onboarding: install Desktop or run `multica setup`, connect a runtime, create an agent, assign an issue, and save skills. |
| **Ecosystem, Partnerships & Moats** | Lock-in via workspace boards, 31-CLI detection, `.squad` packs, Slack/Lark/GitHub bots, and OAuth 2.1 MCP clients. |
| **Retention, Expansion & Risks** | Retains teams via shared history and workflows; unsandboxed host execution, `# Multica License`, and server-first lock-in hinder enterprise adoption. |

### Sharbh Counter-GTM Playbook

* **Displacement wedge & target trigger:** Target security-conscious teams blocked by Multica's unsandboxed daemon (`bypassPermissions` on raw `$HOME`) or `# Multica License` (`NOASSERTION`).
* **Migration & proof-of-value motion:** Deliver step fencing, silent-check wakeups, 10-port env leases, `Context Receipts`, and Workspace Docs atop local-first `Apache-2.0` `srxd` (`<50 MB`) and `srx-pty` (`<15 MB`) with `Cedar` + `srx-proxy` confinement.
* **Counter-messaging:** A board without a sandbox exposes every developer laptop key; Sharbh ships signed `Apache-2.0` binaries, confined execution, offline-first Git COBs, and all 6 native surfaces.

---

## How Sharbh Surpasses or Uses This

### What Makes Multica Effective Today

* Clear separation of Workspace, Issue, Agent, Runtime, and Run with `workflow_step_moved` fencing.
* Practical orchestration ergonomics: silent-check wakeups, loop breakers, 10-port `.multica/environments.toml` blocks, `Context receipt` logs, queued-run switching, and 14-tool OAuth 2.1 MCP.
* Broad 31-CLI reach (`62,233` stars, `v0.19.0`) across Web, Electron Desktop, and source-built iOS.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Sole `Apache-2.0` clean-room runtime:** Delivers layered workflow parity inside `44` frozen Track A Rust crates with zero custom license addenda ([ADR-0019](../../adr/0019-licensing.md)).
* **Real OS and egress confinement:** Replaces Multica's unsandboxed daemon user with `Cedar`, `srx-proxy`, `Tier1MicroVm`/`Tier2OsSandbox`, allowlist env scrubbing, and `Scoped Detail Blobs` ([design/multica.md](../../design/multica.md)).
* **Local-first with optional fence intermediary:** Runs solo and air-gapped on `srx-kernel.db` (`<50 MB` `srxd`, `<15 MB` `srx-pty`) and Git COBs, adding opt-in `srx-cluster` fencing only when teams need it.
* **Six-surface native workbench:** Unifies persistent PTYs, in-app diffs, `Refinery` merge queue, TUI, `gpui` Desktop, Web, Mobile, Tablet, and read-only TV.

### Structural Weaknesses Sharbh Refuses to Inherit

* Unsandboxed host-user execution (`bypassPermissions`, `danger-full-access`, raw `$HOME` access).
* `# Multica License` addendum (`NOASSERTION`), proprietary `ee/` split, and `curl | bash` installers.
* Mandatory central PostgreSQL server, unverified skill imports, and missing in-app diff/terminal workbench.
* Clean-room boundary: Sharbh copies zero source code, prompts, templates, or schemas from Multica.

---

## Primary Sources

* [multica-ai/multica GitHub Repository](https://github.com/multica-ai/multica)
* [Multica Releases (`v0.19.0`)](https://github.com/multica-ai/multica/releases)
* [Multica Security Model Docs](https://github.com/multica-ai/multica/blob/main/apps/docs/content/docs/security-model.mdx)
* [Multica Architecture Docs](https://github.com/multica-ai/multica/blob/main/apps/docs/content/docs/developers/architecture.mdx)
* [Multica CLI and Daemon Guide](https://github.com/multica-ai/multica/blob/main/CLI_AND_DAEMON.md)

---

## Cross-References

* [Multica Clean-Room Parity Design](../../design/multica.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 2)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Dossier Catalog Index](../README.md)
