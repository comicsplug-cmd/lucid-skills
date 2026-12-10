---
type: knowledge
kind: example
url: https://google.github.io/eng-practices/review/
---

# Worked example: a change description

```
## Intent
Charge the same card once when the client retries a timed-out request.

## Invalidated by
The old assumption was "a retry is a new request". This change makes the
idempotency key the identity of the request.

## Where to look
- idem.py:40-90 is the interesting part: the insert-or-conflict transaction.
- The rename in models.py is mechanical; skim it.
- Tests: test_idem.py covers duplicate, mismatch and in-flight.

## Not done
I did not move the key store to Redis; the current SQL table is shared.
```

<https://google.github.io/eng-practices/review/>

Cited by [Author](../../Author.md).
