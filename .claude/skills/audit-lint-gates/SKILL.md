---
name: audit-lint-gates
metadata:
  version: 0.7.4
description: >-
  [scaffoldai] Audit and enforce deterministic quality gates in the current repo. Detects the
  tech stack (rust, go, node/ts, node/js, node/react), inventories the formatters, linters,
  typecheckers, coverage floors, supply-chain audits, git hooks, and CI checks already in place,
  reports the gaps, then installs the approved ones. Use when the user wants to review linting,
  add a linter, tighten quality gates, or set up pre-commit/CI checks.
---

# Audit Lint Gates

Review a codebase's deterministic quality gates against a stack-appropriate baseline, report what
is missing or drifting, and — only for the rows the user approves — install it and verify it runs.
This is a review-and-enforce skill, not a rewrite: existing gates are never loosened.

## Auditing never writes unasked

**Steps 1-3 below are strictly read-only.** Detecting the stack and inventorying existing gates
never creates, edits, or deletes a file. Writes happen only in step 5, only for the gap-table rows
the user explicitly approved — approval is per-row, not all-or-nothing.

Never loosen an existing gate to make the audit look better, and never add a blanket
`allow`/`ignore`/`eslint-disable` (or equivalent) just to make a newly added gate pass. If the
codebase does not yet satisfy a gate worth adding, propose it at **warn** tier and say so in the
report — a ratchet the team can tighten later, not a wall that blocks unrelated work.

If the user's request turns out to be about something other than quality gates (e.g. "review this
feature" or "fix this bug"), **stop and ask for explicit confirmation** before proceeding. Example:
"It sounds like you want a design/code review, not a lint-gate audit — should I switch approaches?"
Only continue after the user explicitly confirms.

## The gate model

Every stack is scored against the same six categories. Definitions are stack-agnostic; concrete
commands and files live in the per-stack reference below.

1. **Format** — a checker that fails on drift (`--check` mode), not a formatter that silently
   rewrites files.
2. **Lint** — with an explicit, committed severity policy, not ad hoc flags.
3. **Typecheck / vet** — a static correctness pass distinct from linting.
4. **Test + coverage floor** — a numeric threshold, ratcheted up over time, not left unset.
5. **Supply chain** — a vulnerability audit plus pinned or locked dependencies.
6. **Toolchain pin** — an exact version, so gate output is reproducible across machines and CI.

Five cross-cutting principles apply regardless of stack:

- **One source of truth** — policy lives in a single committed config file, so the bare command
  behaves identically run by hand, in a git hook, or in CI. No flags to remember or duplicate.
- **Two-tier severity** — *deny* for things with no legitimate use in committed code; *warn* as a
  ratchet for what the codebase does not satisfy yet. A ratchet, not a wall.
- **Layered by cost** — fast gates (format, lint) on commit; slow gates (coverage, audit) on push;
  everything again in CI as the backstop for a skipped or missing hook. Agent hooks add a
  complementary layer: the same fast gates, run on the agent's turn-completion event (`Stop` in
  Claude Code, `agent_stop` in Codex, `agentStop` in Copilot CLI) against changed files only, so
  the LLM gets immediate feedback without burning tokens re-reading the full project's lint output.
- **Documented rationale** — every threshold and every deliberate deviation from the stricter
  default gets a comment explaining why, in the config itself or the agent instructions file.
- **Automation over instruction** — a rule encoded as a tool (linter config, hook, agent hook) is
  strictly better than the same rule written as prose in an agent instructions file. The tool
  cannot be forgotten, costs zero prompt tokens, and produces machine-readable feedback.
  Reserve the instructions file for *rationale* and *one-time setup steps*, not for restating
  what the tooling already enforces.

## Workflow

1. **Detect the stack** (read-only). Check for marker files, in order, and audit every stack found
   (a repo can be more than one):

   | Marker | Stack |
   |---|---|
   | `Cargo.toml` | rust — see [RUST.md](references/RUST.md) |
   | `go.mod` | go — see [GO.md](references/GO.md) |
   | `tsconfig.json` + `package.json` | node/ts — see [NODE.md](references/NODE.md) |
   | `package.json` with `react` in dependencies | node/react (layers on node/ts or node/js) — see [NODE.md](references/NODE.md) |
   | `package.json` only | node/js — see [NODE.md](references/NODE.md) |

   State the detected stack(s) back to the user in one line before proceeding.

2. **Inventory what exists** (read-only). For the detected stack, read the config files, git
   hooks, CI workflows, and agent hook configurations (`.claude/settings.json`, `.codex/hooks.json`,
   `.github/hooks/*.json`, etc.) named in the matching reference file. For each of the six
   categories, record: present / partial / absent, and *where* it is enforced (config, git hook,
   agent hook, or CI) — a gate only in one place is weaker than the same gate mirrored across layers.

3. **Check for drift** (read-only). Compare every threshold and flag for the same gate across its
   config, its git hook, its agent hook, its CI job, and any mention in the agent instructions
   file. A gate that says "coverage >= 79%" in one place and "69%" in another is a finding in its
   own right, independent of anything missing — report it even if every gate nominally "exists".

4. **Report the gap table.** One row per finding (missing gate or drift), most severe first, then
   ask which rows to close:

   ```text
   | Gate            | Now                  | Proposed                          | Layers          | Sev |
   |-----------------|----------------------|-----------------------------------|-----------------|-----|
   | Format check    | absent               | `gofmt -l` in pre-commit + CI     | hook, agent, CI | hi  |
   | Lint            | absent               | golangci-lint + committed config  | hook, agent, CI | hi  |
   | Agent hooks     | absent               | nano-staged/lefthook on Stop      | agent           | med |
   | Coverage floor  | tests, no threshold  | coverage profile, 60% floor       | hook, CI        | med |
   | Supply chain    | absent               | `govulncheck ./...` in CI         | CI              | med |
   | Threshold drift | hook 79 / CI 69      | reconcile to one value            | all             | hi  |
   ```

   Wait for the user's row-by-row decision before writing anything.

5. **Apply the approved rows.** Prefer the stack's single-source-of-truth config file over
   scattering flags across hooks and CI. For fast gates (format, lint), also install an agent
   hook that runs the same check against changed files only on the agent's turn-completion event
   (`Stop` for Claude Code, `agent_stop` for Codex, `agentStop` for Copilot CLI) — this gives the
   LLM immediate, low-cost feedback before commit. Include a loop guard so the agent cannot burn
   tokens infinitely if it cannot fix an issue (see the per-stack reference for the exact script).
   A new gate the codebase does not yet satisfy starts at **warn**, not deny — state the chosen
   tier and threshold in the summary.

6. **Verify.** Run every newly added gate and report the real output. If a gate fails against
   existing code, do not suppress it: either fix the small fallout directly, or set that specific
   check to warn with a comment naming it as a ratchet. Never report a gate as passing without
   having actually run it.

7. **Record the rationale.** Add the new gate commands, thresholds, and the reasoning behind them
   to the repo's agent instructions file (`CLAUDE.md`/`AGENTS.md`/`GEMINI.md`) under an
   "Enforcement" section, including the one-time local activation step (e.g. enabling a hooks
   path) if one exists. Do *not* duplicate lint rules or code-style rules in the instructions
   file — those belong in the linter/formatter config. The instructions file should contain
   only rationale, one-time setup steps, and any rules that cannot be encoded as tooling.
   Recommend what to do next — e.g. re-running the audit after the team
   clears the warn-tier backlog, or handing off to `implement-feature` for any fallout that needs
   real code changes.

## Per-Audit Checklist

```text
[ ] Stack(s) detected and confirmed with the user
[ ] Existing gates inventoried per category, with enforcement location noted
[ ] Agent hook configurations checked (.claude/settings.json, .codex/hooks.json, .github/hooks/*.json, etc.)
[ ] Cross-location drift checked (config vs git hook vs agent hook vs CI vs docs)
[ ] Gap table presented; no writes before this point
[ ] Only user-approved rows applied
[ ] No existing gate loosened; no gate suppressed to force a pass
[ ] Every newly added gate actually run and shown passing (or explicitly left at warn)
[ ] Agent hooks installed for fast gates (format, lint) with loop guard
[ ] Agent instructions file contains only rationale and setup — no duplicated lint rules
[ ] Rationale recorded in CLAUDE.md/AGENTS.md/GEMINI.md
```

## Agent hooks

Modern coding agents support event hooks for fast feedback during coding sessions. See [AGENT-HOOKS.md](references/AGENT-HOOKS.md) for details on setup, pre-commit managers, loop guards, and git-hook vs agent-hook division.

## References

- [AGENT-HOOKS.md](references/AGENT-HOOKS.md) — event hooks setup, pre-commit managers, loop guards, and enforcement layers.
- [RUST.md](references/RUST.md) — the two-tier `[lints]` model, toolchain pin, hooks, and CI for Rust.
- [GO.md](references/GO.md) — gofmt, vet, golangci-lint, coverage, and govulncheck for Go.
- [NODE.md](references/NODE.md) — ESLint, Prettier, typecheck, coverage, and audit for node/ts, node/js,
  and node/react.

