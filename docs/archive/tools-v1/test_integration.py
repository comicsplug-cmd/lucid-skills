#!/usr/bin/env python3
"""Integration test: the documented compositions actually resolve.

`docs/usage-examples.md` doubles as the acceptance test for multi-skill activation.
This test proves the document is not aspirational: every skill it names is
registered, every path it references exists, and each scenario composes at least
two skills.

Run: python tests/test_integration.py
"""

from __future__ import annotations

import re
import unittest
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
USAGE = ROOT / "docs" / "usage-examples.md"
BOUNDARIES = ROOT / "docs" / "skill-boundaries.md"
REGISTRY = ROOT / "registry.yaml"
FINDINGS = ROOT / "docs" / "platform-findings.md"


def load_registry() -> dict:
    return yaml.safe_load(REGISTRY.read_text(encoding="utf-8"))


class UsageExampleTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.registry = load_registry()
        cls.names = {entry["name"] for entry in cls.registry["skills"]}
        cls.text = USAGE.read_text(encoding="utf-8")
        cls.scenarios = re.split(r"\n## \d+\.", cls.text)[1:]

    def test_document_defines_five_scenarios(self) -> None:
        self.assertEqual(len(self.scenarios), 5)

    def test_every_named_skill_is_registered(self) -> None:
        # Backticked hyphenated identifiers. Status names and file aliases are not skills.
        statuses = {
            "completed-verified", "completed-pending", "in-progress",
            "needs-input", "not-started", "blocked",
        }
        aliases = {"multi-skill", "one-file", "one-page", "end-to-end", "read-only", "hard-coded"}
        candidates = set(re.findall(r"`([a-z][a-z0-9]*(?:-[a-z0-9]+)+)`", self.text))
        unknown = candidates - self.names - statuses - aliases
        self.assertEqual(unknown, set(), f"usage examples name unregistered skills: {unknown}")

    def test_each_scenario_composes_at_least_two_skills(self) -> None:
        for index, scenario in enumerate(self.scenarios, start=1):
            named = {name for name in self.names if f"`{name}`" in scenario}
            self.assertGreaterEqual(
                len(named), 2, f"scenario {index} names fewer than two skills: {named}"
            )

    def test_every_referenced_path_exists(self) -> None:
        paths = set(re.findall(r"`((?:skills|docs|scripts|tests|standards)/[A-Za-z0-9._/-]+)`", self.text))
        missing = sorted(path for path in paths if not (ROOT / path).exists())
        self.assertEqual(missing, [], f"usage examples reference missing paths: {missing}")

    def test_branding_appears_in_the_ui_facing_scenario(self) -> None:
        ui_scenario = self.scenarios[0]
        self.assertIn("branding", ui_scenario)
        self.assertIn("ui-design", ui_scenario)

    def test_procedure_appears_in_every_multi_phase_scenario(self) -> None:
        for index in (0, 3):  # settings page, LLM feature
            self.assertIn("procedure-engineering", self.scenarios[index],
                          f"scenario {index + 1} is multi-phase but omits procedure-engineering")

    def test_each_scenario_states_a_verification(self) -> None:
        for index, scenario in enumerate(self.scenarios, start=1):
            self.assertIn("Proof it worked", scenario, f"scenario {index} has no verification")


class BoundaryDocumentTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.text = BOUNDARIES.read_text(encoding="utf-8")

    def test_nine_rules_present(self) -> None:
        headings = re.findall(r"^## (\d)\. ", self.text, re.MULTILINE)
        self.assertEqual(headings, [str(n) for n in range(1, 10)])

    def test_each_rule_has_a_worked_example(self) -> None:
        sections = re.split(r"^## \d\. ", self.text, flags=re.MULTILINE)[1:]
        for index, section in enumerate(sections, start=1):
            self.assertIn("Worked example", section, f"rule {index} has no worked example")

    def test_precedence_has_six_levels(self) -> None:
        table = self.text.split("## Precedence", 1)[1]
        ranks = re.findall(r"^\| (\d) \|", table, re.MULTILINE)
        self.assertEqual(ranks, [str(n) for n in range(1, 7)])

    def test_branding_never_owns_a_boundary_row(self) -> None:
        # Branding owns tokens and voice, so it is always the defers-to target, never the owner
        # of layout or flows. If it ever gains an owner row, the boundary model has drifted.
        section = self.text.split("## The nine boundaries", 1)[1].split("## 1. UI Design", 1)[0]
        rows = re.findall(r"^\| (\d) \| \*\*(.+?)\*\* \|", section, re.MULTILINE)
        self.assertEqual(len(rows), 9, "the boundary table must have nine rows")
        owners = [name for _, name in rows]
        self.assertNotIn("Branding", owners)
        self.assertIn("UI Design", owners)
        self.assertIn("Technical Documentation", owners)

    def test_branding_is_named_as_a_defers_target(self) -> None:
        flat = " ".join(self.text.split())
        self.assertIn("defers-to target", flat)
        self.assertGreaterEqual(self.text.count("Branding for"), 3)


class PlatformFindingsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.text = FINDINGS.read_text(encoding="utf-8")

    def test_mode_is_recorded(self) -> None:
        self.assertIn("Native", self.text)

    def test_unknown_is_recorded_rather_than_invented(self) -> None:
        self.assertIn("UNKNOWN", self.text)
        self.assertIn("Context limits", self.text)

    def test_every_capability_row_has_evidence_or_unknown(self) -> None:
        rows = [line for line in self.text.splitlines() if line.startswith("| ") and "|" in line]
        capability_rows = [row for row in rows if any(
            word in row for word in ("Skill discovery", "Multi-skill", "Nested reference",
                                     "Script execution", "Context limits", "UI rendering")
        )]
        self.assertEqual(len(capability_rows), 6)
        for row in capability_rows:
            self.assertTrue(
                "SUPPORTED" in row or "UNKNOWN" in row,
                f"row has no verdict: {row[:80]}",
            )


class RegistryConsistencyTests(unittest.TestCase):
    def test_every_skill_appears_in_exactly_one_family(self) -> None:
        registry = load_registry()
        members = [name for group in registry["families"].values() for name in group]
        self.assertEqual(len(members), len(set(members)), "a skill is in two families")
        registered = {entry["name"] for entry in registry["skills"]}
        self.assertEqual(set(members), registered)

    def test_dependency_targets_are_registered(self) -> None:
        registry = load_registry()
        names = {entry["name"] for entry in registry["skills"]}
        for entry in registry["skills"]:
            for target in (entry.get("requires") or []) + (entry.get("defers_to") or []):
                self.assertIn(target, names, f"{entry['name']} points at unknown skill {target}")

    def test_no_skill_requires_itself(self) -> None:
        registry = load_registry()
        for entry in registry["skills"]:
            self.assertNotIn(entry["name"], entry.get("requires") or [])

    def test_mandatory_skill_is_marked(self) -> None:
        registry = load_registry()
        mandatory = [e["name"] for e in registry["skills"] if e.get("mandatory")]
        self.assertEqual(mandatory, ["procedure-engineering"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
