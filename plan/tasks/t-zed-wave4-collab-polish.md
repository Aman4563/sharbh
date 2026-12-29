<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293f0-0005-7000-8000-000000000005"
key = "t-zed-wave4-collab-polish"
kind = "task"
title = "Wire P2P loro CRDT editing, follow mode, channels, and iroh calls"
status = "blocked"
priority = "p1"
epic = "e-cp0h-zed-parity"
depends_on = ["t-zed-wave2-tasks-git-ai", "t-zed-wave3-dap-remote-wasm"]
labels = ["checkpoint-0h", "zed-parity", "wave-4"]

[ext]
checkpoint = "0H"
crates = ["srx-collab", "srx-ui"]
freeze = ["FF-105", "FF-163"]
milestone = "v0.2.0"
spec = "specs/collab.md"
```

# Wire P2P loro CRDT editing, follow mode, channels, and iroh calls

## Status Evidence

The [collaboration manifest](../../crates/srx-collab/Cargo.toml) and [local room state](../../crates/srx-collab/src/live.rs) do not establish P2P edits, calls, follow mode, or channels.

Open gaps: [#1532](https://github.com/Tantrh/sharbh/issues/1532), [#1548](https://github.com/Tantrh/sharbh/issues/1548), [#1549](https://github.com/Tantrh/sharbh/issues/1549), [#1550](https://github.com/Tantrh/sharbh/issues/1550).

## Scope

Wire `srx-collab` (`loro`, `iroh`, `str0m`) into `srx-ui` for self-hosted collaborative editing without Zed Cloud.

## Acceptance Criteria

* Sync multi-peer editor buffers, cursors, and follow mode over signed `loro` CRDT deltas.
* Provide channels and audio-first peer calls with zero external Zed Cloud dependency.

## Summary of Changes

* Added `PeerCursorState`, cycle-free `FollowModeState`, `CollabChannelTree`, `AudioCallRoom`, and Zed Cloud endpoint rejection in `srx-collab::live`.
* Added `K-INV-15`-compliant `CollabWorkbenchModel` in `srx-ui::zed_collab` with TV kiosk read-only guards and Collab palette entries in `gpui_app.rs`.
