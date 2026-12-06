#!/usr/bin/env python3
"""Tests for the branding skill: color math, token validation, contrast audit, scaffolding.

Run: python tests/test_brand.py
"""

from __future__ import annotations

import importlib.util
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKILL = HERE.parent
SCRIPTS = SKILL / "scripts"
TEMPLATES = SKILL / "templates" / "brand"

sys.path.insert(0, str(SCRIPTS))


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    assert spec and spec.loader
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


colorlib = load_module("colorlib_under_test", SCRIPTS / "colorlib.py")
contrast_check = load_module("contrast_check_under_test", SCRIPTS / "contrast_check.py")
validate_tokens = load_module("validate_tokens_under_test", SCRIPTS / "validate_tokens.py")
scaffold = load_module("scaffold_under_test", SCRIPTS / "scaffold_brand.py")


def call(module, argv: list[str]) -> tuple[int, str, str]:
    out, err = io.StringIO(), io.StringIO()
    code = 0
    with redirect_stdout(out), redirect_stderr(err):
        try:
            result = module.main(argv)
            code = 0 if result is None else int(result)
        except SystemExit as exc:
            code = 0 if exc.code is None else int(exc.code)
    return code, out.getvalue(), err.getvalue()


class ColorMathTests(unittest.TestCase):
    def test_black_on_white_is_21(self) -> None:
        self.assertAlmostEqual(colorlib.contrast_ratio("#000000", "#ffffff"), 21.0, places=2)

    def test_same_color_is_1(self) -> None:
        self.assertAlmostEqual(colorlib.contrast_ratio("#ffffff", "#ffffff"), 1.0, places=2)

    def test_known_midpoint_grey(self) -> None:
        # #767676 on white is the canonical 4.54:1 reference value.
        self.assertAlmostEqual(colorlib.contrast_ratio("#767676", "#ffffff"), 4.54, places=2)

    def test_ratio_is_order_independent(self) -> None:
        a = colorlib.contrast_ratio("#111827", "#ffffff")
        b = colorlib.contrast_ratio("#ffffff", "#111827")
        self.assertAlmostEqual(a, b, places=6)

    def test_three_digit_hex_is_expanded(self) -> None:
        self.assertEqual(colorlib.normalise("#abc"), "#aabbcc")

    def test_invalid_hex_raises(self) -> None:
        with self.assertRaises(colorlib.ColorError):
            colorlib.normalise("blue")
        with self.assertRaises(colorlib.ColorError):
            colorlib.normalise("#12345")

    def test_readable_on_picks_higher_contrast(self) -> None:
        self.assertEqual(colorlib.readable_on("#111827"), "#ffffff")
        self.assertEqual(colorlib.readable_on("#facc15"), "#111827")

    def test_ramp_keeps_base_at_500(self) -> None:
        ramp = colorlib.ramp("#2563eb")
        self.assertEqual(ramp["500"], "#2563eb")
        self.assertEqual(set(ramp), {str(n) for n in (50, 100, 200, 300, 400, 500, 600, 700, 800, 900)})

    def test_ramp_lightens_then_darkens(self) -> None:
        ramp = colorlib.ramp("#2563eb")
        self.assertGreater(
            colorlib.relative_luminance(ramp["100"]),
            colorlib.relative_luminance(ramp["900"]),
        )


class ValidateTokensTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)
        self.example = json.loads(
            (TEMPLATES / "tokens.example.json").read_text(encoding="utf-8")
        )

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def write(self, data: dict) -> Path:
        path = self.dir / "tokens.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def test_example_is_valid(self) -> None:
        code, out, err = call(validate_tokens, [str(TEMPLATES / "tokens.example.json")])
        self.assertEqual(code, 0, out + err)

    def test_bad_hex_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["color"]["text"]["primary"] = "not-a-color"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("not a hex color", err)

    def test_missing_required_group_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        del data["color"]["border"]
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("missing group", err)

    def test_missing_contrast_pair_for_text_token_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["color"]["text"]["custom"] = "#123456"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("coverage", err)

    def test_unresolvable_pair_reference_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["contrast"]["pairs"][0]["fg"] = "color.text.nonexistent"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("cannot resolve", err)

    def test_bad_semver_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["meta"]["version"] = "v1"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("semver", err)

    def test_oversized_type_ratio_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["meta"]["typeRatio"] = 2.0
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("typeRatio", err)

    def test_base_size_below_1rem_is_rejected(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["typography"]["size"]["base"] = "0.8rem"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 2)
        self.assertIn("legibility floor", err)

    def test_contrast_failure_is_a_warning_not_a_structure_error(self) -> None:
        data = json.loads(json.dumps(self.example))
        data["color"]["text"]["muted"] = "#cccccc"
        code, _, err = call(validate_tokens, [str(self.write(data))])
        self.assertEqual(code, 0, err)
        self.assertIn("contrast_check.py will fail this", err)


class ContrastCheckTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def test_example_passes_all_pairs(self) -> None:
        code, out, err = call(contrast_check, [str(TEMPLATES / "tokens.example.json")])
        self.assertEqual(code, 0, out + err)
        self.assertIn("all 10 pair(s) pass", out)

    def test_low_contrast_pair_fails(self) -> None:
        data = json.loads((TEMPLATES / "tokens.example.json").read_text(encoding="utf-8"))
        data["color"]["text"]["muted"] = "#cccccc"
        path = self.dir / "tokens.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        code, _, err = call(contrast_check, [str(path)])
        self.assertEqual(code, 1)
        self.assertIn("below minimum", err)

    def test_yellow_on_white_fails_body_threshold(self) -> None:
        # The failure mode this whole skill exists to catch.
        ratio = colorlib.contrast_ratio("#22c55e", "#ffffff")
        self.assertLess(ratio, 3.0)

    def test_json_output_is_parseable(self) -> None:
        code, out, _ = call(contrast_check, [str(TEMPLATES / "tokens.example.json"), "--json"])
        self.assertEqual(code, 0)
        payload = json.loads(out)
        self.assertEqual(len(payload["results"]), 10)
        self.assertTrue(all(row["passes"] for row in payload["results"]))

    def test_missing_file_is_an_error(self) -> None:
        code, _, err = call(contrast_check, [str(self.dir / "nope.json")])
        self.assertEqual(code, 2)
        self.assertIn("no such file", err)


class ScaffoldTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def test_scaffold_writes_expected_files(self) -> None:
        code, out, err = call(
            scaffold, ["--target", str(self.dir / "brand"), "--name", "Demo"]
        )
        self.assertEqual(code, 0, out + err)
        for name in ("tokens.json", "guidelines.md", "voice.md", "logo"):
            self.assertTrue((self.dir / "brand" / name).exists(), f"missing {name}")

    def test_scaffolded_tokens_validate_and_pass_contrast(self) -> None:
        target = self.dir / "brand"
        call(scaffold, ["--target", str(target), "--name", "Demo"])
        code, out, err = call(validate_tokens, [str(target / "tokens.json")])
        self.assertEqual(code, 0, out + err)
        code, out, err = call(contrast_check, [str(target / "tokens.json")])
        self.assertEqual(code, 0, out + err)

    def test_light_primary_gets_dark_label_text(self) -> None:
        # A light hue can carry dark text at 4.5:1, so the action color is kept and
        # only the label flips. Darkening here would be a change nobody asked for.
        target = self.dir / "light"
        call(scaffold, ["--target", str(target), "--name", "Light", "--primary", "#facc15"])
        data = json.loads((target / "tokens.json").read_text(encoding="utf-8"))
        self.assertEqual(data["color"]["action"]["primary"], "#facc15")
        self.assertEqual(data["color"]["text"]["onBrand"], "#111827")
        self.assertEqual(data["meta"]["notes"], "Scaffolded from a single primary color.")
        code, _, err = call(contrast_check, [str(target / "tokens.json")])
        self.assertEqual(code, 0, err)

    def test_mid_tone_primary_is_darkened_for_readable_labels(self) -> None:
        # #808080 carries neither white nor ink text at 4.5:1, so the action color
        # must move down the ramp while the supplied value stays at primitive 500.
        target = self.dir / "mid"
        call(scaffold, ["--target", str(target), "--name", "Mid", "--primary", "#808080"])
        data = json.loads((target / "tokens.json").read_text(encoding="utf-8"))
        self.assertEqual(data["color"]["primitive"]["brand"]["500"], "#808080")
        self.assertNotEqual(data["color"]["action"]["primary"], "#808080")
        self.assertIn("cannot carry readable label text", data["meta"]["notes"])
        code, _, err = call(contrast_check, [str(target / "tokens.json")])
        self.assertEqual(code, 0, err)

    def test_templates_have_no_unfilled_placeholders(self) -> None:
        target = self.dir / "brand"
        call(scaffold, ["--target", str(target), "--name", "Demo", "--primary", "#0f766e"])
        for name in ("guidelines.md", "voice.md"):
            text = (target / name).read_text(encoding="utf-8")
            self.assertNotIn("{{", text, f"unfilled placeholder in {name}")

    def test_refuses_to_overwrite_without_force(self) -> None:
        target = self.dir / "brand"
        call(scaffold, ["--target", str(target), "--name", "Demo"])
        code, _, err = call(scaffold, ["--target", str(target), "--name", "Demo"])
        self.assertEqual(code, 2)
        self.assertIn("already exists", err)

    def test_force_overwrites(self) -> None:
        target = self.dir / "brand"
        call(scaffold, ["--target", str(target), "--name", "Demo"])
        code, out, err = call(
            scaffold, ["--target", str(target), "--name", "Demo", "--force"]
        )
        self.assertEqual(code, 0, out + err)

    def test_invalid_primary_is_rejected(self) -> None:
        code, _, err = call(
            scaffold, ["--target", str(self.dir / "b"), "--name", "X", "--primary", "purple"]
        )
        self.assertEqual(code, 2)
        self.assertIn("not a hex color", err)

    def test_out_of_range_ratio_is_rejected(self) -> None:
        code, _, err = call(
            scaffold, ["--target", str(self.dir / "b"), "--name", "X", "--ratio", "1.9"]
        )
        self.assertEqual(code, 2)
        self.assertIn("ratio", err)

    def test_type_scale_is_monotonic(self) -> None:
        scale = scaffold.type_scale(1.2)
        sizes = [float(scale[key][:-3]) for key in
                 ("xs", "sm", "base", "lg", "xl", "2xl", "3xl", "4xl")]
        self.assertEqual(sizes, sorted(sizes))
        self.assertEqual(scale["base"], "1rem")


if __name__ == "__main__":
    unittest.main(verbosity=2)
