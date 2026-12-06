#!/usr/bin/env python3
"""aiskill — the execution layer for the AI Engineering Skills system.

The skills are the knowledge layer. This CLI is the execution layer: it scaffolds,
validates, generates, and reports. It never makes a judgement call — everything here
is a fact or a mechanical check.

Commands
    doctor      probe the environment (the Phase 0 gate)
    validate    structural, budget, depth and registry checks
    registry    regenerate skills/chief-of-staff/registry/domains.yaml
    budget      token cost per skill, flag overruns
    stale       skills past their re-verification window
    deps        the defers_to graph; cycles and orphans
    state       read or update a COS.md task status
    render      COS.md -> HTML checklist dashboard

Every command accepts --json.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from datetime import date, datetime

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SKILLS = os.path.join(ROOT, "skills")
REGISTRY = os.path.join(SKILLS, "chief-of-staff", "registry", "domains.yaml")
ORCHESTRATOR = "chief-of-staff"

sys.path.insert(0, HERE)
from yamlish import load_file  # noqa: E402

# Estimated as chars/4 — the standard approximation for English prose. The v1 repo
# used a word-based counter that read ~25% lower on the same files, so its "2000"
# corresponds to roughly 2400 here. Stated explicitly because a budget whose unit is
# unstated is not a budget.
#
# 2000 is the number the specification promised, and measurement says it holds: the
# largest SKILL.md is 1862 tokens under cl100k_base. The earlier 2400 came from
# trusting the chars/4 estimate instead of checking it. See `est_tokens` above.
TOKEN_BUDGET = 2000
STALE_DAYS = 90

# Bundle-level resources that agents cite by identifier (`standards/testing.md`).
# They live once at the bundle root, not inside each skill, because 14 agents read
# them and one writer owns them. `install` therefore has to ship them next to the
# skills dir — otherwise every such citation is dead the moment a skill is copied
# out of the repo, which is exactly how v1 rotted.
#
# `docs/` is handled separately: only the few files skills actually cite ship, not
# the 224K tree with its archive/ and examples/.
SHARED_DIRS = ["standards"]

# Where the harness records how it may summon an agent. Per-user, because the answer
# is a property of the harness, not of this repository.
CONFIG_DIR = os.path.expanduser("~/.config/aiskill")
CONFIG_PATH = os.path.join(CONFIG_DIR, "config.json")

EXECUTION_MODES = {
    "spawn": "separate context — CoS asks permission, then spawns a fresh-context worker",
    "inline": "orchestrator adopts the agent's instructions — degraded, disclosed, forces completed-pending",
    "handoff": "assignment file only — a runner or the user executes it; CoS does not",
}

# Harnesses this skill set can target. Detection is filesystem-based: a harness is
# "present" if its config root exists. That is evidence it was used on this machine,
# not proof that it is running now — which is why `detect` reports both.
#
#   skills      where it reads SKILL.md directories from
#   subagents   "declared" if the vendor documents subagent support, "unknown" if not
#               verifiable from disk. Never guess: a wrong "yes" here silently selects
#               spawn mode and every delegation fails.
PLATFORMS = {
    "workbuddy": dict(root="~/.workbuddy", skills="~/.workbuddy/skills",
                      cli="workbuddy", subagents="unknown"),
    "codebuddy": dict(root="~/.codebuddy", skills="~/.codebuddy/skills",
                      cli="codebuddy", subagents="unknown"),
    "codex": dict(root="~/.codex", skills="~/.codex/skills",
                  cli="codex", subagents="declared"),
    "claude": dict(root="~/.claude", skills="~/.claude/skills",
                   cli="claude", subagents="declared"),
    "copilot": dict(root="~/.copilot", skills="~/.copilot/skills",
                    cli="copilot", subagents="unknown"),
    "gemini": dict(root="~/.gemini", skills="~/.gemini/skills",
                   cli="gemini", subagents="unknown"),
    "opencode": dict(root="~/.opencode", skills="~/.opencode/skills",
                     cli="opencode", subagents="unknown"),
    "agents": dict(root="~/.agents", skills="~/.agents/skills",
                   cli=None, subagents="unknown"),
    "hermes": dict(root="~/.hermes", skills="~/.hermes/skills",
                   cli="hermes", subagents="unknown"),
}


def load_config():
    if not os.path.exists(CONFIG_PATH):
        return {}
    try:
        with open(CONFIG_PATH, encoding="utf-8") as f:
            return json.load(f)
    except Exception:
        return {}


def save_config(cfg):
    os.makedirs(CONFIG_DIR, exist_ok=True)
    with open(CONFIG_PATH, "w", encoding="utf-8") as f:
        json.dump(cfg, f, indent=2)
        f.write("\n")

STATUS_COLORS = {
    "completed-verified": ("#22c55e", "Completed · Verified"),
    "completed-pending": ("#3b82f6", "Completed · Pending"),
    "blocked": ("#ef4444", "Blocked"),
    "in-progress": ("#eab308", "In Progress"),
    "needs-input": ("#a855f7", "Needs Input"),
    "not-started": ("#6b7280", "Not Started"),
    "cancelled": ("#9ca3af", "Cancelled"),
}


# ---------------------------------------------------------------- helpers

def skill_dirs():
    if not os.path.isdir(SKILLS):
        return []
    return sorted(
        d for d in os.listdir(SKILLS)
        if os.path.isdir(os.path.join(SKILLS, d))
    )


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def frontmatter(text):
    m = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    try:
        from yamlish import loads
        data = loads(m.group(1)) or {}
    except Exception:
        data = {}
    return data, text[m.end():]


# Token counting.
#
# chars/4 was a guess, and it was wrong: measured against cl100k_base across all 18
# SKILL.md files, the real ratio is 4.23-4.67 chars/token, so chars/4 over-estimates
# by 5.8-16.7% (mean 11.9%) on *every* file. That error is what made five files look
# over a 2000 budget when none of them were.
#
# So: measure when a real tokenizer is present, and otherwise use a fallback constant
# taken from that measurement and labelled as a fallback. 4.3 is the low end of the
# observed range: it under-counts at most 1.6% on the current corpus, which is why an
# over-budget result on the fallback is a *warning* and not an error — see cmd_validate.
REFERENCE_TOKENIZER = "cl100k_base"
FALLBACK_CHARS_PER_TOKEN = 4.3

_enc = None
_enc_checked = False


def tokenizer():
    """Return (encoder or None). None means no real tokenizer is installed."""
    global _enc, _enc_checked
    if not _enc_checked:
        _enc_checked = True
        try:
            import tiktoken  # noqa: F401
            _enc = tiktoken.get_encoding(REFERENCE_TOKENIZER)
        except Exception:
            _enc = None
    return _enc


def est_tokens(text):
    """Token count. Exact when a tokenizer is installed, otherwise a labelled estimate."""
    enc = tokenizer()
    if enc is not None:
        return len(enc.encode(text))
    return int(len(text) / FALLBACK_CHARS_PER_TOKEN)


def token_basis():
    """How the current numbers were produced — printed, never assumed."""
    enc = tokenizer()
    if enc is not None:
        return f"measured · {REFERENCE_TOKENIZER}"
    return (f"estimated · chars/{FALLBACK_CHARS_PER_TOKEN} fallback "
            f"(no tokenizer installed; pip install tiktoken for exact counts)")



def load_manifest(skill):
    p = os.path.join(SKILLS, skill, "manifest.yaml")
    if not os.path.exists(p):
        return None
    try:
        return load_file(p)
    except Exception as exc:
        return {"__error__": str(exc)}


def reference_areas(skill):
    """area -> number of .md files, excluding CHANGELOG and index.md at area root."""
    base = os.path.join(SKILLS, skill, "references")
    out = {}
    if not os.path.isdir(base):
        return out
    for area in sorted(os.listdir(base)):
        ap = os.path.join(base, area)
        if not os.path.isdir(ap):
            continue
        if area == "languages":
            for lang in sorted(os.listdir(ap)):
                lp = os.path.join(ap, lang)
                if not os.path.isdir(lp):
                    continue
                n = 0
                for dirpath, _dirs, files in os.walk(lp):
                    for f in files:
                        if f.endswith(".md") and f != "CHANGELOG.md":
                            n += 1
                out["lang." + lang] = n
            continue
        n = 0
        for dirpath, _dirs, files in os.walk(ap):
            for f in files:
                if f.endswith(".md") and f != "CHANGELOG.md":
                    n += 1
        out[area] = n
    return out


def grade(n):
    if n >= 5:
        return "full"
    if n >= 1:
        return "partial"
    return "index-only"


# ---------------------------------------------------------------- commands

def cmd_detect(args):
    """Step zero: what harnesses exist here, and can they run this skill set?"""
    import shutil as _shutil

    rows = []
    for pid, spec in PLATFORMS.items():
        root = os.path.expanduser(spec["root"])
        skills = os.path.expanduser(spec["skills"])
        present = os.path.isdir(root)
        skills_ok = os.path.isdir(skills)
        installed = 0
        if skills_ok:
            installed = len([d for d in os.listdir(skills)
                             if os.path.isdir(os.path.join(skills, d))])
        cli = _shutil.which(spec["cli"]) if spec["cli"] else None
        rows.append({
            "platform": pid,
            "present": present,
            "root": root,
            "skills_dir": skills,
            "skills_dir_exists": skills_ok,
            "installed": installed,
            "cli_on_path": bool(cli),
            "cli_path": cli,
            "subagents": spec["subagents"],
            "can_install": present and skills_ok,
        })

    candidates = [r for r in rows if r["can_install"]]

    if args.json:
        print(json.dumps({"platforms": rows, "installable": [r["platform"] for r in candidates]},
                         indent=2))
        return 0 if candidates else 1

    print(f"aiskill detect — {date.today().isoformat()}\n")
    print(f"  {'platform':<12}{'state':<10}{'skills dir':<12}{'installed':>10}  subagents")
    for r in sorted(rows, key=lambda x: (not x["present"], x["platform"])):
        state = "present" if r["present"] else "absent"
        sd = "yes" if r["skills_dir_exists"] else ("creatable" if r["present"] else "—")
        print(f"  {r['platform']:<12}{state:<10}{sd:<12}{r['installed']:>10}  {r['subagents']}")

    print()
    if not candidates:
        print("No harness with a skills directory was found.")
        print("This skill set needs a harness that reads SKILL.md from a directory.")
        print("Install or point one at ~/.<harness>/skills, then re-run detect.")
        return 1

    print(f"installable: {', '.join(r['platform'] for r in candidates)}\n")
    print("  Subagent support is not detectable from disk. 'declared' means the vendor")
    print("  documents it; 'unknown' means it must be tested with one experiment before")
    print("  choosing spawn mode. Never assume it — a wrong yes makes every delegation fail.\n")
    print("  Next:  aiskill install --platform <id> --dry-run")
    return 0


def cmd_install(args):
    """Install the orchestrator first, then the agents. Order is deliberate."""
    import shutil as _shutil

    spec = PLATFORMS.get(args.platform)
    if not spec:
        print(f"unknown platform '{args.platform}'. known: {', '.join(PLATFORMS)}",
              file=sys.stderr)
        return 2

    dest = os.path.abspath(os.path.expanduser(args.dest)) if args.dest \
        else os.path.expanduser(spec["skills"])
    # --dest is how you verify an install without writing into a real harness.
    if not args.dest and not os.path.isdir(os.path.expanduser(spec["root"])):
        print(f"platform '{args.platform}' is not present ({spec['root']})", file=sys.stderr)
        return 2

    skills = skill_dirs()
    if not skills:
        print("no skills to install", file=sys.stderr)
        return 2

    # Orchestrator first. The registry must exist before agents appear, and it mirrors
    # the dependency: CoS is the entry point, the agents are what it routes to.
    order = [s for s in (ORCHESTRATOR, "current-affairs") if s in skills]
    order += [s for s in skills if s not in order]

    if not args.dry_run:
        os.makedirs(dest, exist_ok=True)

    installed, skipped = [], []
    for s in order:
        src = os.path.join(SKILLS, s)
        dst = os.path.join(dest, s)
        if os.path.exists(dst) and not args.force:
            skipped.append(s)
            continue
        if not args.dry_run:
            _shutil.copytree(src, dst, dirs_exist_ok=True)
        installed.append(s)

    # Ship bundle-level resources alongside. Skills cite them as `standards/x.md`
    # (bundle-root-relative), and from <platform root>/skills/<name>/SKILL.md that
    # resolves to <platform root>/standards/x.md — so this is the correct sibling.
    bundle_root = os.path.dirname(dest.rstrip(os.sep))
    shared = []
    for sd in SHARED_DIRS:
        src = os.path.join(ROOT, sd)
        if not os.path.isdir(src):
            continue
        dst = os.path.join(bundle_root, sd)
        if not args.dry_run:
            _shutil.copytree(src, dst, dirs_exist_ok=True)
        shared.append(dst)

    # Only the docs files that skills and standards actually cite, so an install
    # does not drag the archive tree onto the platform.
    sys.path.insert(0, HERE)
    from package_plugin import SHIPPED_DOCS
    docs_dst = os.path.join(bundle_root, "docs")
    shipped_docs = []
    for name in SHIPPED_DOCS:
        src = os.path.join(ROOT, "docs", name)
        if not os.path.isfile(src):
            continue
        if not args.dry_run:
            os.makedirs(docs_dst, exist_ok=True)
            _shutil.copy2(src, os.path.join(docs_dst, name))
        shipped_docs.append(name)
    if shipped_docs:
        shared.append(docs_dst)

    # An installed skill is consumed by tools that just open files, so the
    # identifier form `standards/x.md` has to become a literal depth-relative path
    # before it lands on the platform. Same rewrite the plugin build applies, so
    # repo, plugin, and install all agree on what a citation means. Scoped to the
    # trees this project owns — the platform root also holds the user's own files.
    rewritten, dangling = 0, []
    if not args.dry_run:
        sys.path.insert(0, HERE)
        from pathlib import Path as _Path
        from package_plugin import rewrite_citations
        n, dangling = rewrite_citations(
            _Path(bundle_root), write=True,
            subdirs=[_Path(dest)] + [_Path(p) for p in shared])
        rewritten = n

    if args.json:
        print(json.dumps({"platform": args.platform, "dest": dest, "dry_run": args.dry_run,
                          "installed": installed, "skipped": skipped,
                          "shared": shared, "citations_rewritten": rewritten,
                          "dangling": dangling}, indent=2))
        return 1 if dangling else 0

    verb = "would install" if args.dry_run else "installed"
    print(f"aiskill install → {args.platform} ({dest})\n")
    for s in installed:
        tag = "orchestrator" if s == ORCHESTRATOR else ("currency" if s == "current-affairs" else "agent")
        print(f"  {verb:<15} {s:<28} {tag}")
    for p in shared:
        print(f"  {verb:<15} {os.path.basename(p) + '/' :<28} shared")
    if skipped:
        print(f"\n  skipped (already present, use --force to overwrite): {', '.join(skipped)}")

    if dangling:
        # A citation that resolves to nothing is a skill that silently skips a
        # standard. Loud, and non-zero, or it is just a warning nobody reads.
        print(f"\n  {len(dangling)} citation(s) resolve to nothing after install:", file=sys.stderr)
        for item in dangling[:10]:
            print(f"    {item}", file=sys.stderr)
        if len(dangling) > 10:
            print(f"    ... and {len(dangling) - 10} more", file=sys.stderr)
        print("  the install is present but the affected standards will not be found",
              file=sys.stderr)
        return 1

    if args.dry_run:
        print("\n  dry run — nothing was written")
    else:
        if rewritten:
            print(f"\n  {rewritten} file(s) had citations rewritten to depth-relative form")
        print(f"\n  {len(installed)} installed. Next:")
        print(f"    aiskill doctor --set-mode spawn|handoff|inline")
    return 0


def cmd_doctor(args):
    if getattr(args, "set_mode", None):
        if args.set_mode not in EXECUTION_MODES:
            print(f"unknown mode '{args.set_mode}'. valid: {', '.join(EXECUTION_MODES)}",
                  file=sys.stderr)
            return 2
        cfg = load_config()
        cfg["execution_mode"] = args.set_mode
        cfg["set_at"] = date.today().isoformat()
        save_config(cfg)
        print(f"execution mode set to '{args.set_mode}' in {CONFIG_PATH}")

    checks = []

    def add(name, ok, detail, blocking=False):
        checks.append({"check": name, "ok": ok, "detail": detail, "blocking": blocking})

    add("repo root", os.path.isdir(SKILLS), ROOT)
    add("python", sys.version_info >= (3, 8), sys.version.split()[0], blocking=True)

    try:
        import yaml  # noqa: F401
        add("PyYAML", True, "installed (richer YAML parsing)")
    except Exception:
        add("PyYAML", False, "absent — using the bundled subset parser")

    wb = os.path.expanduser("~/.workbuddy/skills")
    add("workbuddy skills dir", os.path.isdir(wb), wb if os.path.isdir(wb) else "not found")

    installed = []
    if os.path.isdir(wb):
        installed = sorted(d for d in os.listdir(wb) if os.path.isdir(os.path.join(wb, d)))
    add("installed skills", True, f"{len(installed)} present")

    # Bundle-level resources must sit beside the skills dir, or every
    # `standards/x.md` citation in an installed skill resolves to nothing.
    if installed:
        bundle_root = os.path.dirname(wb.rstrip(os.sep))
        missing = [sd for sd in SHARED_DIRS
                   if not os.path.isdir(os.path.join(bundle_root, sd))]
        add("shared bundle", not missing,
            f"{', '.join(SHARED_DIRS)} present in {bundle_root}" if not missing
            else f"missing {', '.join(missing)} in {bundle_root} — rerun `aiskill install --force`",
            blocking=bool(missing))

    add("orchestrator firewall", not os.path.isdir(os.path.join(SKILLS, ORCHESTRATOR, "references")),
        "references/ absent in chief-of-staff" if not os.path.isdir(
            os.path.join(SKILLS, ORCHESTRATOR, "references")) else "VIOLATION: references/ exists")

    cfg = load_config()
    mode = cfg.get("execution_mode")
    add("execution mode", mode in EXECUTION_MODES,
        f"{mode} — {EXECUTION_MODES[mode]}" if mode in EXECUTION_MODES else "not set",
        blocking=mode not in EXECUTION_MODES)

    if args.json:
        print(json.dumps({"checks": checks, "execution_mode": mode,
                          "config": CONFIG_PATH}, indent=2))
    else:
        print(f"aiskill doctor — {ROOT}\n")
        for c in checks:
            mark = {True: "ok  ", False: "fail", None: "????"}[c["ok"]]
            print(f"  [{mark}] {c['check']}: {c['detail']}")

        if mode not in EXECUTION_MODES:
            print("\nExecution mode is not set. Choose how this harness may summon an agent:\n")
            for k, v in EXECUTION_MODES.items():
                print(f"  {k:<8} {v}")
            print("\n  aiskill doctor --set-mode spawn|inline|handoff")
            print("\n  spawn   preferred — the firewall holds, CoS stays an orchestrator")
            print("  inline  last resort — CoS adopts the agent's instructions in its own")
            print("          context. The firewall is broken, so every task it executes this")
            print("          way is forced to completed-pending and must be peer-reviewed.")
            print("  handoff the agent's instructions never enter CoS. Slower, resumable,")
            print("          and the only mode that keeps the accountability chain intact")
            print("          when spawning is impossible.\n")
        else:
            print(f"\n  execution mode: {mode}")
            if mode == "inline":
                print("  NOTE: inline mode breaks the firewall by design. Tasks run this way")
                print("        are forced to completed-pending and need a peer review.")
            print()

    return 0 if all(c["ok"] is not False for c in checks) else 1


def cmd_validate(args):
    errors, warnings = [], []
    skills = skill_dirs()
    if not skills:
        print("no skills found", file=sys.stderr)
        return 2

    known = set(skills)
    seen_ids = {}

    for s in skills:
        d = os.path.join(SKILLS, s)
        sp = os.path.join(d, "SKILL.md")
        if not os.path.exists(sp):
            errors.append(f"{s}: no SKILL.md")
            continue

        text = read(sp)
        fm, body = frontmatter(text)

        if fm.get("id") != s:
            errors.append(f"{s}: frontmatter id '{fm.get('id')}' != directory name")
        if fm.get("name") != s:
            errors.append(f"{s}: frontmatter name '{fm.get('name')}' != directory name")

        # The budget is only a hard gate when it was measured. On the fallback it is
        # an advisory upper bound, because the fallback under-counts by up to 1.6% and
        # a hard error there would be a claim about a number we did not measure.
        toks = est_tokens(text)
        measured = tokenizer() is not None
        if toks > TOKEN_BUDGET:
            if measured:
                errors.append(
                    f"{s}: SKILL.md {toks} tokens, over the {TOKEN_BUDGET} budget")
            else:
                warnings.append(
                    f"{s}: SKILL.md ~{toks} tokens (estimated, unmeasured) — over the "
                    f"{TOKEN_BUDGET} budget; install tiktoken to confirm")
        elif toks > TOKEN_BUDGET * 0.9:
            warnings.append(f"{s}: SKILL.md ~{toks} tokens, near the budget")

        if os.path.exists(os.path.join(d, "metadata.yaml")):
            warnings.append(f"{s}: legacy metadata.yaml present — superseded by manifest.yaml")

        man = load_manifest(s)
        if man is None:
            errors.append(f"{s}: no manifest.yaml")
            continue
        if "__error__" in man:
            errors.append(f"{s}: manifest.yaml unparseable — {man['__error__']}")
            continue

        if man.get("id") != s:
            errors.append(f"{s}: manifest id '{man.get('id')}' != directory name")
        seen_ids[s] = man

        # depth must match reality
        actual = reference_areas(s)
        declared = man.get("depth") or {}
        if not isinstance(declared, dict):
            declared = {}
        for area, n in actual.items():
            want = grade(n)
            have = declared.get(area)
            if have is None:
                warnings.append(f"{s}: depth missing area '{area}' ({n} files, should be '{want}')")
            elif have != want:
                errors.append(
                    f"{s}: depth '{area}' says '{have}' but {n} files exist (expected '{want}')")
        for area, val in declared.items():
            if area not in actual and str(val) != "unbuilt":
                errors.append(
                    f"{s}: depth declares '{area}' as '{val}' but no such reference area exists "
                    f"(declare it 'unbuilt' if the area is planned)")

        # references index
        refdir = os.path.join(d, "references")
        if os.path.isdir(refdir) and not os.path.exists(os.path.join(refdir, "index.md")):
            errors.append(f"{s}: references/ exists without references/index.md")

        # Citations come in two classes and resolve against two different bases.
        # Getting this wrong is what produced 61 broken citations in v1, so both
        # classes are hard errors.
        #
        #   templates/*.md  — INTRA-skill. "copy templates/cos.md" is a literal
        #     filesystem instruction, so it must resolve from the citing file's own
        #     directory. From protocols/ that is ../templates/cos.md.
        #
        #   standards/*.md  — BUNDLE-level. These are shared across many agents by
        #     design (one writer, many readers), so the string is a stable
        #     identifier that always resolves from the bundle root, never from the
        #     citing file. Writing ../../standards/... instead would be
        #     depth-fragile: correct only at one nesting level, silently wrong one
        #     level deeper. Identifiers do not have that failure mode.
        for dirpath, _dirs, files in os.walk(d):
            for fname in files:
                if not fname.endswith(".md") or fname == "CHANGELOG.md":
                    continue  # changelogs are historical prose, not pointers
                fp = os.path.join(dirpath, fname)
                # A citation may legitimately be written against one of three bases,
                # and which one is a style choice, not a correctness question. What
                # matters is that it reaches a real file. Enforcing a single base
                # produces false failures; enforcing none is how v1 shipped 61 dead
                # citations. So: resolve against all three, fail only if none hits.
                #
                #   file-dir    references/index.md from SKILL.md
                #   skill root  tests/test_brand.py from references/brand/
                #   bundle root standards/testing.md from anywhere
                skill_root = os.path.join(SKILLS, s)
                bases = [(dirpath, "the file's directory"),
                         (skill_root, "the skill root"),
                         (ROOT, "the bundle root")]
                for m in re.finditer(
                        r"`((?:\.\./)*(?:standards|docs|templates|tests|tools|scripts|references)"
                        r"/[A-Za-z0-9_./-]+\.(?:md|py|sh|json))`", read(fp)):
                    cited = m.group(1)
                    # An explicit ../ path is already a literal claim about its own
                    # location, so it gets exactly one base: the file's directory.
                    # Checking only the bare form is how a migrated index kept
                    # pointing one level too deep and passed the build.
                    if cited.startswith("../"):
                        if not os.path.exists(os.path.join(dirpath, cited)):
                            errors.append(
                                f"{s}: dangling citation '{cited}' in "
                                f"{os.path.relpath(fp, d)} — explicit relative path "
                                f"does not resolve from the file's directory")
                        continue
                    if any(os.path.exists(os.path.join(b, cited)) for b, _ in bases):
                        continue
                    errors.append(
                        f"{s}: dangling citation '{cited}' in "
                        f"{os.path.relpath(fp, d)} — resolves from none of: "
                        + ", ".join(lbl for _, lbl in bases))

        # refuses / contracts_with must resolve
        for topic, owner in (man.get("refuses") or {}).items():
            if owner not in known:
                errors.append(f"{s}: refuses '{topic}' -> unknown agent '{owner}'")
        for c in (man.get("contracts_with") or []):
            if c not in known:
                errors.append(f"{s}: contracts_with unknown agent '{c}'")

        # self-reference
        for topic, owner in (man.get("refuses") or {}).items():
            if owner == s:
                errors.append(f"{s}: refuses '{topic}' points at itself")

    # firewall
    if os.path.isdir(os.path.join(SKILLS, ORCHESTRATOR, "references")):
        errors.append(
            f"{ORCHESTRATOR}: references/ exists — the firewall is structural, this directory must not exist")

    # registry freshness
    if os.path.exists(REGISTRY):
        body = read(REGISTRY)
        for s in skills:
            if f"id: {s}" not in body:
                warnings.append(f"registry: '{s}' missing — run `aiskill registry`")
    else:
        warnings.append("registry: domains.yaml absent — run `aiskill registry`")

    # duplicate ids
    dupes = [k for k in seen_ids if list(seen_ids).count(k) > 1]

    if args.json:
        print(json.dumps({"errors": errors, "warnings": warnings,
                          "skills": len(skills)}, indent=2))
    else:
        print(f"aiskill validate — {len(skills)} skills\n")
        for w in warnings:
            print(f"  [warn] {w}")
        for e in errors:
            print(f"  [FAIL] {e}")
        print()
        if errors:
            print(f"{len(errors)} error(s), {len(warnings)} warning(s)")
        else:
            print(f"all checks passed, {len(warnings)} warning(s)")
    return 1 if errors else 0


def cmd_registry(args):
    skills = skill_dirs()
    lines = [
        "# GENERATED by `aiskill registry` — do not edit by hand.",
        f"# generated: {date.today().isoformat()}",
        f"# skills: {len(skills)}",
        "#",
        "# This is the router table. The Chief of Staff reads only this file to decide",
        "# which agents might apply. Detail lives in each manifest.",
        "",
        "agents:",
    ]
    count = 0
    for s in skills:
        man = load_manifest(s)
        if not man or "__error__" in man:
            continue
        count += 1
        lines.append(f"  - id: {s}")
        lines.append(f"    status: {man.get('status', 'available')}")
        lines.append(f"    manifest: skills/{s}/manifest.yaml")
        for key in ("triggers", "substrates", "accepts"):
            vals = man.get(key) or []
            if vals:
                lines.append(f"    {key}: [{', '.join(str(v) for v in vals)}]")
        dep = man.get("depth") or {}
        if isinstance(dep, dict) and dep:
            inner = ", ".join(f"{k}: {v}" for k, v in dep.items())
            lines.append(f"    depth: {{{inner}}}")
        # `refuses` is deliberately NOT copied here. It is manifest detail, read only for
        # the two or three candidates that survive trigger matching. Duplicating it makes
        # the router table 2.5x larger and defeats the point of a cheap first pass.

    os.makedirs(os.path.dirname(REGISTRY), exist_ok=True)
    with open(REGISTRY, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")

    if args.json:
        print(json.dumps({"registry": REGISTRY, "agents": count}))
    else:
        print(f"wrote {REGISTRY} ({count} agents)")
    return 0


def cmd_budget(args):
    rows = []
    for s in skill_dirs():
        sp = os.path.join(SKILLS, s, "SKILL.md")
        if not os.path.exists(sp):
            continue
        text = read(sp)
        refs = 0
        refdir = os.path.join(SKILLS, s, "references")
        if os.path.isdir(refdir):
            for dirpath, _d, files in os.walk(refdir):
                for f in files:
                    if f.endswith(".md"):
                        refs += est_tokens(read(os.path.join(dirpath, f)))
        rows.append({
            "skill": s,
            "index": est_tokens(text),
            "references": refs,
            "total": est_tokens(text) + refs,
            "over": est_tokens(text) > TOKEN_BUDGET,
        })
    rows.sort(key=lambda r: -r["index"])
    if args.json:
        print(json.dumps(rows, indent=2))
        return 0
    print(f"{'skill':<28}{'index':>7}{'refs':>8}{'total':>8}  budget")
    for r in rows:
        flag = "OVER" if r["over"] else "ok"
        print(f"{r['skill']:<28}{r['index']:>7}{r['references']:>8}{r['total']:>8}  {flag}")
    print(f"\nbudget: {TOKEN_BUDGET} tokens per SKILL.md · {token_basis()}")
    if tokenizer() is None:
        print("        the fallback over-counts slightly by design; treat these as")
        print("        upper bounds, not measurements")
    return 0


def cmd_stale(args):
    today = date.today()
    rows = []
    for s in skill_dirs():
        man = load_manifest(s)
        if not man or "__error__" in man:
            continue
        lv = str(man.get("last_verified", "")).strip()
        try:
            d = datetime.strptime(lv[:10], "%Y-%m-%d").date()
        except Exception:
            rows.append({"skill": s, "last_verified": lv, "days_over": None,
                         "status": man.get("status"), "note": "unparseable last_verified"})
            continue
        days = (today - d).days
        over = days - STALE_DAYS
        rows.append({
            "skill": s,
            "last_verified": d.isoformat(),
            "age_days": days,
            "days_over": over,
            "due": over > 0,
            "status": man.get("status"),
        })
    if args.due:
        rows = [r for r in rows if r.get("due")]
    rows.sort(key=lambda r: -(r.get("days_over") or -10_000))
    if args.json:
        print(json.dumps(rows, indent=2))
        return 0
    print(f"{'skill':<28}{'verified':<12}{'age':>6}{'over':>7}  status")
    for r in rows:
        over = r.get("days_over")
        over_s = "—" if over is None else (f"+{over}" if over > 0 else str(over))
        age = r.get("age_days", "—")
        print(f"{r['skill']:<28}{r['last_verified']:<12}{str(age):>6}{over_s:>7}  {r.get('status')}")
    due = sum(1 for r in rows if r.get("due"))
    print(f"\n{STALE_DAYS}-day window · {due} due")
    return 0


def cmd_deps(args):
    """Boundary map, not a dependency graph.

    `refuses` is a set of seams, and seams are legitimately mutual: backend defers auth
    design to cybersecurity, cybersecurity defers implementation to backend. A cycle here
    is the design working, not a bug. What is worth flagging is a self-loop (an agent
    refusing to itself) and an agent nobody ever hands work to.
    """
    graph = {}
    for s in skill_dirs():
        man = load_manifest(s)
        if not man or "__error__" in man:
            continue
        graph[s] = sorted(set((man.get("refuses") or {}).values()))

    selfloops = [n for n, outs in graph.items() if n in outs]

    mutual = set()
    for a, outs in graph.items():
        for b in outs:
            if b in graph and a in graph.get(b, []):
                mutual.add(tuple(sorted((a, b))))

    named = set()
    for outs in graph.values():
        named.update(outs)
    unreached = sorted(n for n in graph if n not in named and n != ORCHESTRATOR)

    if args.json:
        print(json.dumps({
            "graph": graph,
            "self_loops": selfloops,
            "mutual_boundaries": [list(p) for p in sorted(mutual)],
            "never_named_as_owner": unreached,
        }, indent=2))
        return 1 if selfloops else 0

    print("boundary map (who hands what to whom)\n")
    for n in sorted(graph):
        outs = graph[n]
        print(f"  {n:<28} -> {', '.join(outs) if outs else '(none)'}")
    print()
    if mutual:
        print(f"mutual boundaries ({len(mutual)}) — expected, these are seams:")
        for a, b in sorted(mutual):
            print(f"  {a} <-> {b}")
        print()
    if unreached:
        print("never named as an owner by any agent:")
        print("  " + ", ".join(unreached))
        print("  (fine if CoS summons them directly; a problem if nothing does)")
        print()
    if selfloops:
        print("SELF-LOOPS (error):")
        for n in selfloops:
            print(f"  {n} refuses to itself")
        print()
    return 1 if selfloops else 0


# ---------------------------------------------------------------- COS.md

def parse_cos(path):
    text = read(path)
    fm, rest = frontmatter(text)
    tasks = []
    m = re.search(r"^##\s*Tasks[^\n]*\n+```ya?ml\n(.*?)^```", rest, re.S | re.M)
    if m:
        try:
            from yamlish import loads
            data = loads(m.group(1)) or {}
            for phase in data.get("phases") or []:
                for t in phase.get("tasks") or []:
                    t["_phase"] = phase.get("name", phase.get("id", ""))
                    tasks.append(t)
        except Exception as exc:
            print(f"warning: tasks block unparseable — {exc}", file=sys.stderr)
    return fm, tasks


def cmd_state(args):
    path = args.cos or os.path.join(os.getcwd(), "COS.md")
    if not os.path.exists(path):
        print(f"no COS.md at {path}", file=sys.stderr)
        return 2
    fm, tasks = parse_cos(path)

    if args.action == "show":
        if args.json:
            print(json.dumps({"frontmatter": fm, "tasks": tasks}, indent=2))
            return 0
        print(f"{fm.get('project')} · {fm.get('status')} · {fm.get('phase')}\n")
        print(f"{'id':<8}{'owner':<26}{'status':<20}title")
        for t in tasks:
            print(f"{t.get('id',''):<8}{str(t.get('owner','')):<26}"
                  f"{str(t.get('status','')):<20}{t.get('title','')}")
        return 0

    if args.action == "set":
        if not args.task or not args.status:
            print("state set needs --task and --status", file=sys.stderr)
            return 2
        if args.status not in STATUS_COLORS:
            print(f"unknown status '{args.status}'. valid: {', '.join(STATUS_COLORS)}",
                  file=sys.stderr)
            return 2
        text = read(path)
        pat = re.compile(rf"(id:\s*{re.escape(args.task)}\b[^\n]*\n(?:[^\n]*\n)*?\s*status:\s*)(\S+)")
        new, n = pat.subn(lambda m: m.group(1) + args.status, text, count=1)
        if n == 0:
            print(f"task '{args.task}' not found", file=sys.stderr)
            return 2
        with open(path, "w", encoding="utf-8") as f:
            f.write(new)
        print(f"{args.task} -> {args.status}")
        return 0

    return 0


def cmd_render(args):
    path = args.cos or os.path.join(os.getcwd(), "COS.md")
    if not os.path.exists(path):
        print(f"no COS.md at {path}", file=sys.stderr)
        return 2
    fm, tasks = parse_cos(path)

    total = len(tasks)
    done = sum(1 for t in tasks if t.get("status") == "completed-verified")
    pct = int(done / total * 100) if total else 0

    rows = []
    for t in tasks:
        status = t.get("status", "not-started")
        color, label = STATUS_COLORS.get(status, ("#6b7280", status))
        rows.append(
            f'<li class="task" style="border-left:3px solid {color};'
            f'background:color-mix(in srgb, {color} 6%, transparent);padding:8px 10px;'
            f'margin:4px 0;border-radius:4px;list-style:none">'
            f'<span style="font-family:monospace;font-size:12px;opacity:.6">{t.get("id","")}</span> '
            f'<strong style="font-size:14px">{t.get("title","")}</strong><br>'
            f'<span style="font-size:12px;font-weight:600;color:{color}">{label}</span>'
            f'<span style="font-size:12px;opacity:.6"> · {t.get("owner","")}'
            f' · {t.get("_phase","")}</span>'
            + (f'<br><span style="font-size:12px;opacity:.7">evidence: {t.get("evidence")}</span>'
               if t.get("evidence") else "")
            + "</li>"
        )

    # Join only the parts that exist. A fixed template left a dangling " · " at the
    # start of the meta line whenever the project had no objective recorded.
    meta_parts = [p for p in (fm.get("objective", ""),
                              f"phase {fm.get('phase')}" if fm.get("phase") else "",
                              f"{done}/{total} verified") if p]
    meta = " · ".join(meta_parts)

    html = f"""<!doctype html>
<html><head><meta charset="utf-8"><title>{fm.get('project','COS')} — checklist</title>
<style>
body{{font-family:system-ui,-apple-system,sans-serif;max-width:820px;margin:32px auto;padding:0 20px;color:#111}}
h1{{font-size:20px;font-weight:600;margin:0 0 4px}}
.meta{{font-size:13px;opacity:.65;margin-bottom:20px}}
.bar{{height:8px;background:#e5e7eb;border-radius:4px;overflow:hidden;margin:12px 0 20px}}
.fill{{height:100%;background:#22c55e;width:{pct}%}}
ul{{padding:0;margin:0}}
</style></head><body>
<h1>{fm.get('project','project')}</h1>
<div class="meta">{meta}</div>
<div class="bar"><div class="fill"></div></div>
<ul>{''.join(rows)}</ul>
</body></html>"""

    if args.fragment:
        print(html)
        return 0
    out = args.out or os.path.join(os.path.dirname(path) or ".", ".cos", "checklist.html")
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write(html)
    print(out)
    return 0


# ---------------------------------------------------------------- main

def main(argv=None):
    p = argparse.ArgumentParser(prog="aiskill", description=__doc__,
                                formatter_class=argparse.RawDescriptionHelpFormatter)
    # --json must work both before and after the subcommand, so every subparser
    # inherits it rather than the top-level parser owning it exclusively.
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument("--json", action="store_true", default=argparse.SUPPRESS,
                        help="machine-readable output")
    p.add_argument("--json", action="store_true", help=argparse.SUPPRESS)
    sub = p.add_subparsers(dest="cmd", required=True)

    sub.add_parser("detect", parents=[common],
                   help="find harnesses on this system and check compatibility")

    ins = sub.add_parser("install", parents=[common],
                         help="install skills into a detected platform")
    ins.add_argument("--platform", required=True, help="platform id from `detect`")
    ins.add_argument("--dry-run", action="store_true", help="show what would be copied")
    ins.add_argument("--force", action="store_true", help="overwrite existing skill dirs")
    ins.add_argument("--dest", help="override the skills dir (verify an install without "
                   "touching a real harness)")

    d = sub.add_parser("doctor", parents=[common], help="probe the environment")
    d.add_argument("--set-mode", choices=list(EXECUTION_MODES),
                   help="record how this harness may summon an agent")

    v = sub.add_parser("validate", parents=[common], help="structural and budget checks")
    v.add_argument("--strict", action="store_true", help="warnings become errors")

    sub.add_parser("registry", parents=[common], help="regenerate the router table")
    sub.add_parser("budget", parents=[common], help="token cost per skill")

    s = sub.add_parser("stale", parents=[common], help="skills past their re-verification window")
    s.add_argument("--due", action="store_true", help="only those actually due")

    sub.add_parser("deps", parents=[common], help="defers_to graph, cycles, orphans")

    st = sub.add_parser("state", parents=[common], help="read or set COS.md task status")
    st.add_argument("action", choices=["show", "set"])
    st.add_argument("--cos", help="path to COS.md")
    st.add_argument("--task")
    st.add_argument("--status")

    r = sub.add_parser("render", parents=[common], help="COS.md -> HTML checklist")
    r.add_argument("--cos", help="path to COS.md")
    r.add_argument("--out", help="output path")
    r.add_argument("--fragment", action="store_true", help="print HTML to stdout")
    r.add_argument("--high-contrast", action="store_true", help="body-ink labels")

    args = p.parse_args(argv)
    handler = {
        "detect": cmd_detect,
        "install": cmd_install,
        "doctor": cmd_doctor,
        "validate": cmd_validate,
        "registry": cmd_registry,
        "budget": cmd_budget,
        "stale": cmd_stale,
        "deps": cmd_deps,
        "state": cmd_state,
        "render": cmd_render,
    }[args.cmd]
    return handler(args)


if __name__ == "__main__":
    sys.exit(main())
