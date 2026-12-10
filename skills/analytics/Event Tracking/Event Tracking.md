---
type: component
domain: analytics
---

# Event Tracking

## Principles (5)

- [Event](Principles/Event.md)
- [Identity](Principles/Identity.md)
- [Offline](Principles/Offline.md)
- [Production](Principles/Production.md)
- [Property's](Principles/Property's.md)

## Knowledge

### Standards

- [Google Analytics Help](Knowledge/Standards/ga4.md)
- [Google Tag Manager Help](Knowledge/Standards/gtm.md)

### Practitioner

- [Simo Ahava — GTM version naming](Knowledge/Practitioner/simoahava-gtm-versions.md)


### Examples

- [Worked example: one event, versioned](Knowledge/Practitioner/example-worked-example-one-event-versioned.md)

## Where this bends

The client was offline and the event sat in a queue — the timestamp is the flush time, not the event time.

→ [Simo Ahava — GTM version naming](Knowledge/Practitioner/simoahava-gtm-versions.md)

## Support

An offline event carries two times: the client's event time and the SDK's send
time. Keep both, and treat a clock you did not set as untrusted.
