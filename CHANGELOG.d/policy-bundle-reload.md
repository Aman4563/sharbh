section: Added
* Add `srx policy reload --bundle --sha256` and the Admin-plane RPC `CMD_POLICY_BUNDLE_RELOAD` to apply one tighten-only `Cedar` bundle to a live `srxd`. `srxd` adds a row to `srx-audit.db` for each attempt.
* Keep applied policy bundles across `srxd` restarts in `state_dir/policy-bundles.json`. `srxd` does not start if it cannot verify that file.
