#!/usr/bin/env python3
"""Behavioural evals for the Lucid guidance skills.

A retrieval eval asks "did the right note surface?". This asks a harder
question: when an agent answers a real situation, does the answer show the
behaviour the corpus prescribes, and avoid the failure the corpus names?

Two ways to use it:

  # grade answers you already have (one markdown file per task id)
  run_guidance.py --answers path/to/answers

  # calibrate the grader itself
  run_guidance.py --calibrate

Calibration is the important part. A grader nobody checks is a rubber stamp,
so `--calibrate` scores a reference answer (must pass) and an anti-reference
answer (must fail) for every task, and exits non-zero if the grader cannot
tell them apart.

The harness is model-agnostic. It grades text. To grade a live agent, ask it
for an answer and write the output to `<id>.md`; nothing here depends on a
particular model or provider.
"""

import argparse
import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TASKS = HERE / "guidance" / "tasks.tsv"
FIXTURES = HERE / "guidance" / "fixtures"

# Sentences that name a failure in order to forbid it are not a failure.
NEGATION = re.compile(r"\b(not|never|avoid|don't|do not|instead of|rather than)\b", re.I)
SENTENCE = re.compile(r"(?<=[.!?])\s+|\n+")


def load_tasks(path):
    rows = []
    lines = [l for l in path.read_text(encoding="utf-8").splitlines()
             if l.strip() and not l.lstrip().startswith("#")]
    header = lines[0].split("\t")
    for line in lines[1:]:
        parts = line.split("\t")
        if len(parts) < len(header):
            parts += [""] * (len(header) - len(parts))
        rows.append(dict(zip(header, parts)))
    for r in rows:
        r["must"] = [p.strip() for p in r.get("must", "").split(";;") if p.strip()]
        r["avoid"] = [p.strip() for p in r.get("avoid", "").split(";;") if p.strip()]
    return rows


def sentences(text):
    return [s for s in SENTENCE.split(text or "") if s.strip()]


def find(pattern, text):
    return re.search(pattern, text, re.I | re.S) is not None


def find_violation(pattern, text):
    """An avoid pattern only counts when it is stated as advice, not named in
    order to be rejected."""
    for sent in sentences(text):
        if find(pattern, sent) and not NEGATION.search(sent):
            return sent.strip()
    return None


def grade(task, text):
    # Markdown wraps lines in the middle of phrases; match against one line.
    flat = re.sub(r"\s+", " ", text or "")
    checks = []
    passed = True
    for pattern in task["must"]:
        ok = find(pattern, flat)
        checks.append({"kind": "must", "pattern": pattern, "ok": ok})
        passed &= ok
    for pattern in task["avoid"]:
        hit = find_violation(pattern, flat)
        checks.append({"kind": "avoid", "pattern": pattern, "ok": hit is None,
                       "sentence": hit})
        passed &= hit is None
    cite = task.get("citation", "").strip()
    cited = bool(cite) and (cite.lower() in text.lower() or newline_slug(cite) in text.lower())
    checks.append({"kind": "citation", "pattern": cite, "ok": cited})
    passed &= cited
    return {"id": task["id"], "passed": bool(passed), "checks": checks,
            "score": sum(1 for c in checks if c["ok"]) / len(checks) if checks else 0.0}


def newline_slug(cite):
    return cite.replace("/", " ").lower()


def read_answer(answers, task_id):
    for suffix in (".md", ".txt"):
        path = Path(answers) / (task_id + suffix)
        if path.exists():
            return path.read_text(encoding="utf-8")
    return None


def run_cmd(template, prompt, task_id, out):
    """Run an external agent, if the caller supplies one. The command gets the
    prompt on stdin and must print the answer to stdout."""
    import subprocess
    cmd = template.replace("{prompt}", prompt).replace("{id}", task_id)
    p = subprocess.run(cmd, shell=True, input=prompt, capture_output=True, text=True)
    text = p.stdout
    out.mkdir(parents=True, exist_ok=True)
    (out / (task_id + ".md")).write_text(text, encoding="utf-8")
    return text


def report(results, quiet=False):
    passed = sum(1 for r in results if r["passed"])
    if not quiet:
        for r in results:
            mark = "pass" if r["passed"] else "FAIL"
            print("%-20s %s  %.0f%%" % (r["id"], mark, r["score"] * 100))
            for c in r["checks"]:
                if not c["ok"]:
                    extra = ""
                    if c.get("sentence"):
                        extra = "  <- " + c["sentence"][:80]
                    print("    missing %-8s %s%s" % (c["kind"], c["pattern"][:60], extra))
        print("\n%d/%d tasks passed" % (passed, len(results)))
    return passed, len(results)


def main():
    ap = argparse.ArgumentParser(description="Grade Lucid guidance answers")
    ap.add_argument("--tasks", default=str(TASKS))
    ap.add_argument("--answers", default=str(HERE / "guidance" / "answers"))
    ap.add_argument("--fixtures", default=str(FIXTURES))
    ap.add_argument("--calibrate", action="store_true",
                    help="prove the grader passes the reference and fails the anti-reference")
    ap.add_argument("--cmd", help="run this command per task; {prompt} is substituted")
    ap.add_argument("--min-pass", type=float, default=0.8)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    tasks = load_tasks(Path(args.tasks))
    if not tasks:
        raise SystemExit("no tasks in " + args.tasks)

    if args.calibrate:
        bad = []
        for task in tasks:
            for kind, want in (("ref", True), ("anti", False)):
                path = Path(args.fixtures) / ("%s.%s.md" % (task["id"], kind))
                if not path.exists():
                    bad.append("%s: missing %s fixture" % (task["id"], kind))
                    continue
                result = grade(task, path.read_text(encoding="utf-8"))
                if result["passed"] != want:
                    bad.append("%s: %s fixture scored %s, wanted %s"
                               % (task["id"], kind, "pass" if result["passed"] else "fail",
                                  "pass" if want else "fail"))
        print("calibration: %s" % ("ok" if not bad else "FAILED"))
        for b in bad:
            print("  " + b)
        print("  grader passes every reference and fails every anti-reference."
              if not bad else "")
        return 0 if not bad else 1

    results = []
    for task in tasks:
        if args.cmd:
            text = run_cmd(args.cmd, task["prompt"], task["id"], Path(args.answers))
        else:
            text = read_answer(args.answers, task["id"])
        if text is None:
            results.append({"id": task["id"], "passed": False, "score": 0.0,
                            "checks": [{"kind": "answer", "pattern": "missing", "ok": False}]})
            continue
        results.append(grade(task, text))

    if args.json:
        passed, total = report(results, quiet=True)
        print(json.dumps({"passed": passed, "total": total,
                          "rate": passed / total if total else 0.0,
                          "results": results}, indent=2))
    else:
        passed, total = report(results)

    rate = passed / total if total else 0.0
    if rate < args.min_pass:
        print("\nGATE FAILED: %.0f%% < %.0f%%" % (rate * 100, args.min_pass * 100))
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
