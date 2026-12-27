# runc

* **Category:** Section 16B. CNCF, Kubernetes & Open-Source Cloud-Native Infrastructure Continuum
* **Source / Distribution:** [opencontainers/runc](https://github.com/opencontainers/runc) *(`www.opencontainers.org/`)*
* **Access & License:** Open-source permissive, **`Apache-2.0`** (`LICENSE` and `NOTICE` verified)
* **Language / Stack:** **Go** OCI reference container runtime (`libcontainer/`, `internal/`, `types/`, `man/`, `contrib/`, `docs/`, `script/`, `tests/`, `vendor/`, `main.go`, `run.go`, `create.go`, `start.go`, `exec.go`, `delete.go`, `kill.go`, `pause.go`, `ps.go`, `list.go`, `state.go`, `events.go`, `update.go`, `checkpoint.go`, `restore.go`, `spec.go`, `signals.go`, `tty.go`, `init.go`, `rootless_linux.go`, `rlimit_linux.go`, `features.go`, `features_libpathrs.go`, `features_pathrslite.go`, `notify_socket.go`, `runc.keyring`, `CHANGELOG.md`, `CONTRIBUTING.md`, `EMERITUS.md`, `MAINTAINERS`, `MAINTAINERS_GUIDE.md`, `NOTICE`, `PRINCIPLES.md`, `RELEASES.md`, `SECURITY.md`, `THREAT_MODEL.md`, `VERSION`, `LICENSE`)
* **Sharbh Verdict:** **Interop**
* **Source Entry:** **runc** (`opencontainers/runc`)
<!-- srx:research:start -->
* **Verified Snapshot:** repo `opencontainers/runc` | SPDX `Apache-2.0` | release `v1.6.1` | stars `13,643` | pushed `2026-12-24` | verified `2026-12-27` (`github-graphql`)
<!-- srx:research:end -->

---

## Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| **CLI** | Full | Ships `runc` OCI lifecycle CLI (`main.go`, `create.go`, `run.go`, `exec.go`, `checkpoint.go`, `restore.go`, `man/`). |
| **TUI** | None | Headless low-level Linux container runtime CLI only. |
| **Desktop GUI** | None | No bundled desktop UI. |
| **IDE** | None | Low-level runtime binary; no bundled IDE extension. |
| **Web** | None | Specification and project docs hosted at `www.opencontainers.org/`. |
| **Mobile** | None | Linux container runtime only. |
| **Tablet** | None | No tablet UI. |
| **TV** | None | No wallboard display. |

### Hidden Flags, Environment Variables, and Wrappers

* **Verified repository scale:** `13,643` stars, `2,358` forks, and `112` open issues on `opencontainers/runc` (`main` branch).
* **Verified triple-branch synchronized releases:** `v1.6.1`, `v1.5.4`, and `v1.4.5` all shipped `2026-12-18`, following `v1.6.0` (`2026-11-27`) and `v1.3.7` (`2026-11-12`), pushed `2026-12-24`.
* **Exemplary security posture docs:** Root ships `SECURITY.md`, `THREAT_MODEL.md`, `PRINCIPLES.md`, `runc.keyring`, `.oss-scanner`, `RELEASES.md`, and `NOTICE`.
* **Path-safety hardening:** Tracks dedicated `features_libpathrs.go` and `features_pathrslite.go` integrations alongside `rootless_linux.go` and `rlimit_linux.go`.

---

## Core Concepts and Technical Mechanisms

* **OCI container lifecycle (`run.go`, `create.go`, `start.go`, `exec.go`, `delete.go`):** Implements the canonical OCI Runtime Specification for spawning, running, and tearing down Linux containers.
* **Core isolation engine (`libcontainer/`):** Manages Linux namespaces, cgroups, seccomp profiles, capabilities, and mount propagation underneath higher-level engines.
* **Rootless execution (`rootless_linux.go`, `rlimit_linux.go`):** Supports unprivileged user-namespace container execution with explicit resource limits.
* **Filesystem traversal hardening (`features_libpathrs.go`, `features_pathrslite.go`):** Integrates safe path-resolution APIs to defend against symlink and container-breakout races.
* **Checkpoint and restore (`checkpoint.go`, `restore.go`, `pause.go`):** Exposes stateful container snapshotting hooks for migration and debugging flows.
* **Runtime inspection (`list.go`, `ps.go`, `state.go`, `events.go`, `notify_socket.go`):** Reports live container status, PIDs, cgroup events, and readiness notifications.
* **Threat model and signing (`THREAT_MODEL.md`, `SECURITY.md`, `runc.keyring`, `.oss-scanner`):** Documents formal trust boundaries and cryptographic release verification keys in-tree.
* **Synchronized multi-branch patching (`v1.6.1`, `v1.5.4`, `v1.4.5`):** Ships aligned security and bug fixes simultaneously across three active minor series (`2026-12-18`).
* **Vendored Go build (`go.mod`, `go.sum`, `vendor/`, `Makefile`):** Keeps reproducible dependency inputs pinned directly inside the repository.
* **Governance and principles (`PRINCIPLES.md`, `MAINTAINERS`, `MAINTAINERS_GUIDE.md`, `EMERITUS.md`, `RELEASES.md`):** Preserves neutral Open Container Initiative stewardship.
* **Why Sharbh uses it as Interop:** Sharbh runs local ADE tasks natively in Rust without spawning nested rootful OCI runtimes, and classifies **`Apache-2.0`** `runc` strictly as an optional Linux container-runtime **`Interop`** layer underneath `containerd` or `podman` (`ADR-0008`).

```mermaid
flowchart LR
    Engine["containerd / podman (Peers)"] --> CLI["runc CLI (v1.6.1)"]
    CLI --> Lib["libcontainer/ & libpathrs"]
    Lib --> Kernel["Linux Namespaces / Cgroups / Seccomp"]
    Kata["Kata / gVisor / youki (Peers)"] --> Engine
    Sharbh["Sharbh / srx-verify (OCI Interop)"] --> CLI
```

---

## Release Notes and Feature Evolution

* **`v1.6.1`, `v1.5.4` & `v1.4.5` (`2026-12-18`, pushed `2026-12-24`, `13,643` stars, `Apache-2.0`):** Synchronized triple-branch patch release following `v1.6.0` (`2026-11-27`) and `v1.3.7` (`2026-11-12`).
* **Sustained release discipline:** Maintains parallel minor security lines clearly documented in `RELEASES.md` with verified `runc.keyring` signatures.
* **Lean issue backlog (`112` open issues, `2,358` forks):** Focused, high-maturity codebase relative to its foundational industry adoption.

---

## Application Settings, Keybindings, and Configuration Schema

* **Configuration paths:** OCI `config.json` bundles (`spec.go`), `features.go` capability queries, `runc.keyring`, `Makefile`, and `man/` CLI documentation.
* **Security scope:** Verify every release binary against `runc.keyring`, prefer `rootless_linux.go` unprivileged containers where supported, enable strict seccomp and no-new-privileges flags in OCI specs, and keep `v1.6.1`/`v1.5.4`/`v1.4.5` aligned with host Linux kernel patches.
* **Keybindings:** None; headless OCI runtime CLI.

---

## Developer Workflow Analysis

1. **Pin verified branch:** Select `v1.6.1`, `v1.5.4`, or `v1.4.5` matching the host `containerd` or `podman` matrix and verify against `runc.keyring`.
2. **Generate strict OCI spec:** Author minimal `config.json` bundles with read-only rootfs, dropped capabilities, and seccomp filters (`spec.go`).
3. **Run via parent engine:** Normally invoke `runc` indirectly through `containerd` or `podman` rather than manual ad-hoc CLI calls.
4. **Archive host receipts:** Record pinned `runc` versions, `features_libpathrs.go` flags, and kernel baselines inside `srx-verify`.

---

## Empirical Metrics and Benchmarks

* **Adoption signal:** `13,643` stars, `2,358` forks, and `112` open issues on `opencontainers/runc` (`Apache-2.0`).
* **Container spawn latency:** `Unmeasured` inside the Sharbh benchmark harness.
* **Runtime per-container RSS overhead:** `Unmeasured` by Sharbh.

---

## Security Posture, CVEs, and User Pain Points

* **Advisory verification note:** GitHub REST `security-advisories` returned HTTP 403 secondary rate limits on `2026-12-27`; inspect `SECURITY.md`, `THREAT_MODEL.md`, GitHub Security Advisories, and NVD for current CVEs (no CVEs invented).
* **Shared-kernel blast radius:** Because `runc` uses Linux kernel primitives directly (unlike microVMs such as `Kata Containers`), runtime or kernel flaws carry high host-escape impact.
* **Privileged mount and fd complexity:** Historical container-runtime threats revolve around symlink races, leaked file descriptors, and `/proc` handling—motivating `features_libpathrs.go`.
* **Rapid coordinated patching demand:** Teams must roll out synchronized tags (`v1.6.1`, `v1.5.4`, `v1.4.5`) quickly across fleets when advisories publish.

---

## Architectural Trade-offs and Limitations

* **Direct Linux kernel speed vs. VM isolation:** Zero hypervisor overhead compared to `Kata Containers` or `gVisor`, while sharing the host kernel security boundary.
* **Reference Go runtime vs. Rust alternatives:** Industry-standard ecosystem compatibility (`containerd`, `CRI-O`, `Podman`) compared to newer Rust OCI runtimes like `youki`.
* **External `Interop` vs. embedded runtime:** Sharbh keeps Linux container runtimes strictly out-of-process (`ADR-0008`).

---

## SWOT Analysis

| Strengths | Weaknesses |
| :--- | :--- |
| Foundational **`Apache-2.0`** OCI runtime (`13,643` stars). | Shares host Linux kernel without microVM isolation. |
| `THREAT_MODEL.md`, `SECURITY.md`, `runc.keyring`, `libpathrs`. | Linux-only; cannot run natively on macOS or Windows. |

| Opportunities | Threats |
| :--- | :--- |
| `features_libpathrs.go` hardens path-traversal defenses. | Rust `youki` and microVMs (`Kata`/`gVisor`) offer alternatives. |
| Synchronized triple-branch patches ease fleet ops. | Foundational status makes any flaw high-severity globally. |

* **Strategic takeaway:** Keep **`Apache-2.0`** `runc` as the canonical Linux OCI runtime **`Interop`** target alongside `containerd`, `youki`, `gVisor`, and `Kata Containers` (`ADR-0008`).

---

## Competitive Positioning and TCO

| Dimension | runc (`v1.6.1`) | youki (Peer) | Kata Containers (Peer) | Sharbh Core (`srxd`) |
| --- | --- | --- | --- | --- |
| Primary license | **`Apache-2.0`** | **`Apache-2.0`** | **`Apache-2.0`** | Clean-room `Apache-2.0` core |
| Verdict in Sharbh | **`Interop`** | **`Interop`** | **`Interop`** | Core platform |
| Implementation lang | Go (`libcontainer/`) | Rust | Go / Rust + VM | Pure Rust (`srx-verify`) |
| Primary focus | Reference OCI CLI | Fast Rust OCI CLI | MicroVM isolation | Local-first ADE |
| Idle RAM / footprint | `Unmeasured` | `Unmeasured` | `Unmeasured` | `<= 180 MiB` PSS budget (whole ADE) |

* **Operational TCO:** `$0` **`Apache-2.0`** OSS license; teams fund Linux fleet patching, seccomp hardening, and host-kernel update operations.

---

## Jobs-to-be-Done, Personas, and Switching Costs

* **Platform engineer:** Wants the canonical, battle-tested OCI runtime backing `containerd`, `CRI-O`, and `Podman` fleets with synchronized security branches.
* **Security engineer:** Wants `THREAT_MODEL.md`, `runc.keyring` verification, `rootless_linux.go`, and `features_libpathrs.go` path hardening.
* **Developer / operator:** Wants reproducible container execution matching production Linux OCI specs without hidden engine wrappers.
* **Switching costs and lock-in:** Low — standard OCI Runtime Spec (`config.json`) lets teams swap `runc`, `youki`, `gVisor`, or `Kata Containers` cleanly.

---

## STRIDE Threat Model

| Category | Risk in runc (`v1.6.1`) | Mitigation in Sharbh (`srx` / `ADR-0008`) |
| :--- | :--- | :--- |
| **Spoofing** | Altered `runc` binary replaces host runtime | Verify release checksums with `runc.keyring` |
| **Tampering** | Symlink race mutates host files on start | Enable `features_libpathrs.go` and strict mounts |
| **Repudiation** | Ad-hoc `runc exec` escapes engine audit | Drive lifecycle strictly via audited engines |
| **Information Disclosure** | Host `/proc` or fd leak exposes secrets | Restrict namespaces, seccomp, and `rlimit_linux.go` |
| **Denial of Service** | Unbounded fork/memory starves host node | Enforce cgroup v2 CPU/RAM/PID limits |
| **Elevation of Privilege** | Container breakout hits root host shell | Prefer `rootless_linux.go` and microVMs for untrusted code |

---

## Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Likelihood | Blast Radius | Detection | Recovery |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Container breakout flaw | Critical | Low | Full Linux host | Advisory monitor | Roll out synchronized `v1.6.1`/`v1.5.4`/`v1.4.5` |
| Rootfs symlink race | High | Low | Host filesystem write | Kernel/runtime audit | Build with `features_libpathrs.go` enabled |
| Unverified binary drop | Critical | Low | Supply-chain compromise | `runc.keyring` check | Reject unsigned binaries at install |
| Cgroup v2 config mismatch | Medium | Medium | Container start failure | `events.go` error log | Align `config.json` with host kernel |

---

## Go-to-Market (GTM) Strategy

| GTM Dimension | Strategy Analysis |
| :--- | :--- |
| **Target ICP & Buyer** | Linux cloud providers, Kubernetes node maintainers, and container-engine teams worldwide. |
| **Positioning & Messaging** | Markets the reference OCI container runtime implementation (`opencontainers.org`). |
| **Distribution & Acquisition Channels** | Distributed via `opencontainers/runc` (`13,643` stars), Linux distros, `containerd`, and `Podman`. |
| **Pricing, Packaging & Monetization** | Free **`Apache-2.0`** OSS (`$0`); embedded across commercial cloud and distro stacks. |
| **Sales Motion & Adoption Loop** | Adopted invisibly as the default low-level runtime inside nearly all Linux container stacks. |
| **Ecosystem, Partnerships & Moats** | OCI standard stewardship, `2,358` forks, and universal `containerd`/`CRI-O`/`Podman` default status. |
| **Retention, Expansion & Risks** | Rust `youki` and VM-backed sandboxes (`Kata`/`gVisor`) take specialized niches. |

### Sharbh Counter-GTM Playbook

* **Zero local rootful runtime requirement:** Keep Sharbh desktop/TUI workflows pure Rust and OS-portable.
* **Clean remote `Interop`:** Record pinned `runc` versions and `runc.keyring` checks in `srx-verify` (`ADR-0008`).
* **Untrusted-workload boundary:** Route untrusted execution toward `WASI`, microVMs, or rootless sandboxes.

---

## How Sharbh Surpasses or Uses This

### 1. What Makes runc Effective Today

* Provides the industry-standard **`Apache-2.0`** OCI reference runtime (`13,643` stars, `112` open issues) with `THREAT_MODEL.md`, `runc.keyring`, `features_libpathrs.go`, and triple-branch patches (`v1.6.1`, `v1.5.4`, `v1.4.5`).

### 2. How Sharbh Outperforms or Uses It

* **Scoped Linux `Interop`:** Leaves low-level OCI execution strictly out-of-process behind higher-level engines (`ADR-0008`).
* **Supply-chain discipline:** Tracks `runc.keyring` verification, `libpathrs` flags, and patch alignment inside `srx-verify`.
* **Peer alignment:** Complements `containerd`, `CRI-O`, `Podman`, `youki`, `gVisor`, and `Kata Containers` dossiers.

### 3. Structural Weaknesses That Sharbh Refuses to Inherit

* Sharing a rootful host Linux kernel with untrusted agent-generated code.
* Installing unverified runtime binaries without `runc.keyring` validation.
* Assuming Linux-only runtime primitives exist on macOS or Windows workstations.

---

## Primary Sources

* [opencontainers/runc Repository (Apache-2.0)](https://github.com/opencontainers/runc)
* [Open Container Initiative](https://www.opencontainers.org/)
* [runc `v1.6.1` Release Notes](https://github.com/opencontainers/runc/releases/tag/v1.6.1)
* [runc `THREAT_MODEL.md`](https://github.com/opencontainers/runc/blob/main/THREAT_MODEL.md)
* [runc `SECURITY.md`](https://github.com/opencontainers/runc/blob/main/SECURITY.md)

---

## Cross-References

* [containerd Dossier](../containerd/README.md)
* [youki Dossier](../youki/README.md)
* [Kata Containers Dossier](../kata-containers/README.md)
* [gVisor Dossier](../gvisor/README.md)
* [ADE Landscape Matrix](../../design/landscape.md) (Section 16B)
* [Sharbh Modular Rust ADE Concept Brief](../../design/sharbh.md)
* [Design Directory Index](../README.md)
