---
type: component
domain: web
---

# Accessibility

## Principles (4)

- [ARIA](Principles/ARIA.md)
- [Native Element](Principles/Native Element.md)
- [Scanner](Principles/Scanner.md)
- [Standard](Principles/Standard.md)

## Knowledge

### Standards

- [Web Content Accessibility Guidelines 2.2](Knowledge/Standards/wcag22.md)
- [MDN Web Docs](Knowledge/Standards/mdn.md)
- [W3C Accessibility Guidelines 3.0](Knowledge/Standards/wcag30.md)

### Practitioner

- [WebAIM WCAG 2 checklist](Knowledge/Practitioner/webaim-checklist.md)


### Examples

- [Worked example: prefer the element that exists](Knowledge/Practitioner/example-worked-example-prefer-the-element-that-exists.md)

## Where this bends

The widget has no native element — a combobox, a grid, or a date picker has to be built from ARIA and maintained by hand.

→ [WebAIM WCAG 2 checklist](Knowledge/Practitioner/webaim-checklist.md)

## Support

Native behaviour and ARIA support vary by browser and assistive technology.
Check the element you pick against current support, and treat a scanner as one
signal among several.
