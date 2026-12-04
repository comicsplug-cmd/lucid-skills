# Definition of Done

The single checklist that `procedure-engineering` runs at final review, that `code-review` uses as
its gate, and that `testing-qa` maps its evidence to. A task is done when every applicable line is
**verified**, not asserted.

## Universal

- [ ] The stated objective is met — measured against the acceptance criteria recorded *before*
      implementation, not criteria invented afterwards.
- [ ] Every acceptance criterion has evidence: a command output, a test result, a screenshot, or a
      cited artifact.
- [ ] No requirement from the original request was silently dropped. Anything descoped is named
      and agreed.
- [ ] The change is reversible, or irreversibility is documented with a rollback plan.
- [ ] Nothing is marked complete that was not verified in this session.

## Code

- [ ] Builds and type-checks cleanly; warnings introduced by this change are zero.
- [ ] Tests pass, including new tests for the new behavior and for its failure modes.
- [ ] `standards/code-quality.md` satisfied.
- [ ] `standards/security-baseline.md` satisfied for every touched trust boundary.
- [ ] No secret, credential, debug print, or commented-out block left behind.
- [ ] Dependencies added are pinned and justified.

## Interface

- [ ] `standards/accessibility.md` satisfied: contrast, keyboard path, focus, semantics.
- [ ] Colors, type, spacing, and radii come from `brand/tokens.json` — no hardcoded hex in
      components.
- [ ] Empty, loading, error, and success states all exist. A happy path alone is not done.
- [ ] Responsive behavior checked at the project's declared breakpoints.

## Documentation

- [ ] README or usage doc updated for any changed interface, flag, or workflow.
- [ ] `CHANGELOG.md` entry written for the reader.
- [ ] Relative links resolve.

## Operational

- [ ] Configuration changes are documented and have safe defaults.
- [ ] Logging and error messages contain no PII or secrets.
- [ ] Migration, if any, has a tested rollback.
- [ ] Monitoring or alerting covers the new failure mode, or its absence is a recorded decision.

## Sign-off

Report as: **verified** (evidence attached), **unverified** (with the reason), or **not applicable**
(with the reason). "Looks good" is not a status.
