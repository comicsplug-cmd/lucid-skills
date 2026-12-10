---
type: knowledge
kind: example
url: https://martinfowler.com/bliki/TestPyramid.html
---

# Worked example: when the sequence is the requirement

```python
# The order is the requirement, so the sequence stays in one test.
def test_retry_then_success():
    gateway = FakeGateway(fail_times=2)
    client = Client(gateway, clock=FakeClock(), sleeper=NoSleep())
    client.charge("key-1")
    assert gateway.calls == 3           # one try and two retries
    assert gateway.keys == {"key-1"}    # the same key on every attempt
    assert client.last_error is None
```

Two habits the example shows:

- Determinism is construction, not repetition: inject the clock, seed the
  randomness, isolate the mutable state.
- The name is the failure report: `test_retry_then_success`, not
  `test_charge_2`.

<https://martinfowler.com/bliki/TestPyramid.html>

Cited by [Unit Tests](../../Unit Tests.md).
