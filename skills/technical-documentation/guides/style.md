---
id: style
component: style
domain: technical-documentation
summary: Second person, present tense, sentence case, and no adjectives that sell.
load_when: Writing or editing prose that a developer will read — "this reads badly".
bends_when: the page explains why rather than how — present-tense imperatives describe a procedure that is not there, and the tense has to carry causation
sources: [google-style, ms-style, write-the-docs, divio]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Imperatives describe an action the reader is meant to take.** An explanation page offers no such action, so putting its claims in the imperative produces instructions for a procedure that does not exist. → Match tense to form: instructions in the imperative, behaviour in the present, causation in the conditional and past.

**A claim the reader cannot check is a claim they must discount.** Words like seamless, powerful and robust cannot be falsified, so they cost attention without transferring information; a number can be checked. → Replace adjectives that sell with the limit, latency or count that would prove them.

**A limit without a number is not a limit.** "High throughput" describes nothing the reader can compare against their workload, while "1,000 requests per minute" can be planned around. → State the quantity and the conditions under which it holds.

**Two names for one thing read as two things.** A reader who sees the same field called three ways cannot tell whether they are looking at three behaviours or one and will hedge accordingly. → Define a term once and use it identically everywhere.

## What good looks like

The reader is addressed directly, the tense is now, and every sentence either tells them something or tells
them to do something.

## How to

1. Address the reader as **you**, and write the imperative for instructions: "Set the timeout to 30
   seconds", not "the timeout should be set by the user".
2. Use present tense. "This returns the order" describes behaviour; "this will return" hedges and ages.
3. Sentence case for headings, and a heading that states the thing: "Configure retries", not "Configuration
   Options and Considerations".
4. Cut the adjectives that sell: seamless, powerful, robust, blazing, simply, easily, just. Each one is a
   claim the reader has to discount, and "simply" tells them they are slow when they get stuck.
5. Say the number. "Up to 1,000 requests per minute" beats "high throughput"; a limit without a number is
   not a limit.
6. Front-load the condition: "On timeout, the client retries twice" rather than "the client retries twice
   when a timeout occurs".
7. Define a term once, then use it identically everywhere. Two names for one thing reads as two things.

## Worked example

```
Before: Our powerful API seamlessly handles your requests, and you can easily
        configure it to work just the way you need.

After:  Send a request to /v1/orders. The API returns the order within 200ms at
        p99. To retry on failure, set retries in the client config.
```

The second version can be checked. The first cannot be wrong, which is why it is useless.

## Variations

- **Marketing pages** legitimately use different rules; the failure is mixing them into reference, where
  claims must be verifiable.
- **Error messages** follow the same discipline: what happened, what to do, and no apology — "Token
  expired. Request a new one." rather than "Sorry, something went wrong."
- **Localisation** in mind: short sentences, no idiom, no "simply", and no string that only parses in
  English.

## Where this bends

Assumes the page gives instructions. An explanation describes how something works, which needs the conditional
and the past; forcing imperatives onto it produces instructions for nothing. `ms-style`

## Signals you got it wrong

- The word "simply" anywhere in a procedure.
- Passive voice hiding who does the action: "the file will be written".
- Three names for the same object across three pages.
- A performance claim with no number attached.
