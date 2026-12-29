# SSL Exporter

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [ribbybibby/ssl_exporter](https://github.com/ribbybibby/ssl_exporter)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Go** (`client_golang v1.19.1`, `kingpin/v2`, `go-kit/log`) multi-target Prometheus exporter for TLS certificates (`ssl_exporter.go`, `ssl_exporter_test.go`, `config/`, `contrib/`, `examples/`, `prober/`, `test/`, `.goreleaser.yaml`, `Dockerfile`, `Dockerfile.local`, `Makefile`, `README.md`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **SSL Exporter** (`ribbybibby/ssl_exporter`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `ribbybibby/ssl_exporter` | SPDX `Apache-2.0` | release `v2.4.3` | stars `599` | pushed `2024-11-11` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Exporter daemon binary (`ssl_exporter.go`) listening on `:9219` with `/probe` and `/metrics` handlers. |
| **TUI** | None | Headless TLS certificate prober only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Observability exporter; no bundled IDE extension. |
| **Web** | None | Serves HTTP `/metrics` and `/probe` endpoints; docs reside in `README.md` and `contrib/`. |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `599` stars, `103` forks, and `24` open issues on `ribbybibby/ssl_exporter` (`master` branch, HEAD `6037c98a7` committed `2024-09-03`, pushed `2024-11-11`).
* **Verified releases:** Latest **`v2.4.3`** (`2024-04-28`), after `v2.4.2` (`2022-07-15`), `v2.4.1` (`2022-05-07`), and `v2.4.0` (`2021-12-23`) — roughly a **25-month push inactivity gap** and **32-month tag gap** as of `2026-12-29`.
* **CLI flags (`kingpin`, `ssl_exporter.go`):** `--web.listen-address` (`:9219`), `--web.metrics-path` (`/metrics`), `--web.probe-path` (`/probe`), `--config.file` (optional YAML module config), plus `promlog` flags.
* **Timeout header:** Reads `X-Prometheus-Scrape-Timeout-Seconds` (default `10s`) when a module omits an explicit timeout.
* **Security reporting note:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed; `0` published GitHub Security Advisories verified live (`2026-12-29` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Multi-target `/probe` pattern (`ssl_exporter.go`, `prober/`):** Accepts `?target=...&module=...` queries (falling back to `default_module`) and returns per-target TLS certificate metrics via a fresh Prometheus registry.
* **Modular prober config (`config/`, `examples/`):** Supports probing TLS endpoints, files, Kubernetes secrets (using `FieldSelector` for TLS secrets added in `v2.4.0` PR `#82`), and other configured sources.
* **Kubernetes secret filtering (`v2.4.0`):** Restricts secret listings via field selectors to reduce memory and API overhead.
* **Timeout bounding:** Mirrors Prometheus `blackbox_exporter` timeout parsing from `X-Prometheus-Scrape-Timeout-Seconds`.
* **Contrib dashboards (`contrib/`):** Bundles example Grafana dashboards and Prometheus configs.
* **Aging `2024` dependency baseline:** Pins `golang.org/x/crypto v0.22.0`, `prometheus/common v0.53.0`, and `prometheus/client_golang v1.19.1` with no pushes after `2024-11-11`.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `SSL Exporter` strictly as an optional external legacy certificate-probing **`Interop`** target (`ADR-0008`).

```mermaid
flowchart LR
    Prom["Prometheus Server"] -->|"/probe?target=host:443"| SSL["ssl_exporter (:9219, v2.4.3)"]
    Cfg["config.file (modules)"] --> SSL
    SSL --> TLS["Remote TLS / Local Cert / K8s Secret"]
    SSL --> Metrics["Expiry & Chain Metrics"]
    Sharbh["Sharbh / srx-verify (TLS Interop)"] --> SSL
```

---

## Release Notes and Feature Evolution

* **`v2.4.3` (`2024-04-28`, pushed `2024-11-11`, `599` stars, `Apache-2.0`):** Bumped `prometheus/common` to `0.53.0` (`#172`), `golang.org/x/crypto` to `0.22.0` (`#170`), and `prometheus/client_golang` (`#174`).
* **`v2.4.2` (`2022-07-15`) & `v2.4.1` (`2022-05-07`):** Dependency bumps and `v2` Go module path alignment.
* **`v2.4.0` (`2021-12-23`):** Added `default_module` and `target` config options, moved Grafana dashboards to `contrib/`, and added TLS secret `FieldSelector` (`#82`).

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** Optional YAML config passed via `--config.file`, plus `examples/` and `contrib/`.
* **Key flags:** `--web.listen-address` (`:9219`), `--web.metrics-path` (`/metrics`), `--web.probe-path` (`/probe`), `--config.file`.
* **Security scope:** Restrict `/probe` access to trusted internal Prometheus servers to prevent SSRF/port probing, plan rebuilds or migration away from stale `2024` dependencies (`x/crypto v0.22.0`), pin digests, and note **no root `SECURITY.md` or `SECURITY_CONTACTS` observed**.
* **Keybindings:** None; headless Prometheus prober.

---

## Developer Workflow Analysis

1. **Define modules:** Configure TLS, file, or Kubernetes secret modules inside `--config.file`.
2. **Restrict `/probe`:** Place `:9219` behind internal network policies or auth proxies so arbitrary targets cannot be probed.
3. **Track staleness:** Audit the ~25-month push gap and `x/crypto v0.22.0` pin before production deployment.
4. **Archive receipts:** Record `v2.4.3` digests and dependency-age risk inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `599` stars, `103` forks, and `24` open issues on `ribbybibby/ssl_exporter` (`Apache-2.0`).
* **Probe latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (Go exporter daemon).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-29` HTTP 200):** No published advisories on `ribbybibby/ssl_exporter`.
* **Security contact layout:** No root `SECURITY.md` or `SECURITY_CONTACTS` observed in the repository root.
* **~25-month inactivity / ~32-month tag gap:** No commits pushed since `2024-11-11` and no release since `2024-04-28` (`v2.4.3`), leaving `x/crypto v0.22.0` and `client_golang v1.19.1` significantly behind current baselines.
* **SSRF probe surface:** Multi-target `/probe?target=...` endpoints act as network probes and must never be exposed publicly without ACLs.

---

## Architectural Trade-offs and Limitations

* **`ssl_exporter` vs. `blackbox_exporter`:** Offers deeper certificate-chain and Kubernetes TLS secret inspection, at the cost of stalled upstream maintenance since late `2024`.
* **Pull-based prober vs. `cert-manager` native metrics:** Supplements environments lacking `cert-manager`, while adding an extra network-probing daemon.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process from Sharbh's pure-Rust core (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `599` stars, zero advisories. | ~25m push / ~32m tag inactivity gap. |
| Probes remote TLS, files, and K8s TLS secrets. | Aging `2024` deps; no root `SECURITY.md`. |

| Opportunities | Threats |
| :--- | :--- |
| Simple drop-in for TLS expiry alerting. | Unpatched Go/`x/crypto` CVEs since `2024`. |
| `FieldSelector` reduces K8s secret API load. | Open `/probe` endpoint enables SSRF. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `SSL Exporter` strictly as an optional external legacy **`Interop`** target and prefer actively maintained `blackbox_exporter` or `cert-manager` metrics for new clusters (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | ssl_exporter (`v2.4.3`) | cert-manager (native) | nginx-exporter (`v1.5.5`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (Prober) | Go (K8s Controller) | Go (Exporter) | Pure Rust (`srx-verify`) |
| Primary role | TLS cert expiry probing | K8s cert issuance/metrics | NGINX/Plus metrics | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams absorb custom rebuild/patching cost due to the ~25-month upstream inactivity gap.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Monitors TLS certificate expiry across endpoints, files, and Kubernetes secrets (`v2.4.3`).
* **SRE / operator:** Tracks expiry alerts inside Prometheus and restricts `/probe` access to internal networks.
* **Developer:** Receives early certificate-expiry alerts without writing custom TLS polling scripts.
* **Switching costs and lock-in:** Low — standard Prometheus metrics keep migration friction low; main churn triggers are the ~25-month inactivity gap and aging `2024` dependencies (`x/crypto v0.22.0`).

---

## STRIDE Threat Model

| Category | Risk in ssl_exporter (`v2.4.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged probe target DNS / MITM | Pin trusted CAs & internal DNS zones |
| **Tampering** | Writable `--config.file` alters probe modules | Lock config permissions & validate in Git |
| **Repudiation** | Unrecorded stale binary version | Flag `v2.4.3` age inside `srx-verify` |
| **Information Disclosure** | Public `/probe` leaks internal TLS hosts/SANs | Restrict `:9219` via NetworkPolicy / ACL |
| **Denial of Service** | Unbounded probe targets saturate sockets | Enforce scrape timeouts & rate limits |
| **Elevation of Privilege** | Overbroad K8s secret-read ClusterRole | Keep `FieldSelector` & namespace RBAC minimal |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched `x/crypto` CVE | High | High | Prober process exposure | SBOM scan | Rebuild on current Go or migrate to `blackbox_exporter` |
| Open `/probe` SSRF abuse | Medium | Medium | Internal host/cert enumeration | Network policy audit | Restrict `:9219` to Prometheus only |
| Slow target timeout | Low | Medium | Missed expiry scrapes | `probe_success == 0` | Tune `X-Prometheus-Scrape-Timeout-Seconds` |
| Missing `SECURITY.md` | Low | Low | Slower vuln reporting | Policy audit | Monitor upstream GitHub issues |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | SREs and platform teams needing multi-target TLS certificate expiry metrics in Prometheus. |
| **Positioning & Messaging** | Dedicated Prometheus exporter for remote TLS, file, and Kubernetes secret certificates. |
| **Distribution & Acquisition Channels** | Distributed via `ribbybibby/ssl_exporter` (`599` stars) and GitHub/container releases. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); independent community repository. |
| **Sales Motion & Adoption Loop** | Adopted directly as a TLS-focused complement to `blackbox_exporter`. |
| **Ecosystem, Partnerships & Moats** | Clean `blackbox_exporter`-style `/probe` API and Kubernetes TLS secret support. |
| **Retention, Expansion & Risks** | Stalled upstream activity since `2024-11-11` and aging dependency tree. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave TLS probers external.
* **Explicit staleness tracking:** Flag the ~25-month inactivity gap and `2024` deps inside `srx-verify` (`ADR-0008`).
* **Fail-closed probing:** Block public exposure of `/probe` endpoints in reviewed manifests.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes SSL Exporter Effective Today

* Offers a clean **`Apache-2.0`** multi-target TLS certificate exporter (`v2.4.3`, `599` stars, `103` forks) supporting remote endpoints, local certificate files, and Kubernetes TLS secrets with `FieldSelector`.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Go TLS probers strictly out-of-process (`ADR-0008`).
* **Staleness visibility:** Records `v2.4.3`, the ~25-month push gap, and `x/crypto v0.22.0` risk inside `srx-verify`.
* **Peer alignment:** Sits beside `cert-manager`, `csi-driver-spiffe`, and `nginx-prometheus-exporter`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Relying on unpatched `2024` cryptographic dependencies (`x/crypto v0.22.0`) without automated rebuilds.
* Exposing multi-target `/probe` endpoints without network ACLs.
* Embedding legacy Go certificate probers inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [ribbybibby/ssl_exporter Repository (Apache-2.0)](https://github.com/ribbybibby/ssl_exporter)
* [ssl_exporter `v2.4.3` Release Notes](https://github.com/ribbybibby/ssl_exporter/releases/tag/v2.4.3)
* [ssl_exporter `v2.4.0` Release Notes](https://github.com/ribbybibby/ssl_exporter/releases/tag/v2.4.0)

---

## Cross-References

* [cert-manager Dossier](../cert-manager/README.md)
* [cert-manager CSI Driver SPIFFE Dossier](../csi-driver-spiffe/README.md)
* [NGINX Prometheus Exporter Dossier](../nginx-prometheus-exporter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
