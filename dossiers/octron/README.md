# Octron

* **Category:** Section 2. Multi-Agent Orchestrators & Worktree Control Planes
* **Source / Distribution:** [octron.ai](https://www.octron.ai) (Quattrobit Inc.; public issues and release notes at [Quattrobit-io/octron](https://github.com/Quattrobit-io/octron))
* **Access & License:** **Proprietary / Closed-Source** (all rights reserved; GitHub repo holds issues and release notes only)
* **Language / Stack:** Desktop and daemon stack `Undisclosed`; public protocol uses JSON frames with a length prefix; plugins use the open `plugin.json` form `1.1.0`
* **Sharbh Verdict:** **Supersede**
<!-- srx:research:start -->
* **Verified Snapshot:** repo `Quattrobit-io/octron` | license `Proprietary` | release `v0.2.36` | stars `13` | pushed `2026-12-28` | verified `2026-12-28` (`github-api`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | `octron`, `octron run`, `octron connect`, `octron login`, and `octron plugin` ship with the desktop app. |
| **TUI** | None | No standalone SSH multiplexer. The CLI prints one answer or JSON events. |
| **Desktop GUI** | Native | macOS Apple silicon on macOS 15 or later. Windows 11 and Ubuntu 24.04 stay in beta. UI toolkit is `Undisclosed`. |
| **IDE** | None | File cards, diffs, and a preview browser ship. No LSP editor is documented. |
| **Web** | Account pages | The public site covers download, price, docs, and status. No browser ADE client is documented. |
| **Mobile** | Partial | Release notes describe phone control of chats and approvals. The download page still says the apps are not yet available. |
| **Tablet** | None | No dedicated tablet layout is documented. |
| **TV** | None | No 10-foot wallboard is documented. |

### Hidden Flags, Environment Variables, and Wrappers

* **Install commands:** macOS and Linux use `curl -fsSL https://octron.ai/install.sh | sh`. Windows uses `irm https://octron.ai/install.ps1 | iex`.
* **Daemon path:** A remote Spire uses `ssh SERVER .local/share/octron/runtime/current/octron-daemon connect`.
* **Headless run:** `octron run`, alias `octron -p`, prints one answer. Exit codes are `0`, `1`, `2`, and `3`.
* **Permission modes:** `--permission-mode` accepts `dont_ask`, `accept_edits`, `ask`, `plan`, and `bypass`.
* **Plugin variables:** `PLUGIN_ROOT` and `PLUGIN_DATA` expand in hook and MCP `args`, `env`, and `cwd`.
* **Account gate:** The homepage says "Create your account to download Octron." `octron login` is required before `octron run`.

---

## Core Concepts and Technical Mechanisms

* **Spire and Host Runtime:** A Spire is a computer or server on the account. The Host Runtime on that Spire owns files, terminals, agents, and local credentials.
* **Account service:** Quattrobit keeps identity, entitlements, and Spire references. The account service is not general storage for project files.
* **Agent roster:** The desktop UI shows Maya 1.0 plus Claude Code, Codex, Grok Build, Copilot, and Antigravity. A coordinator can assign workers.
* **Built-in browser:** Each chat can open a browser that keeps sign-ins between launches. Version `0.2.36` syncs browser state across computers.
* **Groups:** The price page lists Groups with other people and their agents on the Max plan. Terms describe invite discounts and bonus Credits.
* **Plugin folder:** `plugin.json` follows `https://agent-plugins.org/schemas/1.1.0/plugin.schema.json`. Parts live in `skills/`, `commands/`, `agents/`, `hooks.json`, and `mcp.json`.
* **Consent card:** `octron plugin add` prints hosts, programs, and secret variable names. Nothing from the plugin runs before `y`.
* **Plugin process boundary:** The docs say a plugin program "can do everything you can, and nothing here holds it in."
* **Cross-agent hooks:** `tool_profile` names `shell`, `file.read`, `file.modify`, `web.fetch`, and `web.search`. A hook cannot grant a permission.
* **MCP servers:** `mcp.json` starts `stdio` or calls `streamable-http` and `sse`. Tool names look like `mcp__plugin_shop-database_orders__list_orders`.
* **Script client:** `octron connect` speaks UTF-8 JSON with a length prefix. Each frame is at most `16,384` bytes. `runtime.ping` must arrive about every `10` seconds.
* **Program identity:** `chat.program` names the caller. A program that an agent starts cannot approve, and a wider `permission_mode` returns `origin_refused`.
* **Credits:** Desktop stays free. Maya 1.0 spends Credits. `100` Credits equal `$1`. Lite, Pro, and Max are `$20`, `$50`, and `$100` per month.

```mermaid
flowchart LR
    Desk["Desktop / octron CLI"] --> Acct["Octron account service"]
    Desk --> Spire["User Spire and Host Runtime"]
    Spire --> Agents["Maya 1.0 and local CLIs"]
    Spire --> Plug["Plugins: skills, hooks, MCP"]
    Phone["Phone client, not shipped"] --> Acct
    Acct --> Spire
```

---

## Release Notes and Feature Evolution

* **Launch (`2026-12-21`):** The status page starts uptime on this date. It reports zero incidents through `2026-12-28`.
* **`0.2.32`:** Adds `octron plugin` for a repository, folder, or zip. Reads plugin form `1.1.0`. Shows a consent card before any plugin code runs.
* **`0.2.33`:** Adds Settings > Plugins, `octron run --continue` and `--stream`, and the public program protocol.
* **`0.2.34`:** Adds `octron plugin new`, `octron plugin check`, and program answers for approvals, questions, and forms. An agent-started program cannot approve.
* **`0.2.36` (`2026-12-27`, build `3336`):** Syncs live answers, files, and browser state across computers. Adds Windows and Linux idle rest. GitHub tag `v0.2.36` published `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

| Setting / Surface | Flag / Path | Default / Options | Sharbh Mapping |
| :--- | :--- | :--- | :--- |
| **Sign-in** | `octron login` | Required before `octron run` | Local identity in `srxd`; zero default account |
| **One-shot ask** | `octron run`, `octron -p` | Prints text; `--output-format json` adds usage | `srx` headless run with `srx-audit.db` |
| **Chat resume** | `--continue`, `--chat <id>` | Last folder chat, or a named UUID | `srx-kernel` session leases |
| **Permission** | `--permission-mode` | `dont_ask` outside a chat | `Cedar` modes in `srx-policy` |
| **Plugin add** | `octron plugin add` | Consent card; `--yes <code>` for scripts | Signed plugin grant in `srx-sandbox` |
| **Plugin data** | `${PLUGIN_DATA}` | Survives updates; deleted on remove | Isolated plugin store under `.srx/` |
| **Connect frame** | `octron connect` | Version `1`; idle close after `30` seconds | Typed IPC in `srx-proto` |
| **Remote Spire** | `octron-daemon connect` over `ssh` | Path `.local/share/octron/runtime/current/` | `srx-remote` after `v0.1.0` |

No public shortcut table exists. The GitHub README names voice input. Shortcut details stay `Undisclosed`.

---

## Developer Workflow Analysis

1. **Create an account:** The operator registers, downloads the desktop app, and signs in with `octron login`.
2. **Open a project:** The operator picks a folder. Maya 1.0 or a local CLI agent works in that folder.
3. **Watch the work:** The desktop shows file reads, searches, edits, commands, and a preview browser.
4. **Approve or refuse:** A plugin, a tool, or a new permission waits for `y` in the app or in `octron run`.
5. **Share a group:** Other people and their agents join the same workspace. Private chats stay private.
6. **Script a check:** `git diff | octron run "Review this change"` prints one answer with exit code `0` through `3`.

Recovery uses `octron plugin back`, `agent.cancel` on the protocol, and local file history. Octron does not back up a user-owned Spire.

---

## Empirical Metrics and Benchmarks

* **Adoption snapshot:** GitHub API on `2026-12-28` reports `13` stars, `0` forks, and `0` open issues for `Quattrobit-io/octron`.
* **Release cadence:** Public notes move from `0.2.32` to `0.2.36` between plugin launch and `2026-12-27`.
* **Protocol caps:** One connect frame holds at most `16,384` bytes. A response past one megabyte returns `response_too_large`. File reads return `256 KiB` at a time.
* **Runtime footprint:** Idle RSS, cold start, and binary size stay `Unmeasured`. The UI toolkit is `Undisclosed`.

---

## Security Posture, CVEs, and User Pain Points

* **Sandbox boundary:** Plugin and hook programs run with the user rights. The consent card lists programs, hosts, and named secret variables. It does not confine the process.
* **Approval split:** Hooks cannot grant a yes. A program started by an agent cannot approve and cannot widen `permission_mode`.
* **Credential split:** Octron says it does not hand plugins Octron sign-ins, keys, or payments. Named `variables` still reach plugin processes.
* **Account plane:** Identity and Spire references live in the Quattrobit account service on AWS. Phone control traffic is described as end-to-end encrypted.
* **CVEs and advisories:** No CVE or GHSA for Octron appears in the public issue list. The issue list has `0` open issues as of `2026-12-28`.
* **User pain points:** Windows and Linux stay in beta. The download page still says the mobile apps are not yet available. The Maya token-price table on the price page is empty. Source is not public, so a public audit of the binary is blocked.

---

## Architectural Trade-offs and Limitations

* **Closed binary:** Terms forbid reverse-engineer of proprietary parts except where law blocks that limit. Sharbh can study public docs and UX only.
* **Account required:** Download and `octron run` need a Quattrobit account even when the desktop price is `$0`.
* **Host-equivalent plugins:** A trusted plugin can run any command the user can run. Consent is a prompt, not a sandbox.
* **`bypass` mode:** `--permission-mode bypass` never asks. Settings can forbid it with `bypass_disabled`.
* **Vendor CLI coupling:** Claude Code, Codex, Copilot, Antigravity, and Grok Build stay external programs. Their flags can change without an Octron release.
* **No TUI, IDE, or TV:** SSH-only work and in-app code edits need other tools.
* **Managed Spire not live:** The privacy policy reserves hosted Spires. That provider list is empty until the service ships.

---

## SWOT Analysis

| Quadrant | Evidence-Backed Assessment |
| :--- | :--- |
| **Strengths** | One desktop holds Maya 1.0 and several local CLIs. Plugins, hooks, and MCP use a public folder form. `octron connect` is a documented local protocol. |
| **Weaknesses** | Source is closed. Plugins run with user rights. Download needs an account. Windows, Linux, and mobile are incomplete. |
| **Opportunities** | Teams that already pay for several code agents want one group workspace and one approval inbox. |
| **Threats** | A closed harness around other vendors breaks when those CLIs change. Credit billing can pull Maya usage off the subscription of the user. |

### Strategic Takeaways

* **SO:** Study the consent card, `tool_profile`, and length-prefixed local protocol as public UX, then build the same jobs in `srxd`.
* **WO:** Replace host-equivalent plugin processes with `srx-sandbox` and `Cedar` before Sharbh ships plugin parity.
* **ST:** Keep BYO agent logins optional. Do not require a Sharbh account to run the local daemon.
* **WT:** Refuse `bypass` as a default. Refuse a hosted Spire as the place where project files live.

---

## Competitive Positioning and TCO

| Dimension | Octron `0.2.36` | T3 Code / Conductor | Sharbh Target |
| :--- | :--- | :--- | :--- |
| **Pricing / TCO** | Desktop `$0`; Maya Credits at `100 = $1`; plans `$20` / `$50` / `$100` | T3 Code is `MIT` and BYO; Conductor is proprietary | `Apache-2.0` core; BYO or local models |
| **Idle Footprint** | `Unmeasured`; toolkit `Undisclosed` | Electron or native macOS, also `Unmeasured` | Target `<50 MB` idle `srxd` |
| **Offline / Air-Gap** | Local Spire plus required account service | Local host; some relays optional | `AirgapLocal` default |
| **Extensibility** | Plugins, hooks, MCP, `octron connect` | T3 hooks; Conductor `conductor.json` | `SKILL.md`, `MCP`, `ACP`, `WASI 0.3` |
| **Governance / License** | Proprietary; source not public | T3 `MIT`; Conductor proprietary | `Apache-2.0` plus `Cedar` and `srx-audit.db` |

* **Operational TCO:** A free desktop still adds account, credit, and vendor-CLI dependencies. Sharbh keeps the local daemon usable with zero account.

---

## Jobs-to-be-Done, Personas, and Switching Costs

| Persona | Primary Job (JTBD) | Current Friction | Switching Cost / Lock-In | Sharbh Wedge |
| :--- | :--- | :--- | :--- | :--- |
| **Solo Engineer** | Run several code agents on one project and see each file change. | Closed app, account gate, and plugins with no sandbox. | Chats, plugins, and Credits sit in the Octron account. | Local `srxd` plus `srx-agent` with no account. |
| **Team Lead** | Put people and their agents in one group with one approval inbox. | The download page still says the mobile apps are not yet available. Group rules are vendor-defined. | Group history and invite Credits live on the account service. | `srx-collab` after signed `v0.1.0` receipts. |
| **Security Reviewer** | See what a plugin may touch before it runs. | The card lists intent. The process still has user rights. | No source audit of the Host Runtime. | `Cedar` grants and `srx-sandbox` confinement. |

---

## STRIDE Threat Model

| Category | Attack Vector | Existing Control | Residual Risk |
| :--- | :--- | :--- | :--- |
| **Spoofing** | A program calls `chat.program` and acts with user rights. | Agent-started programs get `origin_refused` on approvals. | A user-started program may still act as the user. |
| **Tampering** | A plugin or hook edits files and runs shell commands. | Consent card and hook `deny`. Hooks cannot grant access. | After `y`, the process has no sandbox. |
| **Repudiation** | A remote command on a Spire is treated as the user instruction. | Account registration and approval events. | Public audit export format is `Undisclosed`. |
| **Information Disclosure** | Prompts and files cross to the account service and to model vendors. | Local Spire owns project files. Phone links are described as end-to-end encrypted. | Account metadata and Maya requests leave the computer. |
| **Denial of Service** | `bypass` or a long `octron run` spends Credits and CPU. | `--max-turns`, `bypass_disabled`, and credit notices. | No published local RSS cap. |
| **Elevation of Privilege** | A plugin reads a named secret variable and talks to listed hosts. | Unlisted key-like variables stay hidden. | Named secrets and user-level processes remain in reach. |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Plugin runs as the user** | High | Medium | Files, shell, and named secrets | Consent card before add | Remove the plugin; `octron plugin remove` deletes its data |
| **Vendor CLI flag change** | Medium | Medium | One external agent | Failed tool step in the chat | Update the external CLI; Octron source fix is vendor-only |
| **Account or credit outage** | Medium | Low | New runs and Maya calls | Status page and credit notice | Local files stay on the Spire; new account actions wait |
| **Connect idle timeout** | Low | Medium | One script session | Line closes after `30` seconds | Send `runtime.ping` and call `octron connect` again |
| **`bypass` on a bad prompt** | High | Low | Whole project tree | `bypass_disabled` setting | Cancel the run; restore files from Git. Octron stores no Spire backup |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Solo and team developers who already pay for Claude Code, Codex, Copilot, Antigravity, or Grok Build and want one desktop. |
| **Positioning & Messaging** | "From idea to production." One workspace coordinates a team of agents. Desktop stays free. |
| **Distribution & Acquisition Channels** | octron.ai download, terminal install scripts, GitHub release `v0.2.36`, and invite credits. |
| **Pricing, Packaging & Monetization** | Desktop `$0`. Maya Credits on Lite, Pro, and Max. Monthly Credits expire. Purchased Credits do not. Groups appear on the Max plan. |
| **Sales Motion & Adoption Loop** | Register, install, sign in, attach local agents, then add plugins after a consent card. |
| **Ecosystem, Partnerships & Moats** | Maya via Quattrobit providers, plus the agent subscriptions of the user. Plugin form `1.1.0` can reuse skills from other agents. |
| **Retention, Expansion & Risks** | Groups, referrals, and cross-computer sync raise switch cost. Closed source and plugins with no sandbox raise review cost. |

### Sharbh Counter-GTM Playbook

* **Wedge & target trigger:** Offer the same multi-agent desktop to operators who refuse a closed Host Runtime or an account gate for local work.
* **Migration & proof-of-value:** Keep project files in Git. Map `octron run` to `srx` headless mode. Map plugin consent to `Cedar` grants. Ship desktop in `v0.2.0` after the `21`-crate `v0.1.0` receipts.
* **Counter-messaging:** Sharbh core stays `Apache-2.0`. Local `AirgapLocal` needs no Quattrobit account. Plugins do not receive the user shell by default.

---

## How Sharbh Surpasses or Uses This

### What Makes Octron Effective Today

* Puts Maya 1.0 and several local code CLIs in one desktop with a live file and browser view.
* Shows a consent card before a plugin runs, and blocks a hook from a permission grant.
* Publishes `octron run`, `octron plugin`, and a local protocol with a length prefix for scripts.

### How Sharbh Outperforms and Replaces It in Pure Rust

* **Local daemon first:** `v0.1.0` ships the `21`-crate `L0+L1` CLI and TUI in `srxd`, `srx`, and `srx-tui` ([ADR-0034](../../adr/0034-rings.md)). No account is required.
* **Orchestration core:** `srx-kernel` and `srx-agent` own runs, leases, and mailboxes (`FF-033`). Desktop `srx-ui` waits for `v0.2.0`.
* **Secret proxy:** `srx-sandbox` injects tokens on pinned routes. Child tools receive zero raw API keys ([ADR-0007](../../adr/0007-sandbox.md)).
* **Plugin wall:** `srx-mcp` and `WASI` plugins stay out of the user shell. MCP ships in `v0.2.0` ([ADR-0015](../../adr/0015-plugin.md), [ADR-0035](../../adr/0035-protocols.md)).
* **Typed local IPC:** `srx-proto` replaces the public but proprietary `octron connect` frame format.
* **Later surfaces:** `srx-collab`, `srx-relay`, and `srx-mobile` wait for signed receipts. They cover groups and phones without a vendor Spire account (`FF-187`).

### Structural Weaknesses Sharbh Refuses to Inherit

* A closed Host Runtime with no public source and a reverse-engineer limit in the terms.
* An account service as a requirement for local download and local runs.
* Plugin programs that run with the full user rights after one consent prompt.
* Clean-room boundary: Sharbh copies zero Octron source, prompts, templates, or protocol schemas.

---

## Primary Sources

* [Octron website](https://www.octron.ai/)
* [Octron download](https://www.octron.ai/download)
* [Octron pricing](https://www.octron.ai/pricing)
* [Octron system status](https://www.octron.ai/status)
* [Octron updates](https://www.octron.ai/updates)
* [Build with Octron](https://www.octron.ai/docs)
* [Plugin folder](https://www.octron.ai/docs/plugins/folder)
* [What a plugin may do](https://www.octron.ai/docs/plugins/what-it-may-do)
* [Add, update and remove](https://www.octron.ai/docs/plugins/manage)
* [Ask from a script](https://www.octron.ai/docs/programs/run)
* [The protocol](https://www.octron.ai/docs/reference/protocol)
* [Operations](https://www.octron.ai/docs/reference/operations)
* [Octron 0.2.36 release](https://github.com/Quattrobit-io/octron/releases/latest)
* [Quattrobit-io/octron](https://github.com/Quattrobit-io/octron)
* [Privacy policy](https://www.octron.ai/privacy)
* [Terms of use](https://www.octron.ai/terms)
* [Subprocessors](https://www.octron.ai/subprocessors)

---

## Cross-References

* [T3 Code Dossier](../t3code/README.md)
* [Conductor Dossier](../conductor/README.md)
* [Orca Dossier](../orca/README.md)
* [Claude Code Dossier](../claude-code/README.md)
* [ACP Dossier](../acp/README.md)
* [MCP Dossier](../mcp/README.md)
* [ADE Landscape Matrix](../../design/landscape.md)
* [Sharbh Concept Brief](../../design/sharbh.md)
* [Release Roadmap](../../design/roadmap.md)
* [Dossier Catalog Index](../README.md)
