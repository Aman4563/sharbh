# Security Profiles Operator

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/security-profiles-operator](https://github.com/kubernetes-sigs/security-profiles-operator)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified; note `recorder.bpf.c` / `.o` artifacts stay strictly out-of-process)
* **Language / Stack:** **Go + C (eBPF)** (`go 1.27.0`, toolchain `go1.27.5`, `k8s.io/api v0.37.4`, `k8s.io/client-go v0.37.4`, `github.com/opencontainers/runc v1.6.0`, `runtime-spec v1.3.0`, `image-spec v1.1.1`, `github.com/sigstore/sigstore-go v1.4.1`, `rekor v1.6.5`) Kubernetes operator for seccomp, SELinux, and AppArmor profiles (`api/`, `cmd/`, `deploy/`, `internal/`, `Dockerfile.ubi`, `SECURITY.md`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Security Profiles Operator** (`kubernetes-sigs/security-profiles-operator`, alias `kubernetes-sigs/seccomp-operator`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/security-profiles-operator` | SPDX `Apache-2.0` | release `v1.1.3` | stars `890` | pushed `2026-12-25` | verified `2026-12-29` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Partial | Operator daemon (`cmd/`), `spoc` CLI helper, and Kubernetes CRDs (`api/`). |
| **TUI** | None | No terminal UI. |
| **Desktop GUI** | None | No desktop UI. |
| **IDE** | None | No bundled IDE extension. |
| **Web** | None | Docs in repository; no native web dashboard. |
| **Mobile** | None | No mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `890` stars, `145` forks, `6` open issues, and `15` open PRs on `kubernetes-sigs/security-profiles-operator` (`main` branch, HEAD `6fbc5faaae` committed `2026-12-18`, pushed `2026-12-25`).
* **Verified releases:** Latest **`v1.1.3`** (`2026-12-01`), after `v1.1.2` (`2026-10-29`), `v1.1.1` (`2026-10-05`), and `v1.1.0` (`2026-09-23`).
* **Live Security Advisories (`0`, verified `2026-12-29`):** Zero active GitHub Security Advisories; ships **`SECURITY.md`** and **`SECURITY_CONTACTS`**.
* **Verified redirect alias:** `kubernetes-sigs/seccomp-operator` redirects to `kubernetes-sigs/security-profiles-operator` (verified `2026-12-29`).

---

## Core Concepts and Technical Mechanisms

* **Multi-LSM Kubernetes operator (`api/`, `cmd/`, `deploy/`):** Distributes and reconciles `SeccompProfile`, SELinux, and AppArmor policies consistently across cluster worker nodes.
* **eBPF syscall recorder (`internal/pkg/daemon/bpfrecorder/bpf/recorder.bpf.c`):** Captures workload syscall activity inside node daemons using prebuilt CO-RE artifacts (`recorder.bpf.o.amd64`, `recorder.bpf.o.arm64`, `bpf_d_path_tetragon.h`).
* **Local recording helper (`spoc`):** Provides CLI profile recording and inspection utilities patched alongside the Helm chart in `v1.1.3`.
* **Log and JSON enrichers (`internal/`):** Enriches audit logs into structured policy recordings; status reporting fixed in `v1.1.3` across recordings, bindings, and `SPOD`.
* **OCI profile distribution (`github.com/opencontainers/image-spec v1.1.1`, `runc v1.6.0`):** Packages security profiles as OCI artifacts and records seccomp base profiles against `runc v1.6.0` and `runtime-spec v1.3.0`.
* **Sigstore profile signing (`github.com/sigstore/sigstore-go v1.4.1`, `rekor v1.6.5`):** Supports cryptographically verifying signed security profile artifacts fetched from registries.
* **Current Go & Kubernetes baseline (`go 1.27.0`, toolchain `go1.27.5`, `k8s.io/api v0.37.4`):** Tracks fresh `k8s.io/client-go v0.37.4` and Go security releases.
* **Image scan remediation (`v1.1.3`, `#3683`):** Rebuilt with Go `1.27.4` and OpenTelemetry `v1.47.0` to fix `CVE-2026-97054` and `CVE-2026-128085` flagged in `v1.1.2` image scans.
* **Enterprise container builds (`Dockerfile.ubi`):** Ships UBI-based container definitions supporting regulated Linux distributions.
* **Governance & alias continuity (`SECURITY.md`, `SECURITY_CONTACTS`, `kubernetes-sigs/seccomp-operator`):** Maintains strong Kubernetes SIG security hygiene with only `6` open issues after evolving from `seccomp-operator`.
* **Why Sharbh uses it as Interop:** Sharbh uses pure-Rust `landlock`/`seccompiler` natively for local sandboxing and treats **`Apache-2.0`** `security-profiles-operator` strictly as an optional external Kubernetes LSM **`Interop`** operator (`ADR-0008`).

```mermaid
flowchart LR
    CR["Seccomp / SELinux / AppArmor CRs"] --> SPO["SPO Operator (v1.1.3)"]
    SPO --> SPOD["SPOD Daemon (recorder.bpf.c / runc v1.6.0)"]
    SPOD --> Verify["sigstore-go v1.4.1 + Rekor"]
    Sharbh["Sharbh / srx-verify (LSM Interop)"] --> CR
```

---

## Release Notes and Feature Evolution

* **`v1.1.3` (`2026-12-01`, `main` `6fbc5faaae`, pushed `2026-12-25`, `890` stars, `Apache-2.0`):** Fixes in recorders, log/JSON enrichers, recording/binding/`SPOD` status reporting, Helm chart, and `spoc`. Built with Go `1.27.4` and OpenTelemetry `v1.47.0` fixing `CVE-2026-97054` and `CVE-2026-128085` (`#3683`); seccomp base profiles recorded against `runc v1.6.0`.
* **`v1.1.2` (`2026-10-29`):** Previous patch release flagged by image scans (`#3683`) remediated in `v1.1.3`.
* **`v1.1.1` (`2026-10-05`) & `v1.1.0` (`2026-09-23`):** Earlier `v1.1` milestones preceding the `v1.1.3` hardening rollup.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** CRD specs under `api/`, Helm chart values, `deploy/` manifests, `SPOD` daemon config, and `spoc` CLI flags.
* **Base profile alignment:** Record/validate seccomp baselines against `runc v1.6.0` and `runtime-spec v1.3.0`.
* **Trust scope:** Node `SPOD` daemons require privileged kernel/eBPF access to record syscalls and install LSM profiles; keep `recorder.bpf.c` / `.o` strictly out-of-process and pin **`v1.1.3+`** digests.
* **Keybindings:** None; Kubernetes operator and `spoc` CLI.

---

## Developer Workflow Analysis

1. **Deploy operator:** Install `security-profiles-operator` **`v1.1.3+`** via Helm chart or `deploy/` manifests.
2. **Record baseline profile:** Run the eBPF recorder or `spoc` against staging workloads matching `runc v1.6.0`.
3. **Sign & bind policy:** Publish OCI profiles verified via `sigstore-go v1.4.1` and bind them to target namespaces.
4. **Archive audit receipts:** Record deployed `v1.1.3+` digest, `CVE-2026-97054` / `CVE-2026-128085` clearance, and profile bindings inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `890` stars, `145` forks, `6` open issues, and `15` open PRs on `kubernetes-sigs/security-profiles-operator` (`Apache-2.0`).
* **Syscall recorder overhead:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (in-cluster Go operator + privileged `SPOD` DaemonSet).

---

## Security Posture, CVEs, and User Pain Points

* **Live GitHub Security Advisories (`0`, verified `2026-12-29`):** Zero active advisories on the repository.
* **Rapid scan remediation (`#3683`):** `v1.1.3` bumped Go to `1.27.4` and OpenTelemetry to `v1.47.0` to resolve `CVE-2026-97054` and `CVE-2026-128085` found in `v1.1.2` container scans.
* **Privileged daemon boundary:** Node `SPOD` recorders hold elevated Linux capabilities to inspect syscalls and write host seccomp/SELinux/AppArmor files; disable recording mode in hardened production clusters once profiles stabilize.
* **External eBPF boundary:** Prebuilt `recorder.bpf.o.amd64` / `arm64` artifacts and `bpf_d_path_tetragon.h` remain strictly out-of-process from Sharbh's pure-Rust workspace.

---

## Architectural Trade-offs and Limitations

* **Automated policy recording vs. host privilege:** Recording syscalls via eBPF accelerates least-privilege profile authoring, yet requires privileged node daemons during capture.
* **Linux-only LSM scope:** Seccomp, SELinux, and AppArmor policies apply strictly to Linux worker nodes, not macOS/Windows hosts.
* **External `Interop` vs. embedded runtime:** Kept strictly out-of-process; Sharbh relies on native Rust `landlock` and `seccompiler` locally (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, `SECURITY.md`, `6` open issues. | Privileged `SPOD` node daemon required. |
| `v1.1.3` fixes + `sigstore-go v1.4.1` signing. | Linux-only; prebuilt `.o` BPF boundary. |

| Opportunities | Threats |
| :--- | :--- |
| Automated least-privilege seccomp profiles. | Overly permissive recorded syscalls. |
| OCI + `runc v1.6.0` base alignment. | Kernel drift breaking eBPF CO-RE probes. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `security-profiles-operator` strictly as an optional external Kubernetes LSM **`Interop`** operator pinned at **`>= v1.1.3`** (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | Security Profiles Operator (`v1.1.3`) | OpenTelemetry OBI (`v1.0.1`) | Stargz Snapshotter (`v0.19.1`) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go + C/eBPF (`go 1.27.0`) | Go + C/eBPF (`go 1.26.0`) | Go (`go 1.26.6`) | Pure Rust |
| Primary role | K8s seccomp/SELinux/AppArmor | eBPF OTel auto-instrument | Lazy `estargz` image mount | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** license; low maintenance cost, reducing manual syscall auditing labor on Linux Kubernetes fleets.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Rolls out uniform seccomp, SELinux, and AppArmor profiles across multi-node Linux Kubernetes clusters via GitOps CRDs.
* **SRE / operator:** Tracks `v1.1.3+` container scan fixes (`CVE-2026-97054`, `CVE-2026-128085`), `runc v1.6.0` base profiles, and `SPOD` status reports.
* **Developer:** Records minimal syscall allowlists locally with `spoc` or eBPF capture before shipping hardened containers.
* **Switching costs and lock-in:** Low — output seccomp/SELinux/AppArmor policies follow standard Linux/OCI formats; migration friction involves replacing operator binding CRDs, and churn triggers include privileged-daemon restrictions or kernel incompatibilities.

---

## STRIDE Threat Model

| Category | Risk in Security Profiles Operator (`v1.1.3`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Forged OCI security profile artifact | Verify signatures via `sigstore-go v1.4.1` + Rekor |
| **Tampering** | Weakened `SeccompProfile` CR edits | Gate CRD write RBAC to security admins |
| **Repudiation** | Unrecorded policy binding changes | Archive `SPOD` bindings & digests in `srx-verify` |
| **Information Disclosure** | Audit enricher logs leak args | Scope log/JSON enrichers & redact exports |
| **Denial of Service** | Over-strict profile crashes workload | Test recorded profiles in staging against `runc v1.6.0` |
| **Elevation of Privilege** | Permanently enabled privileged recorder | Disable eBPF capture in prod once profiles land |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Missing syscall blocks prod pod | Medium | High | Pod crash / `EPERM` failure | Audit log enricher event | Re-record in staging & update profile |
| Container scan CVEs (`v1.1.2`) | Medium | Low | Vulnerable Go/OTel in `SPOD` | Image scan (`#3683`) | Upgrade to **`v1.1.3+`** |
| Kernel CO-RE probe load failure | Low | Medium | Recording disabled on node | `SPOD` readiness alert | Align kernel headers or use log enricher |
| Leftover recorder privilege | High | Low | Elevated node attack surface | Cluster policy audit | Disable recorder feature flag in prod |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Regulated Kubernetes platform teams enforcing CIS, NIST, or zero-trust node policies. |
| **Positioning & Messaging** | Official Kubernetes SIG operator simplifying seccomp, SELinux, and AppArmor lifecycle. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/security-profiles-operator` (`890` stars), Helm, and `Dockerfile.ubi`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); community-governed SIG Security subproject. |
| **Sales Motion & Adoption Loop** | Adopted directly as teams move beyond default `RuntimeDefault` seccomp baselines. |
| **Ecosystem, Partnerships & Moats** | `runc v1.6.0`, Sigstore signing, UBI images, and `seccomp-operator` heritage. |
| **Retention, Expansion & Risks** | Requires balancing privileged `SPOD` capture daemons against hardened prod baselines. |

### Sharbh Counter-GTM Playbook

* **Pure-Rust local sandboxing:** Sharbh ships native `landlock` and `seccompiler` locally without requiring a privileged Kubernetes daemon.
* **Verified `Interop`:** Pin **`v1.1.3+`**, verify signed OCI profiles, and record `kubernetes-sigs/seccomp-operator` alias hygiene (`ADR-0008`).
* **Out-of-process eBPF:** Keep `recorder.bpf.c` / `.o` artifacts strictly outside Sharbh's workspace.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Security Profiles Operator Effective Today

* Active **`Apache-2.0`** SIG Security operator (`890` stars, `145` forks, `6` open issues, `v1.1.3`) aligning `k8s.io v0.37.4`, `go 1.27.5`, `runc v1.6.0`, `sigstore-go v1.4.1`, `spoc`, `Dockerfile.ubi`, `SECURITY.md`, `SECURITY_CONTACTS`, and fast remediation of `CVE-2026-97054` / `CVE-2026-128085` (`#3683`).

### 2. How Sharbh Outperforms or Uses It

* **External LSM `Interop`:** Complements Sharbh's native pure-Rust `landlock`/`seccompiler` sandboxing when targeting Linux Kubernetes clusters (`ADR-0008`).
* **Hardened baseline:** Pins **`>= v1.1.3`** and verifies Sigstore-signed profile digests inside `srx-verify`.
* **Alias hygiene:** Records `kubernetes-sigs/seccomp-operator` -> `kubernetes-sigs/security-profiles-operator` in `dossiers/sources.md`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Leaving privileged syscall-recording daemons active permanently on production hosts.
* Shipping container images containing unresolved Go/OTel scan CVEs (`#3683`).
* Coupling local developer sandboxing to cluster-only Kubernetes CRDs.

---

## Primary Sources

* [kubernetes-sigs/security-profiles-operator Repository (Apache-2.0)](https://github.com/kubernetes-sigs/security-profiles-operator)
* [Security Profiles Operator `v1.1.3` Release Notes](https://github.com/kubernetes-sigs/security-profiles-operator/releases/tag/v1.1.3)
* [Security Profiles Operator `SECURITY.md`](https://github.com/kubernetes-sigs/security-profiles-operator/blob/main/SECURITY.md)

---

## Cross-References

* [Linux Landlock + seccompiler Dossier](../linux-landlock-seccompiler/README.md)
* [OpenTelemetry eBPF Instrumentation Dossier](../opentelemetry-ebpf-instrumentation/README.md)
* [Stargz Snapshotter Dossier](../stargz-snapshotter/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
