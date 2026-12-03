# Feedback Loop Construction

Phase 1 of `debug-issue` is "build a red-capable loop." This is the ladder of ways to build one,
roughly in order of how cheap and tight they are. Pick the highest rung that actually reaches the
bug — don't default to the top of the list if a lower rung is the only one that touches the real
code path.

## 1. Failing automated test at the narrowest seam

Fastest and tightest when the bug lives inside a single function, method, or module. Use the
project's own test framework and file/naming convention (its instruction file names these). Add a
test case that reproduces the exact reported input and asserts the exact reported (wrong) output —
not a nearby symptom.

```text
run: <project's test command> <narrowed to the one test/file>
```

## 2. A request against a locally running instance

When the bug depends on request parsing, routing, validation, or middleware that a unit test one
layer down won't exercise: start the service locally and drive it the way the real caller does
(HTTP call, RPC, CLI invocation), capturing the exact request and response.

```text
curl / rpc-client / cli-invocation <redacted-request> → compare against expected response
```

Redact any auth header, key material, or personal data in the payload before showing it.

## 3. A script or REPL session with a fixture input

For bugs that only appear with real dependencies wired up (a real database connection, a real
message queue), write a throwaway script that calls the affected code path directly the same way
its real caller would, and prints the result. Diff the output against the known-good/expected value.

## 4. Replay a captured real payload

If the report includes (or you can obtain, redacted) a real request body, event, or file that
triggered the bug, save it to a fixture and feed it through the code path in isolation rather than
trying to regenerate a synthetic equivalent. Real captured payloads surface encoding and edge-case
issues synthetic fixtures miss.

## 5. Throwaway harness over a minimal subset

For bugs isolated to one external integration (a third-party API, a storage service, a signing
service), mock or stub only that dependency and exercise the single function in question — no need
to boot the whole system.

## 6. Property/fuzz loop

For "sometimes wrong output" bugs with no single failing input yet: generate N random inputs in the
suspected shape, run them through the code path, and log which ones fail.

## 7. Bisection harness

When the bug appeared between two known-good and known-bad states (commit, dataset version,
dependency version), script the check as a single exit-code command (the Phase 1 test, if you have
one) and automate "boot at state X, check, repeat" — e.g. `git bisect run <check-command>`.

## 8. Differential loop

Run the same input through the pre-change and post-change code (two branches, or two config values)
and diff the outputs. Useful when a dependency bump or a shared-schema change is suspected as the
cause.

## 9. Last resort: human-in-the-loop script

Only when the bug requires a human action that cannot be scripted (a manual approval step, a
physical device interaction). Write a short script that prints exact steps, pauses for the human to
perform them, and captures whatever output they report back — so the loop stays structured instead
of becoming an unstructured back-and-forth.

## Tightening a loop, once you have one

- **Faster**: cache setup, skip unrelated init, narrow the test scope to the one seam.
- **Sharper**: assert on the specific symptom (exact error type/message, exact wrong value) — not
  "didn't throw".
- **More deterministic**: pin time, seed RNG, isolate state (a dedicated test scope, transaction
  rollback), freeze outbound network calls.

A 30-second flaky loop is barely better than no loop. A 2-second deterministic one is a debugging
superpower — spend the extra few minutes to get there before moving to Phase 2.

## Non-deterministic bugs

Don't chase a single clean repro. Chase a **higher reproduction rate**: loop the trigger 100×,
run in parallel, add stress (concurrent callers against the same resource), narrow timing windows,
inject deliberate delays at suspected race points. A 50%-flake bug is debuggable; a 1%-flake bug is
not — keep raising the rate until it is.
