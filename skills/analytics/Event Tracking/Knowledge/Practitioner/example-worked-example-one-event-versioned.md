---
type: knowledge
kind: example
url: https://www.simoahava.com/gtmtips/automatically-generate-version-information-in-gtm/
---

# Worked example: one event, versioned

A tracking-plan row is the contract between the client that sends an event and
the analyst who queries it:

```
event        checkout_started
version      2
owner        payments
properties
  cart_id     string   required
  item_count  int
  value_cents int
identity      anonymous_id -> user_id (merge rule: on sign-in)
timestamps    event_time (client clock), send_time (SDK)
```

Rules the row encodes:

- Renaming the event or changing a property's type is a new `version`, not an
  edit. Old queries keep working against v1 while v2 rolls out.
- `event_time` is when it happened; `send_time` is when it left the device. An
  offline queue makes them differ, often by hours.
- Identity is a rule applied the same way on web, app and server, not a field
  that happens to be present.

<https://www.simoahava.com/gtmtips/automatically-generate-version-information-in-gtm/>

Cited by [Event Tracking](../../Event Tracking.md).
