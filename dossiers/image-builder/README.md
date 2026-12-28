# Kubernetes Image Builder

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [kubernetes-sigs/image-builder](https://github.com/kubernetes-sigs/image-builder) | [Image Builder Docs](https://image-builder.sigs.k8s.io/)
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` verified)
* **Language / Stack:** **Packer / Ansible / Make** node image build templates for Cluster API (`images/`, `docs/`, `Makefile`, `cloudbuild.yaml`, `netlify.toml`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **Kubernetes Image Builder** (`kubernetes-sigs/image-builder`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `kubernetes-sigs/image-builder` | SPDX `Apache-2.0` | release `v0.1.55` | stars `554` | pushed `2026-12-25` | verified `2026-12-28` (`github-graphql+rest`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Minimal | Build orchestration driven through `Makefile` targets invoking external `packer` and Ansible under `images/`. |
| **TUI** | None | Non-interactive VM/node image build pipeline only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Infrastructure image templates; no bundled IDE extension. |
| **Web** | None | Documentation site built from `docs/` and `netlify.toml` (`image-builder.sigs.k8s.io`). |
| **Mobile** | None | No native mobile app. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `554` stars, `514` forks, and `28` open issues on `kubernetes-sigs/image-builder` (`main` branch).
* **Verified releases:** `v0.1.55` (`2026-07-13`), `v0.1.54` (`2026-07-10`), `v0.1.53` (`2026-07-01`), `v0.1.52` (`2026-05-06`), and `v0.1.50` (`2026-04-01`), pushed `2026-12-25`.
* **Build & governance files:** Ships `images/`, `docs/`, `Makefile`, `cloudbuild.yaml`, `netlify.toml`, `OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, and `SECURITY_CONTACTS`.
* **Security reporting note:** Ships **`SECURITY_CONTACTS` (no root `SECURITY.md` observed**; GitHub exposes `securityPolicyUrl`); `0` published GitHub Security Advisories verified live (`2026-12-28` HTTP 200).

---

## Core Concepts and Technical Mechanisms

* **Multi-cloud image templates (`images/`):** Encodes Packer definitions and Ansible roles producing Kubernetes-ready VM images for AWS, Azure, GCP, vSphere, and QEMU targets.
* **Make-driven build interface (`Makefile`):** Standardizes provider variables, Kubernetes version pins, and container runtime inputs.
* **Upstream CI pipelines (`cloudbuild.yaml`):** Executes automated image verification and build jobs on Google Cloud Build.
* **High fork ratio (`514` forks across `554` stars):** Platform teams routinely fork templates to inject enterprise hardening, CIS checks, and custom CA bundles.
* **Documentation publishing (`docs/`, `netlify.toml`):** Hosts provider guides and variable references at `image-builder.sigs.k8s.io`.
* **Kubernetes SIG governance (`OWNERS`, `OWNERS_ALIASES`, `RELEASE.md`, `SECURITY_CONTACTS`):** Operates under SIG Cluster Lifecycle alongside Cluster API.
* **Active pre-1.0 cadence (`v0.1.55`, `v0.1.54`, `v0.1.53`, `v0.1.52`, `v0.1.50`):** Five releases shipped across four months through July `2026`, with commits pushed `2026-12-25`.
* **Low open backlog (`28` open issues):** Focused provider template maintenance.
* **Security contact layout:** Ships `SECURITY_CONTACTS` and GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Complements `cluster-api`, `cluster-api-operator`, `packer`, & `kind`:** Builds immutable node OS images consumed directly by Cluster API machine deployments.
* **Why Sharbh uses it as Interop:** Sharbh keeps its core runtime pure Rust and classifies **`Apache-2.0`** `Kubernetes Image Builder` strictly as an optional external infrastructure build **`Interop`** template set (`ADR-0008`).

```mermaid
flowchart LR
    Src["image-builder Templates (v0.1.55)"] --> Pkr["packer + Ansible"]
    Pkr --> Img["Immutable Node OS Image"]
    CAPI["cluster-api MachineDeployment"] --> Img
    Sharbh["Sharbh / srx-verify (Infra Interop)"] --> Src
```

---

## Release Notes and Feature Evolution

* **`v0.1.55` (`2026-07-13`, pushed `2026-12-25`, `554` stars, `Apache-2.0`):** Latest release after `v0.1.54` (`2026-07-10`), `v0.1.53` (`2026-07-01`), `v0.1.52` (`2026-05-06`), and `v0.1.50` (`2026-04-01`).
* **Frequent pre-1.0 patch cycle:** Tracks Kubernetes minor releases and provider OS updates actively with December `2026` pushes.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** `images/`, `Makefile` build variables, `docs/`, and provider JSON/YAML overrides.
* **Security scope:** Pin `v0.1.55` template commits, verify base OS image signatures and downloaded Kubernetes binary checksums, avoid embedding static secrets inside baked node images, and note **`SECURITY_CONTACTS` (no root `SECURITY.md` observed)**.
* **Keybindings:** None; batch image build templates.

---

## Developer Workflow Analysis

1. **Pin template tag (`v0.1.55`):** Select the verified release matching the target Kubernetes version.
2. **Customize hardening variables:** Layer organization CA certificates and OS hardening overrides cleanly.
3. **Run Packer build (`Makefile`):** Produce immutable machine images for `cluster-api` providers.
4. **Archive receipts:** Store `v0.1.55` template hashes and resulting image digests inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `554` stars, `514` forks, and `28` open issues on `kubernetes-sigs/image-builder` (`Apache-2.0`).
* **Image build duration:** `Unmeasured` inside the Sharbh benchmark harness.
* **Idle RSS:** `Unmeasured` (offline build-time Packer/Ansible template repository).

---

## Security Posture, CVEs, and User Pain Points

* **Published GitHub Security Advisories (`0`, verified `2026-12-28` HTTP 200):** No published advisories on `kubernetes-sigs/image-builder`.
* **Security contact layout:** Ships `SECURITY_CONTACTS` with GitHub `securityPolicyUrl`, without a root `SECURITY.md`.
* **Baked secret risk:** Passing credentials carelessly into Ansible/Packer steps can leak secrets into shared VM images or build logs.
* **Upstream supply-chain trust:** Node images bundle OS packages, container runtimes, and Kubernetes binaries; unpinned URLs widen drift and tampering risk.

---

## Architectural Trade-offs and Limitations

* **Pre-baked `image-builder` images vs. cloud-init bootstrap:** Cuts Cluster API node boot time and runtime internet dependency, adding image rebuild pipelines for every OS CVE.
* **Packer/Ansible vs. pure Rust:** Multi-cloud VM imaging ecosystem, kept strictly outside Sharbh's pure-Rust core.
* **External `Interop` vs. embedded runtime:** Sharbh does not run VM image builders inside `srxd` (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| **`Apache-2.0`**, SIG-owned, zero advisories. | Pre-1.0 (`v0.1.55`); relies on external `packer`. |
| `514` forks; multi-cloud `cluster-api` support. | Image rebuild toil for every OS CVE patch. |

| Opportunities | Threats |
| :--- | :--- |
| Pairs with `cluster-api` & `cluster-api-operator`. | Managed node AMIs reduce custom builds. |
| Active commits pushed `2026-12-25`. | Fork drift across `514` enterprise copies. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `Kubernetes Image Builder` strictly as an optional external immutable-node **`Interop`** template set with checksum pinning (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | image-builder (`v0.1.55`) | packer | cluster-api | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | Source-available / external | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Packer / Ansible / Make | Go (Builder) | Go (Operators) | Pure Rust (`srx-verify`) |
| Primary role | K8s node images | General VM imaging | Cluster lifecycle | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund CI build compute and ongoing OS CVE image refresh pipelines.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Builds repeatable hardened Kubernetes node images for `cluster-api` across clouds (`v0.1.55`).
* **SRE / operator:** Replaces slow runtime `cloud-init` installs with deterministic pre-baked VM images.
* **Developer:** Tests Cluster API node upgrades against consistent pinned local/QEMU image builds.
* **Switching costs and lock-in:** Low — produces standard provider VM images (AMI, VHD, OVA, QCOW2).

---

## STRIDE Threat Model

| Category | Risk in image-builder (`v0.1.55`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Rogue mirror serves tampered K8s binary | Pin SHA256 checksums for every download |
| **Tampering** | Compromised fork alters Ansible role | Require signed commits & pin `v0.1.55` |
| **Repudiation** | Unknown source template for live node | Record template & image digests in `srx-verify` |
| **Information Disclosure** | Build secrets baked into VM image | Scrub temp files & use ephemeral CI creds |
| **Denial of Service** | Broken provider template blocks rebuilds | Keep previous verified image versions |
| **Elevation of Privilege** | Over-scoped cloud image-build IAM role | Restrict builder IAM to target image buckets |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Unpatched OS CVE in AMI | High | High | Fleet-wide exposure | Image vuln scan | Rebuild & roll `cluster-api` machines |
| Baked credential leak | Critical | Low | Cloud/cluster breach | Secret scan gate | Revoke key & delete compromised image |
| Upstream `packer` drift | Medium | Medium | Broken image build | CI build failure | Pin builder container & `v0.1.55` |
| Missing root `SECURITY.md` | Low | Low | Slight lookup friction | Policy audit | Use `SECURITY_CONTACTS` / policy URL |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Platform engineers and infrastructure teams running self-managed `cluster-api` fleets. |
| **Positioning & Messaging** | Official Kubernetes SIG tool building reproducible node OS images across cloud providers. |
| **Distribution & Acquisition Channels** | Distributed via `kubernetes-sigs/image-builder` (`554` stars, `514` forks) and `image-builder.sigs.k8s.io`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); Kubernetes SIG Cluster Lifecycle project. |
| **Sales Motion & Adoption Loop** | Pull-through adoption from teams deploying `cluster-api` across hybrid/on-prem clouds. |
| **Ecosystem, Partnerships & Moats** | Official Cluster API alignment, `SECURITY_CONTACTS`, zero advisories. |
| **Retention, Expansion & Risks** | Heavy fork drift (`514` forks) and cloud-managed Kubernetes AMI alternatives. |

### Sharbh Counter-GTM Playbook

* **Zero external runtime bloat:** Keep Sharbh core pure Rust and leave VM image builders external.
* **Verified image `Interop`:** Record `v0.1.55` template hashes and image digests inside `srx-verify` (`ADR-0008`).
* **Checksum-pinned builds:** Verify base OS images and Kubernetes binaries before every build.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes Kubernetes Image Builder Effective Today

* Provides the official **`Apache-2.0`** Kubernetes SIG Cluster Lifecycle image template set (`v0.1.55`, `554` stars, `514` forks, `28` issues) with `SECURITY_CONTACTS`, `cloudbuild.yaml`, and zero published advisories.

### 2. How Sharbh Outperforms or Uses It

* **Scoped external `Interop`:** Keeps Packer/Ansible build pipelines strictly out-of-process (`ADR-0008`).
* **Provenance receipts:** Tracks `v0.1.55` hashes and image digests inside `srx-verify`.
* **Peer alignment:** Sits beside `cluster-api`, `cluster-api-operator`, `packer`, and `kind`.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Baking static credentials or unverified upstream packages into immutable node images.
* Allowing forked templates to drift silently behind unpatched OS CVEs.
* Embedding external Packer/Ansible toolchains inside Sharbh's pure-Rust core runtime.

---

## Primary Sources

* [kubernetes-sigs/image-builder Repository (Apache-2.0)](https://github.com/kubernetes-sigs/image-builder)
* [image-builder `v0.1.55` Release Notes](https://github.com/kubernetes-sigs/image-builder/releases/tag/v0.1.55)
* [image-builder `SECURITY_CONTACTS`](https://github.com/kubernetes-sigs/image-builder/blob/main/SECURITY_CONTACTS)
* [Image Builder Documentation](https://image-builder.sigs.k8s.io/)

---

## Cross-References

* [Cluster API Dossier](../cluster-api/README.md)
* [Cluster API Operator Dossier](../cluster-api-operator/README.md)
* [Packer Dossier](../packer/README.md)
* [kind Dossier](../kind/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
