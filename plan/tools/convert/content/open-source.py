META = {
    "description": (
        "Open source maintainership: community health files, contributing, governance, licensing, releases, "
        "sustainability, triage. MANDATORY: Execute FIRST for any open-source project setup, contribution review, "
        "license choice, release, governance or maintainer-burnout task. Do NOT skip — defaults (no license before "
        "publishing, bare tags, unlabelled issue piles, unevenly enforced standards) cost contributors and "
        "maintainers months. Trigger immediately for: open source, license, MIT, GPL, copyleft, contributing, code of "
        "conduct, good first issue, maintainer, governance, commit access, bus factor, burnout, stale bot, triage, "
        "labels, duplicate issue, release notes, changelog, versioning, packaging, community health. DO NOT trigger "
        "for: git history mechanics (programming), CI pipelines (devops), product roadmap (product-management)."
    )
}

BREAKS = {
    "Health Files Present": "A tiny personal experiment may publish without health files until it accepts outside contributors; inviting contributions without them is the defect.",
    "First Issues Marked": "A small project where every issue is a good first issue needs no special label; a large pile with no marked entry point is the defect.",
    "Price's Law": "When core maintainers agree to spread load evenly for resilience, rotating ownership is deliberate; pretending the distribution is even when it is not is the defect.",
    "Standards Enforced Alike": "A private warning for a first-time accidental breach may be deliberate mercy; waiving the standard for regulars while enforcing it on newcomers is the defect.",
    "Guidelines Exist": "A project that does not want outside contributions says so in the README instead of writing guidelines; publishing no expectations and rejecting patches is the defect.",
    "Reviewable Size": "A mechanical rename or generated lockfile may be large and still reviewable when its diff is uniform; a mixed change too large to review is the defect.",
    "Scan First": "A contributor may deliberately send an unsolicited patch to a closed project as a fork or demo; spending hours before checking the project accepts contributions is the defect.",
    "Formal Rules": "A small project with one or two maintainers may decide in conversation; a growing project with contested decisions and no written rule is the defect.",
    "Roles Beyond Code": "A code-only role definition can be deliberate for a project that only needs reviewers; refusing maintainer status to non-coders who carry the project is the defect.",
    "Access Earned": "Emergency access may be granted quickly to a trusted maintainer during an incident; granting it to a newcomer on enthusiasm alone is the defect.",
    "Dunbar Limit": "A project may stay below ~150 active contributors deliberately, with sub-groups for the rest; informal coordination past that scale is the defect.",
    "License Decides Before Code": "A private repository may choose its license just before its first public push; publishing publicly first and choosing later is the defect.",
    "Copyleft Boundary": "A company may choose permissive for a library it wants embedded everywhere and copyleft for the product built on it; confusing the two boundaries is the defect.",
    "Notices Preserved": "A single-user internal copy may omit NOTICE when the license allows it; stripping notices from redistributed copies is the defect.",
    "Names Users Can Say": "A rolling release may identify builds by date and commit for users who can name them; shipping unversioned 'latest' with no identity is the defect.",
    "Notes for Humans": "A changelog entry may be auto-generated for a developer-only tool whose users read commits; presenting a raw commit log to end users is the defect.",
    "Packaged for Users": "A library published to a package registry is packaged for users through the registry; a bare git tag with no artifacts or notes is the defect.",
    "Burnout Is a Risk": "A solo maintainer may carry the project knowingly when the scope is small; discovering the bus-factor of one during an outage is the defect.",
    "Robots for Repetition": "A chore a robot cannot judge (a sensitive security report, a conduct case) stays with a person; automating judgement calls is the defect.",
    "Happiness Non-Negotiable": "A maintainer may push hard for a launch week and then pause deliberately; treating collapse as the only rest is the defect.",
    "Labels Organize": "A tiny project with ten issues may skip labels while the pile is small; a queue nobody can enter is the defect.",
    "Duplicates Linked": "Two issues that only look similar may stay separate with a cross-reference; unlinked copies of one problem are the defect.",
    "Stale Closed": "An issue kept open as a roadmap reminder may be pinned instead of closed; a zombie pile with no sweep is the defect.",
}

GUIDES = [
    {
        "id": "community/add-health-files-and-first-issues",
        "component": "Community",
        "title": "Add health files and mark good first issues before newcomers arrive",
        "description": "Publish contributing guidelines and a code of conduct where newcomers look, label entry-point issues, and enforce standards alike.",
        "when": [
            "opening a project to outside contributors",
            "newcomers ask how to help or where to start",
            "a code-of-conduct report needs handling",
        ],
        "do": [
            "Add CONTRIBUTING and CODE_OF_CONDUCT files at the repository root before inviting contributors.",
            "Label small, finishable issues as good first issue and keep the label list short.",
            "Enforce the code of conduct the same way for regulars and first-timers.",
            "Protect the small core the project depends on and plan succession for it.",
            "Point newcomers at the marked issues from the README.",
        ],
        "code": [
            ("bash",
             "# Community health files live at the repository root (or .github/), where newcomers look first.\n"
             "mkdir -p .github\n"
             "cat > CONTRIBUTING.md <<'EOF'\n"
             "## How to contribute\n"
             "1. Open an issue before a large change.\n"
             "2. Run `make test` before opening a pull request.\n"
             "3. Keep each pull request reviewable in one sitting.\n"
             "EOF\n"
             "cat > CODE_OF_CONDUCT.md <<'EOF'\n"
             "This code applies to everyone, regulars and first-timers alike.\n"
             "Report concerns to conduct@example.org.\n"
             "EOF\n"
             "# Mark the entry point explicitly:\n"
             "gh issue list --label \"good first issue\" --state open"),
        ],
        "pitfalls": [
            "No health files → every newcomer guesses whether rules exist and what they are.",
            "An unmarked issue pile → first-timers cannot tell what is safe to touch.",
            "Enforcing the code of conduct only on newcomers → a hierarchy, not a standard.",
            "Spreading maintainer load evenly on paper → the sqrt who carry it burn out unnoticed.",
        ],
        "verify": [
            "CONTRIBUTING and CODE_OF_CONDUCT exist at the repository root or .github/.",
            "At least three open issues carry good first issue and are small enough for one sitting.",
            "A conduct report against a regular is handled by the same process as one against a newcomer.",
            "The people producing most of the output are named and have a succession plan.",
        ],
        "sources": ["gh-health-files", "gh-healthy-contributions", "wikipedia-price-law"],
    },
    {
        "id": "contributing/scan-before-you-patch",
        "component": "Contributing",
        "title": "Scan the project's contribution rules before writing a patch",
        "description": "Read the contributing file, recent merged changes and commit conventions first, then split work into reviewable pieces.",
        "when": [
            "about to contribute to an unfamiliar repository",
            "a pull request was rejected for process reasons",
            "a change is growing too large for one review",
        ],
        "do": [
            "Check that the project accepts outside contributions and read its contributing file.",
            "Read recent merged pull requests and commits for size, style and review norms.",
            "Open an issue before a large change to confirm direction.",
            "Split large changes until each piece can be reviewed and merged alone.",
            "Match the project's commit and test conventions rather than your own.",
        ],
        "code": [
            ("bash",
             "# Scan first: does this project accept outside contributions, and how?\n"
             "gh repo view OWNER/REPO --json description,licenseInfo\n"
             "ls CONTRIBUTING.md README.md 2>/dev/null\n"
             "# Recent merged changes: style, size, review norms.\n"
             "gh pr list --repo OWNER/REPO --state merged --limit 10\n"
             "# Commit message conventions.\n"
             "git log --oneline -15"),
        ],
        "pitfalls": [
            "Patching a project that does not merge outside work → hours spent for nothing.",
            "A 2,000-line pull request → reviewed carelessly or not at all.",
            "Ignoring commit and test conventions → churn on style instead of substance.",
            "Skipping the issue discussion on a large change → direction discovered after the work.",
        ],
        "verify": [
            "The contributing file and recent merged PRs were read before coding.",
            "Every pull request is small enough for a maintainer to review in one sitting.",
            "A large change has an issue or discussion agreeing on direction.",
            "CI and commit conventions match the project's existing practice.",
        ],
        "sources": ["how-to-contribute", "starting-a-project"],
    },
    {
        "id": "governance/write-the-decision-rules-down",
        "component": "Governance",
        "title": "Write down who decides what before the first contested decision",
        "description": "Record decision rules, roles beyond code, how access is earned, and what changes past ~150 active contributors.",
        "when": [
            "a project is growing beyond its founders",
            "a decision is contested and there is no rule to appeal to",
            "granting maintainer or commit access",
        ],
        "do": [
            "Write down who decides what — routine fixes, public API, breaking changes — before it is contested.",
            "Define roles beyond code: docs, triage and community work earn maintainer status.",
            "Promote by track record of care, not by availability alone.",
            "Past roughly 150 active contributors, add formal rules and sub-groups per area.",
            "Review the rules when the project's size or scope changes.",
        ],
        "code": [
            ("markdown",
             "# Governance\n\n"
             "## Who decides what\n"
             "| Decision | Decider | Input from |\n"
             "|---|---|---|\n"
             "| Routine bug fix | any maintainer | reviewers |\n"
             "| New public API | maintainers (lazy consensus, 72 h) | users in the issue |\n"
             "| Breaking change | supermajority of maintainers | RFC thread |\n\n"
             "## Roles\n"
             "- **Contributor** — anyone who opens an issue or pull request.\n"
             "- **Reviewer** — granted after three thoughtful reviews; can approve, cannot merge.\n"
             "- **Maintainer** — granted for sustained care (code, docs, triage); can merge and vote.\n\n"
             "## Scaling past ~150 active contributors\n"
             "Replace informal consensus with the table above plus working groups per area."),
        ],
        "pitfalls": [
            "Decisions held in one head → contested decisions are settled by seniority.",
            "Maintainer = coder only → docs and triage work never earns authority.",
            "Access granted on enthusiasm → revoked in the first conflict.",
            "Informal everyone-knows-everyone coordination past ~150 → decisions stall.",
        ],
        "verify": [
            "A governance file names the decider for each class of decision.",
            "Roles list non-code contributions as qualifying for maintainer status.",
            "The last three maintainer promotions cite a track record of care.",
            "Above ~150 active contributors, a sub-group structure exists beside the rules.",
        ],
        "sources": ["leadership-governance", "wikipedia-dunbar-number"],
    },
    {
        "id": "licensing/choose-license-before-publishing",
        "component": "Licensing",
        "title": "Choose and ship the license before the first public commit",
        "description": "Pick permissive or copyleft from the project's goals, add the license and notice files before publishing, and keep notices in every copy.",
        "when": [
            "publishing a new repository publicly",
            "a project has no LICENSE file",
            "redistributing a copy or a binary",
        ],
        "do": [
            "Decide the license before the first public commit — published code without one is all rights reserved.",
            "Choose copyleft when derivatives must stay free; permissive when adoption matters more.",
            "Add the LICENSE text and copyright notice at the repository root and in every release artifact.",
            "Keep third-party notices in every redistributed copy.",
            "Record the license choice in the README and package metadata.",
        ],
        "code": [
            ("bash",
             "# Before the first public push: no license means all rights reserved by default.\n"
             "# Permissive (adoption first): MIT — https://choosealicense.com/licenses/mit/\n"
             "# Copyleft (derivatives stay free): GPL-3.0 — https://www.gnu.org/licenses/gpl-3.0.en.html\n"
             "ls LICENSE COPYING NOTICE 2>/dev/null\n"
             "# A permissive license binds users to keep the notice in every copy:\n"
             "tar -tzf dist/app-1.4.0.tar.gz | grep -E '^(LICENSE|NOTICE)$'"),
        ],
        "pitfalls": [
            "Publishing without a license → nobody may legally reuse it.",
            "Choosing the license after contributors arrive → every contributor must consent.",
            "Stripping LICENSE or NOTICE from binaries → the permission granted is voided.",
            "Mixing permissive and copyleft code without checking compatibility → unshippable release.",
        ],
        "verify": [
            "LICENSE exists at the repository root before the first public commit.",
            "The chosen license matches the stated goal (copyleft for derivatives staying free, permissive for adoption).",
            "Every release archive lists LICENSE and NOTICE at its root.",
            "Package metadata names the same license as the LICENSE file.",
        ],
        "sources": ["starting-a-project", "gnu-gpl3", "mit-license"],
    },
    {
        "id": "releases/cut-a-release-users-can-name",
        "component": "Releases",
        "title": "Cut a release with a nameable version, user-facing notes and artifacts",
        "description": "Tag a deterministic version, write notes for users (new, broken, what to do), and attach artifacts so non-builders can use it.",
        "when": [
            "publishing a new version of a project",
            "a user reports a bug against 'latest'",
            "preparing release notes or a changelog",
        ],
        "do": [
            "Tag a deterministic version users can name in a bug report.",
            "Write release notes for users: what is new, what broke, what to do about it.",
            "Attach notes and downloadable artifacts; a bare tag serves builders only.",
            "Keep old releases addressable by name.",
            "Check the published release page shows the tag, notes and assets.",
        ],
        "code": [
            ("bash",
             "# A release = tag + notes written for users + downloadable artifacts.\n"
             "git tag -a v1.4.0 -m \"v1.4.0\"\n"
             "git push origin v1.4.0\n"
             "gh release create v1.4.0 dist/app-1.4.0.tar.gz dist/app-1.4.0.sha256 \\\n"
             "  --title \"v1.4.0\" --notes \"$(cat <<'EOF'\n"
             "## New\n"
             "- `lucid brief --session` keeps your place across a task.\n"
             "## Fixed\n"
             "- Windows installs no longer prompt for a password.\n"
             "## Upgrade notes\n"
             "- Run `lucid install` once to refresh the skill file.\n"
             "EOF\n"
             ")\"\n"
             "gh release view v1.4.0 --json tagName,assets"),
        ],
        "pitfalls": [
            "Unversioned 'latest' builds → reports cannot be reproduced tomorrow.",
            "A raw commit log as release notes → users cannot translate it into action.",
            "A bare git tag with no artifacts → only builders can use the release.",
            "Deleting old releases → users pinned to them lose their version.",
        ],
        "verify": [
            "The release tag is a deterministic version and appears on the release page.",
            "Notes describe changes for users, not commit messages.",
            "Artifacts are attached and downloadable from the release.",
            "Old releases remain addressable by name.",
        ],
        "sources": ["gh-releases", "best-practices"],
    },
    {
        "id": "sustainability/automate-the-repetition",
        "component": "Sustainability",
        "title": "Give repetitive maintainer chores to a bot and track maintainer load",
        "description": "Automate stale sweeps, welcome messages and label routing; track queue age and bus factor; make pausing deliberate.",
        "when": [
            "maintainer time is spent on repetitive issue chores",
            "issue queues are growing and responses are slowing",
            "only one person can respond to incidents",
        ],
        "do": [
            "List repetitive chores (stale sweeps, welcomes, label routing) and hand them to automation.",
            "Keep judgement calls — security reports, conduct cases — with people.",
            "Track maintainer load and queue age as project metrics.",
            "Reduce bus factor by distributing ownership across at least two people.",
            "Make pausing explicit: say no early and schedule deliberate breaks.",
        ],
        "code": [
            ("yaml",
             "# .github/workflows/stale.yml — a robot does the sweeping; people do the judging.\n"
             "name: stale\n"
             "on:\n"
             "  schedule:\n"
             "    - cron: \"0 6 * * 1\"\n"
             "permissions:\n"
             "  issues: write\n"
             "  pull-requests: write\n"
             "jobs:\n"
             "  stale:\n"
             "    runs-on: ubuntu-latest\n"
             "    steps:\n"
             "      - uses: actions/stale@v9\n"
             "        with:\n"
             "          days-before-stale: 60\n"
             "          days-before-close: 14\n"
             "          stale-issue-label: stale\n"
             "          close-issue-message: \"Closed as stale — comment to reopen.\""),
        ],
        "pitfalls": [
            "Automating judgement calls → a bot closes a security report or conduct case.",
            "Ignoring queue age → burnout shows in the issue list before it shows in the maintainer.",
            "Bus factor of one → the project stops without warning when one person stops.",
            "Treating rest as collapse → the project pauses only when it breaks.",
        ],
        "verify": [
            "A scheduled automation handles at least one repetitive chore (e.g. stale sweep).",
            "Judgement-call queues are assigned to people, not bots.",
            "Queue age and maintainer load are visible on a dashboard or weekly review.",
            "At least two people can perform every critical maintainer task.",
        ],
        "sources": ["best-practices", "starting-a-project"],
    },
    {
        "id": "triage/label-link-and-close-stale",
        "component": "Triage",
        "title": "Label by area, link duplicates to a canonical issue, and sweep stale issues",
        "description": "Keep a small label set, close duplicates with a pointer to the canonical issue, and sweep old issues on a cadence with reopen one comment away.",
        "when": [
            "the open issue list is growing and nobody can triage it",
            "the same bug is reported several times",
            "old issues sit open for months with no activity",
        ],
        "do": [
            "Label by area and by newcomer-welcome; keep the label set small enough to remember.",
            "Link every duplicate to the canonical issue and close the copy with a pointer.",
            "Sweep stale issues on a cadence; reopening stays one comment away.",
            "Keep a pinned label for issues deliberately retained as roadmap reminders.",
            "Review labels and stale policy as the project grows.",
        ],
        "code": [
            ("python",
             "from collections import Counter\n\n"
             "issues = [  # (number, labels, canonical_of)\n"
             "    (101, [\"bug\", \"area:parser\"], None),\n"
             "    (102, [\"bug\", \"area:parser\"], None),\n"
             "    (103, [\"question\"], None),\n"
             "    (104, [\"bug\", \"area:parser\"], 101),   # duplicate of 101\n"
             "]\n"
             "labels = Counter(l for _, ls, _ in issues for l in ls)\n"
             "open_issues = [n for n, _, canon in issues if canon is None]\n"
             "dupes = {n: canon for n, _, canon in issues if canon is not None}\n"
             "print(\"label counts:\", dict(labels))\n"
             "print(\"open queue :\", open_issues)\n"
             "print(\"duplicates :\", dupes, \"-> linked to canonical, copies closed with a pointer\")"),
        ],
        "pitfalls": [
            "An unlabelled pile → the queue is sorted only in the maintainer's head.",
            "Parallel duplicate issues → discussion, votes and verification split apart.",
            "Zombie issues left open → contributors learn reporting is pointless.",
            "Closing stale issues with no reopen path → legitimate reports are lost.",
        ],
        "verify": [
            "Every open issue has at least an area label or an explicit 'needs triage' label.",
            "Duplicates are closed with a link to the canonical issue.",
            "Stale issues are swept on a schedule and can be reopened with one comment.",
            "Roadmap reminders are pinned rather than left as stale open issues.",
        ],
        "sources": ["best-practices", "gh-healthy-contributions"],
    },
]

OVERRIDES = {
    "Price's Law": {
        "why": "Half the output in a field comes from the square root of its contributors; volunteer communities concentrate the same way, and continuity lives with that small core.",
    },
    "Dunbar Limit": {
        "why": "Dunbar's number is the suggested cognitive limit to people one can hold stable social relationships with; past that scale informal mutual awareness cannot carry coordination.",
    },
}
