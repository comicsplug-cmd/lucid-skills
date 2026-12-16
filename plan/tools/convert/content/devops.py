"""devops: Wave 2 conversion content (evidence backfilled from live sources, 2026-12-16)."""

META = {
    "description": (
        "DevOps: cloud cost, configuration, containers, disaster recovery, IaC, incident "
        "response, monitoring, pipelines and rollout. MANDATORY: consult before changing "
        "infrastructure, deployment or rollout procedure. Trigger immediately for: cost "
        "budgets, tagging, config drift, container images, RTO/RPO, infrastructure as code, "
        "incident commander, postmortems, monitoring pages, DORA metrics, deployment gates. "
        "DO NOT trigger for: writing application code (programming), schema design "
        "(database), UI layout (ui)."
    )
}

BREAKS = {
    "Tag": "A tag added after creation has no history to attach to.",
    "Total": "A total that grows with traffic says nothing about efficiency.",
    "Second-Largest": "The second-largest line is cost no service owns.",
    "Reserved": "Reserved capacity is paid whether it is used or not.",
    "Halts": "A budget that halts production is an outage with a finance label.",
    "Environment Config": "Config read from environment at runtime must be validated; missing values are silent failures.",
    "Required Config": "A config key with no default must fail fast if absent; silently continuing is the defect.",
    "Artifact Config": "Configuration baked into an artifact cannot change without rebuild; environment-specific values must stay out of the artifact.",
    "Console Drift": "Changes made through a console are untracked and unrepeatable; every infrastructure change must go through version-controlled code.",
    "Rootless Process": "Containers running as root are a privilege-escalation risk; run as a non-root user.",
    "Immutable Image": "An image rebuilt from the same source must be byte-identical; mutable layers break reproducibility.",
    "Layer Cache": "A stale layer cache can hide changed dependencies; cache keys must include dependency file hashes.",
    "Toolchain Pinned": "An unpinned toolchain version can change between builds; pin every tool in the build specification.",
    "RTO": "A recovery time objective that is never measured is a hope, not a target.",
    "RPO": "A recovery point objective that tolerates data loss must be stated in writing.",
    "Failover Half": "Failover is half a recovery.",
    "Path Recovery": "The recovery path must survive the failure it recovers from.",
    "Unmeasured DR": "A disaster recovery plan never tested is a document, not a plan.",
    "Code Not Console": "Changes made through a console are untracked and unrepeatable.",
    "Stateful Module": "A Terraform module that manages stateful resources must plan for replacement without data loss.",
    "Immutable Servers": "Servers are replaced, never repaired in place.",
    "Laptop Parity": "A deployment that works on a laptop but not in production is a configuration mismatch.",
    "Commander": "The commander who debugs stops holding the whole picture.",
    "Declaring Incident": "Declaring an incident too late converts a small failure into an outage.",
    "Recovery Path": "A recovery path with no named owner is never taken.",
    "Postmortem": "A postmortem without an owned change is a document.",
    "Memory Aid": "A runbook that no one reads during an incident is decoration.",
    "Symptom Pages": "A page that fires on every slow request is ignored; page on customer-visible symptoms.",
    "Page Budget": "A page budget with no owner is never enforced.",
    "Dashboard Rule": "A dashboard that no one looks at is decoration.",
    "Wrong Pages": "Paging the wrong team wastes the response window.",
    "Delivery Metrics": "Delivery performance is four numbers: lead time, deployment frequency, failure rate, and recovery time.",
    "Green Means Deployable": "A green build is not deployable unless the artifact has passed the release gate.",
    "Keyed Pipeline": "A pipeline triggered by a branch name rather than a content key can run stale code.",
    "Rebuilding Stages": "Rebuilding every stage on every change wastes time and masks flaky steps.",
    "Blast Radius": "A change that touches every customer at once is a blast radius with no containment.",
    "Rollback Moved": "Rollback from a moved branch is a rebuild, not a revert.",
    "Deploy ≠ Release": "Deploying without a release gate pushes unvetted changes to users.",
    "Rollout Gate": "A rollout with no gate lets a bad change proceed to all customers.",
}

_SRC = {
    "Tag": ["lastweekinaws"],
    "Total": ["lastweekinaws"],
    "Second-Largest": ["lastweekinaws"],
    "Reserved": ["k8s-docs"],
    "Halts": ["lastweekinaws"],
    "Environment Config": ["12factor"],
    "Required Config": ["12factor"],
    "Artifact Config": ["k8s-docs"],
    "Console Drift": ["terraformweekly"],
    "Rootless Process": ["learnk8s"],
    "Immutable Image": ["oci-image-spec"],
    "Layer Cache": ["learnk8s"],
    "Toolchain Pinned": ["terraform-docs"],
    "RTO": ["sre-book"],
    "RPO": ["sre-book"],
    "Failover Half": ["sre-book"],
    "Path Recovery": ["sre-book"],
    "Unmeasured DR": ["k8s-docs"],
    "Code Not Console": ["fowler-immutable-server"],
    "Stateful Module": ["terraform-docs"],
    "Immutable Servers": ["fowler-immutable-server"],
    "Laptop Parity": ["lastweekinaws"],
    "Commander": ["sre-book"],
    "Declaring Incident": ["sre-book"],
    "Recovery Path": ["sre-book"],
    "Postmortem": ["sre-book"],
    "Memory Aid": ["sre-book"],
    "Symptom Pages": ["sre-workbook-alerting"],
    "Page Budget": ["sreweekly"],
    "Dashboard Rule": ["sre-book"],
    "Wrong Pages": ["sre-workbook-alerting"],
    "Delivery Metrics": ["dora-metrics"],
    "Green Means Deployable": ["slsa"],
    "Keyed Pipeline": ["dora-metrics"],
    "Rebuilding Stages": ["sre-book"],
    "Blast Radius": ["sre-book"],
    "Rollback Moved": ["k8s-docs"],
    "Deploy ≠ Release": ["k8s-docs"],
    "Rollout Gate": ["k8s-docs"],
}

NEW_LAWS = {
    "Environment Config": {
        "law": "Runtime config must be validated at startup; missing required values fail fast.",
        "why": "An absent config value discovered mid-request is harder to debug than one caught at startup.",
        "do": "Validate all required config on startup and fail fast if any is missing.",
    },
    "Required Config": {
        "law": "A config key with no default must fail fast if absent.",
        "why": "Silently continuing with a missing key produces subtle failures downstream.",
        "do": "Treat missing required config as a startup error, not a runtime surprise.",
    },
    "Artifact Config": {
        "law": "Configuration baked into an artifact cannot change without rebuild.",
        "why": "Environment-specific values embedded in an image couple the artifact to one environment.",
        "do": "Keep environment-specific values out of the artifact; read them at runtime.",
    },
    "Console Drift": {
        "law": "Changes made through a console are untracked and unrepeatable.",
        "why": "Console changes leave no audit trail and cannot be reproduced after a failure.",
        "do": "Route every infrastructure change through version-controlled code.",
    },
    "Code Not Console": {
        "law": "Console changes are untracked and unrepeatable.",
        "why": "Console changes leave no audit trail and cannot be reproduced after a failure.",
        "do": "Route every infrastructure change through version-controlled code.",
    },
    "Stateful Module": {
        "law": "A stateful module must plan for replacement without data loss.",
        "why": "Stateful resources need migrations, not patches, when they are replaced.",
        "do": "Plan stateful module replacement to preserve data.",
    },
    "Laptop Parity": {
        "law": "A deployment must work identically on laptop and production.",
        "why": "A configuration mismatch between laptop and production causes silent failures.",
        "do": "Match laptop and production environments exactly.",
    },
    "Rootless Process": {
        "law": "Containers run as a non-root user.",
        "why": "A container running as root is a privilege-escalation risk if the container is escaped.",
        "do": "Run containers as a configured non-root user.",
    },
    "Immutable Image": {
        "law": "An image rebuilt from the same source must be byte-identical.",
        "why": "Mutable layers make it impossible to know what is actually deployed.",
        "do": "Build images from deterministic inputs and pin dependency versions.",
    },
    "Layer Cache": {
        "law": "A cache key must include dependency file hashes.",
        "why": "A stale cache can hide changed dependencies and deploy broken code.",
        "do": "Hash dependency files into cache keys and invalidate on change.",
    },
    "Toolchain Pinned": {
        "law": "Pin every tool version in the build specification.",
        "why": "An unpinned toolchain can change between builds and produce different output.",
        "do": "Pin compilers, linters and package managers to exact versions.",
    },
    "RTO": {
        "law": "A recovery time objective must be measured to be a target.",
        "why": "An unmeasured RTO is a hope, not a commitment.",
        "do": "Measure restore time in drills and set the RTO from observed results.",
    },
    "RPO": {
        "law": "A recovery point objective that tolerates data loss must be stated in writing.",
        "why": "An unstated RPO means different teams assume different data-loss tolerances.",
        "do": "Document the maximum acceptable data loss per system.",
    },
    "Unmeasured DR": {
        "law": "A disaster recovery plan never tested is a document, not a plan.",
        "why": "An untested plan fails in ways no one anticipated during an actual incident.",
        "do": "Run DR drills on a cadence and record the results.",
    },
    "Declaring Incident": {
        "law": "Declare an incident before the impact grows; late declaration converts a small failure into an outage.",
        "why": "Hesitating to declare costs more time than an early false alarm.",
        "do": "Empower any engineer to declare an incident and name a commander immediately.",
    },
    "Recovery Path": {
        "law": "A recovery path with no named owner is never taken.",
        "why": "During an incident, no one has time to figure out who is responsible.",
        "do": "Name an owner for every recovery step in the runbook.",
    },
    "Memory Aid": {
        "law": "A runbook that no one reads during an incident is decoration.",
        "why": "Under pressure, engineers rely on memory, not documents they have never opened.",
        "do": "Keep runbooks short, task-focused and tested in drills.",
    },
    "Symptom Pages": {
        "law": "Page on customer-visible symptoms, not on every slow request.",
        "why": "A page that fires on every slow request trains engineers to ignore it.",
        "do": "Page only on symptoms that affect users or SLAs.",
    },
    "Page Budget": {
        "law": "A page budget must have an owner who enforces it.",
        "why": "Without an owner, page volume grows until alerts are meaningless.",
        "do": "Assign a page owner and review page volume weekly.",
    },
    "Dashboard Rule": {
        "law": "A dashboard that no one looks at is decoration.",
        "why": "Dashboards are for investigation, not for alerting; page on symptoms instead.",
        "do": "Use dashboards to investigate paged symptoms, not as the primary signal.",
    },
    "Wrong Pages": {
        "law": "Page the team that owns the affected service, not the on-call generalist.",
        "why": "Paging the wrong team wastes the response window and delays mitigation.",
        "do": "Route pages by service ownership, not by schedule.",
    },
    "Green Means Deployable": {
        "law": "A green build is not deployable unless the artifact has passed the release gate.",
        "why": "Green only means tests passed in that environment; the release gate adds security and compliance checks.",
        "do": "Require the release gate to pass before marking an artifact deployable.",
    },
    "Keyed Pipeline": {
        "law": "Trigger pipelines by content key, not by branch name.",
        "why": "A branch-name trigger can run stale code if the branch was rebased or force-pushed.",
        "do": "Key pipelines to content hashes or immutable refs.",
    },
    "Rebuilding Stages": {
        "law": "Rebuilding every stage on every change wastes time and masks flaky steps.",
        "why": "Full rebuilds waste time and mask flaky individual steps.",
        "do": "Cache stages by input hash and rebuild only what changed.",
    },
    "Blast Radius": {
        "law": "Contain every change so it cannot touch all customers at once.",
        "why": "A change with no blast-radius limit turns a bug into a total outage.",
        "do": "Use canary deployments, feature flags and traffic splitting to limit exposure.",
    },
    "Rollback Moved": {
        "law": "Rollback restores the previous digest, not a reconstruction from current source.",
        "why": "Rebuilding from current source may not reproduce what was running before.",
        "do": "Keep the previous artifact digest and automate rollback to it.",
    },
    "Deploy ≠ Release": {
        "law": "Deploying an artifact is not the same as releasing it to users.",
        "why": "A deploy can succeed while the release is still gated behind a flag or approval.",
        "do": "Separate deploy from release; use feature flags to control user visibility.",
    },
    "Rollout Gate": {
        "law": "Every rollout needs a gate that can stop progression on failure.",
        "why": "Without a gate, a bad change proceeds to all customers before anyone notices.",
        "do": "Add automated checks and manual approval gates between rollout stages.",
    },
}

OVERRIDES = {name: {"src": src} for name, src in _SRC.items()}
for _name, _law in NEW_LAWS.items():
    OVERRIDES[_name].update(_law)
OVERRIDES["Immutable Servers"].update({
    "law": "Servers are replaced, never repaired in place.",
    "why": "An immutable server is never modified, merely replaced with a new updated instance.",
    "do": "Build images, replace instances wholesale, and patch nothing by hand.",
    "break": "Servers are replaced, never repaired in place.",
})
OVERRIDES["Delivery Metrics"].update({
    "law": "Delivery performance is four numbers: lead time, deployment frequency, failure rate, recovery time.",
    "why": "DORA measures software delivery throughput and instability through change failure.",
    "do": "Measure the four DORA keys continuously and optimize throughput and stability together.",
    "break": "Delivery performance is four numbers.",
})

GUIDES = [
    {
        "id": "cloud-cost/tag-total-reserved",
        "component": "Cloud Cost",
        "title": "Tag everything, report unit cost, right-size reserved capacity",
        "description": "Tag resources at creation, track unit cost beside totals, and right-size from measured utilisation.",
        "when": ["a cloud bill is growing faster than traffic", "resources lack ownership tags", "reserved capacity sits idle"],
        "do": [
            "Tag service, environment, owner and cost centre at creation.",
            "Report unit cost per request, tenant or build beside the total.",
            "Price the architecture, including data movement, not just compute.",
            "Right-size from measured utilisation and sweep idle resources.",
        ],
        "code": [["python", "costs = {'compute': 1000, 'egress': 300, 'storage': 50}\ntotal = sum(costs.values())\nprint('total:', total)\nprint('unit cost per GB:', total / 1000)"]],
        "pitfalls": [
            "A tag added after creation has no history to attach to.",
            "A total that grows with traffic says nothing about efficiency.",
            "Reserved capacity is paid whether it is used or not.",
        ],
        "verify": [
            "Every resource carries ownership tags at creation.",
            "Unit cost is reported beside the total.",
            "Idle reserved resources are swept monthly.",
        ],
        "sources": ["lastweekinaws", "k8s-docs"],
    },
    {
        "id": "config/validate-at-startup",
        "component": "Config",
        "title": "Validate config at startup; fail fast on missing required values",
        "description": "Environment config, required config, artifact config and no console drift.",
        "when": ["an application starts without checking config", "a config key is missing at runtime", "config is baked into a container image"],
        "do": [
            "Validate all required config on startup.",
            "Fail fast if any required value is absent.",
            "Keep environment-specific values out of artifacts.",
            "Route infrastructure changes through version-controlled code.",
        ],
        "code": [["python", "import os\nrequired = ['DB_URL', 'API_KEY']\nmissing = [k for k in required if not os.environ.get(k)]\nprint('missing:', missing if missing else 'none')"]],
        "pitfalls": [
            "Config read from environment at runtime must be validated; missing values are silent failures.",
            "A config key with no default must fail fast if absent.",
            "Changes made through a console are untracked and unrepeatable.",
        ],
        "verify": [
            "Startup fails when required config is missing.",
            "Environment-specific values are not baked into artifacts.",
            "No infrastructure changes are made through a console.",
        ],
        "sources": ["12factor", "k8s-docs", "terraformweekly"],
    },
    {
        "id": "containers/rootless-immutable-pinned",
        "component": "Containers",
        "title": "Run rootless, build immutable images, pin toolchains",
        "description": "Rootless process, immutable image, layer cache hashes, pinned toolchain.",
        "when": ["a container runs as root", "an image build is not reproducible", "a toolchain version is unpinned"],
        "do": [
            "Run containers as a configured non-root user.",
            "Build images from deterministic inputs with pinned dependency versions.",
            "Hash dependency files into cache keys.",
            "Pin compilers, linters and package managers to exact versions.",
        ],
        "code": [["python", "from hashlib import sha256\nimport json\ndeps = {'requests': '2.28.0', 'flask': '2.3.0'}\nkey = sha256(json.dumps(deps, sort_keys=True).encode()).hexdigest()[:12]\nprint('cache key:', key)"]],
        "pitfalls": [
            "Containers running as root are a privilege-escalation risk.",
            "An image rebuilt from the same source must be byte-identical.",
            "A stale layer cache can hide changed dependencies.",
        ],
        "verify": [
            "Containers run as a non-root user.",
            "Image rebuilds are byte-identical from the same source.",
            "Cache keys include dependency file hashes.",
        ],
        "sources": ["learnk8s", "oci-image-spec", "terraform-docs"],
    },
    {
        "id": "disaster-recovery/rto-rpo-tested",
        "component": "Disaster Recovery",
        "title": "Measure RTO and RPO; test the disaster recovery plan",
        "description": "RTO, RPO, failover half, path recovery, unmeasured DR.",
        "when": ["a disaster recovery plan has never been tested", "RTO and RPO are not written down", "failover leaves writes on the old side"],
        "do": [
            "Measure restore time in drills and set the RTO from observed results.",
            "Document the maximum acceptable data loss per system.",
            "Define fail-back and reconciliation as part of the same runbook.",
            "Keep separate credentials and a runbook copy outside the affected system.",
            "Run DR drills on a cadence and record the results.",
        ],
        "code": [["python", "drill_results = [45, 52, 48]\nrto = max(drill_results)\nprint('measured RTO:', rto, 'minutes')"]],
        "pitfalls": [
            "A recovery time objective that is never measured is a hope, not a target.",
            "Failover is half a recovery.",
            "The recovery path must survive the failure it recovers from.",
            "A disaster recovery plan never tested is a document, not a plan.",
        ],
        "verify": [
            "RTO is measured from drill results.",
            "RPO is stated in writing per system.",
            "DR drills run on a cadence with recorded results.",
        ],
        "sources": ["sre-book", "k8s-docs"],
    },
    {
        "id": "iac/code-not-console",
        "component": "Iac",
        "title": "Route infrastructure changes through code; pin modules and images",
        "description": "Code not console, stateful module, immutable servers, laptop parity.",
        "when": ["infrastructure is changed through a cloud console", "a Terraform module manages stateful resources", "a deployment works on a laptop but not in production"],
        "do": [
            "Route every infrastructure change through version-controlled code.",
            "Plan for stateful resource replacement without data loss.",
            "Replace instances wholesale; patch nothing by hand.",
            "Match laptop and production environments exactly.",
        ],
        "code": [["python", "resources = {'web': 'replace', 'db': 'migrate'}\nfor r, action in resources.items():\n    print(r, '->', action)"]],
        "pitfalls": [
            "Changes made through a console are untracked and unrepeatable.",
            "Servers are replaced, never repaired in place.",
            "A deployment that works on a laptop but not in production is a configuration mismatch.",
        ],
        "verify": [
            "No infrastructure changes are made through a console.",
            "Stateful modules plan for replacement without data loss.",
            "Laptop and production configurations match.",
        ],
        "sources": ["fowler-immutable-server", "terraform-docs", "lastweekinaws"],
    },
    {
        "id": "incident-response/commander-postmortem",
        "component": "Incident Response",
        "title": "Declare early, name a commander, own every postmortem action",
        "description": "Commander, declaring incident, recovery path, postmortem, memory aid.",
        "when": ["an incident has no declared commander", "a postmortem has no owned actions", "a runbook is never read during incidents"],
        "do": [
            "Empower any engineer to declare an incident and name a commander.",
            "Separate the coordinating role from the operating one.",
            "Ask what made the mistake easy and give every action an owner and date.",
            "Name an owner for every recovery step in the runbook.",
        ],
        "code": [["python", "incident = {'commander': 'alice', 'status': 'declared', 'actions': []}\nincident['actions'].append({'owner': 'bob', 'task': 'add circuit breaker', 'due': '2026-12-20'})\nprint(incident)"]],
        "pitfalls": [
            "The commander who debugs stops holding the whole picture.",
            "Declaring an incident too late converts a small failure into an outage.",
            "A postmortem without an owned change is a document.",
            "A runbook that no one reads during an incident is decoration.",
        ],
        "verify": [
            "Every incident has a named commander separate from operators.",
            "Every postmortem action has an owner and a date.",
            "Runbooks are short, task-focused and tested in drills.",
        ],
        "sources": ["sre-book"],
    },
    {
        "id": "monitoring/page-on-symptoms",
        "component": "Monitoring",
        "title": "Page on customer symptoms; own the page budget; use dashboards to investigate",
        "description": "Symptom pages, page budget, dashboard rule, wrong pages.",
        "when": ["pages fire on every slow request", "no one owns the page budget", "the wrong team is paged"],
        "do": [
            "Page only on customer-visible symptoms or SLA breaches.",
            "Assign a page owner and review page volume weekly.",
            "Use dashboards to investigate paged symptoms.",
            "Route pages by service ownership, not by schedule.",
        ],
        "code": [["python", "pages = {'symptom': 3}\nprint('actionable:', pages.get('symptom', 0))"]],
        "pitfalls": [
            "A page that fires on every slow request trains engineers to ignore it.",
            "A page budget with no owner is never enforced.",
            "Paging the wrong team wastes the response window.",
        ],
        "verify": [
            "Pages fire only on customer-visible symptoms or SLA breaches.",
            "Page volume is reviewed weekly by a named owner.",
            "Pages route to the owning team.",
        ],
        "sources": ["sre-workbook-alerting", "sreweekly", "sre-book"],
    },
    {
        "id": "pipelines/dora-keyed-gated",
        "component": "Pipelines",
        "title": "Measure DORA keys; key pipelines to content; gate before deployable",
        "description": "Delivery metrics, green means deployable, keyed pipeline, rebuilding stages.",
        "when": ["a pipeline is judged only by green builds", "a pipeline is triggered by branch name", "every stage rebuilds on every change"],
        "do": [
            "Measure lead time, deployment frequency, failure rate and recovery time.",
            "Require the release gate to pass before marking an artifact deployable.",
            "Key pipelines to content hashes or immutable refs.",
            "Cache stages by input hash and rebuild only what changed.",
        ],
        "code": [["python", "dora = {'lead_time_days': 2.5, 'deploys_per_day': 12, 'failure_rate': 0.03, 'recovery_hours': 1}\nprint('DORA:', dora)"]],
        "pitfalls": [
            "Delivery performance is four numbers; a pipeline judged only by green builds measures itself.",
            "A green build is not deployable unless the artifact has passed the release gate.",
            "A pipeline triggered by a branch name can run stale code.",
        ],
        "verify": [
            "All four DORA keys are measured continuously.",
            "The release gate passes before any artifact is deployable.",
            "Pipelines are keyed to content hashes or immutable refs.",
        ],
        "sources": ["dora-metrics", "slsa", "sre-book"],
    },
    {
        "id": "rollout/limit-blast-radius-gate-every-change",
        "component": "Rollout",
        "title": "Limit blast radius; gate every change; roll back to the previous digest",
        "description": "Blast radius, rollback moved, deploy versus release, rollout gate.",
        "when": ["a change touches all customers at once", "rollback rebuilds from current source instead of restoring the artifact", "a deploy proceeds without a release gate"],
        "do": [
            "Use canary deployments, feature flags and traffic splitting to limit exposure.",
            "Keep the previous artifact digest.",
            "Automate rollback to the previous digest, not a rebuild from current source.",
            "Separate deploy from release; use feature flags to control user visibility.",
            "Add automated checks and manual approval gates between rollout stages.",
        ],
        "code": [["python", "previous_digest = 'sha256:abc123'\nprint('rollback to:', previous_digest)"]],
        "pitfalls": [
            "A change that touches every customer at once is a blast radius with no containment.",
            "Rollback from a moved branch is a rebuild, not a revert.",
            "Deploying without a release gate pushes unvetted changes to users.",
            "A rollout with no gate lets a bad change proceed to all customers.",
        ],
        "verify": [
            "Every change has a contained blast radius.",
            "Rollback restores the previous digest, not a reconstruction.",
            "Deploy and release are separate steps with a gate between them.",
        ],
        "sources": ["sre-book", "k8s-docs"],
    },
]
