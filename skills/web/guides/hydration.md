---
id: hydration
component: hydration
domain: web
summary: Make the server's HTML and the client's first render produce the same tree.
load_when: A console warns about a hydration mismatch, or content flickers on load — "the page flickers when it loads".
bends_when: the first render depends on the client — a timestamp, a random id, or `window` produces a tree the server could not have sent
sources: [mdn, mwg, overreacted]
verified: 2026-12-06
recheck_by: 2027-06-06
---

## Principles

**Hydration attaches to markup; it does not recreate it.** When the client's first tree differs, the framework discards the server DOM and rebuilds it, producing the flicker and focus loss the user noticed. → Make the first client render a pure function of the same data the server had.

**A value read from the client cannot be known by the server.** A timestamp, a random id or a read of `window` produces a tree the server could not have sent, so the mismatch is an impossible contract rather than a rendering bug. → Compute the value after mount or pass it from the server as a prop.

**A stable placeholder is a real answer to an unshareable value.** Rendering the same placeholder on both sides gives server and client something identical to agree on before the client fills the slot. → Use a placeholder for client-only subtrees instead of tolerating a warning.

**A suppression at the root hides the evidence.** Suppressing the warning at the app root leaves the mismatch happening silently and removes the signal that would have found it. → Narrow suppression to the single text node whose difference you accept.

## What good looks like

The client's first render matches the server's markup exactly, so hydration attaches without replacing
DOM nodes. No warning, no flicker, no lost focus.

## How to

1. Understand what hydration does: it does not re-render, it *attaches*. A mismatch forces the client to
   discard server markup and rebuild, which is both slower and the source of the flicker.
2. Find the nondeterminism. These are the causes, in frequency order:

   | Cause | Example |
   |---|---|
   | Time | `new Date()`, `Date.now()` in render |
   | Randomness | `Math.random()`, generated ids |
   | Locale | `toLocaleString()` with the host's locale |
   | Environment | `window`, `localStorage`, `navigator` read during render |
   | Invalid nesting | `<div>` inside `<p>`, which the parser silently repairs |
   | Browser extensions | Injected attributes on `<body>` — the classic false positive |

3. Fix by moving the difference to after hydration: compute in `useEffect`, or gate on a mounted flag, or
   pass the value from the server as a prop so both sides agree.
4. For genuinely client-only subtrees, render a stable placeholder on the server and swap after mount.
5. For the one value that cannot be shared — a timestamp — mark the element explicitly
   (`suppressHydrationWarning`) and accept that the text will differ.

## Worked example

```jsx
// mismatch: the server and client compute different values
<span>{new Date().toLocaleTimeString()}</span>

// matches: server renders a stable placeholder, client fills it in
const [time, setTime] = useState(null);
useEffect(() => setTime(new Date().toLocaleTimeString()), []);
return <span>{time ?? "--:--"}</span>;
```

## Variations

- **Id generation**: `useId()` produces a stable id across server and client. A random id does not, and
  it also breaks `aria-labelledby` associations on hydration.
- **Third-party scripts** that mutate the DOM before hydration — load them after, or accept the warning
  and confirm it comes from an extension rather than your code.
- **A deliberate mismatch** in a subtree that is replaced wholesale on mount is acceptable; the warning
  is then noise, and suppressing it narrowly is better than suppressing it globally.
- **No hydration** at all when the route is server-rendered and static — a mismatch cannot occur if
  nothing hydrates.

## Where this bends

Assumes the first render is a function of the data. A timestamp, a random id, or a read of `window` produces a
tree the server could not have sent, and the mismatch is the bug. `overreacted`

## Signals you got it wrong

- The warning suppressed at the root component — the mismatch is still happening, now silently.
- Content that changes a second after load — a client-only value rendered during the server pass.
- Focus lost after load — the input was remounted because its subtree mismatched.
- `Math.random()` for a DOM id — mismatched ids, and broken label associations after hydration.
- A layout shift exactly at hydration — the server markup was replaced, not attached.
