# Standards

Cross-skill written standards. Content lives here **once** and is cited by skills rather than
restated inside them. This is what keeps thirty `SKILL.md` files from duplicating each other.

## Rule

A skill may state a standard only as a **citation plus the one-line reason it matters in that
domain**. The normative text lives in this directory. `aiskill validate` fails the build
when a `SKILL.md` copies a standard's normative paragraph verbatim.

## Index

| Standard | File | Cited by |
|---|---|---|
| Code quality baseline | `code-quality.md` | All engineering skills, code-review |
| Security baseline | `security-baseline.md` | All engineering skills, cybersecurity, devops |
| Accessibility baseline | `accessibility.md` | ui-design, ux-design, web, android |
| Testing baseline | `testing.md` | All engineering skills, testing-qa |
| Documentation baseline | `documentation.md` | technical-documentation, all skills that emit docs |
| Research and citation | `research.md` | technical-research, all skills making factual claims |
| Claims and disclosure | `claims-and-disclosure.md` | All twelve marketing agents, `advertising-copywriting`, `content-marketing` |
| Definition of done | `definition-of-done.md` | procedure-engineering (final review), code-review, testing-qa |

## Precedence

Standards rank **below** explicit user instruction, Procedure Engineering, and the active domain
skill; they rank **above** project brand assets and generic model knowledge. See
`docs/skill-boundaries.md` §2.

Where a standard and a domain skill disagree, the domain skill wins for its own domain and the
conflict must be recorded in that skill's `CHANGELOG.md`.
