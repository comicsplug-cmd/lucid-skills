---
id: cloud-identity
component: cloud-identity
domain: security
summary: Give every workload its own identity and the smallest role that does the job, then prove it with a denied call.
load_when: Wiring a service to a cloud resource — "we put the admin key in an environment variable because it was faster".
bends_when: the workload cannot assume a role — a legacy process with a static key on disk gives smallest-role advice nothing to attach to
sources: [cloudseclist, owasp-asvs]
verified: 2026-12-08
recheck_by: 2027-03-08
---

## Principles

**A key that works everywhere is worth stealing everywhere.** A shared long-lived credential gives a compromise of one process the reach of all of them. → Give each workload its own identity and scope the role to the resources it touches.

**Advice to assume a role needs something to attach it to.** A legacy process with a static key on disk has no platform-issued identity, so smallest-role guidance has no handle. → Provide workload identity federation or a platform role before asking for least privilege.

**A trust policy with a wildcard is a role anyone can assume.** The permission looks narrow while the path into it is open. → Review cross-account roles and identity providers for wildcards and test with a call that should be denied.

**Deploy and run permissions have different blast radii.** A pipeline that can delete a database eventually will, at the worst moment. → Separate deploy-time from run-time permissions and cap broad roles with permission boundaries.

**An untested policy is a guess.** Policy simulators know only what was configured, not what the service actually accepts. → Make a call the role should refuse and confirm the denial, then alert on privilege changes and denied-call spikes.

## What good looks like

Every workload assumes its own role, scoped to the resources it touches. There are no long-lived access keys. A permission change is a reviewable diff, and the blast radius of a compromised service is the resources in its role.

## How to

1. Give each workload an identity — a service account, an instance role, a workload identity federation — rather than a shared key. A key that works everywhere is a key that is worth stealing.
2. Scope the role to resources and actions: a bucket prefix, a table, a specific queue. `s3:*` on `*` is the default in every tutorial and the finding in every audit.
3. Long-lived access keys have no place in the design. Where a vendor requires one, rotate on a schedule and store it in a secret manager, not an environment variable in a manifest.
4. Separate deploy-time from run-time permissions. A pipeline that can delete a database is a pipeline that will, at 5pm on a Friday.
5. Test the boundary: make a call the role should not allow and confirm it is denied. An untested policy is a guess, and IAM simulators only know what you told them.
6. Review trust relationships — cross-account roles, OIDC providers, and any `*` in a trust policy. A confused-deputy path is a role that anyone can assume.
7. Log and alert on privilege changes and on `AccessDenied` spikes, which are the signature of both an attack and a broken deploy.

## Worked example

```json
{ "Effect": "Allow",
  "Action": ["s3:GetObject", "s3:PutObject"],
  "Resource": "arn:aws:s3:::acme-invoices/${aws:PrincipalTag/tenant}/*" }
```

The resource pattern carries the tenancy, so the role cannot reach another tenant's prefix.

## Variations

- **Workload identity federation** removes the key entirely — the platform issues a short-lived token bound to the workload.
- **Permission boundaries** cap what an otherwise over-broad role can do, which contains a mistake without a full redesign.
- **Break-glass roles** need a reason, a time limit and an alert; a permanent admin role is not break-glass.
- **Multi-cloud** multiplies the models; the principle is the same and the tooling is not.

## Where this bends

Assumes the workload can hold an identity. A legacy process with a static key baked into an image has nothing
to attach a role to; the first step is a platform that can issue one. `cloudseclist`

## Signals you got it wrong

- One access key shared by three services, in an environment variable.
- A role with `*` on `*` because the policy was "hard to get right".
- Deploy credentials that can also read customer data.
- No test that a forbidden action is actually denied.
- Privilege escalation with no alert, discovered in an audit a quarter later.
