# Quality gates

Deterministic checks that run the same way by hand, in git hooks, in the Claude Code
Stop hook, and in CI. Set up with the `audit-lint-gates` skill.

## Gates

| Gate | Command | Where |
|---|---|---|
| Format | `cargo fmt --check` | pre-commit, agent Stop hook, CI |
| Lint | `cargo clippy --all-targets -- -D clippy::all` | pre-commit, agent Stop hook, CI |
| Tests + coverage | `cargo llvm-cov --summary-only` (report-only, no floor) | pre-push, CI |
| Supply chain | `cargo audit` | pre-push (advisory), CI (blocking) |
| Toolchain | `rust-toolchain.toml` pins `1.100.1` | everywhere |

## Decisions

- **Lint policy is in `Cargo.toml` `[lints]`.** A single source of truth means no CLI
  flags to copy between hooks and CI.
- **Two tiers.** Deny: `unsafe_code` (forbid), `todo`, `unimplemented`, `dbg_macro`,
  `mem_forget`. Warn (a ratchet): `unwrap_used`, `expect_used`, `panic`,
  `missing_debug_implementations`, `unused_qualifications`.
- **`-D clippy::all`, not `-D warnings`.** This stops the warn-tier lints from blocking
  commits while the codebase does not satisfy them yet.
- **Tests can panic.** `src/main.rs` exempts the panic-path lints under `cfg(test)`,
  because `[lints]` cannot be conditional on `cfg(test)`.
- **No coverage floor yet.** The crate has no tests, so a floor would block all work.
  Add `--fail-under-lines <N>` in `.githooks/pre-push` and in CI when tests exist.
  Keep the two values the same.
- **`cargo audit` is advisory locally and blocking in CI.** Local runs can fail
  without network access. CI always has network access.
- **No `--offline`.** The dependencies are not vendored.
- **CI actions are pinned to commit SHAs.** Tags can change. `dependabot.yml`
  updates the SHAs every week.
- **The agent hook has a loop guard.** When Claude Code reruns the hook after a block
  (`stop_hook_active`), the hook only reports. It does not block again, so an
  unfixable issue cannot loop.

## One-time local setup

```sh
git config core.hooksPath .githooks
cargo install cargo-llvm-cov cargo-audit   # optional; pre-push falls back to cargo test
```
