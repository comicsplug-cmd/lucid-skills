#!/usr/bin/env python3
"""Structural validation for the skills repository.

Checks the system-level requirements that a human reviewer would otherwise have to hold in
their head:

  1. registry <-> filesystem agreement (every skill registered, every directory registered)
  2. identity: directory name == frontmatter name == id
  3. frontmatter completeness
  4. SKILL.md token budget
  5. required sections present and in canonical order
  6. relative links resolve
  7. reference index completeness in both directions
  8. metadata.yaml shape and agreement with the filesystem
  9. CHANGELOG.md present
 10. no verbatim paragraph duplicated across SKILL.md files
 11. scripts compile and respond to --help
 12. no cross-skill reference file is shared (each skill is self-contained)

Usage:
    python tests/validate_system.py
    python tests/validate_system.py --verbose
    python tests/validate_system.py --json

Exit codes: 0 all checks pass, 1 at least one failure, 2 the repository cannot be read.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

try:
    import yaml
except ImportError:  # pragma: no cover
    print("error: PyYAML is required (pip install pyyaml)", file=sys.stderr)
    raise SystemExit(2)

ROOT = Path(__file__).resolve().parent.parent
SKILLS = ROOT / "skills"
REGISTRY = ROOT / "registry.yaml"

CANONICAL_SECTIONS = [
    "Purpose",
    "When to Activate",
    "When NOT to Activate",
    "Scope",
    "Areas of Expertise",
    "Subdomains Covered",
    "Required Workflows",
    "Engineering Standards",
    "Limitations",
    "Reference Index",
    "Verification of Current Info",
    "Interaction with Other Skills",
    "Precedence",
]

REQUIRED_FRONTMATTER = [
    "id",
    "name",
    "display_name",
    "description",
    "version",
    "family",
    "platforms",
    "token_budget",
    "last_verified",
    "update_status",
]

REQUIRED_METADATA = [
    "id",
    "name",
    "version",
    "family",
    "token_budget",
    "last_verified",
    "references",
    "maintenance",
]

LINK_RE = re.compile(r"(?<!\!)\[[^\]]*\]\(([^)]+)\)")
H2_RE = re.compile(r"^##\s+(.+?)\s*$", re.MULTILINE)
CODE_FENCE_RE = re.compile(r"```.*?```", re.DOTALL)

# Inline code paths that are meant to be real repository paths. Anything else in
# backticks (e.g. `src/auth/login.rs`) is illustrative and is not checked.
REPO_ROOTS = ("docs/", "standards/", "skills/", "tests/", "scripts/", "templates/")
SKILL_RELATIVE_ROOTS = ("references/", "scripts/", "templates/")
CODE_PATH_RE = re.compile(r"`([A-Za-z0-9._/-]+\.(?:md|py|json|ya?ml|html|txt))`")

SKIP_LINK_PREFIXES = ("http://", "https://", "mailto:", "#", "tel:")


class Result:
    def __init__(self, name: str) -> None:
        self.name = name
        self.failures: list[str] = []
        self.notes: list[str] = []

    def fail(self, message: str) -> None:
        self.failures.append(message)

    def note(self, message: str) -> None:
        self.notes.append(message)

    @property
    def ok(self) -> bool:
        return not self.failures


def estimate_tokens(text: str) -> int:
    """Conservative estimate: the larger of chars/4 and words*1.33."""
    words = len(re.findall(r"\S+", text))
    return max(round(len(text) / 4), round(words * 1.33))


def split_frontmatter(text: str) -> tuple[dict, str]:
    if not text.startswith("---"):
        return {}, text
    end = text.find("\n---", 3)
    if end == -1:
        return {}, text
    try:
        data = yaml.safe_load(text[3:end]) or {}
    except yaml.YAMLError:
        return {}, text
    return (data if isinstance(data, dict) else {}), text[end + 4 :]


def load_registry() -> dict:
    if not REGISTRY.is_file():
        print(f"error: no registry at {REGISTRY}", file=sys.stderr)
        raise SystemExit(2)
    data = yaml.safe_load(REGISTRY.read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        print("error: registry root must be a mapping", file=sys.stderr)
        raise SystemExit(2)
    return data


def skill_dirs() -> list[Path]:
    return sorted(p for p in SKILLS.iterdir() if p.is_dir() and (p / "SKILL.md").is_file())


def check_registry(registry: dict, dirs: list[Path]) -> Result:
    result = Result("registry <-> filesystem")
    entries = registry.get("skills") or []
    registered = {entry["name"]: entry for entry in entries}
    on_disk = {d.name for d in dirs}

    for name in sorted(registered.keys() - on_disk):
        result.fail(f"{name}: registered but no skills/{name}/SKILL.md")
    for name in sorted(on_disk - registered.keys()):
        result.fail(f"{name}: directory exists but is not in registry.yaml")

    for name, entry in registered.items():
        expected = f"skills/{name}"
        if entry.get("path") != expected:
            result.fail(f"{name}: registry path {entry.get('path')!r} != {expected!r}")
        if entry.get("family") not in {"engineering", "design", "quality"}:
            result.fail(f"{name}: family {entry.get('family')!r} not in engineering|design|quality")
        if not entry.get("summary"):
            result.fail(f"{name}: registry entry has no summary")

    families = registry.get("families") or {}
    for family, members in families.items():
        for member in members:
            if member not in registered:
                result.fail(f"families.{family}: {member} is not a registered skill")
    result.note(f"{len(registered)} registered, {len(on_disk)} on disk")
    return result


def check_identity(dirs: list[Path]) -> tuple[Result, dict[str, dict]]:
    result = Result("identity and frontmatter")
    fronts: dict[str, dict] = {}
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        front, _ = split_frontmatter(text)
        fronts[skill_dir.name] = front
        if not front:
            result.fail(f"{skill_dir.name}: no parseable YAML frontmatter")
            continue
        for key in REQUIRED_FRONTMATTER:
            if key not in front or front[key] in ("", None, []):
                result.fail(f"{skill_dir.name}: frontmatter missing {key!r}")
        if front.get("name") != skill_dir.name:
            result.fail(
                f"{skill_dir.name}: frontmatter name {front.get('name')!r} != directory name"
            )
        if front.get("id") != skill_dir.name:
            result.fail(f"{skill_dir.name}: frontmatter id {front.get('id')!r} != directory name")
        if front.get("agent_created") is not True:
            result.fail(f"{skill_dir.name}: missing agent_created: true")
        description = str(front.get("description", ""))
        if len(description) < 120:
            result.fail(
                f"{skill_dir.name}: description is {len(description)} chars; "
                "it is the only always-resident text and must state what and when"
            )
        if front.get("token_budget") != 2000:
            result.fail(f"{skill_dir.name}: token_budget is {front.get('token_budget')}, expected 2000")
        if not re.fullmatch(r"\d+\.\d+\.\d+", str(front.get("version", ""))):
            result.fail(f"{skill_dir.name}: version {front.get('version')!r} is not semver")
    return result, fronts


def check_budget(dirs: list[Path]) -> Result:
    result = Result("SKILL.md token budget")
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        _, body = split_frontmatter(text)
        tokens = estimate_tokens(body)
        budget = 2000
        if tokens > budget:
            result.fail(f"{skill_dir.name}: {tokens} tokens > {budget} budget")
        else:
            result.note(f"{skill_dir.name}: {tokens}/{budget}")
    return result


def check_sections(dirs: list[Path]) -> Result:
    result = Result("required sections")
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        _, body = split_frontmatter(text)
        headings = [h.strip() for h in H2_RE.findall(body)]
        missing = [s for s in CANONICAL_SECTIONS if s not in headings]
        if missing:
            result.fail(f"{skill_dir.name}: missing sections {missing}")
            continue
        positions = [headings.index(s) for s in CANONICAL_SECTIONS]
        if positions != sorted(positions):
            result.fail(f"{skill_dir.name}: sections out of canonical order")
        extra = [h for h in headings if h not in CANONICAL_SECTIONS]
        if extra:
            result.note(f"{skill_dir.name}: extra sections {extra}")
    return result


def _resolves(start: Path, candidate: str) -> bool:
    """True if `candidate` resolves from `start` or any ancestor up to the repo root."""
    node = start
    while True:
        if (node / candidate).exists():
            return True
        if node == ROOT or node.parent == node:
            break
        node = node.parent
    return (ROOT / candidate).exists()


def check_shell_safe_spans(dirs: list[Path]) -> Result:
    """No inline code span in SKILL.md may contain a shell-special character.

    Discovered empirically (2026-12-03): the Workbuddy skill loader expands backtick
    spans in `SKILL.md` as command substitutions when it assembles the body, so a span
    such as `select!` is executed and the surrounding prose is replaced with the error
    output. The skill still loads, but its body arrives corrupted.

    Scope is `SKILL.md` only. Files under `references/` are read directly by the agent
    rather than assembled by the loader, so `$1` or `query!` there is safe and is
    deliberately left accurate.
    """
    result = Result("SKILL.md inline code is shell-safe")
    risky = re.compile(r"`([^`\n]*)`")
    for skill_dir in dirs:
        path = skill_dir / "SKILL.md"
        if not path.is_file():
            continue
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for span in risky.findall(line):
                bad = [ch for ch in ("!", "$", "\\") if ch in span]
                if bad:
                    result.fail(
                        f"{path.relative_to(ROOT)}:{number}: inline code {span!r} contains "
                        f"{bad}; the loader will execute it as a command substitution"
                    )
    return result


def check_subdomain_coverage(dirs: list[Path], strict: bool) -> Result:
    """Declared subdomains vs delivered reference units.

    A skill that lists nine subdomains and ships two reference files is promising depth it does
    not have. This check measures that gap. It reports by default and fails under
    `--strict-coverage`, so the suite stays green while the gap is being closed and becomes a gate
    once it is.
    """
    result = Result("subdomain coverage")
    total_declared = 0
    total_units = 0
    shortfalls: list[str] = []
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        _, body = split_frontmatter(text)
        match = re.search(
            r"^## Subdomains Covered\s*$(.*?)(?=^## |\Z)", body, re.MULTILINE | re.DOTALL
        )
        declared = len(re.findall(r"^- \*\*.+?\*\*", match.group(1), re.MULTILINE)) if match else 0
        units = sum(
            1 for p in (skill_dir / "references").iterdir()
            if p.is_dir() and any(p.glob("*.md"))
        )
        total_declared += declared
        total_units += units
        result.note(f"{skill_dir.name}: {declared} declared / {units} units")
        # A skill declaring four or more subdomains needs at least four loadable units.
        floor = min(4, declared)
        if units < floor:
            shortfalls.append(f"{skill_dir.name}: {units} unit(s) for {declared} declared (floor {floor})")

    ratio = (total_units / total_declared * 100) if total_declared else 0
    result.note(f"total: {total_units} units / {total_declared} declared ({ratio:.0f}%)")

    if shortfalls:
        message = (
            f"{len(shortfalls)} skill(s) below the coverage floor; "
            f"{total_units} units for {total_declared} declared subdomains ({ratio:.0f}%)"
        )
        if strict:
            for item in shortfalls:
                result.fail(item)
        else:
            result.note(message)
    return result


def check_links(dirs: list[Path]) -> Result:
    result = Result("relative links resolve")
    md_links = 0
    code_paths = 0
    for path in sorted(ROOT.rglob("*.md")):
        if any(part in {".git", "node_modules"} for part in path.parts):
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        text = CODE_FENCE_RE.sub("", text)

        for target in LINK_RE.findall(text):
            target = target.strip()
            if not target or target.startswith(SKIP_LINK_PREFIXES):
                continue
            if target.startswith("<") and target.endswith(">"):
                target = target[1:-1]
            clean = target.split("#", 1)[0].strip()
            if not clean:
                continue
            md_links += 1
            if not (path.parent / clean).resolve().exists():
                result.fail(f"{path.relative_to(ROOT)}: broken link -> {target}")

        for candidate in CODE_PATH_RE.findall(text):
            inside_skill = SKILLS in path.parents
            repo_relative = candidate.startswith(REPO_ROOTS)
            skill_relative = inside_skill and candidate.startswith(SKILL_RELATIVE_ROOTS)
            if not (repo_relative or skill_relative):
                continue
            code_paths += 1
            if not _resolves(path.parent, candidate):
                result.fail(f"{path.relative_to(ROOT)}: path does not resolve -> `{candidate}`")

    result.note(f"{md_links} markdown link(s), {code_paths} inline code path(s) checked")
    if md_links + code_paths == 0:
        result.fail("no links or code paths were checked; the check is vacuous")
    return result


def check_references(dirs: list[Path]) -> Result:
    result = Result("reference index completeness")
    for skill_dir in dirs:
        ref_dir = skill_dir / "references"
        index = ref_dir / "index.md"
        if not index.is_file():
            result.fail(f"{skill_dir.name}: no references/index.md")
            continue
        index_text = index.read_text(encoding="utf-8")
        listed: set[str] = set()
        for match in re.findall(r"`(references/[A-Za-z0-9._/-]+\.md)`", index_text):
            listed.add(match)

        on_disk = {
            str(p.relative_to(skill_dir)).replace("\\", "/")
            for p in ref_dir.rglob("*.md")
            if p.name != "index.md"
        }

        # v2: references are organised per subdomain, never flat.
        flat = {p.name for p in ref_dir.glob("*.md") if p.name != "index.md"}
        for name in sorted(flat):
            result.fail(
                f"{skill_dir.name}: references/{name} sits at the top level; "
                "v2 requires references/<subdomain>/<file>.md"
            )

        subdirs = {p.name for p in ref_dir.iterdir() if p.is_dir()}
        if not subdirs:
            result.fail(f"{skill_dir.name}: references/ has no subdomain directory")
        for sub in sorted(subdirs):
            if not any((ref_dir / sub).glob("*.md")):
                result.fail(f"{skill_dir.name}: references/{sub}/ contains no markdown")

        for missing in sorted(on_disk - listed):
            result.fail(f"{skill_dir.name}: {missing} exists but is not in index.md")
        for extra in sorted(listed - on_disk):
            result.fail(f"{skill_dir.name}: index.md lists {extra} but the file is missing")

        for rel in sorted(on_disk):
            body = (skill_dir / rel).read_text(encoding="utf-8")
            has_citation = re.search(r"\[[^\]]+\]\((https?://[^)]+)\)", body)
            if has_citation and "last-checked" not in body and "accessed" not in body:
                result.fail(f"{skill_dir.name}/{rel}: cites a URL without an access date")
    return result


def check_subdomains(dirs: list[Path]) -> Result:
    """v2: SKILL.md must declare the subdomains it bundles."""
    result = Result("subdomains declared")
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        _, body = split_frontmatter(text)
        match = re.search(
            r"^## Subdomains Covered\s*$(.*?)(?=^## |\Z)", body, re.MULTILINE | re.DOTALL
        )
        if not match:
            result.fail(f"{skill_dir.name}: no '## Subdomains Covered' section")
            continue
        bullets = re.findall(r"^- \*\*.+?\*\*", match.group(1), re.MULTILINE)
        if len(bullets) < 3:
            result.fail(
                f"{skill_dir.name}: only {len(bullets)} subdomain(s) declared; "
                "a super-skill must enumerate the discipline"
            )
        result.note(f"{skill_dir.name}: {len(bullets)} subdomains")
    return result


def check_metadata(dirs: list[Path]) -> Result:
    result = Result("metadata.yaml")
    for skill_dir in dirs:
        path = skill_dir / "metadata.yaml"
        if not path.is_file():
            result.fail(f"{skill_dir.name}: no metadata.yaml")
            continue
        try:
            data = yaml.safe_load(path.read_text(encoding="utf-8")) or {}
        except yaml.YAMLError as exc:
            result.fail(f"{skill_dir.name}: metadata.yaml is not valid YAML: {exc}")
            continue
        if not isinstance(data, dict):
            result.fail(f"{skill_dir.name}: metadata.yaml root must be a mapping")
            continue
        for key in REQUIRED_METADATA:
            if key not in data:
                result.fail(f"{skill_dir.name}: metadata missing {key!r}")
        if data.get("id") != skill_dir.name:
            result.fail(f"{skill_dir.name}: metadata id {data.get('id')!r} != directory name")

        declared = {item["path"] for item in data.get("references") or [] if isinstance(item, dict)}
        actual = {
            str(p.relative_to(skill_dir)).replace("\\", "/")
            for p in (skill_dir / "references").rglob("*.md")
            if p.name != "index.md"
        }
        for missing in sorted(actual - declared):
            result.fail(f"{skill_dir.name}: metadata omits {missing}")
        for extra in sorted(declared - actual):
            result.fail(f"{skill_dir.name}: metadata lists missing file {extra}")

        scripts_declared = {item["path"] for item in data.get("scripts") or [] if isinstance(item, dict)}
        scripts_actual = {f"scripts/{p.name}" for p in (skill_dir / "scripts").glob("*.py")}
        for missing in sorted(scripts_actual - scripts_declared):
            result.fail(f"{skill_dir.name}: metadata omits script {missing}")

        if not (skill_dir / "CHANGELOG.md").is_file():
            result.fail(f"{skill_dir.name}: no CHANGELOG.md")
    return result


def check_duplication(dirs: list[Path]) -> Result:
    result = Result("no duplicated paragraphs across SKILL.md")
    seen: dict[str, list[str]] = {}
    for skill_dir in dirs:
        text = (skill_dir / "SKILL.md").read_text(encoding="utf-8")
        _, body = split_frontmatter(text)
        body = CODE_FENCE_RE.sub("", body)
        for paragraph in re.split(r"\n\s*\n", body):
            clean = " ".join(paragraph.split())
            # Ignore headings, table rows, and short lines; compare prose only.
            if len(clean) < 200 or clean.startswith("#") or clean.startswith("|"):
                continue
            seen.setdefault(clean, []).append(skill_dir.name)
    for paragraph, owners in seen.items():
        unique = sorted(set(owners))
        if len(unique) > 1:
            result.fail(
                f"identical paragraph in {', '.join(unique)}: {paragraph[:90]!r}..."
            )
    result.note(f"{len(seen)} distinct prose paragraph(s) compared")
    return result


def check_scripts(dirs: list[Path]) -> Result:
    result = Result("scripts compile and run")
    for skill_dir in dirs:
        for script in sorted((skill_dir / "scripts").glob("*.py")):
            compile_result = subprocess.run(
                [sys.executable, "-m", "py_compile", str(script)],
                capture_output=True,
                text=True,
            )
            if compile_result.returncode != 0:
                result.fail(f"{script.relative_to(ROOT)}: does not compile: {compile_result.stderr.strip()[:200]}")
                continue
            if script.name == "colorlib.py":
                continue  # a library, not a CLI
            help_result = subprocess.run(
                [sys.executable, str(script), "--help"],
                capture_output=True,
                text=True,
                timeout=30,
            )
            if help_result.returncode != 0:
                result.fail(f"{script.relative_to(ROOT)}: --help exited {help_result.returncode}")
    return result


def check_self_contained(dirs: list[Path]) -> Result:
    result = Result("skills are self-contained")
    for skill_dir in dirs:
        for ref in (skill_dir / "references").glob("*.md"):
            text = ref.read_text(encoding="utf-8")
            for match in re.findall(r"\.\./\.\./skills/([a-z0-9-]+)/", text):
                if match != skill_dir.name:
                    result.fail(
                        f"{skill_dir.name}/references/{ref.name}: reaches into skills/{match}/"
                    )
    return result


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate the skills repository.")
    parser.add_argument("--verbose", action="store_true", help="show passing checks' notes")
    parser.add_argument("--json", action="store_true", help="machine-readable output")
    parser.add_argument(
        "--strict-coverage",
        action="store_true",
        help="fail when a skill delivers fewer reference units than its declared subdomains require",
    )
    args = parser.parse_args(argv)

    if not SKILLS.is_dir():
        print(f"error: no skills directory at {SKILLS}", file=sys.stderr)
        return 2

    registry = load_registry()
    dirs = skill_dirs()
    if not dirs:
        print("error: no skill directories found", file=sys.stderr)
        return 2

    identity_result, _ = check_identity(dirs)
    results = [
        check_registry(registry, dirs),
        identity_result,
        check_budget(dirs),
        check_sections(dirs),
        check_subdomains(dirs),
        check_subdomain_coverage(dirs, args.strict_coverage),
        check_shell_safe_spans(dirs),
        check_links(dirs),
        check_references(dirs),
        check_metadata(dirs),
        check_duplication(dirs),
        check_scripts(dirs),
        check_self_contained(dirs),
    ]

    failed = [r for r in results if not r.ok]

    if args.json:
        print(
            json.dumps(
                {
                    "skills": len(dirs),
                    "checks": [
                        {
                            "name": r.name,
                            "ok": r.ok,
                            "failures": r.failures,
                            "notes": r.notes,
                        }
                        for r in results
                    ],
                },
                indent=2,
            )
        )
        return 1 if failed else 0

    for result in results:
        mark = "PASS" if result.ok else "FAIL"
        print(f"[{mark}] {result.name}")
        for failure in result.failures:
            print(f"       x {failure}")
        if args.verbose:
            for note in result.notes:
                print(f"       . {note}")

    total_failures = sum(len(r.failures) for r in results)
    print(
        f"\n{len(results) - len(failed)}/{len(results)} checks passed, "
        f"{len(dirs)} skills, {total_failures} failure(s)"
    )
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
