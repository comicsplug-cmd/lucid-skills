# Token Taxonomy

## The two layers

```
primitive   raw values, named for what they are      blue.500 = #2563eb
   ↓
semantic    intent, named for the job they do        action.primary = primitive.blue.500
   ↓
component   per-component aliases (only if needed)   button.bg = semantic.action.primary
```

**Components reference semantic tokens.** A component bound to `blue.500` cannot be re-themed, and
a rebrand becomes a search-and-replace across the codebase instead of one file.

A third component layer is worth adding only when a component's mapping is non-obvious or
frequently overridden. Adding it everywhere produces three names for every color and no clarity.

## Naming grammar

`<category>.<role>[.<variant>]`, lowerCamel or dot-separated, never abbreviated beyond the
category itself.

| Good | Bad | Why |
|---|---|---|
| `text.secondary` | `grayText2` | Names the job, not the appearance |
| `surface.raised` | `lightGrayBg` | Survives a dark theme |
| `border.focus` | `blueBorder` | Survives a rebrand |
| `action.danger` | `redButton` | Intent, not hue |

## Required token groups

| Group | Tokens | Notes |
|---|---|---|
| `color.primitive` | A palette ramp per hue: 50–900 | Raw values. Not referenced by components. |
| `color.surface` | `base`, `raised`, `sunken`, `overlay`, `inverse` | Backgrounds, lightest to darkest intent |
| `color.text` | `primary`, `secondary`, `muted`, `inverse`, `onBrand` | Every one needs a declared background pair |
| `color.border` | `subtle`, `strong`, `focus` | `focus` must reach 3:1 against adjacent surfaces |
| `color.action` | `primary`, `primaryHover`, `danger`, `success`, `warning`, `info` | Interactive intent |
| `typography.family` | `sans`, `mono`, optional `display` | Family names only |
| `typography.size` | `xs`…`4xl` | From a stated ratio |
| `typography.weight` | `regular`, `medium`, `semibold`, `bold` | Numeric |
| `typography.lineHeight` | `tight`, `normal`, `relaxed` | Unitless |
| `space` | `0`–`16` on a 4px base | Strings with units |
| `radius` | `none`, `sm`, `md`, `lg`, `full` | |
| `shadow` | `sm`, `md`, `lg` | Full CSS shadow strings |
| `motion` | `duration.fast/base/slow`, `easing.standard/entrance` | Respect reduced-motion downstream |
| `breakpoint` | `sm`, `md`, `lg`, `xl` | Declared once, referenced by layout |
| `contrast.pairs` | `{fg, bg, min, usage}` | The audit surface |

## Type scale

Pick one ratio and state it. Three defensible choices:

| Ratio | Character | Use |
|---|---|---|
| 1.125 (major second) | Tight, dense | Product UI with many levels |
| 1.200 (minor third) | Balanced | Default for most interfaces |
| 1.250 (major third) | Expressive | Marketing, editorial |

Below 1.125 adjacent sizes are indistinguishable; above 1.333 the scale becomes a poster. Body text
never goes below 16px equivalent, and line height never below 1.4 for body copy.

## Spacing

A 4px base is the safe default; 8px gives a chunkier rhythm. Whichever is chosen, every spacing
value in the product is a multiple of it. Half-steps (`0.5` = 2px) are permitted only for icon
alignment and must be named as such.

## Adding a token

1. Does an existing token express the intent? If yes, use it. Most requests for a new token are a
   naming failure.
2. Is it primitive or semantic? Primitives are added freely; semantics need a distinct job.
3. Declare its contrast pair if it is a foreground color.
4. Run `validate_tokens.py` and `contrast_check.py`.
5. Bump the version: adding is minor, renaming or removing is major.

## Deprecating a token

Keep the name, point it at the replacement, mark `deprecated: true` with a `replacedBy` field, and
remove it only in a major version. Silent removal is how a design system breaks someone else's
build on a Friday.
