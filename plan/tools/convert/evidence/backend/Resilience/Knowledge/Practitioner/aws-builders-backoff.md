---
type: knowledge
kind: practitioner
url: https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/
---

# AWS Builders' Library: Timeouts, retries, and backoff with jitter

Retries amplify load; backoff and jitter spread them out.

<https://aws.amazon.com/builders-library/timeouts-retries-and-backoff-with-jitter/>

## Locator

> A retry can increase the load on the system being called, if the system is already failing because it’s approaching an overload.
> — AWS Builders' Library: Timeouts, retries, and backoff with jitter

> This is a random amount of time before making or retrying a request to help prevent large bursts by spreading out the arrival rate.
> — AWS Builders' Library: Jitter

Cited by [Resilience](../../Resilience.md).
