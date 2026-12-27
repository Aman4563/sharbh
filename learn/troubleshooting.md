---
diataxis: troubleshooting
scope: shipped_001
paths:
  - "crates/srx-xtask/src/hook.rs"
  - "crates/srx-docgen/src/refcheck.rs"
  - ".srx/ste-glossary.toml"
symbols:
  - "srx"
  - "cargo xtask docs check"
  - "SRX_NO_PREBUILT"
diagnostics:
  - "STE-001"
  - "STE-002"
---
# Sharbh Troubleshooting Guide

* **Author:** Sarvex Jatasra (`sarvex.jatasra@gmail.com`)
* **Date:** 2026-12-27
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

Use this guide to fix common hook, docs, build, and sandbox errors.
Each card lists the exact error, the cause, the fix steps, and one verify command.

## Missing DCO Trailer

<a id="DCO_MISSING"></a>

### 1. Exact Error

```sh verify=output
commit-msg failed: missing Signed-off-by: trailer.
# Exit code: 1
```

### 2. Cause

The commit message lacks a DCO `Signed-off-by:` trailer.
The local `.githooks/commit-msg` hook rejects commits without that trailer.

### 3. Fix

1. Run `git commit -s` to add your DCO trailer.
2. Check that `user.name` and `user.email` match your identity.
3. Push only after local hooks pass.

### 4. Verify

```sh verify=external
git log -n 1 --format=%B
```

```sh verify=output
Signed-off-by: Your Name <you@example.com>
```

## Documentation Check Failure (`STE-001` or `STE-002`)

<a id="STE-001"></a>

### 1. Exact Error

```sh verify=output
docs check failed: STE-001 contraction or STE-002 banned term detected.
# Exit code: 1
```

### 2. Cause

A document uses a contraction (`STE-001`) or a forbidden filler word (`STE-002`).
`srx-docgen` blocks commits when strict documents violate ASD-STE100 rules.

### 3. Fix

1. Replace contractions with full forms such as `do not`.
2. Replace filler verbs with approved words from `.srx/ste-glossary.toml`.
3. Run `cargo xtask docs check` again.

### 4. Verify

```sh verify=cmd
cargo xtask docs check
```

```sh verify=output
OK: version=0.0.1
```

## Missing Prebuilt Helper Binary (`SRX_NO_PREBUILT`)

<a id="SRX_NO_PREBUILT"></a>

### 1. Exact Error

```sh verify=output
error: prebuilt xtask helper binary not found in local cache.
# Exit code: 1
```

### 2. Cause

Your clone lacks prebuilt helper binaries for the current host target.
Set `SRX_NO_PREBUILT=1` to compile `srx-docgen` and `srx-site` from source.

### 3. Fix

1. Install stable Rust `1.92.0+` with `rustup`.
2. Export `SRX_NO_PREBUILT=1` in your shell session.
3. Re-run `cargo xtask site check` or `cargo xtask docs check`.

### 4. Verify

```sh verify=external
rustup --version
```

```sh verify=output
rustup 1.28.0
```

## macOS `BestEffort` Sandbox Posture

<a id="MACOS_BEST_EFFORT"></a>

### 1. Exact Error

```sh verify=output
sandbox_posture: BestEffort
# Exit code: 0
```

### 2. Cause

On macOS, `srx doctor` reports `BestEffort` when Seatbelt kernel profiles restrict nested isolation.
This posture is informational for local source checks.

### 3. Fix

1. Run `srx demo --json` to confirm the four-layer proof passes offline.
2. Keep untrusted repositories behind `srx wrap`.
3. Inspect full posture output with `srx doctor`.

### 4. Verify

```sh verify=cmd
cargo run -p srx -- doctor
```

```sh verify=output
Sharbh Doctor v0.0.1
```
