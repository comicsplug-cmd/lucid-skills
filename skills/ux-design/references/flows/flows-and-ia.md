# Flows and Information Architecture

## Task analysis before flow design

The request is usually a solution; the job is the problem. Separate them:

| Ask | Job | Consequence |
|---|---|---|
| "Add a bulk-import button" | Get 400 records in without typing them | The button is one answer; a CSV upload, an API, or a sync may be better |
| "Add a filter panel" | Find the 3 records that matter among 400 | Search may beat filters for a known target |
| "Add a confirmation modal" | Prevent an accidental deletion that is expensive | Undo may be better than a modal — it protects without interrupting |

Write the job as: *As a **[specific person]**, I need to **[verb]** so that **[outcome]**.* If the
outcome is not a change in the world, the job is not yet understood.

## Flow notation

Keep it to four symbols. Anything richer becomes a diagram nobody reads.

```
[step]        a screen or state the user sees
(decision)    a branch — always labelled with the condition
-->           transition
!             failure or interruption point
```

Every flow diagram carries, at minimum:

- **Entry points** — every way a user arrives, including a deep link and a resumed session.
- **Happy path** — the shortest successful route.
- **Branch conditions** — validation failure, permission denied, empty data, partial data.
- **Back path** — what the back button does at each step, and whether data survives.
- **Abandon path** — where the user leaves and what state they leave behind.
- **Resume path** — how they return, and whether they start over.

A flow with five steps and no branches documented has not been designed; it has been hoped for.

## Step count

Each step costs attention and offers a place to leave. Justify each one:

1. **Does the system already know this?** Pre-fill it. Do not ask for what you can derive.
2. **Can this be deferred?** Collect it later, when its absence blocks something the user wants.
3. **Can two steps merge?** Only if they serve one decision. Merging a name and a billing address
   into one screen makes both harder.
4. **Is this step for the user or for us?** A step that exists to satisfy an internal process is a
   step to remove, not to explain.

## Navigation models

| Model | Fits | Breaks when |
|---|---|---|
| **Top bar** | 3–6 destinations, shallow | Destinations exceed ~7, or nesting is deep |
| **Sidebar** | Many destinations, persistent context | Screen width is small; the sidebar becomes a drawer nobody opens |
| **Tabs** | Peer views of one object | Tabs are used for a sequence, or exceed ~6 |
| **Breadcrumb** | Deep hierarchy | It is the only way back — it is orientation, not navigation |
| **Search-first** | Large, flat, unknown-item sets | The user does not know what to search for |

Rules: the current location is always visible; navigation does not move between screens; a
destructive action never sits adjacent to a frequent one; and no destination is reachable only
through a hover.

## Cognitive load

- **Recognition over recall.** Show the options. A user who must remember an ID from the previous
  screen will get it wrong.
- **Chunking.** Seven items in a flat list is fine; seventy is not. Group, then label the groups.
- **Progressive disclosure** for complexity, never for the primary action. The escape hatch — back,
  cancel, skip — stays visible at all times.
- **Defaults do the work.** A good default is a decision the user does not have to make. A bad
  default is a decision made for them without saying so.
- **Consistency beats cleverness.** The same action looks and sits in the same place everywhere. A
  novel interaction is a tax paid on every use.
