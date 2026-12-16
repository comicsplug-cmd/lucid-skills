"""ui: Wave 0 conversion content (evidence backfilled from live sources, 2026-12-15/16).

Eleven map laws are new in v4 and authored here: Layout gains Similarity, Common Region,
Continuity, Closure and Alignment; Responsive Layout is a new component (Breakpoints, One Grid,
Scale, Overflow, Chrome Budget, Stacking Order).
"""

META = {
    "description": (
        "Visual design of screens: hierarchy, typography and type scale, colour and contrast, "
        "spacing, grid and responsive layout, components and their states, iconography, data "
        "display, motion, theming and design tokens. MANDATORY: consult before choosing how a "
        "screen looks — palette, ramp, measure, leading, spacing scale, breakpoints, elevation, "
        "icon family, chart encoding or dark theme. Trigger immediately for: contrast ratios and "
        "WCAG use of colour, perceptual ramps and oklch, target sizes and focus indicators, "
        "design tokens and theming, empty states, charts and axes, modular type scales, "
        "line length and line height, Gestalt grouping, grid and overflow, z-index stacking, "
        "animation duration and easing, reduced motion, design-system governance and versioning. "
        "DO NOT trigger for: user flows and research (ux), browser implementation details "
        "such as hydration, service workers or Core Web Vitals mechanics (web), "
        "API contracts (backend), native mobile patterns (ios/android)."
    )
}

BREAKS = {
    # Colour
    "Contrast": "Decorative elements with no information may ignore contrast; text or controls below the required ratio are the defect.",
    "Naming": "A one-off prototype may hard-code a value; a name that lies about the value it holds, or values with no names, is the defect.",
    "Ramp": "A single accent colour needs no ramp; shipping an unordered pile of swatches as a system is the defect.",
    "Redundancy": "Purely decorative colour may stand alone; colour as the only carrier of a distinction is the defect.",
    "Elevation": "A deliberately flat interface may skip depth cues; relying on shadow alone where lightness carries the cue is the defect.",
    # Colour Theory
    "Lightness": "Adjacent hues with deliberately equal lightness may blend for decoration; expecting hue alone to keep text legible is the defect.",
    "Chroma": "A fully muted, quiet palette may be the design intent; saturating everything so nothing advances is the defect.",
    "Harmony": "A monochrome palette is a valid hue relationship; unrelated favourite colours assembled ad hoc are the defect.",
    "Convention": "A palette tested with the actual audience may break a stereotype; assuming one colour meaning transfers everywhere is the defect.",
    "Perceptual Ramp": "A deliberately non-uniform ramp for a special effect may exist; an HSL-stepped ramp presented as even is the defect.",
    "Vision Deficiency": "Red-green may decorate when the distinction is also carried by shape, label or position; hue as the sole channel is the defect.",
    # Components
    "States": "A static display-only element may have one state; a component shipped as its default screenshot is the defect.",
    "Real Content": "A rough early sketch may use filler to explore shape; reviewing or testing with placeholder content is the defect.",
    "Stable Layout": "A layout shift in direct response to the user's own action is expected; content that moves while the reader is reading is the defect.",
    "Target Size": "Inline sentence links may stay small; shrinking primary controls to fit the layout is the defect.",
    "Focus": "Mouse-only demos may skip focus styling; removing the focus indicator or never designing it is the defect.",
    "Composition": "A component with a deliberately narrow, documented contract may restrict states; a component that breaks on any consumer composition is the defect.",
    # Data Display
    "Encoding": "A familiar form the audience already reads may be kept; choosing the chart by habit or decoration is the defect.",
    "Precision": "A chart meant to show a rough pattern may trade precision for speed; exact values read off an imprecise encoding are the defect.",
    "Units": "A purely relative, unitless index may omit units if labelled as such; bare numbers whose unit the reader must guess are the defect.",
    "Zero": "A chart of deviations or small movements may truncate with the break shown; a truncated axis used to magnify change is the defect.",
    "Empty State": "A dashboard with all widgets populated needs no empty design; a blank container with no explanation or next step is the defect.",
    # Design Systems
    "Generated Tokens": "A spike with no consumers may keep values inline; tokens that live only in documentation are the defect.",
    "Layers": "A small system may start with one flat token set; values that change at different rates sharing one layer are the defect.",
    "Scale Threshold": "A one-off artifact may skip the system; building and governing a full system for a prototype is the defect.",
    "Versioning": "A system with one consumer deployed in lockstep may skip versions; forced upgrades or silent breaks are the defect.",
    "Extension": "A deliberately closed brand system may forbid extensions; consumers driven to fork or hack around it is the defect.",
    # Iconography
    "Recognition": "A genuinely new metaphor may be taught once with a label; an icon expected to define itself is the defect.",
    "Family": "One-off illustrations may differ in style; mixed weights, grids and perspectives inside one icon set are the defect.",
    "Optical Centre": "Geometric centring may suffice for a symmetric icon; asymmetric icons centred by bounding box are the defect.",
    "Small Size Detail": "Large display icons may carry fine detail; the same detail expected to read at 16px is the defect.",
    "Source Grid": "A purely decorative illustration may ignore the grid; icons stretched from raster or off-grid sources are the defect.",
    "Labels": "Home, print and search may stand alone once proven with the audience; unlabelled novel icons are the defect.",
    # Layout
    "Proximity": "Deliberate separation may signal a break in a sequence; equal spacing that hides grouping is the defect.",
    "Similarity": "A deliberate outlier may break similarity to draw attention; random variation within one set is the defect.",
    "Common Region": "An intentionally open, borderless layout may group by proximity alone; boundaries enclosing unrelated items are the defect.",
    "Continuity": "A deliberate interruption may mark a break in the sequence; an axis broken by accident is the defect.",
    "Closure": "A boundary needed for hit targets or contrast may be drawn in full; heavy ink where a suggested outline would do is the defect.",
    "Alignment": "One deliberate outlier may break the axis for emphasis; edges misaligned by accident are the defect.",
    # Responsive Layout
    "Breakpoints": "A documented, content-verified device breakpoint may stay; breakpoints named after this year's phones are the defect.",
    "One Grid": "A genuinely separate product may have its own grid; a special page inventing a second grid is the defect.",
    "Scale": "Fixed sizes that must stay exact at every width may stay fixed; sizes that jump and misfit between breakpoints are the defect.",
    "Overflow": "Content that must never scroll may wrap or reflow instead; clipping or page-wide scrolling by default is the defect.",
    "Chrome Budget": "A wide desktop may keep persistent chrome; full navigation bars consuming a small screen are the defect.",
    "Stacking Order": "A page with no overlays may ignore z-order; arbitrary z-index escalation across components is the defect.",
    # Motion
    "Cause": "Purely ambient motion with no claim may exist for delight; motion that contradicts what just happened is the defect.",
    "Compositor": "A one-off, tiny transition may animate another property; animating layout or paint properties every frame is the defect.",
    "Duration": "A significant, expressive moment may run longer; making the reader wait through the same long animation every time is the defect.",
    "Easing": "A conveyor-like mechanical loop may stay linear; natural movement with no acceleration story is the defect.",
    "Reduced Motion": "Essential motion that carries the information itself may remain; travel and parallax with no reduced alternative are the defect.",
    # Spacing
    "Scale": "A one-off optical adjustment may leave the scale with a note; arbitrary pixel values throughout a product are the defect.",
    "Density": "A single audience-specific product may fix one density; dense styling applied everywhere by taste is the defect.",
    "Dense Surfaces": "A compact tool may compress deliberately; cramming until rhythm and targets break is the defect.",
    "Vertical Rhythm": "A deliberately syncopated layout may break rhythm for effect; arbitrary vertical gaps are the defect.",
    # Theming
    "Contrast Transfer": "A theme pair whose pairs were re-verified may share names; assuming light-theme contrast survives inversion is the defect.",
    "Persistence": "A session-only preview may skip persistence; a user choice lost on every visit is the defect.",
    "Remapping": "A third genuinely different product may fork styles; a second stylesheet for what is only a theme is the defect.",
    "Theme Scope": "A colour-only brand refresh may stay narrow; darkening colours while shadows, images and focus rings stay unthemed is the defect.",
    # Typography
    "Type Scale": "A single document may set sizes once; arbitrary one-off sizes across a product are the defect.",
    "Modular Ratio": "A display face with its own optical sizes may ignore the ratio; additive, eyeballed size steps are the defect.",
    "Measure": "A caption or label may run short by design; body text at 150 characters a line is the defect.",
    "Leading": "A large display heading may tighten deliberately; one fixed line height for every size is the defect.",
    "Rank": "A page where everything is intentionally loud may use size everywhere; size used as the only ranking signal is the defect.",
    "Script": "A Latin-only product may calibrate for Latin; applying Latin metrics to every script is the defect.",
    # Visual Hierarchy
    "Restraint": "A marketing splash may go loud once; every element shouting on a working screen is the defect.",
    "Von Restorff": "A repeated pattern the user must scan may stay uniform; several 'unique' accents competing at once are the defect.",
    "No Primary": "A screen with one job may have one primary; a primary action invented just to fill the slot is the defect.",
    "Norm": "An intentionally norm-breaking brand piece may ignore it; hierarchy claimed without a norm to deviate from is the defect.",
}

NEW_LAWS = {
    "Similarity": {
        "law": "Elements that share a visual property are read as one group.",
        "why": "Colour, shape and size group without any borders, so inconsistent styling splits a set that belongs together.",
        "do": "Give members of a set the same treatment and differentiate non-members deliberately.",
    },
    "Common Region": {
        "law": "A shared boundary groups more strongly than proximity alone.",
        "why": "A card or panel tells the reader its contents belong together even when the spacing is uneven.",
        "do": "Draw the boundary around the set, not around unrelated neighbours.",
    },
    "Continuity": {
        "law": "The eye follows a continuous line through a layout rather than jumping between fragments.",
        "why": "Elements along one curve or axis read as a single sequence, so a broken axis reads as a broken sequence.",
        "do": "Lay sequences on one continuous axis and keep interruptions out of the path.",
    },
    "Closure": {
        "law": "The reader completes an incomplete shape into a whole.",
        "why": "A partial outline still reads as one object, so a fully drawn container is often redundant ink.",
        "do": "Suggest the container with the least ink that still reads as complete.",
    },
    "Alignment": {
        "law": "A shared edge is a visible relationship between elements.",
        "why": "Misaligned edges make the eye search for structure that is not there, while one strong axis organises the scan path.",
        "do": "Choose the axis and align every element to it, allowing deliberate outliers.",
    },
    "Breakpoints": {
        "law": "A breakpoint exists because the content demands it, not because a device is popular.",
        "why": "Device-named breakpoints chase this year's phones and miss the width where the layout actually fails.",
        "do": "Move the breakpoint to the width where the content stops fitting.",
    },
    "One Grid": {
        "law": "Every page shares one grid of columns and gutters.",
        "why": "A second grid for a special page makes the product read as two products and doubles the layout decisions.",
        "do": "Place every page on the shared grid and vary spans, not the grid.",
    },
    "Scale": {
        "law": "Type and space scale fluidly between bounds rather than jumping at breakpoints.",
        "why": "A stepped size is wrong between steps, while a clamped fluid value stays proportionate at every width.",
        "do": "Use clamp with a minimum, a fluid preferred value and a maximum for sizes that must scale.",
    },
    "Overflow": {
        "law": "Overflow is a designed behaviour, not an accident to discover.",
        "why": "Content wider than its box either clips silently or forces the whole page to scroll, and both are defaults, not decisions.",
        "do": "Choose per component whether overflow clips, scrolls or wraps, and test with long content.",
    },
    "Chrome Budget": {
        "law": "On a small screen, navigation chrome spends the space content needs.",
        "why": "Persistent bars and menus consume the viewport's scarcest dimension, so secondary navigation belongs behind a disclosure.",
        "do": "Budget chrome by viewport and move secondary navigation into a disclosure on small screens.",
    },
    "Stacking Order": {
        "law": "Layering is an explicit z-order owned by the layout, not a race of z-index values.",
        "why": "Each new stacking context traps its children, so a large z-index in the wrong context still loses.",
        "do": "Assign layers in one documented scale and create stacking contexts deliberately.",
    },
}

_SRC = {
    # Colour
    "Contrast": ["wcag-contrast-minimum", "wcag-non-text-contrast"],
    "Naming": ["uswds-color", "design-tokens-format"],
    "Ramp": ["uswds-color", "mdn-oklch"],
    "Redundancy": ["wcag-use-of-color"],
    "Elevation": ["carbon-themes", "nng-dark-mode"],
    # Components
    "States": ["nng-states", "nng-design-systems"],
    "Real Content": ["nng-real-content"],
    "Stable Layout": ["webdev-cls"],
    "Target Size": ["wcag-target-size-minimum", "wikipedia-fitts-law"],
    "Focus": ["wcag-focus-visible"],
    "Composition": ["atomic-design", "nng-design-systems"],
    # Data Display
    "Encoding": ["wikipedia-graphical-perception"],
    "Precision": ["wikipedia-graphical-perception"],
    "Units": ["gov-analysis-charts", "wikipedia-misleading-graph"],
    "Zero": ["wikipedia-misleading-graph"],
    "Empty State": ["nng-empty-states", "carbon-empty"],
    # Design Systems
    "Generated Tokens": ["design-tokens-format", "nng-design-systems"],
    "Layers": ["design-tokens-format", "nng-design-systems"],
    "Scale Threshold": ["nng-design-systems"],
    "Versioning": ["bradfrost-versioning"],
    "Extension": ["bradfrost-governance", "nng-design-systems"],
    # Iconography
    "Recognition": ["nng-icon-usability", "uswds-icons"],
    "Family": ["uswds-icons", "carbon-icons"],
    "Optical Centre": ["ibm-icons"],
    "Small Size Detail": ["nng-icon-usability"],
    "Source Grid": ["morningstar-icons", "ibm-icons"],
    "Labels": ["uswds-icons", "nng-icon-usability"],
    # Layout
    "Proximity": ["uxlaw-proximity", "wikipedia-gestalt"],
    "Similarity": ["uxlaw-similarity", "wikipedia-gestalt-grouping"],
    "Common Region": ["uxlaw-common-region"],
    "Continuity": ["wikipedia-gestalt-grouping"],
    "Closure": ["wikipedia-gestalt-grouping"],
    "Alignment": ["smashing-flow"],
    # Responsive Layout
    "Breakpoints": ["mdn-media-queries", "mdn-responsive-design"],
    "One Grid": ["uswds-grid"],
    "Scale": ["mdn-clamp", "uswds-spacing"],
    "Overflow": ["mdn-overflow"],
    "Chrome Budget": ["nng-hamburger-menus"],
    "Stacking Order": ["mdn-stacking"],
    # Motion
    "Cause": ["carbon-motion"],
    "Compositor": ["webdev-animations"],
    "Duration": ["carbon-motion"],
    "Easing": ["carbon-motion"],
    "Reduced Motion": ["mdn-reduced-motion"],
    # Spacing
    "Density": ["carbon-spacing", "uswds-spacing"],
    "Dense Surfaces": ["carbon-spacing"],
    "Vertical Rhythm": ["webtypography-rhythm", "butterick-line-spacing"],
    # Theming
    "Contrast Transfer": ["nng-dark-mode", "wcag-contrast-minimum"],
    "Persistence": ["mdn-localstorage", "mdn-prefers-scheme"],
    "Remapping": ["carbon-themes", "mdn-custom-props"],
    "Theme Scope": ["carbon-themes", "nng-design-systems"],
    # Typography
    "Type Scale": ["carbon-typography", "uswds-typesetting"],
    "Modular Ratio": ["tim-brown-modular-typography", "carbon-typography"],
    "Measure": ["butterick-line-length", "uswds-typesetting"],
    "Leading": ["butterick-line-spacing", "uswds-typesetting"],
    "Rank": ["butterick-emphasis", "nng-visual-hierarchy"],
    "Script": ["uswds-typesetting"],
    # Visual Hierarchy
    "Restraint": ["nng-flat-design", "nng-visual-hierarchy"],
    "Von Restorff": ["wikipedia-von-restorff"],
    "No Primary": ["nng-visual-hierarchy"],
    "Norm": ["nng-visual-hierarchy", "wikipedia-von-restorff"],
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)

GUIDES = [
    {
        "id": "colour/accessible-palette",
        "component": "Colour",
        "title": "Build a palette on contrast, names and redundant cues",
        "description": "Named token ramps, contrast measured per pair, colour never the only channel, elevation carried by lightness.",
        "when": ["a new palette or ramp is needed", "a status is shown only by colour", "text sits on a tinted surface"],
        "do": [
            "Name every colour as a token in a ramp, not as a loose hex value.",
            "Measure contrast per foreground-background pair and fix the pair, not the hue.",
            "Add a second channel — icon, label, shape or position — wherever colour carries meaning.",
            "Carry elevation with lightness steps first and shadow second.",
        ],
        "code": [["python", "def luminance(hex_rgb):\n    channels = [int(hex_rgb[i:i+2], 16) / 255 for i in (1, 3, 5)]\n    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]\n    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]\n\ndef contrast(fg, bg):\n    hi, lo = sorted((luminance(fg), luminance(bg)), reverse=True)\n    return (hi + 0.05) / (lo + 0.05)\n\nRAMP = {'blue-10': '#edf5ff', 'blue-60': '#0f62fe', 'blue-90': '#001d6c'}\nfor fg, bg in [('blue-60', 'blue-10'), ('blue-90', 'blue-10'), ('blue-60', 'blue-90')]:\n    ratio = contrast(RAMP[fg], RAMP[bg])\n    print(f'{fg} on {bg}: {ratio:.2f}:1', 'AA text' if ratio >= 4.5 else 'fails AA text')\n\n# The status is never hue alone: the icon and label carry it too.\nSTATUS = {'error': ('#da1e28', '✕', 'Failed'), 'success': ('#24a148', '✓', 'Passed')}\nfor name, (colour, icon, label) in STATUS.items():\n    print(f'{icon} {label} ({colour})')"]],
        "pitfalls": [
            "Hex values without token names → a palette that cannot be re-themed or audited.",
            "Contrast judged by eye on one pair → the next pairing fails silently.",
            "Red versus green as the only status channel → the distinction disappears for many readers.",
            "Depth carried by shadow alone → the layering vanishes on dark surfaces.",
        ],
        "verify": [
            "Every colour used is a named token in an ordered ramp.",
            "Text pairs meet 4.5:1 and meaningful non-text cues meet 3:1.",
            "Every colour-coded meaning has a second, non-colour channel.",
            "Elevation reads from lightness before shadow.",
        ],
        "sources": ["wcag-contrast-minimum", "wcag-use-of-color", "uswds-color"],
    },
    {
        "id": "colour-theory/perceptual-ramps",
        "component": "Colour Theory",
        "title": "Step ramps perceptually and spend chroma on emphasis",
        "description": "Lightness stepped in a uniform space, one hue relationship, chroma as emphasis, never red-green alone.",
        "when": ["a colour ramp looks uneven despite even steps", "every element is saturated", "a palette mixes unrelated hues"],
        "do": [
            "Step lightness in a perceptually uniform space such as Oklch, not in HSL.",
            "Build the palette from one hue relationship and document the convention for the audience.",
            "Reserve high chroma for the elements that must advance and grey the rest.",
            "Verify every red-green distinction survives a colour-blindness check with a second channel.",
        ],
        "code": [["python", "# Even lightness steps in Oklch: L is perceptual, so equal steps look equal.\ndef ramp(hue, chroma, steps=6):\n    start, end = 0.97, 0.35\n    return [f'oklch({start - i * (start - end) / (steps - 1):.3f} {chroma:.3f} {hue})'\n            for i in range(steps)]\n\nfor css in ramp(hue=250, chroma=0.12):\n    print(css)\n\n# Emphasis budget: one saturated accent, everything else greyed.\nACCENT = 'oklch(0.62 0.19 250)'\nMUTED = 'oklch(0.65 0.02 250)'\nprint('primary action:', ACCENT, '| secondary text:', MUTED)\n\n# A hue relationship, not favourites: analogous neighbours of 250.\nprint('analogous palette hues:', [230, 250, 270])"]],
        "pitfalls": [
            "HSL lightness steps → some steps invisible, others huge, because the space is not perceptual.",
            "Saturated everything → nothing advances and the accent budget is spent.",
            "Unrelated hues per section → a palette with no relationship holding it together.",
            "Red-green as the only signal → a distinction that vanishes for colour-blind readers.",
        ],
        "verify": [
            "Ramp steps are computed in a perceptually uniform space.",
            "The palette follows one documented hue relationship.",
            "Only the elements that must advance carry high chroma.",
            "Every red-green distinction has a non-hue channel.",
        ],
        "sources": ["mdn-oklch", "wikipedia-color-theory", "webaim-colorblind"],
    },
    {
        "id": "components/states-real-content",
        "component": "Components",
        "title": "Design every state with real content and visible focus",
        "description": "Default, hover, focus, disabled, loading and error states, real copy lengths, stable layout, adequate targets, composed consumers.",
        "when": ["a component is delivered as one screenshot", "real data breaks the mockup", "keyboard users cannot see where they are"],
        "do": [
            "List every state the component can be in and design each one, including focus.",
            "Fill the design with the longest, shortest and missing content the product really has.",
            "Reserve space so state changes do not move the reader's content.",
            "Size targets for human movement and keep the focus indicator visible.",
            "Test the states consumers compose, not just the ones you designed.",
        ],
        "code": [["html", "<style>\n  .button { min-block-size: 44px; padding: 0 16px; }\n  .button:focus-visible { outline: 3px solid #0f62fe; outline-offset: 2px; }\n  .button[disabled] { opacity: 0.5; cursor: not-allowed; }\n  .button__spinner { inline-size: 1em; }        /* spinner slot reserved: no layout shift */\n  .field__error { min-block-size: 1.5em; }       /* error text has a home before it exists */\n</style>\n\n<button class=\"button\" type=\"submit\">\n  <span class=\"button__spinner\" aria-hidden=\"true\"></span>\n  Save report\n</button>\n<p class=\"field__error\" role=\"status\"></p>\n\n<!-- Real content: the actual 41-character project name, an empty description,\n     and the loading, error and disabled states — not one perfect screenshot. -->"]],
        "pitfalls": [
            "Only the default state designed → loading, error and disabled are invented in code.",
            "Lorem ipsum in the mockup → real labels wrap and the layout was never tested.",
            "Error text inserted with no reserved slot → the form jumps as it appears.",
            "outline: none on focus → keyboard users lose their place.",
            "Consumer states unconsidered → a disabled-loading combination renders nonsense.",
        ],
        "verify": [
            "Every state, including focus and error, has a deliberate design.",
            "Designs use real content at its real extremes.",
            "State changes cause no unexpected layout shift.",
            "Targets meet the size guidance and focus is always visible.",
            "Composed consumer states are enumerated and tested.",
        ],
        "sources": ["nng-states", "nng-real-content", "wcag-focus-visible"],
    },
    {
        "id": "data-display/choose-the-encoding",
        "component": "Data Display",
        "title": "Choose the encoding by the comparison it must answer",
        "description": "Position over angle, units on every axis, zero on magnitude charts, honest precision, designed empty states.",
        "when": ["a chart type is chosen by habit", "an axis starts above zero", "a filtered chart shows nothing"],
        "do": [
            "Name the comparison the reader must make and pick the encoding that answers it most accurately.",
            "Label every axis and series with its unit.",
            "Start magnitude axes at zero or show the break and say why.",
            "Keep exact values in a table or tooltip when the encoding is only approximate.",
            "Design the empty state to say what happened and what to do next.",
        ],
        "code": [["python", "ROWS = [{'region': 'North', 'revenue': 1_250_000}, {'region': 'South', 'revenue': 980_000}]\n\ndef bar_chart(rows):\n    if not rows:\n        return 'No data for these filters. Clear filters or add a region.'  # empty is not zero\n    peak = max(r['revenue'] for r in rows)\n    lines = ['Revenue (EUR, thousands) — axis starts at 0']\n    for row in rows:\n        width = round(row['revenue'] / peak * 40)\n        lines.append(f\"{row['region']:6} {'#' * width} {row['revenue'] / 1000:,.0f}\")\n    return '\\n'.join(lines)\n\nprint(bar_chart(ROWS))\nprint()\nprint(bar_chart([]))\n# Position on a common scale beats angle for accuracy: bars, not a pie.\n# Exact figures travel beside the shape, never read off a pie slice's angle."]],
        "pitfalls": [
            "Pie chart for precise comparison → angles are read less accurately than position.",
            "Missing units → the number is a riddle the reader must guess.",
            "Truncated axis → small changes read as dramatic ones.",
            "Values read off an approximate encoding → false precision.",
            "Blank chart after filtering → the reader cannot tell empty from broken.",
        ],
        "verify": [
            "The chart's encoding matches the comparison it must answer.",
            "Every axis and series carries its unit.",
            "Magnitude axes start at zero or show a labelled break.",
            "Exact values are available outside the approximate encoding.",
            "Empty states explain the situation and the next step.",
        ],
        "sources": ["wikipedia-graphical-perception", "wikipedia-misleading-graph", "nng-empty-states"],
    },
    {
        "id": "design-systems/tokens-and-governance",
        "component": "Design Systems",
        "title": "Generate tokens, layer by change rate, version and govern",
        "description": "Machine-readable tokens in tiers, a system only once consumers justify it, semver releases, a documented extension path.",
        "when": ["design decisions live only in a style guide PDF", "a token change breaks consumers", "teams fork the system to get work done"],
        "do": [
            "Generate every platform's values from one machine-readable token source.",
            "Split tokens into layers by how often they change: primitive, semantic, component.",
            "Build the system only when future replicable work justifies its cost.",
            "Version releases so consumers choose when to absorb breaking changes.",
            "Publish the extension and contribution path before consumers are forced to fork.",
        ],
        "code": [["python", "import json\n\nTOKENS = {\n    'primitive': {'blue-60': {'$value': '#0f62fe', '$type': 'color'}},\n    'semantic': {'action-primary': {'$value': '{primitive.blue-60}', '$type': 'color'}},\n    'component': {'button-bg': {'$value': '{semantic.action-primary}', '$type': 'color'}},\n}\n\ndef to_css(tokens):\n    # One source generates the platform artifact; the PDF is never the source.\n    def flatten(layer, values):\n        for name, token in values.items():\n            yield f'  --{layer}-{name}: {token[\"$value\"]};'\n    lines = [':root {']\n    for layer, values in tokens.items():\n        lines.extend(flatten(layer, values))\n    return '\\n'.join(lines + ['}'])\n\nprint(to_css(TOKENS))\nprint(json.dumps({'release': '2.4.0', 'change': 'new token', 'bump': 'minor'}))\nprint(json.dumps({'release': '3.0.0', 'change': 'token renamed', 'bump': 'major',\n                  'migration': 'codemod + 3-month deprecation window'}))"]],
        "pitfalls": [
            "Tokens only in documentation → each platform re-types the values and they drift.",
            "One flat token layer → a rebrand and a component fix force the same release.",
            "A system built for one prototype → governance cost with no consumers to repay it.",
            "Unversioned changes → consumers either never update or break without warning.",
            "No extension path → consumers hack styles or abandon the system.",
        ],
        "verify": [
            "Every platform's tokens are generated from one machine-readable source.",
            "Token layers reflect different change rates.",
            "The system's consumer count justifies its cost.",
            "Breaking changes ship with versions and migration paths.",
            "A documented extension path exists and is used.",
        ],
        "sources": ["design-tokens-format", "nng-design-systems", "bradfrost-governance"],
    },
    {
        "id": "iconography/consistent-family",
        "component": "Iconography",
        "title": "Draw one icon family on a grid with labels",
        "description": "Recognition before novelty, shared stroke and grid, optical centring, size-budgeted detail, text where no picture exists.",
        "when": ["a new icon joins the set", "an icon looks off-centre", "a detailed icon must work at 16px"],
        "do": [
            "Start from a familiar metaphor and label anything novel.",
            "Keep stroke weight, corner radius, perspective and grid consistent across the family.",
            "Centre by visual weight, not by bounding box.",
            "Budget detail by display size: at small sizes the silhouette carries the meaning.",
            "Draw on the source grid with aligned vertices and scale from vectors, never raster.",
        ],
        "code": [["html", "<!-- 24px source grid, 2px padding, one stroke weight across the family. -->\n<svg width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" role=\"img\" aria-labelledby=\"download-title\">\n  <title id=\"download-title\">Download report</title>   <!-- the label carries the meaning -->\n  <g fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" stroke-linecap=\"round\">\n    <!-- Asymmetric artwork is nudged for optical centre, not bounding-box centre. -->\n    <path d=\"M12 4v11m0 0l-4-4m4 4l4-4\" />\n    <path d=\"M5 19h14\" />\n  </g>\n</svg>\n\n<!-- Family rules: same 1.5px stroke, same round caps, same 24px grid.\n     At 16px: drop the inner detail and keep the silhouette. -->"]],
        "pitfalls": [
            "Novel metaphor without a label → the icon is a riddle, not a cue.",
            "Mixed stroke weights and grids → a set that reads as clip art from different products.",
            "Bounding-box centring → asymmetric icons look misplaced.",
            "Full detail at 16px → a smudge instead of a symbol.",
            "Raster scaled to size → blurred geometry and lost alignment.",
        ],
        "verify": [
            "Every icon is recognised or labelled.",
            "Stroke, grid and perspective are consistent across the family.",
            "Asymmetric icons are optically centred.",
            "Small sizes keep only the silhouette.",
            "Artwork is drawn on the grid and exported as vectors.",
        ],
        "sources": ["nng-icon-usability", "uswds-icons", "ibm-icons"],
    },
    {
        "id": "layout/group-and-align",
        "component": "Layout",
        "title": "Group with proximity, similarity and regions on one axis",
        "description": "Proximity and similarity as free grouping, common region for stronger sets, continuity and closure, one alignment axis.",
        "when": ["a screen reads as unrelated fragments", "borders are added to force grouping", "edges do not line up"],
        "do": [
            "Put related items closer together than unrelated ones before drawing any border.",
            "Give members of a set one visual treatment and vary only deliberate outliers.",
            "Use a common region where the grouping must survive uneven spacing.",
            "Keep sequences on one continuous axis and let the outline close itself.",
            "Align every edge to the chosen axis and allow only deliberate exceptions.",
        ],
        "code": [["html", "<style>\n  .report { max-inline-size: 60ch; }\n  .report section { padding-block: 12px; }\n  .report h2, .report p, .report .actions { margin-inline-start: 24px; } /* one axis */\n  .filters { display: flex; gap: 8px; }        /* proximity groups the controls */\n  .filters .chip { border-radius: 12px; padding: 2px 10px; background: #edf5ff; }\n  .summary { border-block-start: 1px solid #ccc; } /* a suggested boundary, not a box */\n</style>\n\n<main class=\"report\">\n  <section>\n    <h2>Quarterly report</h2>\n    <div class=\"filters\">\n      <span class=\"chip\">Revenue</span><span class=\"chip\">Costs</span><span class=\"chip\">Region</span>\n    </div>\n  </section>\n  <section class=\"summary\">\n    <p>Totals and the primary action share the same left edge as the heading.</p>\n    <div class=\"actions\"><button>Download</button></div>\n  </section>\n</main>"]],
        "pitfalls": [
            "Even spacing everywhere → grouping exists only in the designer's head.",
            "Random variation within a set → one group reads as several.",
            "Boxes around everything → ink where proximity or a hairline would do.",
            "Sequence broken by an unrelated element → the reader loses the path.",
            "Almost-aligned edges → the eye searches for structure that is not there.",
        ],
        "verify": [
            "Grouping is readable with all borders removed.",
            "Set members share one treatment; outliers are deliberate.",
            "Strong sets use a common region; light sets need none.",
            "Sequences run on one continuous axis.",
            "Every edge aligns to the chosen axis or is an intentional outlier.",
        ],
        "sources": ["uxlaw-proximity", "uxlaw-common-region", "smashing-flow"],
    },
    {
        "id": "responsive-layout/one-grid-fluid-scale",
        "component": "Responsive Layout",
        "title": "One grid, fluid scale, designed overflow and layers",
        "description": "Content-driven breakpoints, one column grid, clamped sizes, chosen overflow behaviour, budgeted chrome, documented z-order.",
        "when": ["a layout breaks between two devices", "text is wrong between breakpoints", "an overlay hides under another"],
        "do": [
            "Place every page on the shared grid and vary spans rather than inventing a second grid.",
            "Move breakpoints to the widths where the content stops fitting.",
            "Scale type and space fluidly with clamp between explicit bounds.",
            "Choose per component whether overflow clips, scrolls or wraps and test long content.",
            "Budget chrome by viewport and assign overlay layers from one documented scale.",
        ],
        "code": [["html", "<style>\n  :root {\n    --space: clamp(8px, 2vw, 24px);       /* fluid between bounds, no dead zones */\n    --z-base: 0; --z-sticky: 100; --z-overlay: 200; --z-toast: 300;\n  }\n  .page { display: grid; grid-template-columns: repeat(12, 1fr);\n          gap: var(--space); padding: var(--space); }\n  .content { grid-column: span 12; }\n  .sidebar { grid-column: span 12; }\n  @media (min-width: 58em) {              /* where the content actually fits two columns */\n    .content { grid-column: span 8; }\n    .sidebar { grid-column: span 4; }\n  }\n  .wide-table { overflow-x: auto; }       /* the table scrolls, the page never does */\n  .site-nav { position: sticky; z-index: var(--z-sticky); }\n  @media (max-width: 40em) { .site-nav { display: none; } } /* secondary chrome disclosed */\n</style>\n<main class=\"page\">\n  <div class=\"content\"><table class=\"wide-table\"><tr><td>Long unbroken content</td></tr></table></div>\n  <nav class=\"site-nav sidebar\">Sections</nav>\n</main>"]],
        "pitfalls": [
            "Breakpoints named after devices → the layout fails between two popular phones.",
            "A special grid for one page → the product reads as two products.",
            "Stepped sizes → wrong at every width between the steps.",
            "Overflow discovered in production → clipped content or page-wide scrolling.",
            "z-index arms race → overlays lose inside the wrong stacking context.",
        ],
        "verify": [
            "All pages share one grid and breakpoints follow the content.",
            "Type and space scale fluidly between explicit bounds.",
            "Each component has a chosen overflow behaviour, tested with long content.",
            "Small screens spend chrome only on what is primary.",
            "Overlay layers come from one documented scale.",
        ],
        "sources": ["mdn-media-queries", "uswds-grid", "mdn-clamp"],
    },
    {
        "id": "motion/purposeful-and-cheap",
        "component": "Motion",
        "title": "Animate with cause, on the compositor, briefly",
        "description": "Motion that explains what happened, transform and opacity only, size-scaled duration, physical easing, reduced-motion alternative.",
        "when": ["an animation plays on every interaction", "a transition stutters", "a user asks for less motion"],
        "do": [
            "Give each animation a cause it explains, or remove it.",
            "Animate transform and opacity so frames stay off layout and paint.",
            "Scale duration to distance and keep repeated interactions short.",
            "Ease with a physical story: quick acceleration, smooth deceleration.",
            "Replace travel with an instant state change under prefers-reduced-motion, keeping the information.",
        ],
        "code": [["html", "<style>\n  .toast {\n    transition: transform 140ms cubic-bezier(0.2, 0, 0.38, 0.9),\n                opacity 120ms linear;      /* compositor properties only */\n    transform: translateY(0);\n  }\n  .toast--enter { transform: translateY(8px); opacity: 0; }\n  /* The toast enters from where the action happened: motion as cause, not decoration. */\n  @media (prefers-reduced-motion: reduce) {\n    .toast, .toast--enter {\n      transition: none;\n      transform: none;                    /* travel removed, the message still arrives */\n    }\n  }\n</style>\n<div class=\"toast\" role=\"status\">Report saved</div>"]],
        "pitfalls": [
            "Motion for its own sake → attention spent on nothing the user did.",
            "Animating width, height or top → layout and paint on every frame.",
            "One long duration for everything → the reader pays the wait on every occurrence.",
            "Linear easing → movement that reads as mechanical rather than physical.",
            "Reduced-motion hiding content → travel removed along with the information.",
        ],
        "verify": [
            "Every animation names the cause it explains.",
            "Only transform and opacity animate.",
            "Durations scale with distance and stay short for repeated actions.",
            "Easing accelerates quickly and decelerates smoothly.",
            "Reduced motion keeps the information and drops the travel.",
        ],
        "sources": ["carbon-motion", "webdev-animations", "mdn-reduced-motion"],
    },
    {
        "id": "spacing/scale-and-rhythm",
        "component": "Spacing",
        "title": "Tokenise spacing and keep the vertical rhythm",
        "description": "A shared spacing scale, density chosen per surface, dense layouts audited, vertical gaps in measured intervals.",
        "when": ["spacing values are arbitrary pixels", "a dense table feels broken rather than compact", "a page feels uncomposed"],
        "do": [
            "Pick spacing from the shared scale and note any optical exception.",
            "Choose density per surface and audience, not by personal taste.",
            "Audit dense surfaces for broken rhythm and shrunken targets.",
            "Add and remove vertical space in multiples of the base line height.",
        ],
        "code": [["python", "SCALE = [4, 8, 12, 16, 24, 32, 48, 64]\nBASE_LINE = 24\n\ndef gap(requested):\n    value = min(SCALE, key=lambda s: abs(s - requested))\n    if value != requested:\n        print(f'  optical exception: {requested}px snapped to {value}px (document it)')\n    return value\n\ndef block_spacing(lines):\n    # Vertical space is added in measured intervals of the base line height.\n    return BASE_LINE * lines\n\nprint('card padding:', gap(16), 'section gap:', block_spacing(2))\nprint('tight list gap:', gap(7))\n\nDENSITY = {'data-table': 'compact', 'marketing-hero': 'comfortable'}\nfor surface, density in DENSITY.items():\n    row = 32 if density == 'compact' else 48\n    print(f'{surface}: {density}, row height {row}px (>= 44px targets stay in comfortable surfaces)')"]],
        "pitfalls": [
            "Arbitrary pixel values → no arithmetic the team can share.",
            "One density everywhere → dense tools feel cramped and marketing pages feel starved.",
            "Compact until it breaks → rhythm, targets and readability sacrificed to fit.",
            "Random vertical gaps → a page that never feels composed.",
        ],
        "verify": [
            "Every spacing value comes from the scale or is a noted exception.",
            "Density is chosen per surface and audience.",
            "Dense surfaces keep their rhythm and target sizes.",
            "Vertical gaps are multiples of the base line height.",
        ],
        "sources": ["uswds-spacing", "carbon-spacing", "webtypography-rhythm"],
    },
    {
        "id": "theming/remap-tokens",
        "component": "Theming",
        "title": "Theme by remapping tokens and re-verifying contrast",
        "description": "One token set remapped per theme, contrast re-measured per pair, elevation by lightness, persisted choice, more than colour themed.",
        "when": ["a dark theme is requested", "light-theme contrast fails after inversion", "the user's choice disappears on reload"],
        "do": [
            "Remap the same semantic tokens per theme instead of writing a second stylesheet.",
            "Re-measure every contrast pair inside each theme.",
            "Carry dark-theme elevation with lightness steps, not stronger shadows.",
            "Persist the user's choice and respect the system preference as the default.",
            "Theme elevation, images and focus rings alongside colour.",
        ],
        "code": [["html", "<style>\n  :root {\n    --surface: #ffffff; --surface-raised: #f4f4f4; --text: #161616; --accent: #0f62fe;\n  }\n  [data-theme='dark'] {\n    --surface: #161616; --surface-raised: #262626;  /* raised means lighter here */\n    --text: #f4f4f4; --accent: #78a9ff;             /* contrast re-measured, not inverted */\n  }\n  body { background: var(--surface); color: var(--text); }\n  .card { background: var(--surface-raised); }\n  a { color: var(--accent); }\n  :focus-visible { outline: 3px solid var(--accent); }\n  @media (prefers-color-scheme: dark) {\n    :root:not([data-theme]) { --surface: #161616; --surface-raised: #262626;\n                              --text: #f4f4f4; --accent: #78a9ff; }\n  }\n</style>\n<script>\n  const saved = localStorage.getItem('theme');\n  if (saved) document.documentElement.dataset.theme = saved;   // the choice survives reloads\n  function chooseTheme(theme) {\n    document.documentElement.dataset.theme = theme;\n    localStorage.setItem('theme', theme);\n  }\n</script>"]],
        "pitfalls": [
            "Second stylesheet per theme → two systems to keep in sync forever.",
            "Inverted colours assumed equivalent → contrast that passed in light mode fails in dark.",
            "Stronger shadows for dark elevation → depth that still reads as lightness anyway.",
            "Choice kept in memory → the promise is broken on every visit.",
            "Only colours themed → shadows, images and focus rings betray the theme.",
        ],
        "verify": [
            "Both themes remap one semantic token set.",
            "Every contrast pair is re-verified inside each theme.",
            "Dark elevation is carried by lighter surfaces.",
            "The theme choice persists and defaults to the system preference.",
            "Elevation, images and focus states are themed too.",
        ],
        "sources": ["carbon-themes", "nng-dark-mode", "mdn-custom-props"],
    },
    {
        "id": "typography/scale-measure-leading",
        "component": "Typography",
        "title": "Set a modular type scale with measure and leading",
        "description": "Multiplicative scale, 45–90 character measure, leading as a function of size, weight before size, per-script calibration.",
        "when": ["font sizes are chosen per screen", "body text runs the full width", "one line height is used everywhere"],
        "do": [
            "Generate sizes from one ratio and reuse the steps.",
            "Keep body measure between 45 and 90 characters.",
            "Set leading as a function of size: tighter for display, looser for body.",
            "Rank with weight before enlarging size.",
            "Recalibrate scale and leading for each script rather than reusing Latin metrics.",
        ],
        "code": [["python", "BASE, RATIO = 16.0, 1.25\n\ndef type_scale(steps):\n    return {step: round(BASE * RATIO ** step, 1) for step in steps}\n\ndef leading(size_px):\n    # Leading is a function of size, not a constant: display tightens, body opens.\n    return round(size_px * (1.2 if size_px >= 32 else 1.45), 1)\n\nfor step, size in type_scale([-1, 0, 1, 2, 3]).items():\n    print(f'step {step:+}: {size}px / {leading(size)}px')\n\nMEASURE_CH = 62\nprint(f'body measure: {MEASURE_CH}ch (45-90 allowed)')\nprint('h3 rank: weight 600 at the same size before reaching for step +1')"]],
        "pitfalls": [
            "Eyeballed sizes → every screen invents its own hierarchy.",
            "Full-width paragraphs → lines the reader cannot track back to the start.",
            "One line-height constant → display text floats and body text suffocates.",
            "Size as the only rank signal → a page of shouting headlines.",
            "Latin metrics everywhere → other scripts clip or sprawl.",
        ],
        "verify": [
            "Every size is a step of the shared ratio.",
            "Body measure stays within 45–90 characters.",
            "Leading varies with size and purpose.",
            "Weight ranks before size.",
            "Each script has its own calibrated scale and leading.",
        ],
        "sources": ["carbon-typography", "butterick-line-length", "butterick-line-spacing"],
    },
    {
        "id": "visual-hierarchy/rank-by-weight",
        "component": "Visual Hierarchy",
        "title": "Rank by weight and restraint, break the norm once",
        "description": "Weight and colour before size, grouping as cheap hierarchy, one accent per screen, no-primary screens allowed, hierarchy against a norm.",
        "when": ["everything on the screen is bold", "a dashboard has five primary buttons", "a quiet screen feels unfinished"],
        "do": [
            "Establish the norm first, then rank by weight and colour before size.",
            "Group related elements so hierarchy comes from structure, not more ink.",
            "Restrain the loud elements: a working screen is usually too loud, not too quiet.",
            "Break the norm exactly once for the element that must be remembered.",
            "Accept screens with no primary action and do not invent one to fill the slot.",
        ],
        "code": [["html", "<style>\n  .metric { font-weight: 400; color: #525252; }      /* the norm: quiet, uniform */\n  .metric--primary { font-weight: 600; color: #161616; } /* weight ranks before size */\n  .metric--alert { color: #da1e28; font-weight: 600; }   /* the one norm break */\n  .metrics { display: grid; grid-template-columns: repeat(3, 1fr); gap: 16px; }\n  .group { border-block-start: 1px solid #ddd; padding-block: 12px; }\n</style>\n\n<section class=\"group\">\n  <div class=\"metrics\">\n    <p class=\"metric\">Open: 12</p>\n    <p class=\"metric metric--primary\">Due today: 4</p>\n    <p class=\"metric metric--alert\">Overdue: 1</p>\n  </div>\n  <!-- No primary action on this screen: it is for scanning, not for one job. -->\n</section>"]],
        "pitfalls": [
            "Everything bold → nothing ranks, because the norm itself is shouting.",
            "Five primary buttons → the Von Restorff effect is spent on all of them at once.",
            "Flat design without signifiers → hierarchy removed along with the decoration.",
            "A primary invented per screen → users trained to click the wrong thing.",
            "Hierarchy claimed in isolation → no norm for the accent to deviate from.",
        ],
        "verify": [
            "The norm is established before any accent is added.",
            "Weight and colour rank before size.",
            "Grouping carries structure without extra ink.",
            "Exactly one element breaks the norm per screen.",
            "No-primary screens are accepted as a deliberate design.",
        ],
        "sources": ["nng-visual-hierarchy", "wikipedia-von-restorff", "nng-flat-design"],
    },
]

# Budget trims: v3 why/do text shortened where the law line exceeded 140 tokens.
# Duplicate law names are qualified "<Component>/<Law>" so each component keeps its own text.
_TRIMS = {
    "Elevation": {
        "why": "Surfaces that rise get lighter; inversion destroys the cue and the screen reads as a photo negative.",
        "do": "Dark mode raises surfaces by lightening them, not by reversing the palette.",
    },
    "Lightness": {
        "why": "Hue and saturation have little effect on reading performance; the light-dark contrast between text and background must hold for every reader.",
        "do": "Build the lightness hierarchy first and check it in greyscale before fixing hues.",
    },
    "Chroma": {
        "why": "Raising chroma makes an element louder against the neutral ground and lowering pushes it back; a fully saturated palette has no emphasis left to spend.",
        "do": "Spend chroma on elements that must be found first and grey the rest.",
    },
    "Harmony": {
        "why": "Analogous hues sit next to each other on the wheel; triadic schemes space three around it. The relationship is chosen first, hues inside it.",
        "do": "Choose the scheme first — analogous for calm, complementary or triadic for tension — then assign roles.",
    },
    "Convention": {
        "why": "Associations vary by culture, age and individual; 'blue means trust' is a learned local convention, not a property of the wavelength.",
        "do": "Verify what a colour signals to this audience instead of importing textbook symbolism.",
    },
    "Perceptual Ramp": {
        "why": "Oklch's L is perceived lightness while HSL's L is relative to other colours, so equal HSL steps land as unequal perceived jumps.",
        "do": "Step ramps in OKLCH lightness and check the perceived jumps, not the numeric ones.",
    },
    "Vision Deficiency": {
        "why": "In red-green deficiencies greens tend to look like reds, so a status pair separated only by hue collapses into one colour.",
        "do": "Simulate red-green deficiency on status pairs and add label, shape or position where they collapse.",
    },
    "Target Size": {
        "why": "Fitts's law makes small, far targets slow and error-prone; WCAG 2.2 sets the floor at 24 by 24 CSS pixels with a spacing exception.",
        "do": "Give every target at least 24×24 CSS pixels — 44px where platform guidance applies — or the required spacing.",
    },
    "Small Size Detail": {
        "why": "Intricate detail is hard to distinguish at small sizes; focusing on the object's basic characteristics speeds recognition.",
        "do": "Redraw simplified icons for small sizes and test recognition at the smallest render size.",
    },
    "Layout/Proximity": {
        "why": "A smaller gap inside a group and a larger one between groups says what belongs together without a border.",
        "do": "Make the two jobs different steps on the scale.",
        "break": "Deliberate separation may signal a break; equal spacing that hides grouping is the defect.",
    },
    "Spacing/Proximity": {
        "why": "The eye groups by distance before it reads a border, so a small gap inside and a large gap between states the grouping for free.",
        "do": "Make the two gaps different steps with a visible ratio.",
        "break": "Deliberate separation may signal a break; equal spacing that hides grouping is the defect.",
    },
    "Visual Hierarchy/Proximity": {
        "why": "Grouping by distance adds a layer of hierarchy without any extra ink.",
        "do": "Group before styling; treat proximity as the first layer of hierarchy.",
        "break": "Deliberate separation may signal a break; equal spacing that hides grouping is the defect.",
    },
    "Modular Ratio": {
        "why": "Weber–Fechner: equal ratios feel like equal steps at every size, while equal additions crowd small text and leap at large sizes.",
        "do": "Pick a base size and one ratio, generate the scale geometrically and name each step's role.",
    },
    "Typography/Rank": {
        "why": "A darker, heavier label at 14px outranks a lighter grey one at 18px, so size is the last and crudest lever.",
        "do": "Rank with weight and colour before reaching for a larger size.",
    },
    "Visual Hierarchy/Rank": {
        "why": "Weight and contrast are read before size, so a heavier label outranks a larger but lighter one.",
        "do": "Rank with weight and colour before reaching for a larger size.",
    },
    "Von Restorff": {
        "why": "An item that differs from its neighbours stands out and is remembered, but only while it is the only difference.",
        "do": "Establish the norm first, then break it exactly once.",
    },
}
for _name, _trim in _TRIMS.items():
    OVERRIDES.setdefault(_name, {}).update(_trim)
