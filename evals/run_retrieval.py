#!/usr/bin/env python3
"""Retrieval evals for the Lucid skills.

Runs the golden queries through the real CLI and scores the answers a skill
actually needs:

  route    did the request land on the right domain, and how high
  search   did the technique land on the right component, and how high
  symptom  did the situation land on the right component, and how high

A query with no hit is a miss, not an error: the point is to measure recall
against how people phrase things, not to make the corpus pass its own search.

Exit 1 when a metric falls below its threshold, so CI can gate on it.
"""

import argparse
import collections
import csv
import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
CLI = REPO / "cli" / "lucid"

# The gate. Raise a number only after a change moves it, never to make a red
# run green. `--no-gate` prints the scores without failing.
#
# The gate sits a little below the current score on purpose: it has to catch a
# regression, not fail on the noise of one query changing rank.
THRESHOLDS = {
    "route": {"top1": 0.95, "top3": 1.0},
    "search": {"p1": 0.90, "recall5": 1.0},
    "symptom": {"p1": 0.80, "recall5": 0.90},
}


def normalise(s):
    return re.sub(r"[^a-z0-9]+", " ", (s or "").lower()).strip()


def run(root, db, *args, build=False):
    cmd = [sys.executable, str(CLI), *args, "--root", str(root), "--json"]
    if db:
        cmd += ["--db", str(db)]
    p = subprocess.run(cmd, capture_output=True, text=True)
    try:
        return json.loads(p.stdout)
    except json.JSONDecodeError:
        raise SystemExit("bad output from lucid %s\n%s\n%s" % (" ".join(args), p.stdout, p.stderr))


def rank_domain(candidates, domain):
    for i, c in enumerate(candidates):
        if normalise(c.get("domain")) == normalise(domain):
            return i + 1
    return None


def rank_component(results, domain, component):
    want_d, want_c = normalise(domain), normalise(component)
    for i, r in enumerate(results):
        if normalise(r.get("domain")) != want_d:
            continue
        if not want_c or normalise(r.get("component")) == want_c:
            return i + 1
    return None


def mean(values):
    return sum(values) / len(values) if values else 0.0


def score_bucket(kind, ranks, components):
    n = len(ranks)
    if kind == "route":
        return {
            "n": n,
            "top1": mean([1.0 if r == 1 else 0.0 for r in ranks]),
            "top3": mean([1.0 if r and r <= 3 else 0.0 for r in ranks]),
            "mrr": mean([1.0 / r if r else 0.0 for r in ranks]),
            "component": mean([1.0 if c else 0.0 for c in components]),
        }
    return {
        "n": n,
        "p1": mean([1.0 if r == 1 else 0.0 for r in ranks]),
        "recall5": mean([1.0 if r and r <= 5 else 0.0 for r in ranks]),
        "mrr": mean([1.0 / r if r else 0.0 for r in ranks]),
    }


def main():
    ap = argparse.ArgumentParser(description="Score Lucid retrieval against a golden set")
    ap.add_argument("--root", default=str(REPO / "skills"))
    ap.add_argument("--db", default=str(REPO / "index" / "lucid.db"))
    ap.add_argument("--file", default=str(Path(__file__).with_name("retrieval.tsv")))
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--no-gate", action="store_true")
    ap.add_argument("--show", type=int, default=20)
    args = ap.parse_args()

    db = Path(args.db)
    if not db.exists():
        built = run(args.root, args.db, "index")
        if not built.get("ok", True):
            raise SystemExit("could not build index: %s" % built)

    rows = list(csv.DictReader(open(args.file, encoding="utf-8"), delimiter="\t"))
    ranks = collections.defaultdict(list)
    comps = collections.defaultdict(list)
    failures = []

    for row in rows:
        kind, query = row["kind"], row["query"]
        split = (row.get("split") or "dev").strip() or "dev"
        expected = "%s/%s" % (row["expected_domain"], row["expected_component"])
        if kind == "route":
            data = run(args.root, args.db, "route", query, "--limit", "5").get("data", {})
            candidates = data.get("candidates", [])
            rank = rank_domain(candidates, row["expected_domain"])
            got = candidates[0]["domain"] if candidates else "(none)"
            hit = bool(candidates) and normalise(candidates[0].get("component")) == normalise(
                row["expected_component"])
            comps[(kind, split)].append(hit)
            comps[kind].append(hit)
        elif kind == "search":
            data = run(args.root, args.db, "search", query, "--limit", "10").get("data", {})
            results = data.get("results", [])
            rank = rank_component(results, row["expected_domain"], row["expected_component"])
            got = "%s/%s" % (results[0]["domain"], results[0].get("component")) if results else "(none)"
        elif kind == "symptom":
            data = run(args.root, args.db, "symptoms", query, "--limit", "10").get("data", {})
            results = data.get("results", [])
            rank = rank_component(results, row["expected_domain"], row["expected_component"])
            got = "%s/%s" % (results[0]["domain"], results[0].get("component")) if results else "(none)"
        else:
            raise SystemExit("unknown kind: " + kind)

        ranks[kind].append(rank)
        ranks[(kind, split)].append(rank)
        if rank is None or rank > 1:
            failures.append({"kind": kind, "split": split, "query": query,
                             "expected": expected, "got": got, "rank": rank})

    scores = {kind: score_bucket(kind, ranks[kind], comps.get(kind, []))
              for kind in ("route", "search", "symptom") if ranks[kind]}
    splits = {}
    for split in sorted({k[1] for k in ranks if isinstance(k, tuple)}):
        splits[split] = {kind: score_bucket(kind, ranks[(kind, split)], comps.get((kind, split), []))
                         for kind in ("route", "search", "symptom") if ranks[(kind, split)]}

    gate_failures = []
    if not args.no_gate:
        for kind, bucket in scores.items():
            for metric, floor in THRESHOLDS.get(kind, {}).items():
                if bucket.get(metric, 0) < floor:
                    gate_failures.append("%s.%s %.1f%% < %.0f%%"
                                         % (kind, metric, bucket[metric] * 100, floor * 100))

    result = {"ok": not gate_failures, "scores": scores, "splits": splits,
              "thresholds": THRESHOLDS, "failures": failures,
              "gate_failures": gate_failures}
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print("%-8s %4s  %8s %8s %8s  %s" % ("kind", "n", "top1/p1", "top3/r5", "mrr", "component"))
        for kind in ("route", "search", "symptom"):
            b = scores.get(kind)
            if not b:
                continue
            if kind == "route":
                print("%-8s %4d  %7.1f%% %7.1f%% %8.2f  %5.1f%%" %
                      (kind, b["n"], b["top1"] * 100, b["top3"] * 100, b["mrr"],
                       b["component"] * 100))
            else:
                print("%-8s %4d  %7.1f%% %7.1f%% %8.2f" %
                      (kind, b["n"], b["p1"] * 100, b["recall5"] * 100, b["mrr"]))
        for split, buckets in splits.items():
            print("\n%s split:" % split)
            for kind in ("route", "search", "symptom"):
                b = buckets.get(kind)
                if not b:
                    continue
                if kind == "route":
                    print("  %-8s %4d  %7.1f%% %7.1f%% %8.2f" %
                          (kind, b["n"], b["top1"] * 100, b["top3"] * 100, b["mrr"]))
                else:
                    print("  %-8s %4d  %7.1f%% %7.1f%% %8.2f" %
                          (kind, b["n"], b["p1"] * 100, b["recall5"] * 100, b["mrr"]))
        if failures:
            print("\nmisses (%d):" % len(failures))
            for f in failures[:args.show]:
                print("  %-7s %-52s expected %-40s got %s"
                      % (f["kind"], f["query"][:52], f["expected"], f["got"]))
            if len(failures) > args.show:
                print("  ... %d more" % (len(failures) - args.show))
        if gate_failures:
            print("\nGATE FAILED:")
            for g in gate_failures:
                print("  " + g)
        else:
            print("\ngate passed")
    return 1 if gate_failures else 0


if __name__ == "__main__":
    sys.exit(main())
