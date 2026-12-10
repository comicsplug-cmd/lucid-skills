---
type: knowledge
kind: example
url: https://tr.designtokens.org/format/
---

# Worked example: primitives and semantics for two themes

Components ask for a role, never for a colour. The theme is one block of values
per mode; the component does not know which mode is active.

```css
:root {
  /* primitives: one scale, named by what they are */
  --grey-0: #ffffff;
  --grey-900: #121212;
  --blue-500: #3b82f6;

  /* semantics: named by the job, remapped per theme */
  --surface: var(--grey-0);
  --text: var(--grey-900);
  --accent: var(--blue-500);
  --elevation-1: 0 1px 2px rgb(0 0 0 / 0.08);
}

@media (prefers-color-scheme: dark) {
  :root {
    --surface: var(--grey-900);
    --text: var(--grey-0);
    /* not a shadow: dark elevation is lightness */
    --elevation-1: inset 0 1px 0 rgb(255 255 255 / 0.10);
  }
}

.card {
  background: var(--surface);
  color: var(--text);
  box-shadow: var(--elevation-1);
}
```

Two rules the example is meant to show:

- `.card` never names `--grey-0`. If it did, dark mode would need a second
  stylesheet instead of a second block of values.
- The dark block redefines the *pair* `--surface`/`--text`, because contrast
  does not transfer: a pair that clears 4.5:1 on white can fail on near-black.
  Measure each pair in each theme; do not assume the ratio survives the remap.

`color-scheme: light dark` on `:root` lets the browser style form controls and
scrollbars for the active mode, so the native widgets do not stay light inside a
dark page.

<https://tr.designtokens.org/format/>

Cited by [Theming](../../Theming.md).
