#!/usr/bin/env python3
"""Plugin package tests: the artifact must be installable, not merely well-intentioned.

This file exists because 1.2.0 shipped correct content inside a package the client
refused to install. `plugin.json` declared top-level `skills` and `category`; the
client's validator allows only a fixed key set, so the whole plugin was rejected,
the app never installed it, and it kept serving the previous skill set from disk.
Nothing failed loudly. The update simply appeared to do nothing.

The trap is that declaring `skills` looks helpful. It is not: the client discovers
skills by walking `skills/`. Writing the field is redundant at best and fatal at
worst, and it was fatal.

So these tests check the built artifact rather than the template, because the
template was never the thing that shipped:

  1. The build produces a manifest whose keys are a subset of what the client allows.
  2. `name` equals the directory name — the client requires it, and a rename would
     otherwise yield a package that validates as JSON and still refuses to install.
  3. The icon exists at its fixed path, since a missing icon means a blank tile.
  4. The template itself stays clean, so the failure cannot be reintroduced upstream.

Run: python3 tools/aiskill/tests/test_plugin_package.py
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE.parent
ROOT = TOOL.parent.parent
PACKAGER = TOOL / "package_plugin.py"
TEMPLATE = TOOL / "assets" / "plugin.template.json"
ICON = TOOL / "assets" / "icon.svg"

# Mirrors plugin_common.MANIFEST_KEYS. Kept as a literal on purpose: importing the
# client's module would make this test pass by definition, including on the day the
# client tightens the schema and our package stops installing.
ALLOWED_MANIFEST_KEYS = {
    "$schema", "name", "version", "description", "author", "homepage",
    "repository", "license", "keywords", "extensions",
}
FORBIDDEN = {"skills", "category"}


class TemplateStaysCleanTest(unittest.TestCase):
    """The template is the source; a bad field here propagates to every build."""

    def setUp(self):
        self.template = json.loads(TEMPLATE.read_text(encoding="utf-8"))

    def test_template_declares_no_skills_or_category(self):
        present = FORBIDDEN & set(self.template)
        self.assertFalse(
            present,
            f"template declares {sorted(present)}; the client rejects these and the "
            "package becomes uninstallable. Skills are discovered by walking skills/.",
        )

    def test_template_has_no_unknown_top_level_keys(self):
        extra = set(self.template) - ALLOWED_MANIFEST_KEYS
        self.assertFalse(extra, f"template has keys the client does not allow: {sorted(extra)}")

    def test_template_name_is_the_plugin_name(self):
        self.assertEqual(self.template["name"], "lucid-skills")

    def test_template_version_is_semver(self):
        version = self.template["version"]
        parts = version.split(".")
        self.assertEqual(len(parts), 3, f"version {version!r} is not major.minor.patch")

    def test_display_name_is_localized(self):
        display = self.template["extensions"]["ai.workbuddy"]["display"]
        self.assertTrue(display["displayName"].get("zh"))
        self.assertTrue(display["displayName"].get("en"))


class BuiltPackageIsInstallableTest(unittest.TestCase):
    """Build for real into a temp dir and inspect what came out."""

    @classmethod
    def setUpClass(cls):
        cls._tmp = tempfile.TemporaryDirectory()
        # The client requires name == directory name, so the build dir must be
        # called lucid-skills for this to be a faithful test.
        cls.target = Path(cls._tmp.name) / "lucid-skills"
        cls.target.mkdir()
        result = subprocess.run(
            [sys.executable, str(PACKAGER), "--target", str(cls.target)],
            cwd=str(ROOT), capture_output=True, text=True,
        )
        cls.build = result
        cls.manifest_path = cls.target / ".codebuddy-plugin" / "plugin.json"
        cls.manifest = (
            json.loads(cls.manifest_path.read_text(encoding="utf-8"))
            if cls.manifest_path.is_file() else None
        )

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def test_build_succeeds(self):
        self.assertEqual(
            self.build.returncode, 0,
            f"packaging failed:\n{self.build.stdout}\n{self.build.stderr}",
        )

    def test_manifest_is_written(self):
        self.assertIsNotNone(self.manifest, "no plugin.json produced")

    def test_built_manifest_declares_no_skills_or_category(self):
        present = FORBIDDEN & set(self.manifest)
        self.assertFalse(
            present,
            f"built manifest declares {sorted(present)} — this is the 1.2.0 bug: the "
            "client rejects the package and the app keeps serving the old skill set.",
        )

    def test_built_manifest_uses_only_allowed_keys(self):
        extra = set(self.manifest) - ALLOWED_MANIFEST_KEYS
        self.assertFalse(extra, f"built manifest has disallowed keys: {sorted(extra)}")

    def test_built_name_matches_directory_name(self):
        self.assertEqual(
            self.manifest["name"], self.target.name,
            "the client requires plugin.json name to equal the plugin directory name",
        )

    def test_built_version_matches_template(self):
        template = json.loads(TEMPLATE.read_text(encoding="utf-8"))
        self.assertEqual(self.manifest["version"], template["version"])

    def test_icon_is_shipped(self):
        icon = self.target / "ai.workbuddy" / "assets" / "icon.svg"
        self.assertTrue(icon.is_file(), "no icon at ai.workbuddy/assets/icon.svg")
        text = icon.read_text(encoding="utf-8")
        self.assertIn("<svg", text)
        self.assertIn("viewBox", text)

    def test_every_skill_directory_is_present(self):
        built = {p.name for p in (self.target / "skills").iterdir() if p.is_dir()}
        source = {p.name for p in (ROOT / "skills").iterdir() if p.is_dir()}
        self.assertEqual(built, source, "the package does not match the source skill set")


class IconAssetTest(unittest.TestCase):
    def test_icon_exists_in_the_repo(self):
        self.assertTrue(ICON.is_file(), "tools/aiskill/assets/icon.svg is missing")

    def test_icon_is_self_contained(self):
        text = ICON.read_text(encoding="utf-8")
        self.assertIn("<svg", text)
        self.assertNotIn("xlink:href", text, "keep the icon free of external references")
        self.assertNotIn("http://", text.replace('xmlns="http://www.w3.org/2000/svg"', ""))


if __name__ == "__main__":
    unittest.main(verbosity=2)
