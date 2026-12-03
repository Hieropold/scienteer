# Node Gate Reference (node/ts, node/js, node/react)

Shared core applies to all three variants; each variant section adds what's specific to it.

## Core

**Lint — ESLint flat config** (`eslint.config.js`/`.mjs`) is the single source of truth for lint
policy. Flat config is the current default as of ESLint 9 — do not author the legacy
`.eslintrc.*` format for a new setup. `error` vs `warn` per rule is the two-tier split:

```js
import { defineConfig } from "eslint/config";
import js from "@eslint/js";

export default defineConfig([
  js.configs.recommended,
  {
    rules: {
      "no-unused-vars": "warn", // ratchet: tighten to "error" once the backlog clears
    },
  },
]);
```

**Format — Prettier in check mode**, not write mode, as the gate:

```sh
prettier --check .
```

**Supply chain**:

```sh
npm audit --audit-level=high     # or: pnpm audit --audit-level=high
```

Requires a committed lockfile (`package-lock.json`/`pnpm-lock.yaml`) and `npm ci`/`pnpm install
--frozen-lockfile` in CI so installs are reproducible — treat an uncommitted or drifted lockfile as
its own gate failure.

**Toolchain pin** — `.nvmrc` or `engines` in `package.json`, ideally paired with `packageManager`
(Corepack) so the package manager version is pinned too:

```json
{ "engines": { "node": ">=20" }, "packageManager": "npm@10.9.0" }
```

**Coverage floor** — enforced via the test runner's own threshold config (Vitest `coverage.thresholds`,
Jest `coverageThreshold`), not a separate tool.

**Hooks, layered by cost** — `husky` (or `simple-git-hooks`) + `nano-staged` for the fast
pre-commit tier (format + lint on staged files only); full lint + typecheck + test + coverage in CI
as the backstop. Prefer `nano-staged` over `lint-staged` — it has 0 dependencies (vs 24), LLM-
optimized output, and is 1.5× faster. `lint-staged` is an acceptable fallback for existing setups.

```json
// .nano-staged.json
{
  "**/*.{js,ts,jsx,tsx}": "eslint --fix",
  "**/*.{js,ts,jsx,tsx,json,md,css}": "prettier --write"
}
```

### Fast alternatives for the feedback loop

For tighter agent and pre-commit feedback loops, suggest Rust-powered next-gen tools (`oxlint`, `oxfmt`), especially when the existing ESLint/Prettier config is compatible and migration can be done as drop-in:

- **`oxlint`** — 5-10× faster than ESLint, supports custom ESLint JS plugins, built-in TypeScript support. Ideal for pre-commit and agent-hook feedback loops; keep ESLint for CI where full type-aware or custom rules are needed.
- **`oxfmt`** — drop-in Prettier replacement with 1:1 compatibility. Use in hooks for speed; keep Prettier as the canonical config if plugins require it.
- **Biome** — single tool for format + lint, using its own config. Recommend for fresh projects preferring a single toolchain.

Next-gen `nano-staged` config:

```json
{
  "*": "oxfmt --no-error-on-unmatched-pattern",
  "**/*.{js,ts,jsx,tsx}": "oxlint",
  "**/*.css": "stylelint --fix"
}
```

## node/ts — add typecheck and type-aware linting

`tsc --noEmit` is the typecheck gate — it doesn't emit output, just fails on type errors:

```sh
tsc --noEmit
```

Enable `"strict": true` in `tsconfig.json` and treat turning it on as a gate in its own right, not
just a nice-to-have.

Layer `typescript-eslint`'s type-checked rules on top of the core ESLint config for rules that need
type information (current flat-config API — `projectService: true` replaces the older `project`
glob-array setup):

```js
import tseslint from "typescript-eslint";

export default defineConfig([
  js.configs.recommended,
  tseslint.configs.recommendedTypeChecked,
  {
    languageOptions: {
      parserOptions: { projectService: true },
    },
  },
]);
```

## node/js — no `tsc`, compensate in ESLint

Without a type system there's no typecheck gate; compensate with ESLint's stricter correctness
rules (`no-undef`, `no-unused-vars` at `error` rather than `warn` once the backlog clears) and
consider `checkJs` via JSDoc + a `jsconfig.json` if partial type-checking is wanted without a full
TS migration.

## node/react — add hook and accessibility linting

On top of the base (node/ts or node/js) config, add:

```js
import reactHooks from "eslint-plugin-react-hooks";
import jsxA11y from "eslint-plugin-jsx-a11y";

export default defineConfig([
  // ...base config
  reactHooks.configs.recommended,
  jsxA11y.flatConfigs.recommended,
]);
```

`react-hooks/exhaustive-deps` catches a real, common class of bugs (stale closures in effects) and
belongs at `error` once the codebase is clean, `warn` as the ratchet otherwise.

## Agent hooks (Node)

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
            "command": "./node_modules/.bin/nano-staged --unstaged --quiet --bail || exit 2"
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
        "command": "./node_modules/.bin/nano-staged --unstaged --quiet --bail || exit 2"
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
        "bash": "./node_modules/.bin/nano-staged --unstaged --quiet --bail || exit 2"
      }
    ]
  }
}
```

For autonomous / software-factory usage across agent runtimes, wrap with the loop guard script described in AGENT-HOOKS.md.


