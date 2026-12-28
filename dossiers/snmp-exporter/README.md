# snmp_exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [prometheus/snmp_exporter](https://github.com/prometheus/snmp_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** Prometheus SNMP exporter and MIB generator (`collector/`, `config/`, `config_test.go`, `examples/`, `generator/`, `scraper/`, `snmp-mixin/`, `snmp.yml`, `testdata/`, `main.go`, `auth-split-migration.md`, `Dockerfile`, `Dockerfile.distroless`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, `.yamllint`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **snmp_exporter** (`prometheus/snmp_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `prometheus/snmp_exporter` | SPDX `Apache-2.0` | release `v0.31.0` | stars `2,215` | pushed `2026-12-16` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Ships `generator/` MIB-to-`snmp.yml` generator CLI plus exporter daemon flags (`main.go`). |
| **TUI** | None | Headless SNMP scraping exporter only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Network observability exporter; no bundled IDE extension. |
| **Web** | Partial | Exposes HTTP `/snmp` multi-target scrape endpoint (`collector/`, `scraper/`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `2,215` stars, `757` forks, and `91` open issues on `prometheus/snmp_exporter` (`main` branch).
* **Verified releases:** `v0.31.0` (`2026-10-25`), `v0.30.1` (`2026-01-07`), `v0.30.0` (`2026-01-05`), `v0.29.0` (`2025-04-23`), and `v0.28.0` (`2025-02-07`), pushed `2026-12-16`.
* **Container & migration hygiene:** Tracks `Dockerfile`, `Dockerfile.distroless`, `auth-split-migration.md`, `snmp-mixin/`, `snmp.yml`, `SECURITY.md`, `MAINTAINERS.md`, `NOTICE`, `VERSION`, `.promu.yml`, `.golangci.yml`, and `.yamllint`.
* **Advisory status:** `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Multi-target SNMP scraping (`collector/`, `scraper/`):** Walks SNMPv1/v2c/v3 OID trees on network gear and translates replies into Prometheus metrics at `/snmp`.
* **MIB-to-YAML generator (`generator/`, `snmp.yml`, `examples/`):** Converts vendor ASN.1 MIB files into declarative `snmp.yml` scrape modules offline.
* **Separated auth config (`auth-split-migration.md`, `config/`, `config_test.go`):** Splits SNMP credentials out of generated module definitions to keep secrets isolated.
* **Distroless container packaging (`Dockerfile.distroless`):** Minimizes runtime image footprint for cluster and jump-host deployments.
* **Reusable mixin dashboards (`snmp-mixin/`):** Bundles Prometheus alert rules and Grafana dashboards for network hardware monitoring.
* **Steady annual/semi-annual cadence (`v0.31.0`, `v0.30.1`, `v0.30.0`, `v0.29.0`, `v0.28.0`):** Latest `v0.31.0` shipped `2026-10-25` with commits pushed `2026-12-16`.
* **Official Prometheus org stewardship (`MAINTAINERS.md`, `NOTICE`, `SECURITY.md`):** Backed by `757` forks and zero published GitHub Security Advisories (`2026-12-28`).
* **Fixtures & regression tests (`testdata/`, `config_test.go`):** Validates config parsing and SNMP walk translation.
* **UDP SSRF & community-string risk:** Open `/snmp?target=` access lets attackers trigger SNMPv2c/v3 walks against arbitrary internal network devices.
* **Complements `blackbox-exporter`, `node-exporter`, & `windows-exporter`:** Extends Prometheus hardware coverage from servers and endpoints to switches, routers, and PDUs.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `snmp_exporter` strictly as an optional external network-metrics **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    MIB["Vendor MIB Files"] --> Gen["generator/ CLI"]
    Gen --> YML["snmp.yml + Split Auth Config"]
    YML --> Exp["snmp_exporter (v0.31.0)"]
    Dev["Switches / Routers / PDUs"] --> Exp
    Prom["prometheus"] --> Exp
    Sharbh["Sharbh / srx-verify (SNMP Interop)"] --> Exp
```

---

## Release Notes and Feature Evolution

* **`v0.31.0` (`2026-10-25`, pushed `2026-12-16`, `2,215` stars, `Apache-2.0`):** Latest minor release after `v0.30.1` (`2026-01-07`), `v0.30.0` (`2026-01-05`), `v0.29.0` (`2025-04-23`), and `v0.28.0` (`2025-02-07`).
* **Nine-month gap closed in October `2026`:** `v0.31.0` refreshed the stable line with active pushes through `2026-12-16`.
* **Auth-split architecture:** `auth-split-migration.md` guides separating secrets from generated MIB modules.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `snmp.yml`, `config/`, `examples/`, `auth-split-migration.md`, `generator/`, and `Dockerfile.distroless`.
* **Security scope:** Prefer SNMPv3 with authentication and encryption over plaintext SNMPv2c community strings, split auth files per `auth-split-migration.md`, firewall `/snmp` strictly to Prometheus scrapers, pin `v0.31.0` distroless digests, and follow `SECURITY.md` for disclosures.
* **Keybindings:** None; headless metrics daemon and MIB generator CLI.

---

## Developer Workflow Analysis

1. **Generate offline (`generator/`):** Build `snmp.yml` from verified vendor MIBs in isolated CI, keeping auth secrets separate.
2. **Pin distroless digest (`v0.31.0`):** Lock container digests before deploying inside management VLANs.
3. **Use SNMPv3 auth/priv:** Configure encrypted SNMPv3 read-only views and restrict `/snmp` ingress.
4. **Archive receipts:** Store `v0.31.0` pins and `snmp.yml` hashes inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `2,215` stars, `757` forks, and `91` open issues on `prometheus/snmp_exporter` (`Apache-2.0`).
* **SNMP walk latency & OID throughput:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (external Go daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `prometheus/snmp_exporter`; follow `SECURITY.md`.
* **Plaintext SNMPv1/v2c exposure:** Legacy community strings travel unencrypted over UDP and expose device state if sniffed.
* **Open `/snmp` SSRF risk:** Allowing arbitrary callers to hit `/snmp?target=` triggers internal SNMP walks with exporter credentials.
* **MIB build complexity:** Generating clean `snmp.yml` profiles requires C/Net-SNMP headers inside the offline `generator/` toolchain.

---

## Architectural Trade-offs and Limitations

* **SNMP polling vs. streaming telemetry (gNMI):** Supports decades of installed network gear universally, at the cost of slower walk intervals and higher OID config overhead.
* **Go daemon vs. pure Rust:** Official CNCF Prometheus exporter, kept external to Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh keeps network hardware exporters strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `2,215` stars, `757` forks, zero CVEs. | Complex MIB `generator/` toolchain. |
| `Dockerfile.distroless`, `auth-split-migration.md`. | Open `/snmp` endpoint risks UDP SSRF. |

| Opportunities | Threats |
| :--- | :--- |
| Bridges legacy switches/PDUs into `prometheus`. | Modern switches move toward gNMI streaming. |
| `snmp-mixin/` accelerates dashboard rollout. | Plaintext SNMPv2c remains weak in field gear. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `snmp_exporter` strictly as an optional external network-metrics **`Interop`** target using split SNMPv3 auth (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | snmp_exporter (`v0.31.0`) | blackbox-exporter | node-exporter | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Daemon + gen) | Go (Daemon) | Go (Daemon) | Pure Rust (`srx-verify`) |
| Primary target | SNMP devices | HTTP/TCP/ICMP | Linux hosts | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund management-VLAN isolation, MIB curation, and SNMPv3 credential rotation.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants hardware network telemetry inside the same `prometheus` stack as compute clusters (`v0.31.0`).
* **SRE / operator:** Wants secret-separated `auth-split-migration.md` configs and distroless runtime images.
* **Developer:** Consumes network interface metrics indirectly when debugging packet loss or link saturation.
* **Switching costs and lock-in:** Low — uses standard SNMP MIBs and Prometheus OpenMetrics text.

---

## STRIDE Threat Model

| Category | Risk in snmp_exporter (`v0.31.0`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged UDP SNMP reply | Require SNMPv3 auth/priv verification |
| **Tampering** | Poisoned MIB alters OID mapping | Build `snmp.yml` in reviewed offline CI |
| **Repudiation** | Missing audit of config changes | Hash `snmp.yml` & `v0.31.0` in `srx-verify` |
| **Information Disclosure** | Community string sniffed in transit | Mandate SNMPv3 encryption & split auth |
| **Denial of Service** | Open `/snmp` walks overload switches | Firewall `/snmp` & cap scrape intervals |
| **Elevation of Privilege** | Write-enabled SNMP creds configured | Restrict device views strictly read-only |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Switch CPU spike from walk | High | Medium | Dropped network packets | Device CPU / timeout alert | Narrow OID module & widen interval |
| Community string leak | High | Medium | Network inventory exposure | Config scan alert | Migrate to SNMPv3 auth/priv |
| Open `/snmp` SSRF abuse | High | Low | Internal network probing | Firewall/ingress audit | Allow only Prometheus scraper IP |
| Bad MIB generation | Low | Medium | Missing OID metrics | `config_test.go` / CI check | Fix MIB deps & regenerate |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Network SRE, bare-metal, and platform teams monitoring switches, routers, and PDUs via `prometheus`. |
| **Positioning & Messaging** | Official Prometheus SNMP exporter for querying network hardware OIDs. |
| **Distribution & Acquisition Channels** | Distributed via `prometheus/snmp_exporter` (`2,215` stars), distroless images, and Helm charts. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); CNCF Prometheus governance. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from organizations running `prometheus` on hybrid/on-prem networks. |
| **Ecosystem, Partnerships & Moats** | `757` forks, `generator/`, `snmp-mixin/`, `auth-split-migration.md`, `SECURITY.md`. |
| **Retention, Expansion & Risks** | Streaming gNMI telemetry slowly supersedes SNMP on newer datacenter hardware. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave SNMP pollers external.
* **Split-auth `Interop`:** Record `v0.31.0` pins and `snmp.yml` hashes inside `srx-verify` (`ADR-0008`).
* **SNMPv3-only posture:** Reject plaintext community strings and open `/snmp` endpoints.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes snmp_exporter Effective Today

* Provides the official **`Apache-2.0`** Prometheus SNMP exporter (`v0.31.0`, `2,215` stars, `757` forks, `91` issues) with `generator/`, `auth-split-migration.md`, `Dockerfile.distroless`, `SECURITY.md`, and zero published GitHub Security Advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go network pollers strictly out-of-process (`ADR-0008`).
* **Module receipts:** Tracks `v0.31.0` digests and `snmp.yml` hashes inside `srx-verify`.
* **Peer alignment:** Sits beside `prometheus`, `blackbox-exporter`, `node-exporter`, and `windows-exporter` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Committing plaintext SNMPv2c community strings directly inside generated module files.
* Exposing `/snmp?target=` scraping endpoints without strict firewall allowlists.
* Embedding Go network telemetry exporters inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [prometheus/snmp_exporter Repository (Apache-2.0)](https://github.com/prometheus/snmp_exporter)
* [snmp_exporter `v0.31.0` Release Notes](https://github.com/prometheus/snmp_exporter/releases/tag/v0.31.0)
* [snmp_exporter `auth-split-migration.md`](https://github.com/prometheus/snmp_exporter/blob/main/auth-split-migration.md)
* [snmp_exporter `SECURITY.md`](https://github.com/prometheus/snmp_exporter/blob/main/SECURITY.md)

---

## Cross-References

* [Prometheus Dossier](../prometheus/README.md)
* [blackbox-exporter Dossier](../blackbox-exporter/README.md)
* [node_exporter Dossier](../node-exporter/README.md)
* [windows_exporter Dossier](../windows-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
