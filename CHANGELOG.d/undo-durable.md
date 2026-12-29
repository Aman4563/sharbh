section: Added
* `srx-agent undo [turn_id]` and the `/undo` prompt restore the exact bytes of a turn after a restart.
* `srx-agent checkpoints` lists or clears the saved turns.
* The saved file contents are encrypted. The key stays in the OS keyring. When the keyring is not available, `srx-agent` does not edit the file. Use `--ephemeral-checkpoints` to run without a saved `/undo`.
