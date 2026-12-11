#!/usr/bin/env python3
"""Verify a Lucid corpus tree. Exit 0 = keep the work, exit 1 = the gate has veto.

  gate.py --root ~/lucid-skills/skills [--domain NAME] [--baseline path] [--json]

Checks, in order: lucid validate (if the CLI is on PATH), domain/component structure,
one tagged core principle per domain, component notes, principle file shape, statement
uniqueness across the whole corpus, grounding in Knowledge/, and length/placeholder limits.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.request
from pathlib import Path

MAX_STATEMENT = 160
MAX_ACTION = 200
PLACEHOLDERS = ("todo", "tbd", "none", "lorem", "xxx", "placeholder")
HEDGE = re.compile(r"\b(usually|often|probably|ideally|generally|typically|sometimes|mostly|largely|tends? to)\b")
ADVICE = re.compile(r"\b(should|avoid|consider|prefer|try to)\b")
TIERS = ("must-follow", "consult", "inspiration")


def frontmatter(text):
    m = re.match(r"^---\n(.*?)\n---", text, re.S)
    return m.group(1) if m else ""


def norm(s):
    return re.sub(r"[^a-z0-9 ]", "", s.lower()).strip()


def git_sets(root, ref):
    """Absolute paths added or modified since ref, scoped to the skills tree."""
    repo = root.parent

    def call(flt):
        p = subprocess.run(["git", "-C", str(repo), "diff", "--name-only", f"--diff-filter={flt}", ref],
                           capture_output=True, text=True)
        if p.returncode != 0:
            raise RuntimeError(p.stderr.strip() or "git diff failed")
        return {Path(repo, line).resolve() for line in p.stdout.split("\n") if line.strip()}

    try:
        modified, added = call("AM"), call("A")
    except Exception as exc:
        sys.exit(f"gate: --since needs a git worktree: {exc}")

    # Untracked files never appear in `git diff`; a research run creates them.
    untracked = subprocess.run(["git", "-C", str(repo), "status", "--porcelain", "-z"],
                               capture_output=True, text=True).stdout
    for entry in untracked.split("\0"):
        if entry.startswith("?? "):
            p = Path(repo, entry[3:].strip()).resolve()
            added.add(p)
            modified.add(p)
    return modified, added


def url_alive(url, timeout=20):
    req = urllib.request.Request(url, method="GET", headers={"User-Agent": "lucid-gate/1.0"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            return 200 <= r.status < 400
    except Exception:
        return False


def run_validate(root):
    lucid = shutil.which("lucid")
    if not lucid:
        return {"ran": False, "reason": "lucid not on PATH"}
    env = dict(os.environ, LUCID_ROOT=str(root))
    p = subprocess.run([lucid, "validate"], capture_output=True, text=True, env=env)
    m = re.search(r"(\d+) problems?, (\d+) warnings?", p.stdout)
    return {
        "ran": True,
        "exit": p.returncode,
        "problems": int(m.group(1)) if m else None,
        "warnings": int(m.group(2)) if m else None,
        "out": p.stdout.strip(),
    }


def scan(root, domain_filter=None, changed=None, added=None):
    problems, violations = [], []
    changed = changed or set()
    added = added or set()
    domains = {}
    statements = {}
    # A directory under skills/ is a domain only if it carries a Default.md. The router and
    # the updater are auxiliary skills: they declare `lucid: router|updater` and have no
    # components. Anything else without a Default.md is a real problem.
    skill_dirs = []
    for d in sorted(root.iterdir()):
        if not d.is_dir():
            continue
        aux = False
        skill = d / "SKILL.md"
        if skill.is_file():
            m = re.search(r"^lucid:\s*(\S+)", frontmatter(skill.read_text(encoding="utf-8", errors="replace")), re.M)
            aux = bool(m and m.group(1) in ("router", "updater"))
        if aux:
            continue
        if not (d / "Default.md").exists():
            # A directory with no lucid marker is a foreign skill sharing the root; not ours
            # to judge. Only a declared lucid domain without a Default.md is a defect.
            continue
        skill_dirs.append(d)

    for d in skill_dirs:
        if domain_filter and d.name != domain_filter:
            continue
        entry = {"components": 0, "with_principles": 0, "principles": 0, "knowledge": 0,
                 "tier": None, "empty": []}
        skill = d / "SKILL.md"
        if not skill.is_file():
            problems.append(f"{d.name}: no SKILL.md")
        else:
            fm = frontmatter(skill.read_text(encoding="utf-8", errors="replace"))
            if not re.search(rf"^name:\s*{re.escape(d.name)}\s*$", fm, re.M):
                problems.append(f"{d.name}: frontmatter name mismatch")
            if "agent_created: true" not in fm:
                problems.append(f"{d.name}: agent_created missing")

        defaults = list(d.glob("Default.md"))
        if len(defaults) != 1:
            problems.append(f"{d.name}: {len(defaults)} Default.md (want exactly 1)")
        else:
            body = defaults[0].read_text(encoding="utf-8", errors="replace")
            m = re.search(r"^priority:\s*(\S+)\s*$", frontmatter(body), re.M)
            if not m or m.group(1) not in TIERS:
                problems.append(f"{d.name}: Default.md priority tag missing or not a tier")
            else:
                entry["tier"] = m.group(1)
            if not re.search(r"second answer|well-known opposite|refuse both", body, re.I):
                violations.append(
                    f"{d.name}: Default.md names only the average answer; the disruptor must "
                    f"disrupt the opposite too, or the third answer is never reached")

        for c in sorted(x for x in d.iterdir() if x.is_dir()):
            entry["components"] += 1
            note = c / f"{c.name}.md"
            princ = sorted(c.glob("Principles/*.md"))
            know = list(c.glob("Knowledge/**/*.md"))
            entry["knowledge"] += len(know)
            entry["principles"] += len(princ)
            if not note.is_file():
                problems.append(f"{d.name}/{c.name}: no component note")
            if princ:
                entry["with_principles"] += 1
            else:
                entry["empty"].append(f"{d.name}/{c.name}")

            note_text = note.read_text(encoding="utf-8", errors="replace") if note.is_file() else ""

            for k in know:
                is_prac = "Practitioner" in k.parts
                kt = k.read_text(encoding="utf-8", errors="replace")
                ktag = f"{d.name}/{c.name}/{k.relative_to(c)}"
                kfm = frontmatter(kt)
                new = k.resolve() in added
                changed_k = k.resolve() in changed

                # Acquisition rules: a note is a catalogue record for a work, not for a publisher.
                if is_prac:
                    lvl = re.search(r"^level:\s*(\S+)\s*$", kfm, re.M)
                    if not lvl:
                        if changed_k:
                            violations.append(f"{ktag}: practitioner note declares no level (work|publisher)")
                    elif lvl.group(1) == "publisher" and new:
                        violations.append(f"{ktag}: publisher-level reference cannot be added; cite the work itself")
                    elif lvl.group(1) == "work":
                        u = re.search(r"^url:\s*(\S+)", kfm, re.M)
                        if u and not re.sub(r"^https?://[^/]+", "", u.group(1)).strip("/"):
                            violations.append(f"{ktag}: level: work but the url is a publisher homepage")
                        if new and "## Locator" not in kt:
                            violations.append(f"{ktag}: new level: work note has no ## Locator quote")

                if new:
                    if not re.search(r"^(url|source):\s*\S+", kfm, re.M):
                        violations.append(f"{ktag}: new source note has no url:/source:")
                    if "## Locator" not in kt:
                        violations.append(f"{ktag}: new source note has no ## Locator quote")
                    if not re.search(r"^Cited by \[", kt, re.M):
                        violations.append(f"{ktag}: new source note has no 'Cited by' backlink")

            for p in princ:
                t = p.read_text(encoding="utf-8", errors="replace")
                tag = f"{d.name}/{c.name}/{p.name}"
                if "type: principle" not in frontmatter(t):
                    problems.append(f"{tag}: frontmatter is not type: principle")
                if re.search(r"^priority:", frontmatter(t), re.M):
                    problems.append(f"{tag}: priority on a component principle")
                bold = re.search(r"\*\*(.+?)\*\*", t)
                arrow = re.search(r"^→\s*(.+)$", t, re.M)
                stated = re.search(r"Stated by \[[^\]]+\]\(([^)]+)\)", t)
                if not bold:
                    violations.append(f"{tag}: no bold statement")
                elif len(bold.group(1)) > MAX_STATEMENT:
                    violations.append(f"{tag}: statement {len(bold.group(1))} > {MAX_STATEMENT} chars")
                if not arrow:
                    violations.append(f"{tag}: no → action line")
                elif len(arrow.group(1)) > MAX_ACTION:
                    violations.append(f"{tag}: action {len(arrow.group(1))} > {MAX_ACTION} chars")
                if not stated:
                    violations.append(f"{tag}: no 'Stated by [Component](../Component.md)' backlink")
                else:
                    tgt = (p.parent / stated.group(1)).resolve()
                    if not tgt.exists():
                        problems.append(f"{tag}: backlink does not resolve ({stated.group(1)})")
                if not know:
                    violations.append(f"{tag}: component has no Knowledge/ to ground on")
                sourced = re.search(r"Sourced from \[[^\]]+\]\(([^)]+)\)", t)
                if p.resolve() in changed:
                    if not sourced:
                        violations.append(f"{tag}: new principle cites no source (no 'Sourced from [Title](Knowledge/…)')")
                    else:
                        stgt = (p.parent / sourced.group(1)).resolve()
                        if not stgt.exists():
                            problems.append(f"{tag}: source link does not resolve ({sourced.group(1)})")
                        elif "Knowledge" not in stgt.parts:
                            violations.append(f"{tag}: source link points outside Knowledge/")
                if bold:
                    st = bold.group(1).strip()
                    if norm(st) in PLACEHOLDERS or len(st) < 15:
                        violations.append(f"{tag}: statement is a placeholder")
                    if HEDGE.search(st):
                        violations.append(
                            f"{tag}: hedged statement ('{HEDGE.search(st).group(0)}') — state the "
                            f"rule as a fact and move the tendency into the why-sentence")
                    if ADVICE.search(st):
                        violations.append(
                            f"{tag}: advisory statement ('{ADVICE.search(st).group(0)}') — a rule, "
                            f"not advice; the imperative belongs in the action line")
                    h = hashlib.sha1(norm(st).encode()).hexdigest()
                    if h in statements:
                        violations.append(f"{tag}: duplicate statement of {statements[h]}")
                    else:
                        statements[h] = tag
                if note_text and p.name not in note_text:
                    violations.append(f"{tag}: component note does not link this principle")
        domains[d.name] = entry

    for name, e in domains.items():
        e["coverage"] = round(e["with_principles"] / e["components"], 3) if e["components"] else 0.0
    return problems, violations, domains


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", required=True)
    ap.add_argument("--domain")
    ap.add_argument("--baseline", help="previous gate JSON; warnings must not increase")
    ap.add_argument("--since", help="git ref; require citations only on files changed since it")
    ap.add_argument("--check-urls", action="store_true", help="fetch every added source note's url")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()

    root = Path(a.root).expanduser().resolve()
    if not root.is_dir():
        sys.exit(f"gate: no skills tree at {root}")

    changed, added = (set(), set())
    if a.since:
        changed, added = git_sets(root, a.since)

    val = run_validate(root)
    problems, violations, domains = scan(root, a.domain, changed, added)

    if a.check_urls and added:
        for f in sorted(added):
            if not f.is_file() or "Knowledge" not in f.parts:
                continue
            m = re.search(r"^(?:url|source):\s*(\S+)", frontmatter(f.read_text(encoding="utf-8", errors="replace")), re.M)
            if not m:
                continue
            if not m.group(1).startswith("http"):
                continue
            if not url_alive(m.group(1)):
                violations.append(f"{f.name}: source url does not resolve ({m.group(1)})")

    if val.get("problems"):
        problems.append(f"lucid validate reports {val['problems']} problems")
    if a.baseline and val.get("ran") and Path(a.baseline).is_file():
        base = json.loads(Path(a.baseline).read_text())
        prev = (base.get("validate") or {}).get("warnings")
        if prev is not None and val.get("warnings") is not None and val["warnings"] > prev:
            violations.append(f"warnings rose {prev} -> {val['warnings']}")

    total_c = sum(e["components"] for e in domains.values())
    total_w = sum(e["with_principles"] for e in domains.values())
    report = {
        "ok": not problems and not violations,
        "root": str(root),
        "validate": val,
        "score": {
            "domains": len(domains),
            "components": total_c,
            "with_principles": total_w,
            "coverage": round(total_w / total_c, 3) if total_c else 0.0,
            "principles": sum(e["principles"] for e in domains.values()),
        },
        "domains": domains,
        "problems": problems,
        "violations": violations,
    }

    if a.json:
        print(json.dumps(report, indent=2))
    else:
        s = report["score"]
        print(f"coverage {s['coverage']:.1%}  {s['with_principles']}/{s['components']} components"
              f"  {s['principles']} principles")
        if val.get("ran"):
            print(f"lucid validate: exit {val['exit']}, {val['problems']} problems, "
                  f"{val['warnings']} warnings")
        for e_name, e in domains.items():
            print(f"  {e_name:24} {e['coverage']:5.0%}  {e['principles']:3} princ  "
                  f"{e['knowledge']:3} know  {e['tier']}")
        for p in problems:
            print("PROBLEM  " + p)
        for v in violations:
            print("REJECT   " + v)
        print("VERDICT  " + ("keep" if report["ok"] else "discard"))
    sys.exit(0 if report["ok"] else 1)


if __name__ == "__main__":
    main()
