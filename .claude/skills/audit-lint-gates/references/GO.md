# Go Gate Reference

## Format

`gofmt -l .` should print nothing; a non-empty listing is a fail. Prefer this in both the hook and
CI over `gofmt -w`, since `-w` rewrites instead of failing:

```sh
test -z "$(gofmt -l .)"
```

## Lint — `golangci-lint` with a committed config

Use `golangci-lint` as the single source of truth, driven by a checked-in `.golangci.yml` rather
than CLI flags, so the same command behaves identically by hand, in a hook, and in CI. The config
schema is versioned — pin `version: "2"` explicitly (an unversioned or `version: "1"` file is
rejected by current `golangci-lint`):

```yaml
version: "2"

linters:
  default: standard
  enable:
    - govet
    - staticcheck
    - errcheck
    - unused
  settings: {}
```

Express the deny/warn split through `linters.default` (baseline set that always runs) plus
`linters.enable`/`linters.exclude-rules` for anything advisory — golangci-lint does not have a
native warn-vs-error severity concept per linter the way clippy does, so treat "warn tier" as
"not yet in `linters.enable`" and track it as a follow-up rather than suppressing findings inline.

## Typecheck / vet

`go vet ./...` is the static-correctness pass; it's cheap and usually already covered by
`golangci-lint` via the `govet` linter above, but running it standalone is a reasonable first gate
for a repo with nothing yet.

## Test + coverage floor

```sh
go test ./... -race -covermode=atomic -coverprofile=coverage.out
go tool cover -func=coverage.out | tail -1
```

Enforce a floor by parsing the last line's percentage in the hook/CI script (there is no built-in
`--fail-under` flag in the standard toolchain); start the floor at or slightly below current
coverage and ratchet it up, per the two-tier principle.

## Supply chain

```sh
govulncheck ./...
```

Requires `golang.org/x/vuln/cmd/govulncheck`. Needs network access to check the vulnerability
database — treat as advisory locally (like `cargo audit` in the Rust model) and blocking in CI.

## Toolchain pin

The `go` directive in `go.mod` is the minimum-version pin; add a `toolchain` directive for an exact
pinned version if reproducibility across machines matters more than flexibility:

```
go 1.23.0
toolchain go1.23.4
```

## Hooks and CI — layered by cost

Pre-commit (fast): `gofmt -l .` check + `golangci-lint run` on changed files.
Pre-push (slower): `go test ./... -race -coverprofile=...` + coverage-floor check.
Agent hook (Stop): same as pre-commit, against changed `.go` files only.
CI: all of the above, plus `govulncheck ./...` as a blocking step (network available there).

For Go projects, recommend `lefthook` (a single Go binary) for config-driven git hooks and agent hooks with parallel execution and staged-file filtering (`lefthook.yml`):

```yaml
pre-commit:
  commands:
    gofmt:
      run: test -z "$(gofmt -l {staged_files})"
    golangci-lint:
      run: golangci-lint run {staged_files}
```

This repo (scaffoldai) currently has none of the above — only a bare `Makefile` with `build`/
`test`/`clean` targets and no CI. That is the concrete gap an audit run here should surface first.

## Agent hooks (Go)

Configure the agent hook for your agent engine:

**Claude Code** (`.claude/settings.json`):
```json
{
  "hooks": {
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "./.agent-hooks/go-lint.sh"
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
        "command": "./.agent-hooks/go-lint.sh"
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
        "bash": "./.agent-hooks/go-lint.sh"
      }
    ]
  }
}
```

`.agent-hooks/go-lint.sh`:

```sh
#!/bin/bash
# Runs format + lint on changed Go files only for fast agent feedback.
# See AGENT-HOOKS.md for the cross-platform loop-guard variant.
set -e
CHANGED=$(git diff --name-only --diff-filter=ACMR -- '*.go')
[ -z "$CHANGED" ] && exit 0
test -z "$(gofmt -l $CHANGED)" || { gofmt -l $CHANGED; exit 2; }
golangci-lint run $CHANGED || exit 2
```


