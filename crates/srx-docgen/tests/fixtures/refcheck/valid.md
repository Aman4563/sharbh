---
diataxis: howto
scope: shipped_001
paths:
  - "Cargo.toml"
symbols:
  - "srx"
diagnostics:
  - "STE-001"
---
# Valid Fixture

```sh verify=cmd
cargo run -p srx -- doctor --json
```

```sh verify=external
git status
```

```sh verify=output
OK
```

Reference `STE-001` and `SRX_NO_PREBUILT` safely.
