---
id: output-encoding
component: output-encoding
domain: security
summary: Escape for the context the value lands in, and keep the number of bypass sinks small enough to review.
load_when: Rendering user content into a page — "someone put a script tag in their profile name and it ran".
bends_when: the template engine infers the context itself — it is right until it misclassifies, and the misclassification looks like correct code
sources: [portswigger, owasp-cheatsheets, cwe]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**The sink determines the encoding, not the value.** The same string is safe in HTML text and executable inside a script block because different characters are special in each. → Escape at the point of output for the context it lands in.

**An engine that infers context is right until it misclassifies.** A value moved from text into an attribute or a URL changes context without changing the code that renders it. → Prefer APIs that choose the encoding and keep the bypass sinks few and named.

**Escaping is not sanitizing.** Escaped HTML shows markup as text, which is wrong for a rich-text field that must render. → Run user HTML through an allow-list DOM sanitizer after parsing and sanitize on render.

**A URL scheme is executable input.** JavaScript and data schemes in a link run code rather than navigate. → Allow only the schemes the feature needs and encode path segments separately.

**Trusted Types turn a sink into a type error.** The browser refuses a raw string where a safe value is required, so a missed escape fails closed. → Enable them where supported and keep the small set of bypasses reviewable.

## What good looks like

Values are escaped by the templating layer, for the context they land in, by default. The places that deliberately bypass it are few, named, and small enough to read in one sitting.

## How to

1. Escape per context: HTML text, HTML attribute, URL, JavaScript string and CSS each need different rules. HTML-escaping a value and placing it inside a `<script>` block leaves the quote characters intact and the injection works.
2. Let the engine do it. React, Vue, Angular and Go templates escape on interpolation; the risk sits in the bypass API (`dangerouslySetInnerHTML`, `v-html`, `template.HTML`), not in the engine.
3. Know the sinks by name: `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval`, `new Function`, `setTimeout("…")`, and jQuery's `.html()`.
4. For user HTML, sanitise with an allowlist library after parsing the DOM — DOMPurify or equivalent. A regex over a string is a guess about a parser you are not running.
5. Validate URL schemes before putting user input into `href` or `src`: allow `http`, `https`, `mailto` and reject `javascript:` and `data:`.
6. Quote every attribute. An unquoted attribute breaks out on a space, and an event handler attribute executes whatever it lands in.
7. Enable Trusted Types where supported — the sink becomes a type error rather than a silent execution.

## Worked example

```js
// same value, three contexts, three encodings
el.textContent = name;                       // HTML text
el.setAttribute('title', name);              // attribute — quoted by the API
new URL(`/u/${encodeURIComponent(name)}`, location.origin);  // path segment
```

The API chooses the encoding, which is why `textContent` is safer than `innerHTML`.

## Variations

- **Rich text editors** produce HTML you must sanitise on render, not on save — the sanitised form changes when the library updates.
- **Markdown** needs a renderer configured to escape raw HTML, plus sanitisation of the output. Sanitising the markdown source misses what the renderer generates.
- **Server-side rendering** must produce the same escaping as the client, or hydration re-inserts the raw value.
- **Emails and PDFs** are different output contexts with their own injection classes; the same rule applies with different encoders.

## Where this bends

Assumes the sink's context is known where the escaping happens. Auto-escaping engines infer it, and the
inference fails on a value moved from HTML into an attribute or a URL. `portswigger`

## Signals you got it wrong

- Sanitising on input and storing the "clean" value, then rendering it with `innerHTML`.
- A regex-based sanitiser with a list of blocked tags.
- `` el.innerHTML = `<b>${name}</b>` `` where `name` came from a form.
- An `href` built from user input with no scheme check.
- A markdown renderer with raw HTML enabled and no sanitiser downstream.
