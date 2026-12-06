# {{PROJECT_NAME}} — Brand Guidelines

Generated {{DATE}} · primary `{{PRIMARY}}` · type ratio {{TYPE_RATIO}}

> {{NOTES}}

## 1. What this is

`tokens.json` is the source of truth. This document explains the reasoning; it never contradicts
the tokens. If the two disagree, the tokens win and this file is a bug.

## 2. Color

Two layers:

- **Primitive** — raw ramps, named for hue (`brand.500`, `neutral.700`). Never referenced by a
  component.
- **Semantic** — named for the job (`surface.base`, `text.muted`, `action.primary`). This is what
  components use.

| Token | Value | Use |
|---|---|---|
| `surface.base` | — | Page background |
| `surface.raised` | — | Cards, popovers |
| `surface.sunken` | — | Wells, code blocks |
| `text.primary` | — | Body copy, headings |
| `text.secondary` | — | Supporting copy |
| `text.muted` | — | Metadata, captions |
| `action.primary` | `{{ACTION_PRIMARY}}` | Primary buttons, links |
| `action.danger` | — | Destructive actions |
| `border.focus` | — | Focus rings |

Rules:

1. Every foreground color has a declared background pair in `contrast.pairs`. Adding a foreground
   without a pair is incomplete work.
2. Never encode meaning in color alone. Pair status color with an icon or a word.
3. Components reference semantic tokens only. `brand.500` in a component is a defect.

## 3. Typography

- Sans: `{{FONT_SANS}}`
- Mono: `{{FONT_MONO}}`
- Scale ratio: **{{TYPE_RATIO}}**, anchored at 1rem body.

Sizes come from the scale in `typography.size`. Body copy never below 1rem; line height never below
1.4 for body text. Weights are limited to 400/500/600/700 — a fifth weight is a new decision, not a
convenience.

## 4. Space and shape

Spacing is a 4px base: every value in `space` is a multiple. Half-steps are for icon alignment only.

Radii: `sm` for inputs, `md` for cards and buttons, `lg` for panels, `full` for pills and avatars.
Mixing radii in one view reads as an accident.

## 5. Motion

`fast` (120ms) for state changes, `base` (200ms) for transitions, `slow` (320ms) for entrances.
Honour `prefers-reduced-motion` by removing non-essential animation entirely, not by shortening it.

## 6. Logo

Files live in `logo/`. Rules to record per asset: minimum size, clear space, permitted backgrounds,
monochrome variant. Never recolour the logo to fit a palette — use the approved variant.

## 7. Accessibility

Target WCAG 2.2 AA. Minimums: 4.5:1 body text, 3:1 large text, 3:1 UI boundaries and focus
indicators. Verify with:

```bash
python scripts/contrast_check.py brand/tokens.json
```

Contrast is computed, not judged by eye. `#22c55e` on white looks fine and is 2.28:1.

## 8. Changing the brand

Adding a token is a minor version. Renaming or removing one is major, with a migration note.
Deprecate by pointing the old name at the replacement and marking it; do not delete silently.
