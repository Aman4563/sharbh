# CNI Plugins

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [containernetworking/plugins](https://github.com/containernetworking/plugins)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** reference Container Network Interface plugins (`plugins/`, `pkg/`, `integration/`, `build_linux.sh`, `build_windows.sh`, `test_linux.sh`, `test_windows.sh`, `DCO`, `OWNERS.md`, `RELEASING.md`, `.golangci.yml`, `.yamllint.yml`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **CNI Plugins** (`containernetworking/plugins`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `containernetworking/plugins` | SPDX `Apache-2.0` | release `v1.10.0` | stars `2,603` | pushed `2026-12-28` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships standalone CNI plugin binaries (`plugins/`) invoked by container runtimes via stdin/env contract; not an interactive user CLI. |
| **TUI** | None | Headless runtime network plugins only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Node networking plugins; no bundled IDE extension. |
| **Web** | None | No web dashboard. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,603` stars, `885` forks, and `65` open issues on `containernetworking/plugins` (`main` branch).
* **Verified releases:** `v1.10.0` (`2026-11-09`), `v1.9.1` (`2026-03-16`), `v1.9.0` (`2025-12-09`), `v1.8.0` (`2025-09-01`), and `v1.7.1` (`2025-04-25`), pushed `2026-12-28`.
* **Build & governance hygiene:** Tracks `DCO`, `OWNERS.md`, `RELEASING.md`, `build_linux.sh`, `build_windows.sh`, `test_linux.sh`, `test_windows.sh`, `integration/`, `.golangci.yml`, and `.yamllint.yml`.
* **Security reporting note:** **No root `SECURITY.md` observed and `securityPolicyUrl: null`**; `1` published GitHub Security Advisory verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Modular reference plugins (`plugins/`, `pkg/`):** Implements bridge, macvlan, ipvlan, loopback, host-local IPAM, portmap, and bandwidth CNI binaries chained by container runtimes.
* **Cross-platform builds (`build_linux.sh`, `build_windows.sh`):** Compiles plugin bundles for both Linux and Windows Kubernetes node hosts.
* **Integration test harnesses (`test_linux.sh`, `test_windows.sh`, `integration/`):** Validates plugin chaining and packet plumbing across OS network namespaces.
* **Milestone `v1.10.0` release (`2026-11-09`):** Follows `v1.9.1` (`2026-03-16`), `v1.9.0` (`2025-12-09`), `v1.8.0` (`2025-09-01`), and `v1.7.1` (`2025-04-25`), with commits pushed `2026-12-28`.
* **Strong ecosystem reuse (`885` forks across `2,603` stars):** Consumed inside nearly every Kubernetes node image and runtime distro.
* **DCO & maintainer governance (`DCO`, `OWNERS.md`, `RELEASING.md`):** Aligns with CNCF Container Networking standards.
* **Missing security pointer:** No root `SECURITY.md` observed and `securityPolicyUrl: null` on the repository.
* **Portmap nftables advisory (`CVE-2025-67499`):** `GHSA-jv3w-x3r3-g6rm` (`medium`, `2025-12-09`) disclosed that the portmap nftables backend can intercept non-local traffic.
* **Chained under `cilium`, `calico`, & `multus`:** Provides low-level loopback/interface/portmap building blocks beneath higher-level CNI solutions.
* **Host-root network privilege:** CNI plugins execute with `CAP_NET_ADMIN` / host-network access directly on cluster nodes.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `CNI Plugins` strictly as an optional external node-networking **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    RT["Container Runtime (containerd / cri-o)"] --> Ch["CNI Plugin Chain (v1.10.0)"]
    Ch --> Plug["plugins/ (bridge, loopback, portmap, IPAM)"]
    Multus["multus Meta-CNI"] --> Ch
    Peers["cilium & calico"] --> Plug
    Sharbh["Sharbh / srx-verify (CNI Interop)"] --> Ch
```

---

## Release Notes and Feature Evolution

* **`v1.10.0` (`2026-11-09`, pushed `2026-12-28`, `2,603` stars, `Apache-2.0`):** Latest minor release after `v1.9.1` (`2026-03-16`), `v1.9.0` (`2025-12-09`), `v1.8.0` (`2025-09-01`), and `v1.7.1` (`2025-04-25`).
* **Security patch alignment:** `v1.9.0` (`2025-12-09`) coincided with publication of `CVE-2025-67499`.
* **Same-day December activity:** Pushes landed on `2026-12-28`.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Runtime CNI JSON config directories, `integration/`, `OWNERS.md`, and `RELEASING.md`.
* **Security scope:** Upgrade past versions affected by `CVE-2025-67499` to `v1.10.0` (or `v1.9.0+`), lock down node CNI binary directories as root-only writable, install only required plugins, verify SHA256 release digests, and note **no root `SECURITY.md` and `securityPolicyUrl: null`**.
* **Keybindings:** None; runtime-invoked network plugins.

---

## Developer Workflow Analysis

1. **Pin patched bundle (`v1.10.0`):** Verify release archive SHA256 checksums before baking node OS images.
2. **Audit enabled plugins:** Remove unused plugins (especially `portmap` when unnecessary) from CNI chains.
3. **Lock directory permissions:** Keep plugin binary and config directories writable strictly by root.
4. **Archive receipts:** Store `v1.10.0` tags and enabled plugin lists inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,603` stars, `885` forks, and `65` open issues on `containernetworking/plugins` (`Apache-2.0`).
* **Pod network setup latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (one-shot runtime-invoked binaries).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`1`, verified `2026-12-28` HTTP 200):**
  * **`CVE-2025-67499`** ([GHSA-jv3w-x3r3-g6rm](https://github.com/containernetworking/plugins/security/advisories/GHSA-jv3w-x3r3-g6rm), `medium`, published `2025-12-09`): Portmap nftables backend can intercept non-local traffic.
* **No root `SECURITY.md` and `securityPolicyUrl: null`:** Missing repo-level disclosure pointer despite widespread production node placement.
* **Privileged host execution:** Any write access to CNI plugin directories enables root code execution on the node during pod scheduling.
* **Nftables / iptables backend divergence:** Subtle host firewall differences complicate troubleshooting across Linux distributions.

---

## Architectural Trade-offs and Limitations

* **Reference `cni-plugins` vs. eBPF CNIs (`cilium`):** Minimal, universally compatible OS networking primitives, lacking built-in observability and advanced policy engines found in `cilium` or `calico`.
* **Go binaries vs. pure Rust:** CNCF reference standard, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps node networking plugins strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,603` stars, `885` forks (`v1.10.0`). | No root `SECURITY.md` & `securityPolicyUrl: null`. |
| Linux + Windows coverage; `DCO` & `OWNERS.md`. | `CVE-2025-67499` portmap interception risk. |

| Opportunities | Threats |
| :--- | :--- |
| Ubiquitous foundation under `multus` & runtimes. | Full eBPF CNIs replace legacy bridge/iptables. |
| Active maintenance pushed `2026-12-28`. | Privileged binary dir raises node blast radius. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `CNI Plugins` strictly as an optional external node-networking **`Interop`** target pinned at patched `v1.10.0` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | cni-plugins (`v1.10.0`) | multus | cilium | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (CNI bins) | Go (Meta-CNI) | Go + eBPF | Pure Rust (`srx-verify`) |
| Primary role | Base pod plumbing | Multi-network CNI | Full eBPF CNI/mesh | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund node-image patching, nftables/iptables testing, and plugin hardening.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants standardized loopback, bridge, and IPAM plugins baked cleanly into node images (`v1.10.0`).
* **SRE / operator:** Wants patched nftables `portmap` behavior (`CVE-2025-67499`) and predictable multi-distro Linux/Windows support.
* **Developer:** Relies indirectly on pod networking configured by the node runtime and `multus` chains.
* **Switching costs and lock-in:** Low — implements the open CNCF CNI specification across runtimes.

---

## STRIDE Threat Model

| Category | Risk in cni-plugins (`v1.10.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Non-local traffic hijack (`CVE-2025-67499`) | Upgrade to `v1.10.0` & audit `portmap` |
| **Tampering** | Writable CNI bin dir swaps plugin | Enforce root-only read-only node mounts |
| **Repudiation** | Missing audit of node CNI versions | Pin archive hashes inside `srx-verify` |
| **Information Disclosure** | Intercepted traffic leaks payloads | Disable unneeded `portmap` & enforce mTLS |
| **Denial of Service** | Exhausted IPAM pool blocks pods | Size pod CIDRs & monitor allocations |
| **Elevation of Privilege** | Compromised plugin runs as host root | Remove unused plugins & lock permissions |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `CVE-2025-67499` | High | Medium | Non-local traffic interception | Node advisory scan | Upgrade bundle to `v1.10.0` |
| IPAM address exhaustion | Medium | Medium | Pods stuck `ContainerCreating` | Node CNI error logs | Reclaim stale leases / widen CIDR |
| Altered CNI binary | Critical | Low | Full node compromise | File-integrity monitor | Rebuild immutable node image |
| Missing `SECURITY.md` | Low | Medium | Delayed vuln reporting | Policy audit check | Track CNCF CNI advisories |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Kubernetes distro builders, node OS maintainers, and SRE teams shipping container runtimes. |
| **Positioning & Messaging** | Reference CNCF Container Network Interface plugins for Linux and Windows containers. |
| **Distribution & Acquisition Channels** | Distributed via `containernetworking/plugins` (`2,603` stars), OS packages, and node images. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Container Networking stewardship. |
| **Sales Motion & Adoption Loop** | Bundled automatically alongside `containerd`, `cri-o`, `kind`, and `multus` stacks. |
| **Ecosystem, Partnerships & Moats** | `885` forks, CNCF CNI standard, Linux + Windows support, `v1.10.0` freshness. |
| **Retention, Expansion & Risks** | Lack of root `SECURITY.md` and `CVE-2025-67499` highlight need for disciplined node patching. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave node CNI binaries external.
* **Advisory-gated `Interop`:** Record `v1.10.0` archive digests inside `srx-verify` (`ADR-0008`).
* **Minimal plugin surface:** Ship only required CNI plugins inside immutable root-owned paths.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes CNI Plugins Effective Today

* Provides the reference **`Apache-2.0`** CNCF CNI plugin collection (`v1.10.0`, `2,603` stars, `885` forks, `65` issues) spanning Linux and Windows with active December `2026` commits.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps privileged node networking binaries strictly out-of-process (`ADR-0008`).
* **Version receipts:** Tracks `v1.10.0` pins and advisory posture inside `srx-verify`.
* **Peer alignment:** Sits beside `cilium`, `calico`, and `multus` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Shipping unpatched `portmap` nftables plugins vulnerable to non-local traffic interception (`CVE-2025-67499`).
* Omitting a root `SECURITY.md` or `securityPolicyUrl` on critical node-root repositories.
* Embedding privileged Go networking plugins inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [containernetworking/plugins Repository (Apache-2.0)](https://github.com/containernetworking/plugins)
* [CNI Plugins `v1.10.0` Release Notes](https://github.com/containernetworking/plugins/releases/tag/v1.10.0)
* [CNI Plugins `GHSA-jv3w-x3r3-g6rm` / `CVE-2025-67499` Advisory](https://github.com/containernetworking/plugins/security/advisories/GHSA-jv3w-x3r3-g6rm)
* [CNI Plugins `LICENSE` (Apache-2.0)](https://github.com/containernetworking/plugins/blob/main/LICENSE)

---

## Cross-References

* [Cilium Dossier](../cilium/README.md)
* [Calico Dossier](../calico/README.md)
* [Multus Dossier](../multus/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
