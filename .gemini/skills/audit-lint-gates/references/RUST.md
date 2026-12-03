# Rust Gate Reference

The reference model for the whole skill. This is the gate setup used by mature Rust repos in this
organization (e.g. `trogue`) — replicate it rather than inventing a new shape.

## Single source of truth: `Cargo.toml` `[lints]`

Put every lint level in the manifest, not in CLI flags, so `cargo clippy` behaves identically run
by hand, from a hook, or in CI:

```toml
[lints.rust]
unsafe_code = "forbid"
missing_debug_implementations = "warn"
unused_qualifications = "warn"

[lints.clippy]
# Deny tier: no legitimate use in committed code.
todo = "deny"
unimplemented = "deny"
dbg_macro = "deny"
mem_forget = "deny"
# Warn tier: a ratchet the codebase may not satisfy everywhere yet.
unwrap_used = "warn"
expect_used = "warn"
panic = "warn"
```

`unsafe_code = "forbid"` is the strongest guard Rust offers — if a dependency genuinely needs
`unsafe`, treat that as an architectural decision to raise with the team, not something to work
around locally.

For a cargo workspace, put the same table under `[workspace.lints]` and have each member crate
opt in with `[lints] workspace = true`, rather than repeating the table per crate.

`[lints]` cannot be made `cfg(test)`-conditional. Exempt the panic-path trio in tests at the crate
root instead of relaxing the manifest:

```rust
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
```

## Toolchain pin

`rust-toolchain.toml`, pinned to an exact patch version (not `stable`) so lint output is
reproducible across machines and CI:

```toml
[toolchain]
channel = "1.97.1"
components = ["rustfmt", "clippy"]
```

Add `llvm-tools-preview` to `components` if the coverage gate below uses `cargo llvm-cov`.

`rustfmt.toml` should at minimum pin the edition:

```toml
edition = "2024"
```

## Hooks — layered by cost

`.githooks/pre-commit` — fast gate, every commit:

```sh
#!/bin/sh
set -e
cargo fmt --check
cargo clippy --offline --all-targets -- -D clippy::all
```

Use `-D clippy::all`, **not** `-D warnings` — the manifest's warn-tier lints are a ratchet the
codebase may not satisfy everywhere, and `-D warnings` would turn every one of them into a
commit-blocking failure. `-D clippy::all` still hard-fails the default correctness/style/
complexity/perf categories.

`.githooks/pre-push` — slower gate, before a push:

```sh
#!/bin/sh
set -e
cargo llvm-cov --offline --summary-only --fail-under-lines 69
cargo audit || echo "warning: cargo audit failed (offline?); CI will enforce it"
```

`cargo llvm-cov` already runs the test suite, so there is no separate `cargo test` step. Drop
`--offline` from both hooks if the project does not vendor dependencies (no `.cargo/config.toml`
`replace-with = "vendored-sources"`). Make `cargo audit` advisory locally only if it needs network
access the local audit cannot rely on — CI should treat it as blocking.

Document the one-time activation step wherever hooks are introduced:

```sh
git config core.hooksPath .githooks
```

For config-driven hook management across Git and agent hooks, consider `lefthook` (`lefthook.yml`):

```yaml
pre-commit:
  commands:
    fmt:
      run: cargo fmt --check
    clippy:
      run: cargo clippy --offline --all-targets -- -D clippy::all
```

## CI — the backstop

Re-run the same checks in `.github/workflows/ci.yml`, with `cargo audit` blocking (not advisory)
since CI has network access:

```yaml
permissions:
  contents: read
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@<pinned-sha> # vX.Y.Z
      - uses: dtolnay/rust-toolchain@<pinned-sha>
        with:
          components: rustfmt, clippy
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D clippy::all
      - run: cargo llvm-cov --summary-only --fail-under-lines 69
      - run: cargo audit
```

Pin every third-party action to a commit SHA, not a version tag — tags are mutable, so a
compromised maintainer account could repoint one at malicious code with no visible diff in this
repo's history. Keep a trailing `# vX.Y.Z` comment for human readability; it has no effect on what
the workflow engine resolves. Pair this with a weekly `dependabot.yml` entry for
`package-ecosystem: "github-actions"` so the pins get refreshed automatically. Use least-privilege
`permissions: contents: read` unless a step genuinely needs more.

## Agent hooks (Rust)

Rust's `cargo fmt --check` and `cargo clippy` operate on the crate level, so the agent hook runs fast format and clippy checks on the agent turn-completion event.

Configure the agent hook for your engine:

**Claude Code** (`.claude/settings.json`):
```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "./.agent-hooks/rust-lint.sh"
          }
        ]
      }
    ]
  }
}
```

**OpenAI Codex** (`.codex/hooks.json`):
```json
{
  "hooks": {
    "agent_stop": [
      {
        "type": "command",
        "command": "./.agent-hooks/rust-lint.sh"
      }
    ]
  }
}
```

**GitHub Copilot CLI** (`.github/hooks/agent-stop.json` or `.github/hooks.json`):
```json
{
  "version": 1,
  "hooks": {
    "agentStop": [
      {
        "type": "command",
        "bash": "./.agent-hooks/rust-lint.sh"
      }
    ]
  }
}
```

`.agent-hooks/rust-lint.sh`:

```sh
#!/bin/bash
# Runs format + clippy as an agent feedback loop with cross-platform loop guard.
INPUT=$(cat)
ACTIVE=$(echo "$INPUT" | jq -r '.stop_hook_active // .stop_active // .is_retry // "false"')
if [ "$ACTIVE" = "true" ]; then
  cargo fmt --check 2>&1 || true
  cargo clippy --offline --all-targets -- -D clippy::all 2>&1 || true
  exit 0
fi
set -e
cargo fmt --check || exit 2
cargo clippy --offline --all-targets -- -D clippy::all || exit 2
```


## Cross-location drift to check for

The coverage floor is the most likely place for drift: a hook, a CI job, and the docs can each
carry their own number, and nothing forces them to agree. Compare all three explicitly during the
audit's drift-check step, not just whether each one exists.
