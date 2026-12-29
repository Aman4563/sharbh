<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "01a293eb-aaf9-7d4f-98a2-692fecf3b6dc"
key = "t-crate-srx-vcs"
kind = "task"
title = "Implement srx-vcs with gix reads, CoW worktrees, and ghost commits"
status = "blocked"
priority = "p0"
epic = "e-cp0c-selfhost"
depends_on = ["t-cp0b-sandbox-pty"]
labels = ["checkpoint-0c", "vcs"]

[ext]
checkpoint = "0C"
crates = ["srx-vcs"]
freeze = ["FF-004", "FF-015"]
milestone = "v0.0.x"
spec = "specs/collab.md"
```

# Implement srx-vcs with gix reads, CoW worktrees, and ghost commits

## Status Evidence

The [VCS tests](../../crates/srx-vcs/tests/vcs.rs) cover worktrees. The [ghost tests](../../crates/srx-vcs/tests/ghost_guards.rs) cover object isolation. Windows native clone support remains open.

Open gap: [#1502](https://github.com/Tantrh/sharbh/issues/1502).

## Scope

Implement hardened `srx-vcs` reads, isolated `ghost-odb`, CoW worktrees, `.worktreeinclude` bootstrap, AI blame, and `RefineryQueue`.

## Acceptance Criteria

* Meet linked specification invariants with fail-closed defaults.
* Pass the Cargo license allowlist and crate isolation checks.

## Extensive Verification Plan

* Add unit tests for core logic, boundary inputs, and error paths.
* Add integration tests for normal paths, idempotency, and security checks.
* Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.
