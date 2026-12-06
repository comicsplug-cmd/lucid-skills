#!/usr/bin/env python3
"""Budget tests: the token number has to be measured, not asserted.

This file exists because the budget was wrong for two revisions in a row, both times
for the same reason — nobody counted. v1 counted words and called them tokens. v1's
successor counted chars/4 and believed it. Measured against cl100k_base, chars/4
over-estimates by 5.8-16.7% on every SKILL.md, which is why five files looked over a
2000 budget when the largest was actually 1862.

The lesson is not "pick a better constant". It is that a budget nobody can reproduce
is a slogan. So these tests do two things:

  1. Pin the real count. With a tokenizer installed, every SKILL.md must be under
     budget *as measured*. This is the only assertion that can fail a build.
  2. Pin the fallback. The chars/N constant used when no tokenizer is present must
     stay within a stated error band of the real count, so it cannot silently drift
     away from reality as the corpus changes.

Without a tokenizer the measured assertions skip with a loud message rather than
passing quietly — a skipped test that reports itself as passing is how the previous
suite rotted.

Run: python3 tools/aiskill/tests/test_budget.py
     pip install tiktoken   # to run the measured assertions
"""

from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
AI_PATH = HERE.parent / "aiskill.py"
SKILLS = HERE.parent.parent.parent / "skills"


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


AI = load_module("aiskill", AI_PATH)

# The fallback is allowed to be off, but not by much. Over-counting is safe (it flags
# early); under-counting is not (it lets a file creep past), so the bands are asymmetric.
MAX_OVER_COUNT = 0.15   # fallback may claim up to 15% more tokens than reality
MAX_UNDER_COUNT = 0.02  # fallback may claim at most 2% fewer than reality


def skill_files() -> list[Path]:
    return sorted(p for p in SKILLS.glob("*/SKILL.md") if p.is_file())


class BudgetIsMeasurableTest(unittest.TestCase):
    """Every SKILL.md must be under budget when actually counted."""

    def setUp(self) -> None:
        self.files = skill_files()
        self.assertGreater(len(self.files), 0, "no SKILL.md files found")
        self.enc = AI.tokenizer()
        if self.enc is None:
            self.skipTest(
                "no tokenizer installed — the budget is UNVERIFIED on this machine. "
                "pip install tiktoken to run the measured assertions.")

    def test_every_skill_is_under_budget_as_measured(self) -> None:
        over = []
        for fp in self.files:
            text = fp.read_text(encoding="utf-8")
            real = len(self.enc.encode(text))
            if real > AI.TOKEN_BUDGET:
                over.append(f"{fp.parent.name}: {real} tokens")
        self.assertEqual(over, [], f"over the {AI.TOKEN_BUDGET} budget: {over}")

    def test_budget_has_headroom_for_tokenizer_variance(self) -> None:
        """A different serving tokenizer may count higher. Leave a real margin."""
        worst = max(len(self.enc.encode(fp.read_text(encoding="utf-8")))
                    for fp in self.files)
        headroom = (AI.TOKEN_BUDGET - worst) / AI.TOKEN_BUDGET
        self.assertGreater(
            headroom, 0.05,
            f"largest SKILL.md is {worst} tokens — only {headroom:.1%} below the "
            f"{AI.TOKEN_BUDGET} budget; another tokenizer could push it over")

    def test_est_tokens_uses_the_tokenizer_when_present(self) -> None:
        text = "The quick brown fox jumps over the lazy dog. " * 20
        self.assertEqual(AI.est_tokens(text), len(self.enc.encode(text)))

    def test_basis_is_reported_as_measured(self) -> None:
        self.assertIn("measured", AI.token_basis())
        self.assertIn(AI.REFERENCE_TOKENIZER, AI.token_basis())


class FallbackStaysHonestTest(unittest.TestCase):
    """The no-tokenizer constant must track reality, not drift away from it."""

    def setUp(self) -> None:
        self.files = skill_files()
        self.enc = AI.tokenizer()
        if self.enc is None:
            self.skipTest("no tokenizer installed — cannot calibrate the fallback")

    def test_fallback_is_within_the_stated_error_band(self) -> None:
        fallback = AI.FALLBACK_CHARS_PER_TOKEN
        problems = []
        for fp in self.files:
            text = fp.read_text(encoding="utf-8")
            real = len(self.enc.encode(text))
            estimated = int(len(text) / fallback)
            err = (estimated - real) / real
            if err > MAX_OVER_COUNT:
                problems.append(f"{fp.parent.name}: +{err:.1%} (over)")
            elif err < -MAX_UNDER_COUNT:
                problems.append(f"{fp.parent.name}: {err:.1%} (under)")
        self.assertEqual(
            problems, [],
            f"chars/{fallback} fallback drifted outside "
            f"+{MAX_OVER_COUNT:.0%}/-{MAX_UNDER_COUNT:.0%}: {problems}")

    def test_fallback_is_not_silently_better_than_the_old_constant(self) -> None:
        """chars/4 must actually be worse than the fallback, or the fix is pointless."""
        fallback_err = []
        old_err = []
        for fp in self.files:
            text = fp.read_text(encoding="utf-8")
            real = len(self.enc.encode(text))
            fallback_err.append(abs(int(len(text) / AI.FALLBACK_CHARS_PER_TOKEN) - real) / real)
            old_err.append(abs(len(text) // 4 - real) / real)
        mean_fallback = sum(fallback_err) / len(fallback_err)
        mean_old = sum(old_err) / len(old_err)
        self.assertLess(
            mean_fallback, mean_old,
            f"fallback ({mean_fallback:.1%}) is not more accurate than chars/4 "
            f"({mean_old:.1%}) — the calibration is not doing anything")


class FallbackIsLabelledTest(unittest.TestCase):
    """Whatever the environment, the basis must be stated and never overclaimed."""

    def test_basis_names_the_estimator(self) -> None:
        basis = AI.token_basis()
        self.assertTrue("measured" in basis or "estimated" in basis, basis)

    def test_basis_mentions_the_fallback_constant_when_unmeasured(self) -> None:
        if AI.tokenizer() is not None:
            self.skipTest("tokenizer present — fallback wording does not apply")
        self.assertIn(f"chars/{AI.FALLBACK_CHARS_PER_TOKEN}", AI.token_basis())

    def test_est_tokens_is_positive_and_monotonic(self) -> None:
        short = AI.est_tokens("hello")
        long = AI.est_tokens("hello " * 100)
        self.assertGreater(short, 0)
        self.assertGreater(long, short)


if __name__ == "__main__":
    unittest.main(verbosity=2)
