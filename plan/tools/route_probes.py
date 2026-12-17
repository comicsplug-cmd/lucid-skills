#!/usr/bin/env python3
"""Router probe battery (DELIVERY.md §10): re-run after every corpus wave.

Usage: python3 plan/tools/route_probes.py [--binary target/release/lucid] [--verbose]

Each in-domain probe names the domain that must win. The brief gates on the best single
guide score (`brief_from_hits`), so that is the metric calibrated here: in-domain probes
need best.domain == expected and best.score >= τ; off-domain probes need best.score < τ.
Domain scores (sum of top-2 guides) are printed for context. Exit 1 on any failure.
"""
import argparse
import json
import subprocess
import sys

# (query, expected domain or None for off-domain)
PROBES = [
    # --- pilot: cli
    ("my cli hangs waiting for confirmation in CI", "cli"),
    ("design a subcommand tree for my tool", "cli"),
    ("exit code for failed command", "cli"),
    ("stdout stderr", "cli"),
    ("command line flags", "cli"),
    # --- pilot: rust
    ("borrow checker complains about two mutable borrows", "rust"),
    ("threads for parallel work", "rust"),
    ("unwrap vs question mark", "rust"),
    ("how do I avoid cloning when borrowing", "rust"),
    ("lifetime annotation elision", "rust"),
    # --- statistics
    ("my A/B test has a tiny sample size", "statistics"),
    ("Simpson's paradox in my conversion table", "statistics"),
    ("is this correlation evidence of causation", "statistics"),
    ("confidence interval for a proportion", "statistics"),
    # --- learning
    ("design a study plan with spaced repetition", "learning"),
    ("how to remember this material in a month", "learning"),
    ("flashcards versus rereading the textbook", "learning"),
    # --- networking
    ("api calls are slow, how many round trips", "networking"),
    ("dns resolution fails intermittently", "networking"),
    ("tls handshake error on client connect", "networking"),
    # --- media
    ("ffmpeg transcode mp4 to webm", "media"),
    ("audio and video drift out of sync", "media"),
    ("which codec for streaming delivery", "media"),
    # --- graphics
    ("z-fighting between two coplanar surfaces", "graphics"),
    ("write a fragment shader for lighting", "graphics"),
    ("webgl canvas is black after render", "graphics"),
    # --- machine-learning
    ("my model overfits the training set", "machine-learning"),
    ("choose a metric for imbalanced classification", "machine-learning"),
    ("validation loss is rising while training loss falls", "machine-learning"),
    # --- data-engineering
    ("backfill last month's events into the warehouse", "data-engineering"),
    ("design an incremental load pipeline", "data-engineering"),
    ("schema contract between producer and warehouse", "data-engineering"),
    # --- open-source
    ("triage stale GitHub issues", "open-source"),
    ("choose a license for my library", "open-source"),
    ("review an external contributor's pull request", "open-source"),
    # --- ios
    ("swiftui view does not update when state changes", "ios"),
    ("persist models with swiftdata", "ios"),
    ("navigation stack deep link in swiftui", "ios"),
    # --- programming
    ("extract a shared abstraction from duplicated code", "programming"),
    ("this function is too long to read", "programming"),
    ("name a boolean variable", "programming"),
    ("big O of a nested loop", "programming"),
    # --- web
    ("add a dark mode toggle", "web"),
    ("hydration mismatch in my server rendered app", "web"),
    ("service worker cache is stale after deploy", "web"),
    ("improve largest contentful paint on the landing page", "web"),
    ("consent banner must block analytics tags", "web"),
    ("validate a form without annoying the user", "web"),
    # --- backend
    ("design cursor pagination for my api", "backend"),
    ("idempotency key for payment retries", "backend"),
    ("return 429 with retry-after", "backend"),
    ("etag conditional requests", "backend"),
    ("dead letter queue for failed messages", "backend"),
    # --- ui
    ("fix contrast ratio on my buttons", "ui"),
    ("build a type scale with a modular ratio", "ui"),
    ("design an icon family on a grid", "ui"),
    ("empty state for my dashboard", "ui"),
    # --- database
    ("slow query, read the execution plan", "database"),
    ("n+1 queries on my list page", "database"),
    ("zero-downtime migration for a renamed column", "database"),
    ("restore drill for my postgres backup", "database"),
    ("staged cutover for replacing a legacy service", "architecture"),
    ("bounded context ownership of one flow", "architecture"),
    # --- security
    ("prevent xss in user comments", "security"),
    ("session fixation after login", "security"),
    ("iam role trust policy wildcard", "security"),
    ("secret committed to git history", "security"),
    # --- architecture
    ("design a circuit breaker for my service", "architecture"),
    ("zero-downtime database migration strategy", "database"),
    ("ADR status field and supersession", "architecture"),
    ("tenant isolation in shared database", "architecture"),
    # --- code-review
    ("check scope and cognitive load in a review", "code-review"),
    ("review comments with reasons not opinions", "code-review"),
    ("split a large diff into smaller changes", "code-review"),
    ("review tests as part of the change", "code-review"),
    # --- ai-engineering
    ("prompt injection in retrieved documents", "ai-engineering"),
    ("llm token cost per request", "ai-engineering"),
    ("calibrate llm judge against human labels", "ai-engineering"),
    ("structured output json schema strict validation", "ai-engineering"),
    ("agent memory path traversal", "ai-engineering"),
    # --- off-domain: must be rejected
    ("write a cover letter", None),
    ("git rebase conflict", None),
    ("make the settings form less of a wall", None),
    ("what is the capital of France", None),
    ("translate this sentence into German", None),
    ("plan my wedding seating chart", None),
]


def run(binary, query):
    proc = subprocess.run([binary, "route", query, "--json", "--limit", "40"],
                          capture_output=True, text=True)
    try:
        hits = json.loads(proc.stdout)["data"]["hits"]
    except Exception:
        return [], proc.stderr.strip()
    by_domain = {}
    for h in hits:
        by_domain.setdefault(h["domain"], []).append(h["score"])
    scores = sorted(((d, sum(v[:2])) for d, v in by_domain.items()),
                    key=lambda kv: (-kv[1], kv[0]))
    best = hits[0] if hits else None
    return (best["domain"] if best else "-", best["score"] if best else 0.0), scores, ""


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", default="target/release/lucid")
    ap.add_argument("--tau", type=float, default=None)
    ap.add_argument("--verbose", action="store_true")
    args = ap.parse_args()
    tau = args.tau
    if tau is None:
        import os
        tau = float(os.environ.get("LUCID_TAU", "9.0"))
    failures = []
    in_scores, off_scores = [], []
    for query, expected in PROBES:
        (top_domain, top_score), scores, err = run(args.binary, query)
        if err:
            failures.append(f"{query!r}: router error {err}")
            continue
        if expected is None:
            off_scores.append((top_score, query, top_domain))
            if top_score >= tau:
                failures.append(f"OFF-DOMAIN accepted {query!r}: {top_domain} {top_score:.1f} >= tau {tau}")
        else:
            in_scores.append((top_score, query, expected, top_domain))
            if top_domain != expected:
                runner = ", ".join(f"{d} {s:.1f}" for d, s in scores[:3])
                failures.append(f"MISROUTE {query!r}: want {expected}, best guide {top_domain} "
                                f"{top_score:.1f}; domain scores {runner or 'no hits'}")
            elif top_score < tau:
                failures.append(f"WEAK {query!r}: {expected} {top_score:.1f} < tau {tau}")
        if args.verbose:
            print(f"{top_score:6.1f} {top_domain:18} want {expected or 'REJECT':18} {query}")
    in_scores.sort()
    off_scores.sort(reverse=True)
    print(f"\nprobes: {len(in_scores)} in-domain, {len(off_scores)} off-domain, tau {tau}")
    print("weakest in-domain:", "; ".join(f"{q!r} {s:.1f} ({d})" for s, q, d, _ in in_scores[:4]))
    print("strongest off-domain:", "; ".join(f"{q!r} {s:.1f} ({d})" for s, q, d in off_scores[:4]))
    if in_scores and off_scores:
        low, high = off_scores[0][0], in_scores[0][0]
        if low < high:
            print(f"separation: off-domain max {low:.1f} < in-domain min {high:.1f}; "
                  f"safe tau in ({low:.1f}, {high:.1f}]")
        else:
            print(f"NO SEPARATION: off-domain max {low:.1f} >= in-domain min {high:.1f}")
    for f in failures:
        print("FAIL", f)
    print(f"\n{len(failures)} failure(s)")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
