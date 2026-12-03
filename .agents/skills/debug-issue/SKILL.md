---
name: debug-issue
metadata:
  version: 0.7.4
description: >-
  [scaffoldai] Diagnose and fix a bug from a GitHub issue, Jira ticket, or plain text description using a
  loop-first debugging discipline: build a red-capable repro, find the root cause, fix at the
  source, verify. Use when the user reports something broken, throwing, failing, or slow, or
  says "debug" or "diagnose".
---

# Debug Issue

A discipline for hard bugs.

## The Iron Law

```
NO FIX WITHOUT (1) A RED-CAPABLE REPRO LOOP AND (2) AN IDENTIFIED ROOT CAUSE.
```

Symptom fixes are failure. If you catch yourself reading code to build a theory before a red-capable
loop exists, **stop** — that is the exact failure this skill prevents.

## Intake — resolve the input

### Load the project's conventions first

Before touching the bug itself, read the repo-root agent instruction file — `CLAUDE.md`, `AGENTS.md`,
or `GEMINI.md`, whichever exists. Treat it as authoritative for: the test command, the lint/typecheck
command, test-file naming and seam conventions, the project's architecture and layer boundaries,
prohibited operations (e.g. a ban on running migrations directly), git write policy, where change
summaries or root-cause records are kept, and which data classes count as sensitive. Where this
skill and that file disagree, the instruction file wins. If no such file exists, ask the user for
these facts before proceeding rather than guessing.

### Resolve the bug report

Accepted inputs, in this order of preference:

- **GitHub issue** (number or link, default): `gh issue view <N> --comments`
- **Jira ticket** (key or link): `acli jira workitem view <KEY> --fields '*all' --json` and
  `acli jira workitem comment list --key <KEY>`
- **Plain text description**: use the prompt text as the symptom record directly.

**If none of the three was given, stop and ask.** Use `AskUserQuestion` offering GitHub
issue / Jira ticket / text description as the choices. Do not start exploring the codebase or
guessing at a bug before an input exists.

> **Sandbox note:** `gh`, `acli`, and similar authenticated CLIs need credentials and network access
> that an agent sandbox often blocks. If a command fails with an auth error, this usually means
> you're running inside the sandbox and credentials aren't available directly — retry the same
> command through the `ysnpass` MCP bridge (find it via `mcp-find`/`mcp-add` if not already loaded)
> before falling back to rerunning it outside the sandbox or asking the user to run it.

From the source, extract and write down: the exact symptom text, stack trace, environment, repro
steps, first-seen date, and affected identifiers. **List what the source does not say and ask,
rather than assume it.** Record the issue id now — Phase 6 needs it if the project records root
causes per-issue.

**Redaction rule:** replace every secret, token, credential, and personal identifier with
`<REDACTED>` before showing any command output, log, or captured payload — plus any data class the
instruction file names as sensitive for this project. Build loops against env vars so credentials
stay in the environment, never in what you print. If the redacted output is not enough to diagnose
the bug, say so and ask the user.

This skill treats the source ticket as **read-only context**. Do not comment, transition, or edit
it — findings go wherever the project records diagnoses (Phase 6), never back to the tracker.

## Phase 1: Build a feedback loop

**This is the skill. Everything else is mechanical.** A tight, red-capable pass/fail signal for the
bug turns hypothesis-testing and instrumentation into consumption of that signal, not guesswork. Be
aggressive, be creative, refuse to give up before you have one.

Ways to construct one, roughly in this order — see
[FEEDBACK-LOOPS.md](references/FEEDBACK-LOOPS.md) for the full ladder and how to pick a rung:

1. Failing automated test at the narrowest seam that reaches the bug, using the project's own test
   framework and naming convention.
2. A request against a locally running instance (HTTP call, RPC, CLI invocation) whose response you
   can diff against a known-good value.
3. A script or REPL session that drives the affected code path directly with a fixture input.
4. Replay a captured real payload (a request body, an event, a message) through the code path.
5. A throwaway harness over a minimal subset of the system, with external dependencies mocked or
   stubbed.
6. A property/fuzz loop, if the bug is "sometimes wrong output" with no single known-bad input yet.
7. A bisection harness (e.g. `git bisect run`) if the bug appeared between two known states.
8. A differential loop: same input through two versions or two configs, diff the outputs.
9. Last resort: a human-in-the-loop script that drives a human through fixed steps and captures
   their output back into the loop, so it stays structured.

**Tighten the loop** once it exists: cache setup, skip unrelated init, assert on the specific
symptom rather than "didn't crash", pin time, seed RNG, isolate filesystem and network.

**Non-deterministic bugs:** the goal is not a clean repro but a *higher reproduction rate*. Loop the
trigger 100×, parallelise, add stress, narrow timing windows. 50%-flake is debuggable; 1% is not —
keep raising the rate.

**Completion gate — do not leave Phase 1 until every box is checked.** Name *one* command you have
already run at least once; show the invocation and its (redacted) output:

- [ ] **Red-capable**: drives the real bug code path and asserts the user's exact symptom — not
      "runs without erroring"
- [ ] **Deterministic**: same verdict every run (flaky bugs: a pinned, high reproduction rate)
- [ ] **Fast**: seconds, not minutes
- [ ] **Agent-runnable**: runs unattended

**If you genuinely cannot build a loop:** stop and say so explicitly. List what you tried. Ask the
user for (a) access to an environment that reproduces it, (b) a redacted captured artifact (log
dump, HAR file, screen recording with timestamps), or (c) permission to add temporary
instrumentation. Do not proceed to hypothesise without a loop.

## Phase 2: Reproduce + minimise

Run the loop. Watch it go red.

Confirm:

- [ ] The loop produces the failure mode the **user** described, not a different one that happens
      to be nearby. Wrong bug = wrong fix.
- [ ] Reproducible across multiple runs (or, for non-deterministic bugs, at a high enough rate to
      debug against).
- [ ] The exact symptom is captured so later phases can verify the fix addresses it.

**Check recent changes** while here: recent commits and diffs against the last known-good state,
recent dependency bumps, config changes, and any schema or data migration applied around the time
the bug first appeared.

**Minimise:** shrink the repro to the smallest scenario that still goes red. Cut inputs, callers,
config, data, and steps one at a time, re-running the loop after each cut. Done when every remaining
element is load-bearing — removing any one of them turns the loop green.

Do not proceed until you have both reproduced and minimised.

## Phase 3: Hypothesise

Generate **3–5 ranked, falsifiable** hypotheses before testing any of them. Single-hypothesis
generation anchors on the first plausible idea.

> Format: "If \<X\> is the cause, then \<changing Y\> will make the bug disappear / \<changing Z\>
> will make it worse."

If you cannot state the prediction, the hypothesis is a vibe — discard or sharpen it.

**Show the ranked list to the user before testing.** They often have domain knowledge that re-ranks
it instantly ("we just deployed a change to #3") or hypotheses they've already ruled out. Don't
block on it; proceed with your own ranking if the user is away.

## Phase 4: Instrument and trace to the source

Each probe maps to one specific prediction from Phase 3. **Change one variable at a time.**

Tool preference: debugger/REPL inspection beats targeted logs; targeted logs beat "log everything
and grep" (never do the last one). Tag every debug log `[DEBUG-<4hex>]` — cleanup in Phase 6 becomes
one grep.

**Trace backward to the origin**, not just to where the error surfaces — see
[ROOT-CAUSE-TRACING.md](references/ROOT-CAUSE-TRACING.md). Walk the project's own architecture
layer by layer (the instruction file loaded in Intake describes it), logging what enters and leaves
each boundary, to find which layer breaks before digging inside it.

**Perf branch:** for slowness, logs are usually wrong. Establish a baseline (timing harness,
profiler, or a query plan / trace), then bisect. Measure first, fix second.

## Phase 5: Fix at the root cause + regression test

Write the regression test **before** the fix, but only if a **correct seam** exists — one that
exercises the real bug pattern as it occurs at the call site. A unit test that can't replicate a
multi-caller chain, or a shallow seam standing in for a deep one, gives false confidence.
**If no correct seam exists, that itself is the finding** — document it in Phase 6 rather than
writing a test that lies.

If a seam exists: turn the minimised repro into a failing test at that seam, following the project's
own test-file and naming conventions, watch it fail, apply the fix, watch it pass, then re-run the
Phase 1 loop against the original, un-minimised scenario.

Apply **one fix, at the source**. No drive-by refactors, no "while I'm here" improvements.

Before editing, re-check the instruction file loaded in Intake for anything that governs how a fix
must be made in this project — prohibited commands, git write policy, existing helpers to reuse
instead of writing new ones, doc-comment format, and test-fixture conventions. Follow it exactly;
it overrides any generic habit.

## Phase 6: Verify, clean up, document

Verification gate — run each command and show its output before claiming anything is fixed:

- [ ] Phase 1 loop no longer reproduces, re-run against the original (un-minimised) scenario
- [ ] The project's test suite passes — full suite, no regressions
- [ ] The project's lint/typecheck command is clean on the changed files
- [ ] `grep -rn '\[DEBUG-'` over the source tree — zero hits
- [ ] Throwaway harnesses and scratch scripts deleted (or moved to a clearly-marked debug location)

Then record the diagnosis wherever this project keeps that record (a change-summary doc, an ADR, a
commit message — whatever the instruction file names). If it names no such convention, put the
record in the final response instead of inventing a file. Either way, the record must contain: the
symptom, the Phase 1 repro loop command, the confirmed root cause, why the fix sits at that layer,
the hypotheses that were ruled out and how, and the regression test added (or the documented absence
of a seam).

Do not comment on, transition, or otherwise write back to the source GitHub issue or Jira ticket —
it stays read-only context.

## Escalation: 3 failed fixes means the architecture is wrong

After a fix fails verification, return to Phase 3 with the new information — don't bolt another fix
on top. On the **third** failure, stop and question fundamentals with the user instead of attempting
a fourth fix:

- Does each fix reveal a new problem in a different place?
- Does the fix require "massive refactoring" to implement cleanly?
- Are you sticking with the current pattern through inertia rather than because it's sound?

This is not a failed hypothesis — it's a wrong architecture. Discuss with the user before attempting
more fixes.

## Red flags — stop and return to Phase 1 (or earlier)

| Thought | Reality |
|---|---|
| "Quick fix for now, investigate later" | First fix sets the pattern. Do it right from the start. |
| "It's probably X, let me fix that" | Seeing a symptom is not understanding the root cause. |
| "Skip the test, I'll verify manually" | Untested fixes don't stick. |
| "Issue is simple, don't need the process" | Simple bugs have root causes too; the process is fast for them. |
| "Emergency, no time for process" | Systematic debugging is faster than guess-and-check thrashing. |
| "One more fix attempt" (after 2+ failures) | 3+ failures = architectural problem, not a fix problem. |
| Proposing a fix before the loop is red | No red-capable command yet means no Phase 2. |

User signals that mean the same thing — return to Phase 1:

- "Stop guessing" / "Is that not happening?" — you assumed without verifying
- "Will it show us...?" — you should have added evidence-gathering instrumentation
- "We're stuck?" — the current approach isn't working; reconsider the architecture, not just the fix

## Per-invocation checklist

```text
[ ] Project instruction file (CLAUDE.md/AGENTS.md/GEMINI.md) read before touching anything
[ ] Input resolved (GitHub / Jira / text) or the user was asked to supply one
[ ] Secrets/PII redacted in every shown output
[ ] Phase 1: named red-capable, deterministic, fast, agent-runnable command; ran it at least once
[ ] Phase 2: reproduced the user's exact symptom; minimised to load-bearing elements only
[ ] Phase 3: 3-5 ranked, falsifiable hypotheses shown to the user before testing
[ ] Phase 4: one variable changed per probe; [DEBUG-xxxx] tags on every temporary log
[ ] Phase 5: regression test written before the fix (or seam absence documented); one fix at the source
[ ] Phase 6: project's tests and lint clean; debug instrumentation removed; diagnosis recorded per project convention
[ ] Source ticket left untouched (read-only)
```
