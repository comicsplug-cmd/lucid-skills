#!/usr/bin/env python3
"""Package the skills repository into a WorkBuddy plugin tree.

The plugin is a **build artifact**, not a copy. Two things differ from the repository:

1. `standards/` and `docs/` are shipped inside the plugin, because skills cite them and a
   citation that resolves in the repository would dangle in the plugin.
2. Citations are rewritten to depth-relative form (`../../standards/...`) so they resolve from
   any skill's location inside the package.

Test suites are not shipped: they reference repository-relative fixtures and are development
artifacts.

Usage:
    python scripts/package_plugin.py --target <plugin-dir>
    python scripts/package_plugin.py --target <plugin-dir> --check-only

Exit codes: 0 ok, 1 dangling citation after packaging, 2 bad input.
"""

from __future__ import annotations

import argparse
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "skills"
STANDARDS = ROOT / "standards"
DOCS = ROOT / "docs"

SHIPPED_DOCS = ("skill-boundaries.md", "usage-examples.md", "platform-findings.md")
SKIP_DIRS = {"__pycache__", "tests", ".pytest_cache"}
SKIP_SUFFIXES = {".pyc", ".pyo"}

CITATION = re.compile(r"`((?:\.\./)*(?:standards|docs)/[A-Za-z0-9._/-]+\.md)`")


def copy_tree(src: Path, dst: Path) -> int:
    if dst.exists():
        shutil.rmtree(dst)
    shutil.copytree(
        src,
        dst,
        ignore=shutil.ignore_patterns(*SKIP_DIRS, *[f"*{s}" for s in SKIP_SUFFIXES]),
    )
    return sum(1 for _ in dst.rglob("*") if _.is_file())


def depth_prefix(file_path: Path, root: Path) -> str:
    """Relative path from the file's directory back to the plugin root."""
    rel = file_path.parent.resolve().relative_to(root.resolve())
    return "../" * len(rel.parts)


def rewrite_citations(root: Path) -> tuple[int, list[str]]:
    changed = 0
    dangling: list[str] = []
    for md in root.rglob("*.md"):
        text = md.read_text(encoding="utf-8")
        prefix = depth_prefix(md, root)

        def repl(match: re.Match) -> str:
            cited = match.group(1)
            if cited.startswith("../"):
                return match.group(0)
            return "`" + prefix + cited + "`"

        new = CITATION.sub(repl, text)
        if new != text:
            md.write_text(new, encoding="utf-8")
            changed += 1

        for cited in CITATION.findall(new):
            if not (md.parent / cited).resolve().exists():
                dangling.append(f"{md.relative_to(root)}: {cited}")
    return changed, dangling


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Package skills into a plugin tree.")
    parser.add_argument("--target", required=True, help="plugin directory")
    parser.add_argument("--check-only", action="store_true", help="verify without copying")
    args = parser.parse_args(argv)

    target = Path(args.target).resolve()
    if not target.is_dir():
        print(f"error: no plugin directory at {target}", file=sys.stderr)
        return 2
    if not (target / ".codebuddy-plugin" / "plugin.json").is_file():
        print(f"error: {target} has no .codebuddy-plugin/plugin.json", file=sys.stderr)
        return 2

    if not args.check_only:
        skills_dst = target / "skills"
        if skills_dst.exists():
            shutil.rmtree(skills_dst)
        skills_dst.mkdir(parents=True)

        names = sorted(p.name for p in SKILLS.iterdir() if p.is_dir())
        for name in names:
            copy_tree(SKILLS / name, skills_dst / name)
        print(f"copied {len(names)} skill(s)")

        print(f"copied standards/ ({copy_tree(STANDARDS, target / 'standards')} file(s))")

        docs_dst = target / "docs"
        docs_dst.mkdir(parents=True, exist_ok=True)
        for name in SHIPPED_DOCS:
            src = DOCS / name
            if src.is_file():
                shutil.copy2(src, docs_dst / name)
        print(f"copied {len(SHIPPED_DOCS)} doc(s)")

    changed, dangling = rewrite_citations(target)
    print(f"rewrote citations in {changed} file(s)")

    if dangling:
        print(f"\n{len(dangling)} dangling citation(s):", file=sys.stderr)
        for item in dangling[:20]:
            print(f"  {item}", file=sys.stderr)
        return 1

    print("every citation resolves inside the package")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
