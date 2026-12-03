# Root Cause Tracing

Phase 4 of `debug-issue` uses this to find *where* a bug originates, not just where it surfaces.
Bugs often manifest deep in a call chain, several layers below where the error is actually thrown or
observed; the instinct to fix where the error appears is treating a symptom.

**Core principle:** trace backward through the call chain until you find the original trigger, then
fix at the source.

## The tracing process

### 1. Observe the symptom

Write down exactly what fails and where — the error message, the stack trace's top frame, the wrong
value and where it was observed.

### 2. Find the immediate cause

What code directly produces this? E.g.:

```text
result = repository.find(key)
// result is null/empty when the caller expected a value
```

### 3. Ask: what called this, with what value?

Walk up one frame at a time:

```text
repository.find(key)
  <- called by service.getStatus(key)
  <- called by handler.handleRequest(request)
  <- key was derived from request.userInput by some earlier parsing step
```

### 4. Keep tracing until you hit the original trigger

At each hop, ask: was the value already wrong when it entered this function, or did this function
corrupt it? A value that's wrong *on entry* means the bug is further up; a value that's wrong *on
exit* from otherwise-correct inputs means this is the source.

Worked example: a lookup fails with "not found" for a value the user swears exists.

```text
Error: NotFound thrown in handler
  <- service.getStatus(key) throws
  <- key = deriveKey(request)  -- looks correct in isolation
  <- request came from an upstream system whose field was renamed in a recent release
  <- deriveKey() still reads the old field name (root cause: stale field mapping after upstream
     changed its schema)
```

The fix belongs at the field-mapping layer (`deriveKey`), not by loosening the `NotFound` check in
the handler — that would hide genuinely-missing records too.

## Layer-boundary instrumentation

When backward tracing by reading code isn't enough, add instrumentation **at each boundary** rather
than scattering logs randomly. Walk the project's own architecture layer by layer (its instruction
file describes the layering) and log what enters and leaves each one:

```text
// Entry-point boundary — log what came in, and what's about to be handed to the next layer
log('[DEBUG-a4f2] entry received', redactedInput)
result = nextLayer.call(...)
log('[DEBUG-a4f2] entry returning', result)

// Business-logic boundary — log what it received and what it's about to pass down
log('[DEBUG-a4f2] logic received', args)

// Data-access boundary — log the actual query/call params and what came back
log('[DEBUG-a4f2] data-access call', { params, resultSummary })
```

Run once with every boundary instrumented. The evidence shows *which* layer first sees the bad
value — that's where the rest of Phase 4's investigation should focus. Use one shared
`[DEBUG-xxxx]` tag per debugging session so Phase 6 cleanup (one grep) removes all of it in one
pass.

## Stack capture, when manual tracing stalls

```text
function suspiciousCall(arg):
  log('[DEBUG-a4f2] suspiciousCall', { arg, stack: currentStackTrace() })
  // ... existing logic
```

The captured stack shows every caller in the current chain at once, which is faster than manually
re-reading each call site when the chain is long or goes through several layers of indirection.

## Defense in depth — after the source fix

Once the fix lands at the true source, consider whether the layer where the symptom appeared should
*also* validate defensively (e.g. reject an obviously-invalid value before using it). This is a
belt-and-suspenders addition, not a substitute for the source fix — never let it become the only fix.

## When backward tracing hits a genuine dead end

If the value's origin is external (a third-party system, a device, a network you don't control) and
cannot be traced further, that is a legitimate stopping point. Document why the trace stops there,
and handle it as an input-validation boundary rather than continuing to guess upstream.
