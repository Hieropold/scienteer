#!/bin/bash
# Agent Stop hook: same fast gates as pre-commit, fed back to the agent before it ends
# its turn. Loop guard: on a retry (stop_hook_active) report but never block again,
# so an unfixable issue cannot burn tokens forever. Ref: docs/features/quality-gates.md.
INPUT=$(cat)
ACTIVE=$(echo "$INPUT" | jq -r '.stop_hook_active // .stop_active // .is_retry // "false"')
cd "$(dirname "$0")/.." || exit 0
if [ "$ACTIVE" = "true" ]; then
  cargo fmt --check 2>&1 || true
  cargo clippy --all-targets -- -D clippy::all 2>&1 || true
  exit 0
fi
cargo fmt --check >&2 || exit 2
cargo clippy --all-targets -- -D clippy::all >&2 || exit 2
