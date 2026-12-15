---
name: lucid-updater
lucid: updater
lucid_version: {{VERSION}}
agent_created: true
description: |
  Dev-only updater loop for the Lucid corpus. Picks the next gap with `lucid next <store>`,
  writes law records and guides into the JSONL store, then gates with `lucid gate <store>`
  and checks budgets with `lucid compile <store> --check`. Never writes a claim without a
  fetched, reachable source. One domain per run, commit once, stop.
  Use only when expanding or auditing the Lucid corpus repository itself.
---

# Lucid Updater

One gap per run: pick it, research it, write it into `corpus/<domain>/`, gate it, compile-check it,
commit once, stop.

1. `lucid next corpus` — the domain/component with the thinnest guide coverage.
2. Read the component's laws (`lucid laws <domain>/<Component>`); open the store record you will change.
3. Fetch the source; quote it verbatim with its locator; add or reuse a `sources.jsonl` record.
4. Write the guide (`guides.jsonl`) citing the laws it applies; update the law `guides` list back.
5. `lucid gate corpus` — fail-closed: fix every error before continuing.
6. `lucid compile corpus --check` — token budgets must hold.
7. Commit the store and the regenerated `out/` payloads in one commit.
