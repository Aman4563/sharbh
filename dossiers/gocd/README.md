# GoCD

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [gocd/gocd](https://github.com/gocd/gocd) *(`www.gocd.org`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Java** continuous delivery server and pipeline agent platform (`server/`, `server-launcher/`, `agent/`, `agent-bootstrapper/`, `agent-common/`, `agent-launcher/`, `agent-process-launcher/`, `api/`, `app-server/`, `base/`, `commandline/`, `common/`, `config/`, `db/`, `db-support/`, `docker/`, `domain/`, `installers/`, `jetty/`, `plugin-infra/`, `spark/`, `tw-go-plugins/`, `test/`, `mise.toml`, `SECURITY.md`, `SECURITY_THREAT_MODEL.md`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **GoCD** (`gocd/gocd`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `gocd/gocd` | SPDX `Apache-2.0` | release `26.2.0` | stars `7,445` | pushed `2026-12-27` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships agent/server launchers, `commandline/` helpers, and REST `api/` endpoints for automation. |
| **TUI** | None | Web UI, JVM server/agent launchers, and API workflow only. |
| **Desktop GUI** | None | No bundled desktop app. |
| **IDE** | Partial | Ships `.idea/` and `mise.toml` contributor metadata in root. |
| **Web** | Full | Primary value-stream map and pipeline UI served via `jetty/`, `spark/`, and `server/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | Web UI only; no native tablet app. |
| **TV** | None | No native TV app. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `7,445` stars, `991` forks, and `59` open issues on `gocd/gocd` (`master` branch).
* **Verified releases:** `26.2.0` (`2026-11-21`), `26.1.0` (`2026-07-06`), `25.4.0` (`2025-12-31`), and `25.3.0` (`2025-08-01`), pushed `2026-12-27`.
* **Threat-model hygiene:** Root publishes both `SECURITY.md` and `SECURITY_THREAT_MODEL.md`.
* **Clean multi-module JVM layout:** Dedicated modules for `agent-bootstrapper/`, `agent-launcher/`, `plugin-infra/`, `db-support/`, `installers/`, and `docker/`.

---

## Core Concepts and Technical Mechanisms

* **Server and agent separation (`server/`, `agent/`):** Splits pipeline orchestration, artifact routing, and web serving from isolated build execution agents.
* **Agent bootstrapper chain (`agent-bootstrapper/`, `agent-launcher/`, `agent-process-launcher/`):** Updates and launches remote JVM build agents consistently against the server version.
* **Shared agent core (`agent-common/`, `common/`, `base/`):** Reuses messaging, config, and lifecycle primitives across server and agent modules.
* **Embedded web stack (`jetty/`, `spark/`, `app-server/`):** Hosts the GoCD web dashboard and API routes without requiring an external servlet container.
* **Plugin architecture (`plugin-infra/`, `tw-go-plugins/`):** Supports external SCM, authentication, notification, and elastic-agent extensions cleanly.
* **Database support layer (`db/`, `db-support/`):** Manages pipeline history, migration schemas, and persistence across supported relational backends.
* **Domain & REST API (`domain/`, `api/`, `config/`):** Models pipelines, stages, materials, and config-as-code workflows through structured APIs.
* **Packaging & installers (`installers/`, `docker/`):** Ships container images and native installers for Linux and enterprise server hosts.
* **Tooling pin (`mise.toml`, `gradle.properties`):** Standardizes local build toolchains for reproducible JVM compilation.
* **Documented threat model (`SECURITY_THREAT_MODEL.md`, `SECURITY.md`):** States explicit trust boundaries between server, agents, plugins, and pipeline secrets.
* **Why Sharbh uses it as Interop:** Sharbh keeps local developer machines free of JVM CI/CD servers, and classifies **`Apache-2.0`** `GoCD` strictly as an optional remote delivery **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Git["Git / Artifact Materials"] --> Server["GoCD Server (26.2.0)"]
    Cfg["config/ & plugin-infra/"] --> Server
    Server --> Agent["agent/ & agent-bootstrapper/"]
    Agent --> Artifacts["Artifacts & Deploy Targets"]
    Sharbh["Sharbh / srx-verify (Remote CI/CD Interop)"] --> Server
```

---

## Release Notes and Feature Evolution

* **`26.2.0` (`2026-11-21`, pushed `2026-12-27`, `7,445` stars, `Apache-2.0`):** Quarterly/semi-annual calendar-versioned release following `26.1.0` (`2026-07-06`), `25.4.0` (`2025-12-31`), and `25.3.0` (`2025-08-01`).
* **Very low open backlog (`59` open issues, `991` forks):** Mature steady engineering cadence with active commits through `2026-12-27`.
* **Security rigor:** Dedicated `SECURITY_THREAT_MODEL.md` complements `SECURITY.md` openly.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `config/`, `db/`, `docker/`, `installers/`, `gradle.properties`, and `mise.toml`.
* **Security scope:** Serve the `jetty/`/`spark/` UI strictly behind TLS and SSO, treat untrusted build agents and third-party plugins as separate trust boundaries per `SECURITY_THREAT_MODEL.md`, store secrets outside plain pipeline YAML, and isolate production `db/` backups securely.
* **Keybindings:** Browser UI interactions only; API scripts automate pipeline triggers and status checks.

---

## Developer Workflow Analysis

1. **Pin release version:** Align `26.2.0` server images and agent launchers together to keep `agent-bootstrapper/` clean.
2. **Model pipeline dependencies:** Author fan-in/fan-out pipelines using reviewed config repositories instead of manual UI clicks.
3. **Isolate build agents:** Run ephemeral container or VM agents with least-privilege credentials for untrusted PR builds.
4. **Archive delivery receipts:** Store released pipeline IDs, artifact digests, and tags inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `7,445` stars, `991` forks, and `59` open issues on `gocd/gocd` (`Apache-2.0`).
* **Pipeline scheduling latency & JVM heap footprint:** `Unmeasured` inside the Sharbh benchmark harness.
* **Server/agent idle RSS:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect GitHub Security Advisories, `SECURITY.md`, `SECURITY_THREAT_MODEL.md`, and NVD for current CVEs (no CVEs invented).
* **Centralized CI server target:** As a long-running JVM CI server holding material credentials and plugin JARs, compromise yields high blast radius (`SECURITY_THREAT_MODEL.md`).
* **Third-party plugin risk:** External `plugin-infra/` JARs run inside the server JVM trust domain unless carefully audited.
* **JVM operational weight:** Running Java server, embedded `jetty/`, and persistent `db/` costs heavier memory overhead than stateless Kubernetes runners.

---

## Architectural Trade-offs and Limitations

* **Value-stream modeling vs. Kubernetes-native pipelines:** Delivers mature fan-in/fan-out delivery pipelines, whereas `Concourse`, `Argo Workflows`, and `Argo Rollouts` fit container-native GitOps stacks natively.
* **Steady calendar cadence vs. cutting-edge hype:** Low open-issue count (`59`) and calm `26.2.0` releases favor stability over rapid feature churn.
* **External `Interop` vs. embedded CI server:** Sharbh keeps remote JVM delivery platforms strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Mature **`Apache-2.0`** CD server (`7,445` stars, `59` open issues). | Heavy JVM server + persistent `db/` footprint. |
| Explicit `SECURITY_THREAT_MODEL.md` and `plugin-infra/`. | Less momentum in Kubernetes-native shops than `Argo`. |

| Opportunities | Threats |
| :--- | :--- |
| Strong fit for complex enterprise value-stream pipelines. | `Argo Workflows`/`Concourse`/`Spinnaker` split the OSS CD space. |
| Steady `26.x` calendar releases ease enterprise budgeting. | Cloud-hosted CI runners absorb greenfield adoption. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `GoCD` as a mature remote delivery **`Interop`** target beside `Concourse`, `Spinnaker`, and `Argo Workflows` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | GoCD (`26.2.0`) | Concourse (`v8.3.4`) | Spinnaker (`2026.2.7`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Java (JVM server/agent) | Go (stateless workers) | Java / Groovy services | Pure Rust (`srx-verify`) |
| Primary focus | Value-stream CD | Pipeline automation | Multi-cloud delivery | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund JVM server hosting, database backups, and agent pool compute.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants deterministic value-stream pipelines and explicit `SECURITY_THREAT_MODEL.md` documentation under **`Apache-2.0`**.
* **SRE / operator:** Wants quiet maintenance (`59` open issues), clear `26.2.0` calendar releases, and isolated agent pools.
* **Developer:** Wants repeatable build-test-promote chains without debugging brittle shell glue across jobs.
* **Switching costs and lock-in:** Moderate — value-stream pipeline configs and custom JVM plugins require translation to move to `Concourse` or `Argo Workflows`.

---

## STRIDE Threat Model

| Category | Risk in GoCD (`26.2.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue agent registers to server pool | Enforce mutual auth and manual/policy approval |
| **Tampering** | Malicious plugin JAR alters build steps | Pin reviewed plugins and isolate untrusted builds |
| **Repudiation** | Missing record of manual stage promotions | Export server audit logs append-only |
| **Information Disclosure** | Pipeline logs echo secret env vars | Mask secrets and use external secret backends |
| **Denial of Service** | Heavy builds starve shared JVM/DB server | Isolate ephemeral agents with CPU/RAM quotas |
| **Elevation of Privilege** | Compromised agent escapes to prod creds | Scope agent credentials strictly per environment |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Vulnerable third-party plugin JAR | High | Low | Server JVM compromise | Plugin audit review | Remove JAR and rotate pipeline credentials |
| Server `db/` corruption or outage | High | Low | All pipelines halted | DB health alert | Restore verified database snapshot backup |
| Agent-server version mismatch | Medium | Low | Stalled build queue | Agent registration alert | Sync `agent-bootstrapper/` with `26.2.0` |
| Secret leaked in console output | High | Medium | Credential exposure | Log secret scan | Rotate secret and tighten masking rules |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Enterprise release-engineering teams managing multi-stage continuous delivery. |
| **Positioning & Messaging** | Markets continuous delivery with value-stream modeling (`www.gocd.org`). |
| **Distribution & Acquisition Channels** | Distributed via `gocd/gocd` (`7,445` stars), `docker/`, and `installers/`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); supported by long-standing community stewardship. |
| **Sales Motion & Adoption Loop** | Adopted by teams needing strict visual value-stream promotion controls. |
| **Ecosystem, Partnerships & Moats** | `991` forks, `59` open issues, `SECURITY_THREAT_MODEL.md`, and `plugin-infra/`. |
| **Retention, Expansion & Risks** | Heavy JVM ops and Kubernetes-native CD alternatives compete for new teams. |

### Sharbh Counter-GTM Playbook

* **Zero local JVM CI servers:** Keep developer machines free of heavy CI/CD servers.
* **Clean remote `Interop`:** Record pipeline release receipts cleanly inside `srx-verify` (`ADR-0008`).
* **Threat-model awareness:** Point operators to `SECURITY_THREAT_MODEL.md` during agent-isolation reviews.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes GoCD Effective Today

* Delivers stable **`Apache-2.0`** continuous delivery (`7,445` stars, `59` open issues) with calendar release `26.2.0`, `plugin-infra/`, and `SECURITY_THREAT_MODEL.md`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped remote `Interop`:** Leaves JVM CD servers and build agents strictly out-of-process (`ADR-0008`).
* **Receipt tracking:** Archives remote pipeline identifiers and artifact digests inside `srx-verify`.
* **Complementary layering:** Pairs beside `Concourse`, `Spinnaker`, `Argo Workflows`, and `Argo Rollouts` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Running long-lived JVM CI/CD servers on developer workstations.
* Installing unaudited third-party plugins inside the central orchestration trust domain.
* Passing long-lived static production secrets into shared build-agent pools.

---

## Primary Sources

* [gocd/gocd Repository (Apache-2.0)](https://github.com/gocd/gocd)
* [GoCD Official Site](https://www.gocd.org)
* [GoCD `26.2.0` Release Notes](https://github.com/gocd/gocd/releases/tag/26.2.0)
* [GoCD `LICENSE` (Apache-2.0)](https://github.com/gocd/gocd/blob/master/LICENSE)
* [GoCD `SECURITY_THREAT_MODEL.md`](https://github.com/gocd/gocd/blob/master/SECURITY_THREAT_MODEL.md)

---

## Cross-References

* [Concourse Dossier](../concourse/README.md)
* [Spinnaker Dossier](../spinnaker/README.md)
* [Argo Workflows Dossier](../argo-workflows/README.md)
* [Argo Rollouts Dossier](../argo-rollouts/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
