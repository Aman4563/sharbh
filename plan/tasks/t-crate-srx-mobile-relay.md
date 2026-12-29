<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-acf9-7bdc-af2c-51176eb3e32a"
key = "t-crate-srx-mobile-relay"
kind = "task"
title = "Implement srx-relay and srx-mobile E2EE companion"
status = "blocked"
priority = "p1"
epic = "e-cp0e-mobile"
depends_on = ["t-crate-srx-ui"]
labels = ["checkpoint-0e", "mobile", "relay"]

[ext]
checkpoint = "0E"
crates = ["srx-relay", "srx-mobile"]
freeze = ["FF-065", "FF-088", "FF-089", "FF-090", "FF-091", "FF-092", "FF-093", "FF-094", "FF-117", "FF-125"]
milestone = "v0.3.0"
spec = "specs/surfaces.md"
```

# Implement srx-relay and srx-mobile E2EE companion

## Status Evidence

The [relay push code](../../crates/srx-relay/src/push.rs) seals messages. The [mobile companion](../../crates/srx-mobile/src/companion.rs) opens them. These files do not prove delivery to a device.

Open gaps: [#1474](https://github.com/Tantrh/sharbh/issues/1474), [#1481](https://github.com/Tantrh/sharbh/issues/1481), [#1513](https://github.com/Tantrh/sharbh/issues/1513), [#1515](https://github.com/Tantrh/sharbh/issues/1515), [#1516](https://github.com/Tantrh/sharbh/issues/1516), [#1517](https://github.com/Tantrh/sharbh/issues/1517), [#1518](https://github.com/Tantrh/sharbh/issues/1518), [#1519](https://github.com/Tantrh/sharbh/issues/1519), [#1520](https://github.com/Tantrh/sharbh/issues/1520), [#1553](https://github.com/Tantrh/sharbh/issues/1553).

## Scope

Harden `srx-proto`, `srx-relay`, and `srx-mobile` for `v2` E2EE push boxes, constant-time X25519 key agreement, bounded replay/mailbox/SNI state, gateway security controls, and ASD-STE100 Issue 9 doc comments.

## Acceptance Criteria

* Satisfy linked specification invariants with fail-closed defaults.
* Keep the Cargo license allowlist and crate isolation walls green.
* Keep the frozen 8-symbol C-ABI intact (`crates/srx-mobile/include/srx_mobile.h`).

## Extensive Verification Plan

* Pending `srx-proto`, `srx-relay`, and `srx-mobile` unit and integration tests (including RFC 7748 vectors and live `ring` X25519 cross-interop).
* Pending live `srxd` E2E test (`e2e_live_daemon`), 8-thread C11 C-ABI harness, and `srx-relay` CLI dry-runs.
* Pending `cargo clippy --workspace --all-targets -- -D warnings`, `no_std` check, and `cargo xtask` validation gates.
