#!/usr/bin/env python3
"""Generate metadata.yaml and CHANGELOG.md for skills that lack them.

Single source of truth: `registry.yaml` (identity and relationships) plus each skill's
`SKILL.md` frontmatter (version, budget) plus the filesystem (references, scripts, tests).

Existing metadata.yaml files are never overwritten — a hand-written file with real
`sources` entries is worth more than a generated one.

Usage:
    python scripts/gen_metadata.py            # fill in what is missing
    python scripts/gen_metadata.py --dry-run  # report only
    python scripts/gen_metadata.py --force    # overwrite (destructive; rarely wanted)
"""

from __future__ import annotations

import argparse
import re
import sys
from datetime import date
from pathlib import Path

import yaml

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "skills"
REGISTRY = ROOT / "registry.yaml"

REF_ROW = re.compile(r"`((?:references/)?[A-Za-z0-9._/-]+\.md)`")
TOKENS = re.compile(r"\|\s*(\d{2,5})\s*\|?\s*$")


def read_frontmatter(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    if not text.startswith("---"):
        return {}
    end = text.find("\n---", 3)
    if end == -1:
        return {}
    block = text[3:end]
    try:
        data = yaml.safe_load(block) or {}
    except yaml.YAMLError as exc:
        print(f"warning: {path}: unreadable frontmatter: {exc}", file=sys.stderr)
        return {}
    return data if isinstance(data, dict) else {}


def read_references(skill_dir: Path) -> list[dict]:
    """Parse references/index.md. Accepts both `foo.md` and `references/foo.md` rows."""
    index = skill_dir / "references" / "index.md"
    if not index.is_file():
        return []
    rows: list[dict] = []
    seen: set[str] = set()
    for line in index.read_text(encoding="utf-8").splitlines():
        match = REF_ROW.search(line)
        if not match:
            continue
        raw = match.group(1)
        path = raw if raw.startswith("references/") else f"references/{raw}"
        if path in seen or not (skill_dir / path).is_file():
            continue
        seen.add(path)
        tokens_match = TOKENS.search(line.rstrip())
        tokens = int(tokens_match.group(1)) if tokens_match else 0
        rows.append({"path": path, "tokens": tokens})
    return rows


def list_files(directory: Path, suffix: str = "*.py") -> list[str]:
    if not directory.is_dir():
        return []
    return sorted(
        f"{directory.name}/{item.name}" for item in directory.glob(suffix) if item.is_file()
    )


def build_metadata(entry: dict, skill_dir: Path, front: dict, referenced_by: list[str]) -> dict:
    references = read_references(skill_dir)
    scripts = list_files(skill_dir / "scripts")
    tests = list_files(skill_dir / "tests")
    data = {
        "id": entry["name"],
        "name": entry["name"],
        "display_name": front.get("display_name", entry["name"]),
        "version": front.get("version", "0.1.0"),
        "family": entry.get("family", front.get("family", "engineering")),
        "platforms": front.get("platforms", ["all"]),
        "depends_on": entry.get("requires", []) or [],
        "referenced_by": referenced_by,
        "token_budget": front.get("token_budget", 2000),
        "last_verified": front.get("last_verified", str(date.today())),
        "update_status": "active",
        "generated": True,
        "sources": [
            {
                "type": "internal",
                "description": "Repository standards and templates",
                "path": "standards/, templates/",
                "license": "MIT",
                "last_checked": str(date.today()),
            }
        ],
        "references": references,
        "scripts": [
            {"path": path, "language": "python", "purpose": "see module docstring"}
            for path in scripts
        ],
        "tests": [
            {"path": path, "command": f"python {path}"} for path in tests
        ],
        "maintenance": {
            "mechanism": "Re-verify citations and re-run tests when a cited standard or the "
            "platform contract changes.",
            "triggers": [
                "a cited standard changes",
                "a reference file is added or removed",
                "the platform contract in docs/platform-findings.md changes",
            ],
        },
    }
    if entry.get("mandatory"):
        data["mandatory"] = True
    return data


def build_changelog(entry: dict, skill_dir: Path, front: dict, metadata: dict) -> str:
    references = metadata["references"]
    total_tokens = sum(item["tokens"] for item in references)
    lines = [
        f"# Changelog — {entry['name']}",
        "",
        f"## [{front.get('version', '0.1.0')}] — {date.today().isoformat()}",
        "",
        "### Added",
        "",
        f"- `SKILL.md` ({front.get('display_name', entry['name'])}) — "
        f"{len(front.get('description', ''))} character description, "
        f"budget {front.get('token_budget', 2000)} tokens.",
        f"- {len(references)} reference file(s), ~{total_tokens} tokens total, lazy-loaded via "
        "`references/index.md`.",
    ]
    for script in metadata["scripts"]:
        lines.append(f"- `{script['path']}` — {script['purpose']}.")
    for test in metadata["tests"]:
        lines.append(f"- `{test['path']}` — run with `{test['command']}`.")
    lines += [
        "",
        "### Notes",
        "",
        f"- Scope boundaries and precedence are declared in `SKILL.md`; the seam rules are recorded "
        f"in `docs/skill-boundaries.md`.",
        f"- Registered in `registry.yaml` under the `{metadata['family']}` family.",
        "",
    ]
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Generate missing skill metadata.")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--force", action="store_true")
    args = parser.parse_args(argv)

    if not REGISTRY.is_file():
        print(f"error: no registry at {REGISTRY}", file=sys.stderr)
        return 2
    registry = yaml.safe_load(REGISTRY.read_text(encoding="utf-8"))
    entries = registry.get("skills", [])

    # Reverse index: who points at this skill, via requires or defers_to.
    referenced_by: dict[str, list[str]] = {entry["name"]: [] for entry in entries}
    for entry in entries:
        for target in (entry.get("requires") or []) + (entry.get("defers_to") or []):
            if target in referenced_by and target != entry["name"]:
                referenced_by[target].append(entry["name"])
    for names in referenced_by.values():
        names.sort()

    written = 0
    for entry in entries:
        name = entry["name"]
        skill_dir = SKILLS / name
        if not skill_dir.is_dir():
            print(f"warning: {name} is registered but {skill_dir} does not exist", file=sys.stderr)
            continue
        front = read_frontmatter(skill_dir / "SKILL.md")
        metadata_path = skill_dir / "metadata.yaml"
        changelog_path = skill_dir / "CHANGELOG.md"

        existing: dict = {}
        if metadata_path.is_file():
            try:
                existing = yaml.safe_load(metadata_path.read_text(encoding="utf-8")) or {}
            except yaml.YAMLError:
                existing = {}
        hand_written = metadata_path.is_file() and not existing.get("generated")

        if (not metadata_path.exists() or args.force) and not hand_written:
            metadata = build_metadata(entry, skill_dir, front, referenced_by[name])
            if args.dry_run:
                print(f"would write {metadata_path.relative_to(ROOT)}")
            else:
                metadata_path.write_text(
                    yaml.safe_dump(metadata, sort_keys=False, allow_unicode=True),
                    encoding="utf-8",
                )
                written += 1
        else:
            if hand_written:
                print(f"kept hand-written {metadata_path.relative_to(ROOT)}")
            metadata = existing

        if (not changelog_path.exists() or args.force) and not hand_written:
            text = build_changelog(entry, skill_dir, front, metadata)
            if args.dry_run:
                print(f"would write {changelog_path.relative_to(ROOT)}")
            else:
                changelog_path.write_text(text, encoding="utf-8")
                written += 1

    print(f"{written} file(s) written" if not args.dry_run else "dry run complete")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
