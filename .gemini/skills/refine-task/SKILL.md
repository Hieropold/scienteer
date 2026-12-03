---
name: refine-task
metadata:
  version: 0.7.4
description: >-
  [scaffoldai] Interview the user relentlessly about a GitHub issue, Jira ticket, or task description until reaching shared understanding,
  resolving each branch of the decision tree. Use when the user wants to stress-test a task, get grilled on the design,
  or mentions "refine task". Targets GitHub issues by default.
---

# Refine Task

Interview the user relentlessly about every aspect of one task (provided as a GitHub issue, Jira ticket, or task description) until shared understanding
is reached. Walk down each branch of the design tree and resolve dependencies between decisions one by one. For each
question, provide your recommended answer.

## Refining is refinement-only

**Refining never writes code or implementation source files.** Do not write, scaffold, or modify any source files,
`GLOSSARY.md`, or `docs/adr/` entries during a refining session. The sole purpose of refining is to refine
understanding of the task. Proposed documentation updates are collected during the session and either posted verbatim to the
source ticket at the end (step 8) or saved to a task file; actual code and architecture files are applied during implementation, never here.

The permitted write operations after refining concludes and the user confirms the summary are:
1. Posting comments (and optionally sub-tasks) to the **source ticket tracker** (GitHub/Jira) if a ticket is used — done in steps 8–9.
   **Never edit the ticket's description/body.** It holds the original human-written task and must be preserved as is;
   every refinement result goes into a comment on the ticket instead.
2. Writing the refined task specification file to `./docs/task-<short-task-name>.md` (e.g. when working from an initial task description prompt, or if requested by the user).

Never edit code files mid-session.

If the user's message looks like a request to implement, write, or modify code, **stop and ask for explicit
confirmation** before leaving the refining phase. Example: "It sounds like you want to start implementing — should I
exit refining and switch to implementation?" Only proceed after the user explicitly confirms.

## Workflow

1. Resolve the task and gather context:

   **Task Description Prompt:**
   If an initial task description was provided directly in the invocation prompt (or if no ticket link/number is given), use that prompt text as the primary task context.

   **GitHub (default if issue number/link provided):**
   ```sh
   gh issue view <ISSUE-NUMBER> --comments
   ```

   **Jira (if link provided):**
   ```sh
   acli jira workitem view <ISSUE-KEY> --fields '*all' --json
   ```

   > **Sandbox note:** Commands like `gh` and `acli` (and other authenticated CLI tools such as the
   > AWS CLI) require credentials and network access, which the agent's sandbox often blocks. This
   > applies to every `gh`/`acli` command in this skill — reads and write-backs alike. If a command
   > fails with an auth error, this usually means you're running inside the sandbox and credentials
   > aren't available directly — retry the same command through the `ysnpass` MCP bridge (find it via
   > `mcp-find`/`mcp-add` if not already loaded) before falling back to running it outside the
   > sandbox or asking the user to run it.

2. **Discover the project's domain docs (read-only).** Look for:

   - `GLOSSARY-MAP.md` at the repo root — if present, the repo has multiple bounded contexts; read it to find which
     context the task relates to (see [GLOSSARY-FORMAT.md](references/GLOSSARY-FORMAT.md) for the decision tree).
   - A root `GLOSSARY.md` — if present, single context; read it for the glossary.
   - `docs/adr/` — if present, skim the titles to note any relevant prior decisions.

   Record what is missing (no `GLOSSARY.md`, no `docs/adr/`) — these become candidates in the summary.

3. Use the task contents to drive the questioning. Ask questions one at a time. For each question:

   - Before asking, check whether the codebase already answers it — if so, present your finding as the answer and move on without blocking the user.
   - Provide your recommended answer.
   - Wait for the user to respond. The user must do one of three things:
     - **Answer** — accept, correct, or redirect your recommendation.
     - **Push back** — challenge the question or reframe it; resolve the disagreement before continuing.
     - **Explicitly defer** — the user must say something like "defer", "skip for now", or "come back to this". Only then is the question added to the deferred list.
   - **Never silently skip a question.** Every question must be asked and receive one of the three responses above before the session ends.
   - Track all deferred questions in a running list as you go, including only those the user explicitly deferred.

4. **During each question, cross-reference docs and code:**

   - If the user (or the task) uses a term that conflicts with `GLOSSARY.md`, call it out immediately. Example: "The
     glossary defines 'cancellation' as X, but you seem to mean Y — which is it?"
   - If a term is fuzzy or overloaded, propose a precise canonical alternative. Example: "You're saying 'account' — do
     you mean the Customer or the User? Those are different things in the glossary."
   - If the user states how something works, check whether the code agrees. Surface contradictions: "Your code cancels
     entire Orders, but you just said partial cancellation is possible — which is right?"
   - Stress-test domain relationships with concrete edge-case scenarios to force precision about boundaries between
     concepts.
   - **Surface the security and attack-surface dimension.** Ask: does this change touch authn/authz, secrets, PII,
     or data that crosses a trust boundary? Does it introduce new endpoints, queue consumers, or CLI commands — and
     if so, what is their threat model? Does it require new external dependencies, new outbound network calls, or
     new Docker base images? If the task implies any new third-party dependencies, flag now that they will require
     explicit justification at implementation time (see the `implement-feature` Dependency Gate).
   - **Vault secrets**: does the task require new secrets to be provisioned in Vault? If so, what paths will be
     used? New secrets must be referenced as `secret://secret/path/to/key` placeholders in env template files — never as real
     values in source control. Secrets should be manually provisioned by developer in the Vault before implementation starts.
   - **GDPR / PII**: does the change create, modify, or remove storage of personal data? If so, which GDPR
     deletion category applies (account closure, formal deletion, or field redaction), and which team owns that
     deletion flow? Flag if a new PII store is introduced without a documented deletion pathway.
     Record all answers in the "Proposed security considerations" tracking list below.

5. **Track proposed doc updates as you go**, in three running lists:

   - **Proposed GLOSSARY.md additions/edits** — new or refined terms (format per [GLOSSARY-FORMAT.md](references/GLOSSARY-FORMAT.md)).
   - **Candidate ADRs** — only when all three hold: hard to reverse, surprising without context, and a real trade-off
     existed. If any criterion is missing, drop the candidate (criteria in [ADR-FORMAT.md](references/ADR-FORMAT.md)).
   - **Proposed security considerations** — anticipated new dependencies with rough justification, new trust
     boundaries, PII or secret handling changes, authn/authz changes, new outbound network calls, new Docker base
     images. These will be surfaced verbatim in the "Security Considerations" section of the comment or task markdown file
     refine-task creates at the end (see step 8).

6. Continue until the important product, implementation, and testing decisions are resolved or deferred.

7. After refining ends, present a summary that includes:

   - **Key decisions reached.**
   - **Deferred questions** (omit if none): list each with your recommended answer so the user has context when
     revisiting them.
   - **Proposed GLOSSARY.md updates** (omit if none): new or revised term entries ready to paste in.
   - **Proposed ADRs** (omit if none): title + 1-3 sentence body per [ADR-FORMAT.md](references/ADR-FORMAT.md).
   - **Proposed security considerations** (omit if none): anticipated dependencies, trust boundaries, PII/secret handling, authn/authz changes, new outbound calls or Docker images.

8. **Update the source ticket or save task document.** After the user confirms the summary, persist the refined task.
   There is no separate skill for this — refine-task handles it directly.

   **GitHub issue (default if GitHub issue used):**
   ```sh
   # Pass the full markdown comment inline (no shell is involved via ysnpass, so newlines/quotes are safe)
   gh issue comment <ISSUE-NUMBER> -R <OWNER/REPO> --body "<comment markdown>"
   ```

   Do **not** run `gh issue edit` (or `acli jira workitem update --description`) on the source ticket — the description
   is the original human-written task and stays untouched. The refined scope lives only in the comment.

   **Jira ticket (if Jira link was provided):**
   ```sh
   acli jira workitem comment add --key <ISSUE-KEY> --body "<comment text>"
   ```

   **Task markdown file (for prompt-based tasks or when requested by user):**
   Write the full refined task specification to `./docs/task-<short-task-name>.md` (creating the `./docs/` directory if needed).
   The document must include **verbatim**: key decisions, deferred questions (if any), proposed GLOSSARY.md updates, proposed ADRs, and a "Security Considerations" section (if applicable).

   Note: `GLOSSARY.md` and `docs/adr/` files are written to the repo during implementation, not here — the comment or task markdown file only records the proposals so the team can review them.

9. **Create sub-tasks if necessary.** If refining revealed the task splits into multiple independent slices,
   confirm the breakdown with the user, then create sub-tasks linked to the source ticket or as additional task files.

   **GitHub:**
   ```sh
   gh issue create -R <OWNER/REPO> --title "<slice title>" --body "Parent: #<ISSUE-NUMBER>\n\n<slice description>"
   ```

   **Jira:**
   ```sh
   acli jira workitem create --type Sub-task --parent <ISSUE-KEY> --summary "<slice summary>"
   ```

   **Task markdown file:**
   Create sub-task files (e.g., `./docs/task-<short-task-name>-part1.md`) or list sub-tasks clearly under a "Sub-tasks" section in `./docs/task-<short-task-name>.md`.

10. **Recommend what should happen next** based on the outcome:

    - **Deferred questions exist** (most common): the ticket or task file (`./docs/task-<short-task-name>.md`) now carries the deferred list for the team to review.
      After the team has answered them, run `refine-deferred` to resolve the remaining open points before
      implementation.
    - **No deferred questions**: go straight to implementation (hand off to `implement-feature`, referencing the GitHub issue, Jira ticket, or `./docs/task-<short-task-name>.md`).
    - Always ask the user to confirm which path to take.

## References

- [ADR-FORMAT.md](references/ADR-FORMAT.md) — when and how to propose architecture decision records
- [GLOSSARY-FORMAT.md](references/GLOSSARY-FORMAT.md) — glossary structure and single-vs-multi-context layout
