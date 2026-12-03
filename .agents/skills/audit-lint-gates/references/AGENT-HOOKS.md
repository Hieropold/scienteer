# Agent Hooks Reference

Modern coding agents (Claude Code, OpenAI Codex, GitHub Copilot CLI, OpenCode) support **event hooks** — scripts that run automatically on events like turn completion (agent finishes a response), file changes, or tool invocations. This is a new enforcement layer distinct from git hooks:

| Dimension       | Git hook (pre-commit)            | Agent hook (turn-completion)         |
|-----------------|----------------------------------|--------------------------------------|
| Trigger         | `git commit`                     | agent finishes processing a prompt   |
| Scope           | staged files (`git add`)         | changed files (`--unstaged`)         |
| Who sees output | developer (terminal)             | the LLM (feeds back into context)    |
| Failure action  | block commit                     | exit 2 → agent continues to fix      |

## Multi-Platform Agent Event & Configuration Matrix

Different agent platforms use different event names, configuration files, and payload structures:

| Agent Platform | Turn Completion Event | Config File Location | Config Format |
| :--- | :--- | :--- | :--- |
| **Claude Code** | `Stop` | `.claude/settings.json` | `{"hooks": {"Stop": [...]}}` |
| **OpenAI Codex** | `agent_stop` | `.codex/hooks.json` or `.codex/config.toml` | `{"hooks": {"agent_stop": [...]}}` |
| **GitHub Copilot CLI** | `agentStop` | `.github/hooks/agent-stop.json` or `.github/hooks.json` | `{"version": 1, "hooks": {"agentStop": [...]}}` |

### Configuration Examples

#### Claude Code (`.claude/settings.json`)
```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "./.agent-hooks/lint-wrapper.sh"
          }
        ]
      }
    ]
  }
}
```

#### OpenAI Codex (`.codex/hooks.json`)
```json
{
  "hooks": {
    "agent_stop": [
      {
        "type": "command",
        "command": "./.agent-hooks/lint-wrapper.sh"
      }
    ]
  }
}
```

#### GitHub Copilot CLI (`.github/hooks/agent-stop.json` or `.github/hooks.json`)
```json
{
  "version": 1,
  "hooks": {
    "agentStop": [
      {
        "type": "command",
        "bash": "./.agent-hooks/lint-wrapper.sh"
      }
    ]
  }
}
```

## Pre-commit managers

Use a pre-commit manager to run linters/formatters only on changed files, rather than the full project. This matters for agent hooks because it keeps the feedback output short and saves tokens.

- **Node/JS/TS**: `nano-staged` (0 dependencies, LLM-optimized output, 1.5× faster than `lint-staged`). Prefer it over `lint-staged` for new setups.
- **Go / Rust / polyglot**: `lefthook` — a single Go binary with config-driven hook management, parallel execution, and staged-file filtering for any language.

## Cross-Platform Loop Guard

When the agent cannot fix a linter error, it may retry indefinitely, burning tokens. Wrap the agent hook script with a guard that extracts retry flags from stdin JSON across Claude Code (`stop_hook_active`), Codex (`stop_active`), and Copilot CLI (`is_retry`):

```sh
#!/bin/bash
# Universal Loop Guard for Claude Code, OpenAI Codex, and GitHub Copilot CLI
INPUT=$(cat)
ACTIVE=$(echo "$INPUT" | jq -r '.stop_hook_active // .stop_active // .is_retry // "false"')

if [ "$ACTIVE" = "true" ]; then
  # Second attempt — run but don't block, so the agent can stop gracefully
  nano-staged --unstaged --quiet || true
  exit 0
fi

# First attempt — block on failure (exit 2) so the agent retries fixing issues
nano-staged --unstaged --quiet --bail || exit 2
```

The exact mechanism varies by agent platform — see the per-stack references for concrete configurations.

## What to run in agent hooks vs. git hooks

Agent hooks and git hooks serve different purposes. Agent hooks are about **fast feedback during the coding session**; git hooks are the **commit-time gate**. In practice:

- **Agent hook (turn completion)**: format check + lint on changed files only. Keep it fast (< 5 seconds). Do *not* run tests or coverage here — those are too slow for interactive feedback.
- **Git hook (pre-commit)**: format check + lint on staged files.
- **Git hook (pre-push)**: tests + coverage floor + supply-chain audit.
- **CI**: everything, as the backstop.
