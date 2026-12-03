# Continuous Instruction Feedback Loop

After **every** tool call or shell command, check whether the outcome revealed a wrong assumption about this repo's conventions. If it did, and you subsequently found the correct approach, update the instruction file (like `CLAUDE.md`, `AGENTS.md`, or `GEMINI.md`) **immediately** — do not accumulate these for the end of the session.

## When to trigger

Trigger this check after any step that:

- Returned a non-zero exit code or error message.
- Required more than one attempt to find the canonical way to do something (build, test, typecheck, publish, run migrations, authenticate, etc.).
- Succeeded only after discovering the correct binary, path, env var, command, or file location through trial and error.

Do **not** trigger for:

- Genuine bugs in the user's own code (compile errors, failing assertions, logic errors).
- Transient errors (network timeouts, missing credentials the user must supply).
- Errors that an experienced developer would diagnose instantly from general knowledge.

## Filter before proposing

Before proposing any update, apply both of the following tests. Drop the lesson if either test fails:

1. **Repo-specific**: The lesson is about this repo's conventions or toolchain — not general programming knowledge.
2. **First-move-changing**: A one-line note in the instructions file would have changed the agent's **first move**, not just corrected it after the fact.

## Inline update workflow

When both tests pass:

1. Find the project's instruction file (`CLAUDE.md`, `AGENTS.md`, or `GEMINI.md` — whichever exists at the repo root).
2. Identify the existing section the snippet belongs under. Prefer inserting into an existing section over adding a new heading.
3. Draft a snippet of one to three lines, imperative, present-tense (e.g. `Use yarn test, not npm test.`).
4. Present the proposed change in chat as a diff-style preview:
   ```
   File:    CLAUDE.md
   Section: ## Running commands
   Add:
     > Use `yarn test` — running `npm test` inside a package directory will not find the test runner.
   ```
5. **Wait for explicit user approval before editing.** If the user rejects it, drop it silently. If they ask to rephrase, revise and re-present.
6. After approval, apply the edit with the `Edit` tool. Do not commit, push, or stage.

## Hard rules

- Never invent a lesson that did not arise from an actual failure in this session.
- Never duplicate guidance already present in the existing instructions.
- Never edit any file before the user approves the proposed diff.
- Only the instruction file(s) may be edited — no source files, no config.
