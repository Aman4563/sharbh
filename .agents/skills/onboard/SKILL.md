---
name: onboard
description: "Read-only onboarding tour for Sharbh layout, quickstart, and local katas."
disable-model-invocation: true
---

This command is read-only. Do NOT edit files, create branches, or run `git commit`.

1. Summarize the Sharbh layout:
   - `crates/srx/`: terminal UI and scriptable CLI (`srx doctor`, `srx demo --json`, `srx wrap`).
   - `crates/srx-docgen/`: zero-dependency doc sync, ASD-STE100, and refcheck validator.
   - `crates/srx-xtask/`: zero-dependency hooks, release, validation, and kata runner.
   - `crates/srx-site/`: static portal generator for `sharbh.dev` and `gh-pages`.
   - `learn/`: quickstart, persona handbooks, troubleshooting cards, cookbooks, and katas.
2. Run read-only checks to orient the contributor:
   ```sh
   cargo xtask learn list
   cargo xtask learn next
   ```
3. Point the contributor to `learn/quickstart.md` for the five-minute smoke check.
4. Explain that `.srx/learn-scratch/` is a gitignored local scratch workspace that keeps `git status` clean. It is NOT an OS security sandbox.
5. List the exact next commands:
   - `cargo xtask learn start <id>` to copy starter files into `.srx/learn-scratch/<id>/`.
   - `cargo xtask learn check <id>` to verify edits with `rustc --test`.
   - `/start <slug>` when ready to create a branch or worktree and edit repository files.

<!-- srx:door:generated -->
