#!/usr/bin/env python3
"""Package the skills repository into a WorkBuddy plugin tree.

The plugin is a **build artifact**, not a copy. Three things differ from the repository:

1. `standards/` and the shipped `docs/` are copied in, because skills cite them.
2. Citations are rewritten to depth-relative form (`../../standards/...`) with the
   correct number of `../` for each citing file, so they resolve from wherever that
   file sits inside the package. The repository keeps the bare identifier form
   (`standards/x.md`) because that is depth-invariant and readable; the package needs
   literal paths because it is consumed by tools that just open files.
3. Tests are not shipped — they reference repository-relative fixtures.

The rewrite is verified, not assumed: every citation in the finished tree is resolved
from its own file's directory, and the build fails if any misses.

Usage:
    python3 tools/aiskill/package_plugin.py --target <plugin-dir>
    python3 tools/aiskill/package_plugin.py --target <plugin-dir> --check-only

Exit codes: 0 ok, 1 dangling citation after packaging, 2 bad input.
"""

from __future__ import annotations

import argparse
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKILLS = ROOT / "skills"
STANDARDS = ROOT / "standards"
DOCS = ROOT / "docs"

SHIPPED_DOCS = ("skill-boundaries.md", "usage-examples.md", "platform-findings.md")
TOOLS = ROOT / "tools"
PLUGIN_TEMPLATE = TOOLS / "aiskill" / "assets" / "plugin.template.json"
SKIP_DIRS = {"__pycache__", ".pytest_cache"}
SKIP_SUFFIXES = {".pyc", ".pyo"}

# Two bases need rewriting, because the package is consumed by tools that just open
# files and those tools resolve against the citing file's directory only.
#
#   BUNDLE_CITATION  standards/x.md, docs/x.md   -> prefix back to the package root
#   SKILL_CITATION   tests/x.py, scripts/x.py,
#                    templates/x.md, references/x.md -> prefix back to the skill root
#
# Both are already-relative-safe: a path starting with `../` never matches, so the
# rewrite is idempotent and re-running it changes nothing.
BUNDLE_CITATION = re.compile(r"`((?:standards|docs)/[A-Za-z0-9._/-]+\.(?:md|json))`")
SKILL_CITATION = re.compile(
    r"`((?:templates|tests|scripts|references)/[A-Za-z0-9._/-]+\.(?:md|py|sh|json))`")


def skill_root_of(md: Path) -> Path | None:
    """Nearest ancestor directory containing SKILL.md, or None if outside a skill."""
    for parent in md.parents:
        if (parent / "SKILL.md").is_file():
            return parent
    return None


def copy_tree(src: Path, dst: Path, skip_tests: bool = False) -> int:
    """Copy a tree. `skip_tests` drops tests/ — used for the toolchain, whose tests
    are repository-only, while skill tests ship because references cite them as the
    evidence behind load-bearing claims."""
    if dst.exists():
        shutil.rmtree(dst)
    patterns = list(SKIP_DIRS) + [f"*{s}" for s in SKIP_SUFFIXES]
    if skip_tests:
        patterns.append("tests")
    shutil.copytree(src, dst, ignore=shutil.ignore_patterns(*patterns))
    return sum(1 for _ in dst.rglob("*") if _.is_file())


def depth_prefix(file_path: Path, root: Path) -> str:
    """Relative path from the file's directory back to the package root."""
    rel = file_path.parent.resolve().relative_to(root.resolve())
    return "../" * len(rel.parts)


def rewrite_citations(root: Path, write: bool = True,
                      subdirs: list[Path] | None = None) -> tuple[int, list[str]]:
    """Rewrite bundle-root citations to depth-relative ones under `root`.

    `root` is the base that depth is measured against. `subdirs` limits which trees
    are touched — necessary when `root` is a platform directory that also holds
    unrelated files (a harness home dir), where walking everything would rewrite
    files this project does not own.

    Returns (files changed, dangling citations). When `write` is False nothing is
    modified — `--check-only` has to be a pure read or it is not a check.
    """
    changed = 0
    dangling: list[str] = []
    trees = subdirs if subdirs is not None else [root]
    for tree in trees:
        if not tree.is_dir():
            continue
        for md in sorted(tree.rglob("*.md")):
            if md.name == "CHANGELOG.md":
                continue  # historical prose; its citations describe past layouts
            text = md.read_text(encoding="utf-8")
            bundle_prefix = depth_prefix(md, root)
            sk_root = skill_root_of(md)
            skill_prefix = depth_prefix(md, sk_root) if sk_root else None

            def repl(match: re.Match, prefix: str = bundle_prefix) -> str:
                return "`" + prefix + match.group(1) + "`"

            new = BUNDLE_CITATION.sub(repl, text)
            if skill_prefix is not None:
                def repl_skill(match: re.Match, prefix: str = skill_prefix) -> str:
                    return "`" + prefix + match.group(1) + "`"
                new = SKILL_CITATION.sub(repl_skill, new)

            if new != text:
                changed += 1
                if write:
                    md.write_text(new, encoding="utf-8")

            for cited in BUNDLE_CITATION.findall(new) + SKILL_CITATION.findall(new):
                if not (md.parent / cited).resolve().exists():
                    dangling.append(f"{md.relative_to(root)}: {cited}")
    return changed, dangling


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Package skills into a plugin tree.")
    parser.add_argument("--target", required=True, help="plugin directory")
    parser.add_argument("--check-only", action="store_true",
                        help="verify the existing tree without copying or writing")
    args = parser.parse_args(argv)

    target = Path(args.target).resolve()
    if not target.is_dir():
        print(f"error: no plugin directory at {target}", file=sys.stderr)
        return 2
    # A real build creates the manifest, so an empty target is legitimate — that is
    # what "one command builds a plugin" has to mean. Only --check-only verifies a
    # tree that already exists, and only there is a missing manifest an error.
    if args.check_only and not (target / ".codebuddy-plugin" / "plugin.json").is_file():
        print(f"error: {target} has no .codebuddy-plugin/plugin.json "
              "(--check-only verifies an existing build; drop the flag to create one)",
              file=sys.stderr)
        return 2

    if not SKILLS.is_dir():
        print(f"error: no skills/ at {SKILLS} (bad ROOT resolution)", file=sys.stderr)
        return 2

    if args.check_only:
        changed, dangling = rewrite_citations(target, write=False)
        print(f"would rewrite citations in {changed} file(s) (check-only, nothing written)")
    else:
        skills_dst = target / "skills"
        if skills_dst.exists():
            shutil.rmtree(skills_dst)
        skills_dst.mkdir(parents=True)

        names = sorted(p.name for p in SKILLS.iterdir() if p.is_dir())
        for name in names:
            copy_tree(SKILLS / name, skills_dst / name)
        print(f"copied {len(names)} skill(s)")

        print(f"copied standards/ ({copy_tree(STANDARDS, target / 'standards')} file(s))")

        # The plugin declares a CLI, so the CLI itself has to ship. Leaving this out
        # is how the packaged `aiskill` ended up older than the repo it came from.
        print(f"copied tools/ ({copy_tree(TOOLS, target / 'tools', skip_tests=True)} file(s))")

        docs_dst = target / "docs"
        docs_dst.mkdir(parents=True, exist_ok=True)
        shipped = 0
        for name in SHIPPED_DOCS:
            src = DOCS / name
            if src.is_file():
                shutil.copy2(src, docs_dst / name)
                shipped += 1
        print(f"copied {shipped} doc(s)")

        # Generate the plugin manifest rather than hand-maintaining a copy in the
        # harness directory.
        #
        # Two fields must NOT be written here, and getting this wrong is silent:
        # `skills` and `category` are rejected by the client's own validator
        # (`plugin_common.MANIFEST_KEYS`). The harness discovers skills by walking
        # `skills/` itself, so declaring them is not just redundant, it makes the
        # whole package uninstallable — which is why the app kept showing the
        # pre-update skill set instead of this one.
        import json
        manifest = json.loads(PLUGIN_TEMPLATE.read_text(encoding="utf-8"))
        manifest["name"] = target.name  # the client requires name == directory name
        manifest_path = target / ".codebuddy-plugin" / "plugin.json"
        manifest_path.parent.mkdir(parents=True, exist_ok=True)
        manifest_path.write_text(
            json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"wrote plugin.json ({len(names)} skill(s) discoverable under skills/)")

        # The icon lives at a fixed path; the client shows it in the plugin market.
        icon_src = TOOLS / "aiskill" / "assets" / "icon.svg"
        if icon_src.is_file():
            icon_dst = target / "ai.workbuddy" / "assets" / "icon.svg"
            icon_dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(icon_src, icon_dst)
            print("wrote ai.workbuddy/assets/icon.svg")

        changed, dangling = rewrite_citations(target, write=True)
        print(f"rewrote citations in {changed} file(s)")

    if dangling:
        print(f"\n{len(dangling)} dangling citation(s):", file=sys.stderr)
        for item in dangling[:20]:
            print(f"  {item}", file=sys.stderr)
        if len(dangling) > 20:
            print(f"  ... and {len(dangling) - 20} more", file=sys.stderr)
        return 1

    print("every citation resolves inside the package")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
