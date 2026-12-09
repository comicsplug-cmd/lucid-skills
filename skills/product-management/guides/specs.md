---
id: specs
component: specs
domain: product-management
summary: Specify the boundaries and the open questions, and leave the solution room to breathe.
load_when: Handing work to a team, or writing a pitch, brief, or ticket — "how do I brief the team".
bends_when: the work is contracted out — the open questions become change requests, and the room left for the solution is room for a dispute
sources: [shape-up, ost]
verified: 2026-12-06
recheck_by: 2028-12-06
---

## Principles

**What you leave open is who decides.** A brief that says the team will work it out transfers a decision rather than deferring it; when the builder is a contractor, the transfer has a price attached. → Close every question the builder cannot cheaply resolve and price the ones you leave open.

**An out-list turns a week-four argument into a week-zero decision.** Scope grows by accretion because each addition sounds reasonable in isolation, and the only moment a refusal is cheap is before anyone has asked. → List exclusions explicitly and treat adding to that list as the same class of decision as adding to the in-list.

**Acceptance you can observe is acceptance you can dispute.** An adjective in the done criteria lets each party declare victory from its own position, which is exactly where a fixed-price contract turns into a claim. → State done as a measurable behaviour with a named observer and a threshold.

**A shape is a boundary, not a design.** Showing places and connections communicates intent while leaving implementation choices to the people paying for them; drawing the screens makes those decisions yours to defend. → Sketch at the abstraction where the team still has room to choose.

## What good looks like

A reader can tell what problem is being solved, what is in and out of scope, how they will know it
worked, and which decisions are still open. Everything else is theirs to decide.

## How to

1. **Lead with the problem and the appetite.** Two sentences: the circumstance, and how much this is
   worth spending. Without the second, the first has no boundary.
2. **List what is out of scope explicitly.** An out-list is the cheapest risk control in product work.
   It converts an argument in week four into a decision in week zero.
3. **Show the shape, not the design.** A breadboard of places and connections, or a fat-marker sketch,
   communicates intent without claiming decisions the team should make.
4. **Name the rabbit holes you already closed.** Each one is a question the team no longer has to
   answer, and its absence is why overruns happen.
5. **Write the acceptance as observable behaviour.** "A user with 40 orders can create next week's in
   under five minutes" is checkable. "Improved UX" is not.
6. **Say what you do not know.** An honest open-questions list is better than a confident document with
   a hole in it; the team will find the hole either way, and this way they find it in week one.

## Worked example

```
Problem   Monday order entry takes 90 min; finance closes at noon.
Appetite  Two weeks.

In        Reuse a previous week's order set. Edit before submit.
          Confirm the total before commit.
Out       Bulk file upload. Recurring schedules. Approval flows.
          Anything that touches invoicing.

Shape     Orders page -> "Repeat last week" -> editable list -> confirm.
          No new navigation. No new settings page.

Closed    Can a past order be edited after invoicing? No — repeat
          copies, never links.
Open      What happens with discontinued products in the set?

Done when 6 accounts can do it unaided in a 5-minute task test.
```

## Variations

- **Pitch (Shape Up)** — problem, appetite, solution sketch, rabbit holes, no-goes. Five parts, two
  pages. Longer pitches are designs pretending to be proposals.
- **Ticket** — for small work, the same five parts compressed to a paragraph. A ticket with no
  out-of-scope line is an invitation to scope creep.
- **Design brief** — add the audience and the constraint that makes this hard; leave the visual
  decisions open or you have done the design badly in prose.
- **API or platform work** — the contract is the spec. Name the guarantee and the failure behaviour,
  since those are what consumers build against.

## Where this bends

Assumes the builder can resolve what is left open. Under a fixed-price contract the open questions become
change requests, and the room left for the solution is room for an argument. `shape-up`

## Signals you got it wrong

- The document answers questions the team was better placed to answer.
- No out-of-scope section.
- "Done" is described with an adjective.
- The team's first question is one the spec should have answered.
