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
# Broken Flag Fixture

```sh verify=cmd
srx doctor --no-such-flag
```
