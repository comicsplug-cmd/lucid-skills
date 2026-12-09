---
id: iac
component: iac
domain: devops
summary: Keep state remote and locked, and review the plan rather than the diff.
load_when: Managing infrastructure with Terraform or an equivalent — "someone changed production by hand and the plan wants to recreate the database".
bends_when: the resource is stateful — a replacement in the plan is data loss, and the diff reads like a version bump
sources: [terraform-docs, terraformweekly, lastweekinaws]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**State is the system's memory of what exists.** A local copy that is lost leaves the tool unable to know whether a resource is managed or foreign. → Keep state remote and locked, with one state per environment and blast radius.

**The diff describes the code; the plan describes the provider.** A one-line version change can mean a replacement, and only the plan says so. → Review the plan and read the replacement lines before approving.

**For a stateful resource, replacement is data loss with a confirmation prompt.** The plan reads like a version bump while the provider tears down the database. → Import existing resources and treat every replacement of state as an outage.

**A module wrapping a whole environment cannot be reasoned about.** It has no testable boundary and no safe reuse. → Keep modules small and versioned and pin provider versions.

**An apply from a laptop is how drift begins.** It uses whatever state and credentials that laptop happens to have. → Run plan on every pull request and apply only from the pipeline against the same state.

## What good looks like

Every resource exists because a commit says so. State is remote and locked, plans are reviewed before they are applied, and applying happens in a pipeline rather than on a laptop.

## How to

1. One state per environment and per blast radius. A shared state means one plan can touch staging and production together, which is the definition of a bad afternoon.
2. Remote state with locking — object storage plus a lock table, or the platform's managed equivalent. Local state is a file that gets lost and a lock that does not exist.
3. Review the plan, not the diff. The diff shows what the code changed; the plan shows what the provider will do, including replacements you did not intend.
4. Read `-/+` before approving. A replacement of a database, a load balancer or a certificate appears as a one-line change and behaves as an outage.
5. Keep modules small and versioned. A module that wraps a whole environment cannot be tested, reused or reasoned about.
6. Import existing resources instead of recreating them. Recreating a stateful resource is data loss with a confirmation prompt.
7. Run `plan` on every pull request and `apply` only from the pipeline, against the same state. A human applying locally is how drift begins.

## Worked example

```
-/+ aws_db_instance.main   (forces replacement: engine_version)
      engine_version: "16.3" -> "16.4"
```

One line, one replacement, one outage — unless the plan was read before it was applied.

## Variations

- **Pulumi and CDK** use a real language, which brings loops and tests, and also brings the temptation to compute infrastructure at apply time.
- **Terragrunt** reduces duplication across environments and adds a layer whose own behaviour must be understood.
- **GitOps controllers** reconcile continuously, which removes the apply step and makes drift a diff rather than an incident.
- **Provider upgrades** change plan output without changing your code; pin the provider version and read the changelog.

## Where this bends

Assumes the plan is a diff. Where the resource is stateful, a replacement is data loss and the plan reads like a version bump. `terraform-docs`

## Signals you got it wrong

- State in a local file, or in a bucket with no locking.
- `apply` run from a laptop during an incident.
- Plans approved without reading the `-/+` lines.
- Manual console changes, discovered when the next plan proposes to undo them.
- One module that wraps the entire environment and is edited by everyone.
