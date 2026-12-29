<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0008-7000-8000-000000000008"
key = "t-zed-wave7-live-parity"
kind = "task"
title = "Live Zed Delta RPCs, GPUI, TUI, Web, Mobile, and design/zed.md"
status = "todo"
priority = "p0"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave6-delta"]
labels = ["checkpoint-0h", "zed-parity", "zed-delta", "wave-7"]

[ext]
checkpoint = "0H"
crates = ["srx-proto", "srxd", "srx-ui", "srx-tui", "srx-web", "srx-mobile", "srx-docgen", "srx-site"]
freeze = ["FF-204", "FF-205", "FF-206", "FF-207"]
milestone = "v0.2.0"
spec = "design/zed.md"
```

# Live Zed Delta RPCs, GPUI, TUI, Web, Mobile, and `design/zed.md`

## Status Evidence

The [Delta state tests](../../crates/srxd/tests/zed_delta_rpc.rs) cover daemon state. The [web tests](../../crates/srx-web/tests/delta_view.rs) cover the read path. This evidence does not establish live write-through on all named surfaces.

Audit: [#1465](https://github.com/Tantrh/sharbh/issues/1465). No separate gap issue covers Delta write-through on all surfaces.

## Scope

* Add `CMD_DELTA_*` RPCs (`0x00B8`–`0x00BF`) in `srx-proto` and lean `DeltaDaemonState` in `srxd` with zero new Cargo dependencies.
* Wire live `srxd` snapshot hydration and write-through into `srx-ui` (`DesktopDaemonClient`).
* Add `/zed` and `/delta` slash workflows, passive `.zed/` import, and Delta header badge to `srx-tui`.
* Hydrate `srx-web` `/delta` from live `srxd` and add authenticated `/api/v1/daemon/delta*` API routes.
* Add `MobileDeltaHubState` companion state in `srx-mobile` with zero C-ABI changes.
* Publish `design/zed.md`, register it in `srx-docgen` and `srx-site`, and add `/migrate/zed/` on `sharbh.dev`.

## Acceptance Criteria

* All crate clippy (`-D warnings`), targeted integration tests, `gui wall`, `docs check`, `backlog check`, `research check`, and `validate` pass.
* All commits are DCO-signed and SSH-signed, rebased, and pushed to `origin/main` while `VERSION` stays `0.0.1`.
