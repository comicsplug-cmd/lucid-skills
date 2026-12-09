---
id: client-routing
component: navigation
domain: web
summary: Let the URL own the location, and restore focus and scroll as deliberately as you restore the view.
load_when: Adding client-side routing, or a back button that lands in the wrong place — "going back loses my scroll position".
bends_when: the route is restored from a stored URL — the history entry the user expects was never pushed, so back leaves the app
sources: [mdn, webdev, baseline, jake-archibald, css-tricks]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The URL is the location, not a reflection of it.** State held only in memory vanishes on refresh and back; a view restored from a stored URL has no history entry to go back to. → Push an entry for every navigation and treat the URL as the state.

**Back is a promise about position, not just about view.** Restoring the view but scrolling to the top makes the user repeat the search that got them there. → Store scroll with the entry and restore it on popstate.

**A route change is a page load for assistive technology.** Without moving focus, a keyboard user stays at the old link and tabbing restarts from the wrong place; without an announcement, a screen reader sees a silent swap. → Move focus to the new heading and announce the title once.

**Prefetching everything competes with the first paint.** Loading all twelve routes on page load spends bandwidth on pages the visitor may never open. → Prefetch on intent, from pointer entry or intersection.

## What good looks like

Every view has a URL that survives a refresh and a shared link. Back and forward move between views and restore the scroll position the reader left. A route change moves focus to the new heading and announces it, the way a page load would.

## How to

1. `history.pushState` on navigation, `popstate` to render. The URL is the state; anything kept only in memory is lost on refresh and on the back button.
2. Set `history.scrollRestoration = 'manual'` and manage scroll yourself: top of the new view, or the remembered offset on back.
3. On route change, move focus to the `<h1>` (`tabindex="-1"` then `.focus()`). Without it, a keyboard user stays where the old page's link was.
4. Announce the change once in a live region — the route title is enough. Screen readers otherwise see a silent DOM swap.
5. Prefetch on intent: `pointerenter` or `IntersectionObserver` on the link, not on page load. Prefetching every route competes with the LCP asset.
6. Intercept only same-origin `<a>` clicks with no modifier keys, no `target`, and a left button. Middle-click and Cmd-click must still open a tab.
7. Use the View Transitions API for cross-fade continuity, guarded by `@supports` and `document.startViewTransition` — it is an enhancement over a working navigation.

## Worked example

```js
document.addEventListener('click', e => {
  const a = e.target.closest('a[href]');
  if (!a || a.origin !== location.origin || e.metaKey || e.ctrlKey || a.target) return;
  e.preventDefault();
  history.pushState({ scroll: scrollY }, '', a.href);
  render(a.pathname);
  document.querySelector('h1')?.focus();
});
addEventListener('popstate', e => {
  render(location.pathname);
  scrollTo(0, e.state?.scroll ?? 0);
});
```

## Variations

- **`replaceState`** for anything that should not add a history entry: filter changes, tab switches, in-page anchors.
- **Hash routing** survives a static host with no rewrite rules; it costs you clean URLs and server-side rendering.
- **Nested layouts** keep the shell and swap an outlet — scroll and focus still belong to the deepest changed region, not the shell.
- **`<dialog>`-based modals** can own a URL too; closing one then becomes a `history.back()`, which is what the user expects.

## Where this bends

Assumes the entry point is a fresh load. Where the route is restored from a stored URL, the history entry the
user expects was never pushed and back leaves the app. `mdn`

## Signals you got it wrong

- Refreshing a route returns a 404 because the host has no rewrite to `index.html`.
- Back returns to the previous view scrolled to the top.
- A route change leaves focus in the footer, so Tab restarts from the end of the page.
- Prefetching all twelve routes on load and then wondering why LCP regressed.
- A click handler that swallows Cmd-click, so the user cannot open a link in a new tab.
