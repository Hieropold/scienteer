---
name: implement-feature
metadata:
  version: 0.7.4
description: "[scaffoldai] Implement a feature end-to-end using a tracer-bullet TDD loop while treating the feature source as read-only context. The source can be a Jira ticket, Github issue, file with specs, or plain prompt text. Use when the user wants a feature built, mentions an issue key, specifies a spec file, or provides a text prompt description."
---

# Implement Feature

Use this when the goal is to implement one feature, not to redesign the roadmap. The source of the feature (Jira ticket, Github issue, file with specs, or plain prompt text) is read-only in this skill: fetch or read the source context, then implement locally.

## Core Rules

- Work on exactly one feature from a specified source (Jira ticket, Github issue, file with specs, or plain prompt text) per invocation.
- Prefer the highest-priority unblocked ticket, issue, spec, or task if the user did not specify one.
- Keep the change as small as possible: bug fix first, then tracer bullet, then polish, then refactor.
- Use `RED -> GREEN -> REPEAT -> REFACTOR`.
- Tests must verify externally visible behavior through public interfaces, not implementation details.
- Do not assign, transition, edit, or comment on the source ticket or issue.
- Treat comments/descriptions as context only. Do not attempt to clean them up or publish back.

## Intake

1. Resolve the source and gather context:
   - **Jira ticket**:
     ```sh
     acli jira workitem view <ISSUE-KEY> --fields '*all' --json
     acli jira workitem comment list --key <ISSUE-KEY>
     ```
   - **Github issue**:
     Use appropriate GitHub CLI commands or tools to view the issue and its comments (e.g. `gh issue view <ISSUE-NUMBER> --comments`).

     > **Sandbox note:** Commands like `gh` and `acli` (and other authenticated CLI tools such as
     > the AWS CLI) require credentials and network access, which the agent's sandbox often blocks.
     > If a command fails with an auth error, this usually means you're running inside the sandbox
     > and credentials aren't available directly — retry the same command through the `ysnpass` MCP
     > bridge (find it via `mcp-find`/`mcp-add` if not already loaded) before falling back to running
     > it outside the sandbox or asking the user to run it.
   - **File with specs**:
     Read the spec file's contents from the workspace directory.
   - **Plain prompt text**:
     Read the feature description provided directly in the prompt text.

   If the source references a parent, PRD, epic, or blocked-by item that matters for implementation, fetch that too.

2. Read the relevant code and tests before editing anything. Use the repo's domain language, docs, and ADRs.

3. Decide the smallest useful slice:
   - Prefer one demoable end-to-end behavior.
   - Avoid horizontal work like "backend only" unless the source explicitly scopes it that way.
   - If the source is too vague or contains unresolved product choices, stop and clarify.

## Execution Loop

4. Plan the first tracer bullet:
   - Name the first behavior to prove.
   - Identify the public interface to exercise.
   - Pick the narrowest failing test that would prove the path works.

5. Run the loop one behavior at a time:

   ```text
   RED: write one failing test for one behavior
   GREEN: write the minimum code to pass it
   REPEAT: add the next behavior only after green
   REFACTOR: clean up only while tests are green
   ```

6. Guardrails during execution:
   - Do not write all tests first.
   - Do not add speculative features.
   - Do not mock internals when a real integration-style path is practical.
   - If the feature expands into multiple independent slices, stop and discuss/create subtasks instead of quietly broadening scope.

## Continuous Instruction Feedback Loop

After every tool call or shell command, check whether the outcome revealed a wrong assumption about this repo's conventions. See [FEEDBACK-LOOP.md](references/FEEDBACK-LOOP.md) for the trigger conditions, filtering rules, proposal workflow, and hard rules.


## Verify And Close

7. Run the project's relevant verification commands before declaring success. At minimum, run the focused tests you
   changed; also run broader test or typecheck commands when the repo norms require them.

8. If blocked, explain the blocker in the final response instead of changing the source. Include what you tried, the
   exact blocker, and what decision or upstream change is needed.

9. If complete, summarize the delivered behavior, tests added or updated, key implementation decisions, and verification
   commands in the final response. Do not transition or comment on the source ticket or issue from this skill.

10. Run this as the final step, after the summary. If the `prose-rewriter` skill is available, invoke it with the list
    of files you changed in this session. It rewrites doc comments and Markdown prose to ASD-STE100 and may switch to a
    cheaper model, so do no other work after it. Skip this step if the skill is not available.

## Per-Cycle Checklist

```text
[ ] Working on one feature/ticket/issue/spec/prompt only
[ ] Current test proves behavior, not implementation
[ ] Code is minimal for the current failing test
[ ] No speculative scope added
[ ] Source was used as read-only context only
[ ] After each failed command: feedback loop check done (repo-specific + first-move-changing)
[ ] Any approved instruction updates applied immediately, not deferred to end of session
```
