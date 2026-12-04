# Accessibility Baseline

Target: **WCAG 2.2 Level AA**. This is the floor for anything a person operates. `ui-design`,
`ux-design`, `web`, and `android` apply it; `branding` must not produce a palette that makes it
unreachable.

## 1. Contrast

| Content | Minimum ratio |
|---|---|
| Body text (< 18.66px regular / < 24px bold) | 4.5:1 |
| Large text (≥ 24px, or ≥ 18.66px bold) | 3:1 |
| UI component boundaries, icons conveying meaning, focus indicators | 3:1 |
| Disabled controls | Exempt from WCAG, still aim for 3:1 |

Contrast is computed on the **rendered** pair: text color against its actual background, including
translucent overlays, gradients (sample the worst pixel), and image backdrops.

## 2. Keyboard

- Every interactive element is reachable and operable by keyboard alone, in a logical order.
- Visible focus indicator on every focusable element: at least a 2px perimeter, 3:1 against the
  adjacent background, and it must survive forced-colors mode.
- No keyboard traps. A modal moves focus in, contains it, restores it on close, and closes on `Esc`.
- Provide a skip-to-content link when navigation precedes content.

## 3. Semantics

- Use the native element for the job: `button` for actions, `a` for navigation, `label` bound to
  its input. A `div` with a click handler is not a button.
- One `h1` per view; heading levels descend without skipping.
- Every input has a programmatic label. Placeholder text is not a label.
- Images: `alt` conveys purpose; decorative images take `alt=""`; complex images get a longer
  description nearby.
- ARIA only when no native element expresses the semantics, and then it must be correct — a wrong
  ARIA role is worse than none.

## 4. Perception

- Do not encode meaning in color alone. Pair with text, icon, or shape.
- Support 200% text zoom and 400% reflow without loss of content or function, no horizontal
  scrolling at 320px width.
- Respect `prefers-reduced-motion`: disable or reduce non-essential animation.
- Respect `prefers-color-scheme`; if only one theme exists, it must still pass contrast.

## 5. Target size and spacing

WCAG 2.2 requires a 24×24 CSS px minimum target (or sufficient spacing). **Project convention:
44×44 CSS px for primary touch targets.** Visual size may be smaller than the hit area.

## 6. Forms and errors

- Errors are announced, associated with the field, and describe how to fix the problem.
- Never rely on a toast alone for an error. Toasts disappear; errors must persist until resolved.
- Do not block paste into password or confirmation fields.
- Time limits are extendable or removable.

## 7. Verification

Automated: axe-core (or platform equivalent) at zero critical/serious violations, plus the contrast
checker in `skills/branding/scripts/contrast_check.py` for token pairs.
Manual, required: keyboard-only pass of every primary flow, and one screen-reader pass
(NVDA/VoiceOver/TalkBack) of the primary flow. Automated tooling catches roughly a third of real
issues; the manual pass is not optional.
