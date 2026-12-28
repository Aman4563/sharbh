# CRI Tools (crictl & critest)

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/cri-tools](https://github.com/kubernetes-sigs/cri-tools) *(alias `kubernetes-incubator/cri-tools`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** Kubernetes CRI debugging and validation CLIs (`cmd/`, `pkg/`, `docs/`, `hack/`, `images/`, `test/`, `tools/`, `vendor/`, `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS`, `AGENTS.md`, `.skills/`, `.snyk`, `.typos.toml`, `dependencies.yaml`, `CHANGELOG.md`, `RELEASE.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CRI Tools** (`kubernetes-sigs/cri-tools`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/cri-tools` | SPDX `Apache-2.0` | release `v1.38.0` | stars `2,041` | pushed `2026-12-21` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `crictl` (node CRI runtime debugger) and `critest` (CRI conformance validation suite) under `cmd/`. |
| **TUI** | None | Headless node debugging CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Node runtime tool; no bundled IDE extension. |
| **Web** | None | Docs maintained under `docs/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,041` stars, `497` forks, and `4` open issues on `kubernetes-sigs/cri-tools` (`master` branch).
* **Verified releases:** `v1.38.0` (`2026-12-16`), `v1.37.0` (`2026-09-01`), `v1.36.0` (`2026-04-24`), `v1.35.0` (`2025-12-10`), and `v1.34.0` (`2025-08-21`), pushed `2026-12-21`.
* **Verified org transfer:** Former `kubernetes-incubator/cri-tools` redirects cleanly to `kubernetes-sigs/cri-tools`.
* **Governance & security hygiene:** Tracks `OWNERS`, `OWNERS_ALIASES`, `SECURITY_CONTACTS` (**no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`), `AGENTS.md`, `.skills/`, `.snyk`, `.typos.toml`, `dependencies.yaml`, `vendor/`, `CHANGELOG.md`, and `RELEASE.md`.

---

## Core Concepts and Technical Mechanisms

* **CRI runtime CLI (`crictl` in `cmd/`, `pkg/`):** Inspects pods, containers, images, logs, and exec sessions directly over Container Runtime Interface gRPC sockets.
* **CRI conformance suite (`critest` in `cmd/`, `test/`):** Validates CRI implementations such as `containerd` and `cri-o` against Kubernetes runtime expectations.
* **Kubernetes minor-locked cadence (`v1.38.0`, `v1.37.0`, `v1.36.0`, `v1.35.0`, `v1.34.0`):** Ships in step with Kubernetes minor releases every ~4 months, latest `2026-12-16`.
* **Vendored dependency tree (`vendor/`, `dependencies.yaml`):** Keeps reproducible offline builds and explicit dependency metadata.
* **Ultra-low open backlog (`4` open issues across `2,041` stars):** Exceptionally clean maintenance backed by `497` forks.
* **Supply-chain & lint hygiene (`.snyk`, `.typos.toml`):** Integrates vulnerability scanning and spelling checks in repository automation.
* **Agent-ready docs (`AGENTS.md`, `.skills/`):** Publishes structured guidance for contributor tooling and agents.
* **Org transfer continuity (`kubernetes-incubator/cri-tools`):** Redirects smoothly to `kubernetes-sigs/cri-tools`.
* **Security reporting (`SECURITY_CONTACTS`):** Uses Kubernetes `SECURITY_CONTACTS` instead of a root `SECURITY.md`; `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).
* **Privileged socket boundary:** Node operators connect `crictl` to root-owned runtime sockets (e.g., `containerd`, `cri-o`), granting high host-level power.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CRI Tools` strictly as an optional external node-debugging **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Op["Node Operator / CI Conformance"] --> CLI["crictl & critest (v1.38.0)"]
    CLI --> Sock["CRI gRPC Unix Socket"]
    Sock --> RT["containerd / cri-o Runtimes"]
    Peers["nerdctl CLI"] --> RT
    Sharbh["Sharbh / srx-verify (CRI Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.38.0` (`2026-12-16`, pushed `2026-12-21`, `2,041` stars, `Apache-2.0`):** Latest Kubernetes-aligned release after `v1.37.0` (`2026-09-01`), `v1.36.0` (`2026-04-24`), `v1.35.0` (`2025-12-10`), and `v1.34.0` (`2025-08-21`).
* **Predictable quarterly cadence:** Tracks each Kubernetes minor version reliably with `4` open issues.
* **Fresh December maintenance:** Active commits pushed on `2026-12-21`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Runtime endpoint config under `docs/`, `dependencies.yaml`, `vendor/`, and `SECURITY_CONTACTS`.
* **Security scope:** Restrict access to CRI Unix sockets tightly, match `v1.38.0` with the cluster's Kubernetes minor version, verify release SHA256 checksums before node installation, and follow `SECURITY_CONTACTS` / GitHub `securityPolicyUrl` (no root `SECURITY.md` observed).
* **Keybindings:** None; headless CLI tools.

---

## Developer Workflow Analysis

1. **Pin matching version (`v1.38.0`):** Align `crictl` / `critest` with the node's Kubernetes minor release and verify checksums.
2. **Debug via scoped node access:** Run `crictl` strictly during approved break-glass node triage over local CRI sockets.
3. **Run conformance checks:** Execute `critest` in isolated test clusters when validating `containerd` or `cri-o` upgrades.
4. **Archive receipts:** Store tool versions and node audit logs inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,041` stars, `497` forks, and `4` open issues on `kubernetes-sigs/cri-tools` (`Apache-2.0`).
* **CRI socket command latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot CLI binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/cri-tools`.
* **No root `SECURITY.md` observed:** Uses `SECURITY_CONTACTS` and GitHub `securityPolicyUrl` for Kubernetes Security Response Committee reporting.
* **Root-equivalent socket access:** Anyone permitted to invoke `crictl` against the node CRI socket can inspect or manipulate running containers on that host.
* **Kubernetes skew friction:** Mismatched `crictl` versions can report confusing fields against older or newer kubelet runtimes.

---

## Architectural Trade-offs and Limitations

* **Runtime-agnostic `crictl` vs. `nerdctl`:** Works identically across `containerd` and `cri-o`, lacking container-build ergonomics found in `nerdctl`.
* **Go CLI vs. pure Rust:** Official Kubernetes SIG-Node standard, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node runtime debuggers strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Official **`Apache-2.0`** SIG-Node CLIs (`v1.38.0`). | No root `SECURITY.md` (uses `SECURITY_CONTACTS`). |
| `4` open issues, `vendor/`, `.snyk`, zero CVEs. | Requires privileged node CRI socket access. |

| Opportunities | Threats |
| :--- | :--- |
| Standard node triage across `containerd` & `cri-o`. | Ephemeral `kubectl debug` lowers direct SSH use. |
| Validates upgrades via `critest` conformance. | Immutable node OS images lock down CLI tools. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CRI Tools` strictly as an optional external node-debugging **`Interop`** target beside `containerd`, `cri-o`, and `nerdctl` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cri-tools (`v1.38.0`) | nerdctl | containerd (`ctr`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CLI) | Go (CLI) | Go (Daemon + CLI) | Pure Rust (`srx-verify`) |
| Primary role | CRI debug & test | Docker-like UX | Runtime daemon CLI | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund node-access auditing and Kubernetes-aligned upgrades.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized `critest` conformance runs before approving `containerd` or `cri-o` upgrades (`v1.38.0`).
* **SRE / operator:** Wants reliable `crictl` node triage when kubelet itself is unhealthy.
* **Developer:** Uses indirectly during low-level runtime debugging; prefers higher-level cluster tools day to day.
* **Switching costs and lock-in:** Low — speaks the open Kubernetes CRI gRPC API across runtimes.

---

## STRIDE Threat Model

| Category | Risk in cri-tools (`v1.38.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue CRI endpoint mimics runtime | Restrict Unix socket dir permissions |
| **Tampering** | Compromised `crictl` binary on node | Verify `v1.38.0` SHA256 checksums |
| **Repudiation** | Unlogged break-glass node commands | Record sessions & versions in `srx-verify` |
| **Information Disclosure** | `crictl inspect` exposes pod env secrets | Restrict break-glass node access strictly |
| **Denial of Service** | Stopping critical system pods via CLI | Use read-only triage commands first |
| **Elevation of Privilege** | Direct `crictl exec` bypasses K8s RBAC | Gate SSH/node access behind MFA & audit |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unauthorized `crictl` exec | High | Low | Full node/pod compromise | Node SSH/audit alert | Revoke node access & rotate keys |
| Accidental pod deletion | Medium | Low | Local workload disruption | Kubelet/node event logs | Let kubelet recreate pod |
| CRI API version skew | Low | Medium | Failed CLI subcommands | Exit code / error log | Align `crictl` with K8s minor |
| `critest` run on prod node | High | Low | Workload interference | Environment check | Run `critest` only in test clusters |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes node operators, runtime maintainers, and SRE teams running `containerd` or `cri-o`. |
| **Positioning & Messaging** | Official CLI and validation testing tools for the Kubernetes Container Runtime Interface. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/cri-tools` (`2,041` stars), OS packages, and node base images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); SIG-Node community stewardship. |
| **Sales Motion & Adoption Loop** | Pre-installed by default on major Kubernetes node distributions and cloud VMs. |
| **Ecosystem, Partnerships & Moats** | `OWNERS`, `vendor/`, `4` open issues, Kubernetes-synchronized `v1.38.0` cadence. |
| **Retention, Expansion & Risks** | Node-level debug access shrinks as ephemeral remote debugging grows. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave node CRI CLIs external.
* **Break-glass `Interop`:** Record `v1.38.0` pins and node triage receipts inside `srx-verify` (`ADR-0008`).
* **Least-privilege nodes:** Prefer cluster-scoped RBAC debugging before root CRI socket access.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CRI Tools Effective Today

* Provides the official **`Apache-2.0`** Kubernetes CRI debugging and conformance CLIs (`v1.38.0`, `2,041` stars, `497` forks, `4` issues) with `vendor/`, `.snyk`, `SECURITY_CONTACTS`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps node runtime CLIs strictly out-of-process (`ADR-0008`).
* **Version & audit receipts:** Tracks `v1.38.0` pins and triage logs inside `srx-verify`.
* **Peer alignment:** Sits beside `containerd`, `cri-o`, and `nerdctl` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Exposing root-equivalent CRI Unix sockets to routine developer sessions.
* Running destructive `critest` conformance suites on production cluster nodes.
* Embedding Go node-runtime CLIs inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/cri-tools Repository (Apache-2.0)](https://github.com/kubernetes-sigs/cri-tools)
* [cri-tools `v1.38.0` Release Notes](https://github.com/kubernetes-sigs/cri-tools/releases/tag/v1.38.0)
* [cri-tools `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/cri-tools/blob/master/SECURITY_CONTACTS)
* [cri-tools `LICENSE` (Apache-2.0)](https://github.com/kubernetes-sigs/cri-tools/blob/master/LICENSE)

---

## Cross-References

* [containerd Dossier](../containerd/README.md)
* [CRI-O Dossier](../cri-o/README.md)
* [nerdctl Dossier](../nerdctl/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
