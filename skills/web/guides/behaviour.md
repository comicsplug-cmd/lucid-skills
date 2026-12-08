---
id: behaviour
component: behaviour
domain: web
summary: Attach listeners once at a stable ancestor, observe instead of polling, and tear everything down with the node.
load_when: Wiring interactions on a page that re-renders, or debugging listeners that fire twice — "the handler runs once per render".
bends_when: the DOM is owned by a framework — delegation at a stable ancestor fights the renderer, and the listener belongs in the component's lifecycle
sources: [mdn, webdev, baseline, jake-archibald, css-tricks]
verified: 2026-12-08
recheck_by: 2027-06-08
---

## What good looks like

One listener per event type on a container, not one per row. Scroll position and element size arrive as callbacks rather than `scroll` handlers. Every listener and observer registered by a component is released when that component leaves the page.

## How to

1. Delegate from a container that outlives its children: `list.addEventListener('click', e => { const row = e.target.closest('[data-id]'); if (!row) return; ... })`. Rows added later need no wiring.
2. Pass `{ passive: true }` to `scroll`, `wheel` and `touchstart`/`touchmove` — the browser can then scroll without waiting for your handler.
3. Use `IntersectionObserver` for visibility and `ResizeObserver` for size. A `scroll` handler that reads `getBoundingClientRect()` runs on every frame and forces layout.
4. Give each `addEventListener` an `AbortController` signal and call `controller.abort()` on teardown. One signal releases every listener added with it.
5. Read layout in one pass, write in the next. Interleaving `offsetHeight` and `style.top` across a loop forces a synchronous reflow per iteration.
6. Yield long work with `await scheduler.yield()` where available, falling back to `setTimeout(0)`. Chunking keeps input responsive without a worker.
7. In custom elements, register in `connectedCallback` and release in `disconnectedCallback`; an element can be re-attached, so the pair must be symmetric.

## Worked example

```js
class RowList extends HTMLElement {
  #ac = new AbortController();

  connectedCallback() {
    this.addEventListener('click', this.#onClick, { signal: this.#ac.signal });
    this.#io = new IntersectionObserver(this.#onSeen);
    this.querySelectorAll('li').forEach(li => this.#io.observe(li));
  }

  disconnectedCallback() {
    this.#ac.abort();
    this.#io.disconnect();
  }
}
```

Re-attaching the element creates a fresh controller, so the handlers exist exactly once.

## Variations

- **Event delegation and shadow DOM**: `composedPath()` sees through shadow boundaries where `e.target` stops at the host.
- **`requestAnimationFrame`** is still right for anything that writes a visual value per frame; observers are for "did this change", not "draw this".
- **`MutationObserver`** suits third-party DOM you cannot control; observing your own renders is usually a sign the state flow is inverted.
- **Framework event systems** (React synthetic events, Vue listeners) already delegate at the root; adding a native listener per item doubles the work.

## Where this bends

Assumes you own the DOM. Where a framework renders it, delegation fights the renderer; the listener belongs in the lifecycle. `mdn`

## Signals you got it wrong

- A listener attached inside a render, so the tenth render leaves ten listeners and one click logs ten times.
- `scroll` handlers that read `window.scrollY` and write styles in the same frame — jank on every wheel tick.
- A timer still running after the component is gone, holding the whole subtree alive.
- `innerHTML` re-render on every keystroke, which destroys focus and any in-flight IME composition.
- An observer created per item rather than one observer with many targets.
