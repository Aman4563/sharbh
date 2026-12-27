//! Zero-JS build-verified Act-1 capability proof table for `/benchmarks/`.

use crate::error::SiteError;
use crate::markdown::html_escape;
use std::path::Path;

struct Act1ProofAnchor {
    title: &'static str,
    commit_ref: &'static str,
    anchor_rel: &'static str,
    boundary: &'static str,
    local_cmd: &'static str,
}

const ACT1_PROOF_ANCHORS: &[Act1ProofAnchor] = &[
    Act1ProofAnchor {
        title: "Orca Parity & CoW Worktrees",
        commit_ref: "1e424f28",
        anchor_rel: "crates/srx/src/orca_cli.rs",
        boundary: "CoW Git worktrees, srx worker --on/--inject, srx inbox ask, srx skills get, and srx import orca.",
        local_cmd: "cargo run -p srx -- import orca --help",
    },
    Act1ProofAnchor {
        title: "Opt-In pqc_strict_tls",
        commit_ref: "c41c6971",
        anchor_rel: "crates/srx-sandbox/src/proxy_server.rs",
        boundary: "ML-KEM-768 key, ciphertext, and shared-secret bounds plus all-zero peer share rejection in srx-proxy and ScopedReverseProxy.",
        local_cmd: "cargo test -p srx-sandbox --test pqc_tls",
    },
    Act1ProofAnchor {
        title: "Sovereign IdentityDetailView",
        commit_ref: "d2de2d8c",
        anchor_rel: "crates/srx-tui/src/render.rs",
        boundary: "Read-only identity detail panels with PQC, TV kiosk, and AirgapLocal filtering across UI, TUI, and Web.",
        local_cmd: "cargo test -p srx-kit",
    },
    Act1ProofAnchor {
        title: "Live Code Mode & BYO MCP",
        commit_ref: "ee2de710",
        anchor_rel: "crates/srx-agent/src/codemode.rs",
        boundary: "Live srx-agent resume, stdio BYO MCP forwarding, and bounded UI trace panels.",
        local_cmd: "cargo test -p srx-agent",
    },
    Act1ProofAnchor {
        title: "Thread Capsule Keys & TUI /collab",
        commit_ref: "3f92f8bb",
        anchor_rel: "crates/srx-tui/src/app.rs",
        boundary: "Phase 8 thread capsule keys, TUI /collab rooms, and mobile SSRF parity checks.",
        local_cmd: "cargo test -p srx-tui --lib",
    },
    Act1ProofAnchor {
        title: "Metal Fused Inference",
        commit_ref: "2323233e",
        anchor_rel: "crates/srx-llm/src/gqa.rs",
        boundary: "Fused QKV/GateUp projections, F16 QK RoPE on Metal, and batched command buffers in srx-llm.",
        local_cmd: "cargo test -p srx-llm --test gqa_parity",
    },
    Act1ProofAnchor {
        title: "Live X-Wing v2 Identity E2E",
        commit_ref: "8c611657",
        anchor_rel: "crates/srx-collab/tests/identity_v040_federation.rs",
        boundary: "Live X-Wing v2 hybrid PQC identity federation suites and identity-pqc CI checks.",
        local_cmd: "cargo xtask pqc linked-e2e",
    },
    Act1ProofAnchor {
        title: "Operator Web Identity Controls",
        commit_ref: "1c6eb000",
        anchor_rel: "crates/srx-web/src/server.rs",
        boundary: "Operator-only identity device, TV link, and federation APIs with zero-JS controls and kiosk/airgap guards.",
        local_cmd: "cargo test -p srx-web",
    },
    Act1ProofAnchor {
        title: "Batched Quantized KV & O(1) Decoder",
        commit_ref: "d2512c7d",
        anchor_rel: "crates/srx-llm/src/kv.rs",
        boundary: "Batched K+V quantized KV cache ops, O(1) incremental decoder, and 3 AM rotation telemetry.",
        local_cmd: "cargo test -p srx-llm",
    },
    Act1ProofAnchor {
        title: "Split Media/Browser WebView IPC",
        commit_ref: "3972d88c",
        anchor_rel: "crates/srx-webview/src/ipc.rs",
        boundary: "Split --mode media/browser webview roles with 0x01/0x02 tagged binary IPC framing.",
        local_cmd: "cargo test -p srx-webview",
    },
    Act1ProofAnchor {
        title: "Live srxd Identity Control E2E",
        commit_ref: "116aaaf4",
        anchor_rel: "crates/srx-tui/tests/live_control_e2e.rs",
        boundary: "Live srxd E2E tests for Desktop, TUI, and Web identity controls across surfaces.",
        local_cmd: "cargo test -p srx-tui --test live_control_e2e",
    },
    Act1ProofAnchor {
        title: "Stateless ES256 OIDC/JWKS",
        commit_ref: "680bb6d3",
        anchor_rel: "crates/srx-collab/src/identity.rs",
        boundary: "Stateless ES256 (P-256) OIDC and JWKS verification plus did:web, X-Wing v2, COB, and CollabDb guards (bdfa27e7).",
        local_cmd: "cargo test -p srx-collab --features identity-sync",
    },
    Act1ProofAnchor {
        title: "TUI /ptc & Web Operator PTC",
        commit_ref: "0396fea7",
        anchor_rel: "adr/0032-codemode.md",
        boundary: "TUI /ptc controls, Operator-only web PTC forms, and Code Mode v0.2.0 closeout.",
        local_cmd: "cargo test -p srx-web",
    },
    Act1ProofAnchor {
        title: "Untrusted SVG Preview (resvg)",
        commit_ref: "a1428ae5",
        anchor_rel: "crates/srx-webview/src/lib.rs",
        boundary: "Sandboxed resvg untrusted SVG preview and srxd media supervisor isolation.",
        local_cmd: "cargo test -p srx-webview",
    },
    Act1ProofAnchor {
        title: "Bounded WASM Outliner & PTC CLI",
        commit_ref: "9d25e2df",
        anchor_rel: "crates/srx-wasm/src/module.rs",
        boundary: "Bounded outliner plugin patches, BiDi/ESC rejection, constant-time CAS check, and srx ptc input hardening (cb54a5ab).",
        local_cmd: "cargo test -p srx-wasm",
    },
    Act1ProofAnchor {
        title: "Wave 9 Font Crispness & Delta Guards",
        commit_ref: "fca0c4be",
        anchor_rel: "tools/srx-font/src/devanagari.rs",
        boundary: "Wave 9 Phase 3 Devanagari, Box Drawing, Powerline, Greek/Math crispness plus unified delta relay/secret hardening (f615ce80).",
        local_cmd: "cargo test -p srx-font",
    },
    Act1ProofAnchor {
        title: "Mandrh ADR-0033 Wire Hooks",
        commit_ref: "518db02b",
        anchor_rel: "crates/srx-proto/src/version.rs",
        boundary: "Reserved CapFlags::MANDRH_HOST_V1, EXT_TAG_MANDRH_ATTEST, and MN-0..MN-3 rpc_kind opcodes (0x0D90..=0x0D9F) with zero Track A dependency on mandrh.",
        local_cmd: "cargo test -p srx-proto",
    },
    Act1ProofAnchor {
        title: "Modular GPUI Window & Bridge",
        commit_ref: "01f49aa6",
        anchor_rel: "crates/srx-ui/src/gpui/daemon_bridge.rs",
        boundary: "Extracted gpui/state, keybindings, daemon_bridge MCP scrubbing, and native window bootstrap (d8f14323, d3ba2a1f, aa91e408).",
        local_cmd: "cargo test -p srx-ui --lib",
    },
    Act1ProofAnchor {
        title: "Live Outliner srxd IPC",
        commit_ref: "24ddf7de",
        anchor_rel: "crates/srx-ui/src/gpui/outliner.rs",
        boundary: "Live srxd 0x0818..0x081F Outliner IPC across GPUI Desktop and srx-tui runtime.",
        local_cmd: "cargo test -p srx-ui --lib",
    },
    Act1ProofAnchor {
        title: "Unified Concentric Radii & F5 Optical",
        commit_ref: "bb42bb66",
        anchor_rel: "crates/srx-ui/src/gpui/tokens.rs",
        boundary: "Unified GPUI and srx-web concentric fidelity radii on srx-kit plus Phase-B F5 Optical Dual Kawase and Dormant0Hz purge (b45b98e5).",
        local_cmd: "cargo test -p srx-web --test minimal",
    },
    Act1ProofAnchor {
        title: "Five-Layer Monotonic Rings (ADR-0034)",
        commit_ref: "c84f25fa",
        anchor_rel: "adr/0034-rings.md",
        boundary: "Five-layer monotonic crate topology (L0-L4), #![no_std] Unicode unification in srx-proto, srx-sys Unix flags, and cargo xtask arch check ratchet.",
        local_cmd: "cargo xtask arch check",
    },
    Act1ProofAnchor {
        title: "Native Pure-Rust Phi-3 GGUF",
        commit_ref: "b5e63271",
        anchor_rel: "crates/srx-llm/src/gguf_engine.rs",
        boundary: "Native pure-Rust phi3 GGUF loader, partial RoPE, and Phi-3 chat template support in srx-llm.",
        local_cmd: "cargo test -p srx-llm",
    },
    Act1ProofAnchor {
        title: "Whiteboard, PDF Sidecar & Datalog",
        commit_ref: "381e876a",
        anchor_rel: "crates/srx-web/src/outliner.rs",
        boundary: "Interactive whiteboard, PDF sidecar, and datalog controls in GPUI and web plus KioskViewer snapshot filtering (199c4255).",
        local_cmd: "cargo test -p srx-web",
    },
    Act1ProofAnchor {
        title: "Monotonic Anti-Downgrade & Live PQC Proxy E2E",
        commit_ref: "a9bb8d4e",
        anchor_rel: "crates/srx-store/src/identity_db.rs",
        boundary: "Monotonic envelope_ver anti-downgrade, full 5-vault rotation on device revoke, EXT_TAG_TRACE_CTX / SSE quota_revision (49ba241c), and live-linked srx-proxy PQC TLS E2E (f77431f2).",
        local_cmd: "cargo test -p srx-sandbox --test pqc_tls",
    },
    Act1ProofAnchor {
        title: "Canonical Six-Surface Defaults",
        commit_ref: "a6eb8d56",
        anchor_rel: "crates/srx-mobile/tests/appearance.rs",
        boundary: "Aligns CLI, TUI, GPUI Desktop, Web, Mobile, and TV to CANONICAL_SURFACE_DEFAULTS plus DesktopShell Medium breakpoint sync (250769df).",
        local_cmd: "cargo test -p srx-mobile --test appearance",
    },
    Act1ProofAnchor {
        title: "LLM Gateway, Spend Lease & UDS Hardening",
        commit_ref: "5c6f5f32",
        anchor_rel: "crates/srx-llm/tests/hardening.rs",
        boundary: "Hardens srx-llm HTTP/UDS, IPC, gateway, quota, CAS, spend lease, and Unicode guards.",
        local_cmd: "cargo test -p srx-llm --test hardening",
    },
    Act1ProofAnchor {
        title: "Remote Unicode Tag & Invisible Guards",
        commit_ref: "83d1671e",
        anchor_rel: "crates/srx-remote/src/lib.rs",
        boundary: "Blocks invisible format and Unicode Tag characters in srx-remote identifiers plus cross-OS archive depth gating (290310f2).",
        local_cmd: "cargo test -p srx-remote",
    },
    Act1ProofAnchor {
        title: "Wave 9 Medium 500 Web Slices & LinkedIn M0",
        commit_ref: "25c470e7",
        anchor_rel: "brand/fonts/sharbh/MANIFEST.toml",
        boundary: "Interpolated Medium 500 Sharbh Nerd Font web slices and Tier-2 ligature polish plus delivery ledgers (4c961131) and M0 LinkedIn readiness (eafaa592).",
        local_cmd: "cargo test -p srx-font",
    },
    Act1ProofAnchor {
        title: "WASM ui-slot-host & tool-host v2",
        commit_ref: "dd9c2616",
        anchor_rel: "crates/srx-wasm/src/runtime.rs",
        boundary: "Binds ui-slot-host and tool-host v2 behind aot-wasmtime with Custom capability serde fixes in srx-wit.",
        local_cmd: "cargo test -p srx-wasm",
    },
    Act1ProofAnchor {
        title: "Live macOS Hardware Morph Probes (F4/F5)",
        commit_ref: "466ffa81",
        anchor_rel: "crates/srx-ui/src/gpui/window.rs",
        boundary: "Wires live macOS hardware probes so Apple Silicon reaches F4/F5 adaptive fidelity.",
        local_cmd: "cargo test -p srx-ui --lib",
    },
    Act1ProofAnchor {
        title: "Mobile Crypto, Path & Secret-Redaction Hardening",
        commit_ref: "702d55da",
        anchor_rel: "crates/srx-mobile/src/security.rs",
        boundary: "Rejects weak Ed25519 keys, validates P-256 pubkey/DER bounds, blocks absolute/drive/reserved paths and ANSI-split secrets (7aa4fd7f), and redacts recipient_secret_key (3af215c6).",
        local_cmd: "cargo test -p srx-mobile",
    },
    Act1ProofAnchor {
        title: "Roam Parity & 434-Paper Research Floor",
        commit_ref: "00f02aca",
        anchor_rel: "design/roam.md",
        boundary: "Publishes /roam/ showcase and pi-roam dossier (f91f1daf) alongside 434 verified papers (240 peer-reviewed, >=34 per domain, >=6 counterpoint; 61ed1ea4, 3bdfc70e).",
        local_cmd: "cargo xtask research check",
    },
    Act1ProofAnchor {
        title: "KERNEL_V13 Worktree Leases & PTY v1.0 Handover",
        commit_ref: "4c03b8bc",
        anchor_rel: "crates/srx-pty/tests/handover.rs",
        boundary: "Adds KERNEL_V13 worktree_leases, CoW pre-DDL backup, and PTY v1.0 handover gate.",
        local_cmd: "cargo test -p srx-pty --test handover",
    },
    Act1ProofAnchor {
        title: "Authenticated Outliner SSR Routes on srxd",
        commit_ref: "5af99777",
        anchor_rel: "crates/srx-web/tests/outliner_live_e2e.rs",
        boundary: "Connects authenticated /notes, /agenda, /neighbors, /srs, and /graph SSR outliner routes live to srxd.",
        local_cmd: "cargo test -p srx-web --test outliner_live_e2e",
    },
    Act1ProofAnchor {
        title: "Verify Weak-Key & ADR-0034 Unicode/Path Guards",
        commit_ref: "87a1e741",
        anchor_rel: "crates/srx-verify/tests/hardening.rs",
        boundary: "Rejects weak Ed25519 keys in srx-verify and unifies ADR-0034 Unicode and path guards.",
        local_cmd: "cargo test -p srx-verify --test hardening",
    },
    Act1ProofAnchor {
        title: "0 Hz SSE v2 Quota Push & 24-Theme Mobile Parity",
        commit_ref: "caa2f827",
        anchor_rel: "crates/srx-relay/tests/gateway_live.rs",
        boundary: "Completes 0 Hz live quota push over SSE v2, wires 24 mobile community theme slugs and concentric radii (e9ec5fe7), and tracks 940 dossiers (bde5f058).",
        local_cmd: "cargo test -p srx-relay --test gateway_live",
    },
    Act1ProofAnchor {
        title: "TV Kiosk Read-Only Identity Isolation",
        commit_ref: "2a1712536",
        anchor_rel: "app/apple/Sources/SrxMobileKit/Gateway.swift",
        boundary: "Enforces TV Kiosk read-only isolation on restricted identity endpoints and UI across Apple, Android, and mobile clients.",
        local_cmd: "cargo test -p srx-site --lib act1_proof_anchors",
    },
    Act1ProofAnchor {
        title: "rustls_provider Parity, C11 Overlap Checks & zbus 6.9",
        commit_ref: "105ea6dca",
        anchor_rel: "tools/srx-pqc-sys/src/rustls_provider.rs",
        boundary: "Aligns rustls_provider hardening parity with C11 overlap checks, upgrades zbus 6.9 for RUSTSEC-2026-0724, and enforces srx-drive K-INV-15 (7827b016c).",
        local_cmd: "cargo test -p srx-pqc-sys",
    },
    Act1ProofAnchor {
        title: "GPUI PTY/IME Bounds & srx-kit EWMA Hardening",
        commit_ref: "ece3e6cea",
        anchor_rel: "crates/srx-ui/src/gpui/pty.rs",
        boundary: "Guards non-finite PTY bounds, bounds explorer tree depth, clamps IME preedit/CRLF, and adds srx-kit u128 EWMA, extended BiDi, and stale MRU pruning (cd670d2b1).",
        local_cmd: "cargo test -p srx-ui --lib && cargo test -p srx-kit --lib",
    },
    Act1ProofAnchor {
        title: "8-Repo Sharbh Vyuha Consolidation & Phase 0 CSS Parity",
        commit_ref: "46272e5bc",
        anchor_rel: "design/vyuha.md",
        boundary: "Remediates the 8-repo Sharbh Vyuha consolidation design, enforces Phase 0 CSS parity and 3D stack slabs (ef840a065), and allowlists byok_guard for K-INV-15 (5e7228e5e).",
        local_cmd: "cargo xtask docs check",
    },
    Act1ProofAnchor {
        title: "Phase 1 Decoupling Wave 3A: L0 MCP Helpers & Sibling Worker",
        commit_ref: "b312784f8",
        anchor_rel: "crates/srx-kernel/src/lib.rs",
        boundary: "Lifts pure MCP wire, scrub, and digest helpers to L0 srx-kernel (1de91d9ae) and severs the srxd -> mcp upward edge via sibling srx-mcp worker (14 -> 13 edges).",
        local_cmd: "cargo test -p srx-kernel",
    },
    Act1ProofAnchor {
        title: "Roam Multiplayer Layouts, Live GPUI Cards & DNS-Rebinding Guard",
        commit_ref: "fb170e935",
        anchor_rel: "crates/srxd/src/roam.rs",
        boundary: "Adds Roam plugin layouts, policy, and docs, live GPUI Roam cards, roam_e2e gates, and srx-relay Host header DNS-rebinding parser hardening (0cb84e280).",
        local_cmd: "cargo test -p srx-relay --test roam_e2e",
    },
    Act1ProofAnchor {
        title: "OIDC Crypto, WASM Slot & Roam Import Hardening Trio",
        commit_ref: "94a377c95",
        anchor_rel: "crates/srx-collab/src/identity.rs",
        boundary: "Enforces P-384 field bounds, odd >=2048-bit RSA modulus, and non-zero OIDC signatures; hardens srx-wasm ui-slot active-script filter, JSON depth, and AOT pointer arithmetic (1166dc72e); hardens srx import-roam against symlink, FIFO, and UTF-8 attacks (8b657d8b9).",
        local_cmd: "cargo test -p srx-collab --test identity_v040_federation",
    },
    Act1ProofAnchor {
        title: "Non-D3cold VRAM Probes, 3-OS CI Baselines & Katas 04-05",
        commit_ref: "c46a20f30",
        anchor_rel: "crates/srx-sys/src/hardware.rs",
        boundary: "Adds non-D3cold VRAM probe guards and 3-OS CI headless baselines, Sharbh onboarding katas 04-05 and policy cookbook (9d3546e23), Wave 90 dossiers 956 -> 964 (623904341), and route-scoped studio.css compaction (1a0f423cb).",
        local_cmd: "cargo test -p srx-sys",
    },
    Act1ProofAnchor {
        title: "Waves 4 & 5 Architectural Decoupling: Zero L0+L1 Upward Edges",
        commit_ref: "226d0236c",
        anchor_rel: "tools/srx-xtask/src/arch.rs",
        boundary: "Promotes pure headless srx-icons, srx-editor, and srx-kit to L1 (12 -> 10 -> 5 edges, zero L0+L1 upward edges; 1b62d5527, 05c805c4b, e3b77b588, 1997b72b0).",
        local_cmd: "cargo xtask arch check",
    },
    Act1ProofAnchor {
        title: "Hub WASI v2 Context Seeding & Structured JSON Outputs",
        commit_ref: "1629287b3",
        anchor_rel: "crates/srx-wasm/src/lib.rs",
        boundary: "Adds cas_inputs and outliner_targets seeding plus structured cas_input_handles, events, ui_slot_patches, and outliner_proposals outputs (specs/sandbox.md §2.5).",
        local_cmd: "cargo test -p srx-wasm",
    },
    Act1ProofAnchor {
        title: "Sliding-Window KV Allocation & Hybrid SWA Memory Sizing",
        commit_ref: "90c75ae80",
        anchor_rel: "crates/srx-llm/src/fit.rs",
        boundary: "Adds ring-buffered sliding-window KV allocation and hybrid SWA memory sizing (adr/0011-inference.md).",
        local_cmd: "cargo test -p srx-llm --lib",
    },
    Act1ProofAnchor {
        title: "srx-flow Hardening Wave, 972 Dossiers & Golden-Vector Spec",
        commit_ref: "e88f126a9",
        anchor_rel: "tools/srx-flow/src/lib.rs",
        boundary: "Ships 4-commit srx-flow hardening (e88f126a9..ee40fb531: multi-commit landing, grandchild-pipe timeout, fail-closed cleanup/archive, changelog fragment lint), Wave 91 972 dossiers (956e64315), and Path 1 golden-vector parity spec (955e20ec7).",
        local_cmd: "cargo test -p srx-flow",
    },
    Act1ProofAnchor {
        title: "hayro Pure-Rust PDF Rasterization & Live GPUI Media Canvas",
        commit_ref: "fe2631f4e",
        anchor_rel: "crates/srx-webview/src/lib.rs",
        boundary: "Adds hayro pure-Rust PDF rasterization in srx-webview --mode media and srxd, plus live GPUI media pixel canvas, settings toggles, and DesktopDaemonClient Roam fixes (6d22c2dfa).",
        local_cmd: "cargo test -p srx-webview",
    },
    Act1ProofAnchor {
        title: "Live .worktreeinclude, CoW Secret Fix & Zero-JS Web Inbox",
        commit_ref: "46cb60b57",
        anchor_rel: "crates/srx-web/src/roam.rs",
        boundary: "Wires live .worktreeinclude, fixes CoW secret leak and inbox ask, adds zero-JS web inbox reader, Roam canvas/PRG fixes (9a03abd06), and Zed prediction keybindings (91dd1f4de).",
        local_cmd: "cargo test -p srx-web",
    },
    Act1ProofAnchor {
        title: "Strict Five-Layer Arch Gate & Publish Order Hardening",
        commit_ref: "96c4341e5",
        anchor_rel: "tools/srx-xtask/src/arch.rs",
        boundary: "Enforces the strict five-layer arch gate in CI, validate, and pre-commit (0621a9600), and restores srx-webview publishability with srx-sandbox ordering (b5b474fc4).",
        local_cmd: "cargo xtask arch check",
    },
    Act1ProofAnchor {
        title: "Cyber Rink 3D Air Hockey, PBR v2 Shaders & 10-Kata Hub",
        commit_ref: "92612b527",
        anchor_rel: "tools/srx-flagship/src/lib.rs",
        boundary: "Ships Cyber Rink 3D air hockey and the 44-game Vyuha directory, PBR v2 shaders/sculpted meshes/volumetric VFX (26f571300), and 10 katas with 4 cookbooks (ebe775e80).",
        local_cmd: "cargo test --manifest-path tools/srx-flagship/Cargo.toml",
    },
    Act1ProofAnchor {
        title: "srx-mcp Worker Timeout, BiDi Tool Guard & Pipe Deadlock Fix",
        commit_ref: "868ed9ef5",
        anchor_rel: "crates/srx-mcp/src/lib.rs",
        boundary: "Hardens srx-mcp worker timeout, BiDi tool names, risk ceiling, JSON depth, and bounded output, and eliminates srxd pipe deadlock with bounded timeout and path checks (861bd5217).",
        local_cmd: "cargo test -p srx-mcp",
    },
    Act1ProofAnchor {
        title: "Roam Plugin, Device-Policy & Docs Reader Symlink/FIFO Guards",
        commit_ref: "74d6607c2",
        anchor_rel: "crates/srxd/src/roam.rs",
        boundary: "Hardens Roam plugin scanning, device-policy loading, and docs reader against symlinks, FIFOs, and unbounded reads.",
        local_cmd: "cargo test -p srxd",
    },
    Act1ProofAnchor {
        title: "Hub WASI Plugin Invocation, Cache-Dir & Terminal Output Guards",
        commit_ref: "ec0c8da8c",
        anchor_rel: "crates/srx-wasm/src/lib.rs",
        boundary: "Hardens Hub WASI plugin invocation argument, cache-dir, and terminal-output validation.",
        local_cmd: "cargo test -p srx-wasm",
    },
    Act1ProofAnchor {
        title: "Track H Rings PRISMA-S Ingestion, Vyuha Consolidation & Unified Density",
        commit_ref: "d387e5b3d",
        anchor_rel: "research/catalog.yaml",
        boundary: "Ingests Track H Rings literature with PRISMA-S receipts, marks 8-repo consolidation implemented and migrates design/toolkit.md to Tantrh (0f239e21e), and unifies Density inside #morph-popover with 44 px mobile targets (50b640481).",
        local_cmd: "cargo xtask research check",
    },
    Act1ProofAnchor {
        title: "Live VRAM_PRESSURE Clamping via UiPressurePush",
        commit_ref: "5f9837479",
        anchor_rel: "crates/srx-kit/src/lib.rs",
        boundary: "Wires live VRAM_PRESSURE clamping across srx-proto, srx-sys, srx-kit, srxd, and srx-ui.",
        local_cmd: "cargo test -p srx-kit",
    },
    Act1ProofAnchor {
        title: "Outliner Parser, Durable SRS, Fresh Index & Strict Sidecars",
        commit_ref: "8436aadee",
        anchor_rel: "crates/srx-editor/src/outliner.rs",
        boundary: "Fixes outliner core parser, durable SRS persistence, fresh index refresh, strict sidecars, and CLI parity.",
        local_cmd: "cargo test -p srx-editor",
    },
    Act1ProofAnchor {
        title: "G13 & Tritan-Safe Neutral shulni-light Palette & Full-Site Blueprint Grid",
        commit_ref: "5abfabfa6",
        anchor_rel: "brand/themes/shulni.toml",
        boundary: "Tunes neutral shulni-light palette for G13 and tritan safety checks and expands the blueprint grid and ambient backdrop across the full website (32659c845).",
        local_cmd: "cargo xtask docs check",
    },
    Act1ProofAnchor {
        title: "17 Excluded Tooling, Sys & Showcase Crates Relocated to tools/",
        commit_ref: "5559a293a",
        anchor_rel: "tools/srx-site/src/proofs.rs",
        boundary: "Relocates 17 excluded tooling, sys, and showcase crates from crates/ to tools/, keeping crates/ strictly core ADE packages.",
        local_cmd: "cargo xtask arch check",
    },
    Act1ProofAnchor {
        title: "OpenCode Wave 9 /diff-comments Add & Filtered List with Live srxd E2E",
        commit_ref: "8c4fa9e72",
        anchor_rel: "crates/srx-tui/tests/opencode_live.rs",
        boundary: "Adds OpenCode Wave 9 /diff-comments add and filtered list flows verified with live srxd end-to-end tests in srx-tui.",
        local_cmd: "cargo test -p srx-tui --test opencode_live",
    },
    Act1ProofAnchor {
        title: "Hub WASI Plugin Cluster Burst Guard & Compute Spec Sync",
        commit_ref: "4f6bbfb3b",
        anchor_rel: "crates/srx-cluster/tests/hardening.rs",
        boundary: "Enforces verified Hub WASI plugin cluster burst guards in srx-cluster and syncs specs/compute.md.",
        local_cmd: "cargo test -p srx-cluster --test hardening",
    },
    Act1ProofAnchor {
        title: "Web Focus Rings, Wide-Glyph Cut Clearing & Replace-All Cursor Mapping",
        commit_ref: "2b89c3a27",
        anchor_rel: "crates/srx-editor/src/buffer.rs",
        boundary: "Adds keyboard focus rings for pill and tab labels in srx-web, clears cut wide glyphs, and maps replace-all cursors across edits in srx-editor.",
        local_cmd: "cargo test -p srx-editor",
    },
    Act1ProofAnchor {
        title: "Flagship First-PR Cookbook, Standalone Density Popover & .page-backdrop",
        commit_ref: "b129c684c",
        anchor_rel: "learn/cookbook-pr.md",
        boundary: "Adds the first-PR cookbook and flagship core SLOC cleanup (c29c1d7c5), separates #density-popover with unified pill spacing (71e843bdf), and promotes .page-backdrop with body stacking context (b129c684c).",
        local_cmd: "cargo test --manifest-path tools/srx-site/Cargo.toml --lib",
    },
    Act1ProofAnchor {
        title: "Live Multi-Cursor Editing, Word-Under-Cursor Selection & Tab Snippets",
        commit_ref: "72d85a41d",
        anchor_rel: "crates/srx-ui/src/gpui/editor.rs",
        boundary: "Adds multi-cursor edit builders and word-under-cursor match selection (0d8462c08) and wires live multi-cursor editing, Tab snippets, and TUI keymap dispatch across srx-ui and srx-tui (72d85a41d).",
        local_cmd: "cargo test -p srx-editor",
    },
    Act1ProofAnchor {
        title: "Cyber Maze 3D Neon Maze (52 Games, 13 Genres) & Canonical Navbar",
        commit_ref: "94ba11d0b",
        anchor_rel: "tools/srx-flagship/src/core/maze.rs",
        boundary: "Ships the Cyber Maze 3D neon maze completing the 52-game 13-genre Vyuha suite (94ba11d0b) and applies the unified canonical navbar spec in srx-site (e026478d1).",
        local_cmd: "cargo test --manifest-path tools/srx-site/Cargo.toml --lib",
    },
    Act1ProofAnchor {
        title: "Logseq pages_directory & Workspace srx-proxy PQC/OCI Feature Assertions",
        commit_ref: "f3278172c",
        anchor_rel: "crates/srx/tests/platforms_cli.rs",
        boundary: "Aligns Logseq pages_directory verification and workspace srx-proxy PQC and OCI feature assertions in srx.",
        local_cmd: "cargo test -p srx --test platforms_cli",
    },
    Act1ProofAnchor {
        title: "Persistent Teammates & ProfileSpace Design (980 Audited Dossiers)",
        commit_ref: "faea464c5",
        anchor_rel: "design/bots.md",
        boundary: "Documents persistent teammates and ProfileSpace architecture in design/bots.md alongside 980 audited clean-room dossiers and converged Tantrh submodule tips (eea921f7e).",
        local_cmd: "cargo xtask docs check",
    },
];

/// Renders the `0 B JS` build-verified Act-1 capability proofs section.
///
/// Fails closed if any referenced source anchor path is missing from `repo_root`.
pub fn render_act1_proofs_section(repo_root: &Path) -> Result<String, SiteError> {
    let mut rows = String::new();
    for entry in ACT1_PROOF_ANCHORS {
        let abs = repo_root.join(entry.anchor_rel);
        if !abs.is_file() {
            return Err(SiteError::ParityMismatch(format!(
                "Act-1 proof anchor '{}' ({}) is missing from repository.",
                entry.anchor_rel, entry.commit_ref
            )));
        }
        rows.push_str(&format!(
            "<tr><td><strong>{}</strong> (<code>{}</code>)</td><td><code>{}</code></td><td>{}</td><td><code>{}</code></td></tr>",
            html_escape(entry.title),
            html_escape(entry.commit_ref),
            html_escape(entry.anchor_rel),
            html_escape(entry.boundary),
            html_escape(entry.local_cmd),
        ));
    }
    Ok(format!(
        "<section aria-label=\"Act-1 Source-Verified Proofs\">\n\
<div class=\"eyebrow\"><span class=\"status-pill status-pill--info\">Source-Verified &middot; Runs Locally via Cargo / CLI</span> &middot; 0 B JS &middot; 0 B WASM</div>\n\
<h2>Act-1 Capability Proofs (<code>sharbh</code> Core)</h2>\n\
<p class=\"muted\">Every row checks its repository source file at site build time. Run the listed Cargo or CLI command locally to execute tests.</p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Capability</th><th>Source Anchor</th><th>Enforcement / Scope</th><th>Local Command</th></tr></thead><tbody>{rows}</tbody></table></div>\n\
</section>\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn act1_proof_anchors_resolve_and_render_zero_js() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let html = render_act1_proofs_section(&root)
            .unwrap_or_else(|e| panic!("render_act1_proofs_section failed: {e}"));
        assert!(!html.to_ascii_lowercase().contains("<script"));
        assert!(!html.contains("style=\""));
        assert_eq!(ACT1_PROOF_ANCHORS.len(), 68);
        for needle in [
            "import orca",
            "pqc_strict_tls",
            "IdentityDetailView",
            "Code Mode",
            "/collab",
            "RoPE",
            "X-Wing v2",
            "srx-web",
            "O(1) incremental decoder",
            "srx-webview",
            "live_control_e2e",
            "ES256",
            "bdfa27e7",
            "/ptc",
            "resvg",
            "srx-wasm",
            "Devanagari",
            "MANDRH_HOST_V1",
            "daemon_bridge",
            "0x0818..0x081F",
            "concentric fidelity radii",
            "Dormant0Hz",
            "ADR-0034",
            "phi3",
            "whiteboard",
            "envelope_ver",
            "f77431f2",
            "CANONICAL_SURFACE_DEFAULTS",
            "spend lease",
            "Unicode Tag",
            "Medium 500",
            "eafaa592",
            "ui-slot-host",
            "Apple Silicon",
            "recipient_secret_key",
            "434",
            "KERNEL_V13",
            "/neighbors",
            "srx-verify",
            "SSE v2",
            "940",
            "TV Kiosk",
            "RUSTSEC-2026-0724",
            "u128 EWMA",
            "byok_guard",
            "1de91d9ae",
            "roam_e2e",
            "P-384",
            "non-D3cold VRAM",
            "zero L0+L1 upward edges",
            "cas_inputs",
            "sliding-window KV",
            "972 dossiers",
            "hayro pure-Rust PDF",
            ".worktreeinclude",
            "five-layer arch gate",
            "Cyber Rink",
            "pipe deadlock",
            "device-policy loading",
            "cache-dir, and terminal-output",
            "Track H Rings",
            "VRAM_PRESSURE",
            "durable SRS",
            "shulni-light",
            "Relocates 17 excluded",
            "/diff-comments",
            "cluster burst guards",
            "wide glyphs",
            ".page-backdrop",
            "multi-cursor editing",
            "Cyber Maze",
            "pages_directory",
            "ProfileSpace",
        ] {
            assert!(html.contains(needle), "missing '{needle}' in proofs HTML");
        }
        assert!(render_act1_proofs_section(Path::new("/nonexistent/repo")).is_err());
    }
}
