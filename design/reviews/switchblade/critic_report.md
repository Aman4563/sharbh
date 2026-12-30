# Stage 7 — Critic Review Report (`egm-design`, `egm-structural`, `egm-style`)

* **Target:** `design/switchblade.md` (FeatureRange lines 1..304)
* **Standards:** `feature-spec-standard.md`, `AGENTS.md` §3–4, `.srx/ste-glossary.toml`
* **Context:** Local repository files inside `/Users/sarvex/Knowledge/sharbh` (external URLs excluded)
* **Verdict:** **BLOCK**

---

## Part A: Design Critique (`egm-design`) Findings

### D7-1 [Blocker] — `CapFlags` Bit-32 Collision and Banned Opcode `0x00D9`
* **Scope:** `design/switchblade.md` lines 74, 122–133, 299; `crates/srx-proto/src/version.rs`; `design/workbench.md` lines 161, 183, 250, 346
* **Finding:** `CapFlags::LAUNCHER_DISPATCH_V1 = 1 << 32` collides with `CapFlags::CHAT_STREAM_V1 = 1 << 32` in `design/workbench.md`. `CMD_COMMAND_EXECUTE = 0x00D9` collides with `design/workbench.md`, which retires `0x00D9` and specifies an `srx-docgen` retired-token lint failing CI when `0x00D9` appears in active normative docs.
* **Fix:** Allocate `>= 1 << 33` and move opcodes off `0x00D9` in lockstep with `specs/proto.md`.

### D7-2 [Blocker] — Missing Mandatory `Risks & Mitigations` / STRIDE / FMEA Section
* **Scope:** `design/switchblade.md` lines 28–35, 275–304
* **Finding:** Violates `feature-spec-standard.md` (`Risks & Limits`). Deferring all six frameworks removes STRIDE threat analysis, failure modes, scalability limits, and mitigations from FeatureRange.
* **Fix:** Add an inline `## Risks, STRIDE, and FMEA` section covering every introduced attack vector, failure mode, scalability ceiling, and mitigation.

### D7-3 [Blocker] — `ocpatch-v1` `VACUUM INTO` Rollback Rewinds Security Tables and Lacks Bundle/Watchdog Mechanics
* **Scope:** `design/switchblade.md` lines 51, 61, 102–105, 190, 294, 302; `crates/srx-sandbox/src/updater.rs`; `crates/srx-store/src/ddl.rs:264-285`; `design/plugins.md` §4
* **Finding:**
  * Restoring all `67` tables of `srx-kernel.db` rewinds strictly non-rewindable security tables (`plugin_revocations`, `plugin_taps`, air-gap replay/quarantine tables, `org_policy_state`, and any anti-rollback epoch stored in the DB).
  * `OcpatchManifest` / `apply_ocpatch_v1` patches a single flat byte buffer (`MAX_OCPATCH_TARGET_BYTES = 128 MiB`), not a macOS `.app` bundle directory tree; adding an epoch requires bumping signing domain `srx.ocpatch.v2\0`.
  * Names no external survivor watchdog for pre-`main()` crashes, no stale `-wal`/`-shm` cleanup before DB restore (`SQLITE_CORRUPT`), and no `2x` disk-headroom preflight.

### D7-4 [Blocker] — `srx-proxy` `AuthHeaderSpec` Smuggling, Injection, and Cross-Plugin Theft Risks
* **Scope:** `design/switchblade.md` lines 49, 58, 86–90, 169; `crates/srx-sandbox/src/types.rs`; `crates/srx-sandbox/src/proxy_server.rs:79-86,885-985,1143-1160,1216,1291`
* **Finding:**
  * `proxy_server.rs:1154` strips only client-supplied `authorization` and `x-api-key`. Custom `auth_header_spec.header_name` lets a guest plugin send a spoofed duplicate header.
  * `value_prefix` lacks CRLF/NUL/control/BiDi validation, and non-hop-by-hop dangerous headers (`host`, `content-length`, `cookie`, `origin`, `referer`, `x-srx-*`, `x-forwarded-*`) are unblocked.
  * `X-Srx-Declassification-Receipt` binds only `{scheme}://{host}{clean_path}` and `body_bytes`, not `(plugin_id, credential_slot, target_host)`, risking cross-plugin secret injection. `strip_bearer_token` handles only `"bearer "`, leaving non-Bearer formatted secrets unstripped.

### D7-5 [Blocker] — `srx-wasm` `WasmHostDispatcher` ABI, Mutex-Held-Across-I/O DoS, `K-INV-15` Hop, and `plugin_id` Regression
* **Scope:** `design/switchblade.md` lines 49, 58, 86–90, 162–163; `crates/srx-wasm/src/runtime.rs:31-44,285-315`; `crates/srx-wasm/src/module.rs:88-96`; `crates/srx-mcp/src/plugin.rs:176-203`
* **Finding:**
  * Specifies zero `i32` linear-memory ABI for marshaling `sharbh:core@1.0.0` `string`/`list<u8>` arguments and results through `call_import(&mut self, import, args: &[i32], memory: &mut [u8])`.
  * `SandboxedWasmHost::invoke` holds `self.loaded.lock()` across `execute_export(...)`; outbound HTTP inside `WasmHostDispatcher` blocks all concurrent plugin operations for up to `UPSTREAM_IO_TIMEOUT` (`30 s`).
  * Unspecified `K-INV-15`-clean IPC hop, `Cedar` eval point, and receipt minting between `srx-wasm` (no HTTP/TLS deps) and `srx-proxy`.
  * Placing `validate_canonical_plugin_id` in `srx-wit` (`0G`) adds a `0C -> 0G` edge from `srx-mcp`; narrowing to `[a-z0-9-]` drops `_` support, leading-hyphen bans, and `allow_builtin` (`srx/*`) checks. Place it in `srx-proto` instead.

### D7-6 [Blocker] — `DeepLinkGuard` Client-Parsed Mode Spoofing, Missing `Cedar` Action, and Storm DoS
* **Scope:** `design/switchblade.md` lines 48, 56, 80–84, 130, 139–158; `crates/srx-ui/src/security.rs:14,155-218,344-357`; `crates/srx-policy/schema/srx.cedarschema`
* **Finding:**
  * `CMD_DEEP_LINK_DISPATCH` (`0x00D8`) trusts a client-parsed `LinkActionMode`; `srxd` must re-parse the raw bounded URI (`<= 2048 B`) under `TrustRank::UntrustedExternal` and verify a server-bound `ApprovalReceipt`.
  * `crates/srx-policy/schema/srx.cedarschema` lacks `InvokeDeepLink`, a `DeepLink` entity, and `baseline.cedar` forbids for non-human principals.
  * Conflates `DEEP_LINK_MIN_DWELL_MS = 500` inter-arrival rate limit with `VER-SURF-27` post-paint modal dwell; lacks single-flight active-capsule guard and burst backoff against `600 ms` modal-spam DoS.
  * Omits cold-start OS handoff (`--` arg separation against flag injection), exact URI grammar, and `Osc8LinkGuard` boundaries.

### D7-7 [Major] — `The Alternatives Rule` Violation (All 10 Alternatives)
* **Scope:** `design/switchblade.md` lines 204–262 (Alternatives A–J)
* **Finding:** Every `Reason for Rejection` starts with bare `"Rejected by author:"` without a linked issue, discussion, or PR (`feature-spec-standard.md` violation).

### D7-8 [Major] — `[ext.commands]` Interpreter Bypass, `BLAKE3` TOCTOU, Action Allowlist, and Untyped `ext`
* **Scope:** `design/switchblade.md` lines 58, 86–90, 164–168; `crates/srx-mcp/src/plugin.rs:42-65`
* **Finding:** Banning `sh -c` does not block `executable = "/bin/sh"`, `argv = ["-c", "..."]` (or `/usr/bin/env`, `python3`, `osascript`, `powershell`). Path hashing before spawn has a TOCTOU window. `Declarative Command` omits a closed internal `srx-proto` allowlist and repo-trust gating. `PluginManifestToml::ext` is untyped `BTreeMap<String, Value>` (does not inherit `deny_unknown_fields`). Gating only on `optional_features = ["commands_v1"]` silently installs broken no-op command-only plugins on older hosts.

### D7-9 [Major] — `ADR-0009` In-Process `StranglerSeam` vs. Peer IPC Contradiction and Economics
* **Scope:** `design/switchblade.md` lines 52, 63, 107–111, 192–198; `adr/0009-shulini.md`; `Cargo.toml:49-65`
* **Finding:** `StranglerSeam` / `SRX_GUI_BACKEND=gpui` is an in-process switch, incompatible with an external standalone peer launcher binary over `SocketPlane::Client`. Reimplementing binary framing, CRC32/CRC32C, peer credentials, and `postcard` in Stage-1 C11/Shulni without `cbindgen` carries high drift cost. `<= 32 MiB` desktop RSS is unmeasured on AppKit/Metal and Win32/DXGI. Opening 3-OS desktop Track B work lacks a `v0.1.0` GA and `G0`/`G2`/`G14` gate.

### D7-10 [Major] — Hybrid Portable Config Violates `ADR-0025` Vault Boundaries and Precedence
* **Scope:** `design/switchblade.md` lines 62, 74, 188, 258–263, 285; `design/settings.md:16-23`; `design/identity.md:20-24,65-66,89`
* **Finding:** Precedence list omits `Env`, `RepoLocal`, and `RepoShared` and risks altering frozen `#[repr(u8)] ConfigLayer`. `ADR-0025` defers Security Policy sync (`[sandbox].mode`, `[policy].approval`, `[sandbox.network].allow`, `[trust].allow_repo_hooks`, `[mcp]`) to `v0.3.0` (`Vault 2`); only `Vault0` (appearance/wallboard) and `Vault1` (advisory bookmarks) exist in `v0.2.0`. Dual-sync split-brain rules and `0600`/`O_NONBLOCK`/`fstat`/size-cap import hardening are missing.

### D7-11 [Major] — Hotkey `unsafe_code` Wall, Unbounded `0x00DA`, and Unbacked Budgets/Signing
* **Scope:** `design/switchblade.md` lines 59, 61, 132–137, 189, 290–293; `Cargo.toml:82`; `specs/proto.md` §1.1
* **Finding:** `srx-ui` and `srx-sys` forbid `unsafe_code`, leaving no crate home for Carbon/Win32 hotkeys or D-Bus Wayland portal deps. `CMD_LAUNCHER_INDEX_SYNC` (`0x00DA`) lacks pagination under `64 KiB` inline cap (`48 KiB` safe page); `0x00DB` lacks a `256`-event replay ring and `SnapshotReset`. `< 5 ms` cold CLI time on codesigned macOS/Windows is implausible (clarify warm IPC RTT); `< 15 MB` lacks a current measured `srx` baseline; CI signing omits secret custody (HSM/OIDC) and unsigned reproducible builds.

### D7-12 [Major] — Pure-Rust `-sys` Error, `BackendDriver` Collision, and Broken `SRX_SIM_REPLAY`
* **Scope:** `design/switchblade.md` lines 57, 60, 94–96, 173–178; `design/workbench.md:358`
* **Finding:** `srx-pqc-sys` and `srx-mobile` are pure-Rust crates (no C source compilation). `BackendDriver` collides with `design/workbench.md` Milestone 1 (`crates/srx-ui/src/daemon.rs`). `SRX_SIM_REPLAY=<seed:steps>` replays the *unshrunk* RNG trace rather than a shrunk `proptest` counterexample; deterministic replay requires a canonical `v1:<ops>` string plus `VirtualClock`.

### D7-13 [Nit] — Unspecified `AuditCategory` Mapping for `srx-audit.db`
* **Scope:** `design/switchblade.md` lines 84, 104, 144, 198
* **Finding:** Names no existing or additive `AuditCategory` enum variants for deep-link denials, command execution, or updater rollbacks.

### D7-14 [Nit] — Overloaded `AvailabilityHold` Terminology
* **Scope:** `design/switchblade.md` line 136; `crates/srx-proto/src/version.rs:248`
* **Finding:** `AvailabilityHold` maps to exit code `75` (`HOLD_EXIT_CODE`) in `srx-proto`; rename hotkey denial state to `HotkeyStatus::AvailabilityHold` (non-fatal).

### D7-15 [Nit] — `anthropic-version` Header and `srx --safe-mode` Scope
* **Scope:** `design/switchblade.md` lines 49, 169, 198; `design/workbench.md:162-169,366`
* **Finding:** Single-header `AuthHeaderSpec` cannot express companion headers like `anthropic-version: 2023-06-01` (unify with `workbench.md`'s provider table). Clarify whether `srx --safe-mode` preserves read-only `Open`/`Stage` deep links and `srx/*` built-in commands.

---

## Part B: Structural Review (`egm-structural`) Findings

* **ST7-1 [Blocker]** Missing mandatory `Risks & Limits` / `Risks & Mitigations` section (`feature-spec-standard.md`, lines 279–304).
* **ST7-2 [Major]** All ten `Reason for Rejection` lines (`Alternative A`–`J`) use unlinked `Rejected by author:` attribution.
* **ST7-3 [Major]** Declared `ASD-STE100 Issue 9` violated by undeclared `-ing` verb forms (lines 190, 201, 203, 209, 229, 259, 301) and overlong multi-clause sentences (lines 44, 51, 53, 60, 87, 93, 99, 105, 209, 215).
* **ST7-4 [Major]** Zero `<!-- srx:sync:start:<id> -->` markers wrap derived counts (`44`, `16`, `10`, `67`, `7`), and no Goal/Plan item defines `srx:sync` reconciliation for drifted excluded-crate counts.
* **ST7-5 [Nit]** Eleven of twelve Glossary `TN` entries are missing from `.srx/ste-glossary.toml` (only `Track A` is present); `SafetyCapsule` diverges from registered `"Safety Capsule"`.
* **ST7-6 [Nit]** Header `References` includes orphaned `Blood Dossier` and `Zed Parity` while omitting `[Business](./business.md)`, `[GTM](./gtm.md)`, and `[ADR-0025](../adr/0025-identity.md)`; `specs/proto.md` on line 34 is plain code instead of a link.
* **ST7-7 [Nit]** Dangling `srx-site` `/llms.txt` claim on line 44 with no supporting Problem, Goal, CUJ, Plan, or NFR entry.

*Passing structural checks:* Header metadata, `VERSION` parity, `design/README.md` registration, H1 -> H2 -> H3 hierarchy, table symmetry, Mermaid syntax/quoted labels (zero `<`/`>` or HTML), zero ASCII diagrams, zero `.srx/ste-glossary.toml` banned terms.

---

## Part C: Style Review (`egm-style`, Lines 1–304) Findings

*Clean checks:* Zero `.srx/ste-glossary.toml` banned terms, zero contractions, compliant header fields.

* **SY7-1 [Blocker]** Systemic sentence-length violations (`> 25` words descriptive, `> 20` words procedural, chained multi-instruction imperatives) across lines 43, 52, 57–62, 64, 78, 84, 86, 90, 92, 98, 104, 110, 159, 189, 200, 202, 206, 208, 212–214, 222, 294 (worst: L104 43w, L92 42w, L59 41w).
* **SY7-2 [Blocker]** Over 30 undeclared `-ing` verb forms outside declared `TN`s (`capturing`, `Setting`, `accepting`, `rejecting`, `carrying`, `using`, `keeping`, `hard-disabling`, `risking`, `defaulting`, `shrinking`, `existing`, `missing`, `passing`, `binding`, `scrubbing`, `pinning`, `signing`, `sharing`, `shaping`, `authoring`, `engineering`, `coupling`, `Incoming`).
* **SY7-3 [Major]** Noun clusters of 4–7 words exceeding the 3-word ceiling (for example: `Excluded Track B Compact Desktop Peer Launcher`, `macOS Input Monitoring keylogger TCC prompts`, `10 s post-swap boot health gate`, `N-1 additive G16 IPC decoders`, `4 min CiTier 1 shard limit`).
* **SY7-4 [Major]** Passive voice violations (L78 `are resolved`, L32 `evolved from`, L191 `gated by`, L222–276 `Rejected by author:` x10).
* **SY7-5 [Major]** Uncalibrated claims (`verified` determinism/ergonomics L41/L47, `Broken`/`rigid` L50, `load cleanly` L92, `heavy plugins` L252).
* **SY7-6 [Major]** 11 of 12 Glossary `TN` entries absent from `.srx/ste-glossary.toml`.
* **SY7-7 [Nit]** Informal abbreviations (`specs`, `auth`, `repo`, `distro`, `max`, `configs`, `forward-compat`, `temp`), Latinisms (`vs.`, `via`), and prose arrow shorthand (`->`).
* **SY7-8 [Nit]** Filler/colloquialisms/internal jargon (`seven-lens Goldfish brainstorm brief`, `targeted`, `concrete`, `today`, `bespoke`, `lands`, `grows`).
* **SY7-9 [Nit]** Minor inconsistencies (`Zone-0` vs `Zone 0`, `Pre-filled` vs `Prefill`, subjectless fragments L192–193, semicolon-joined imperatives L283).
