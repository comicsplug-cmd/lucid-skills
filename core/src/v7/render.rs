//! Renders the installed `SKILL.md` for a framework pack, plus the optional
//! gateway router and single updater skills.
//!
//! A rendered framework skill leads with the binder command, not with prose. The
//! model reads what substrates engage, then the obligations that bind, and only
//! then the guide bodies. This is the progressive-disclosure order: bind first,
//! read second.

use super::generated::{Component, Framework, Guide, Knowledge, Obligation};
use super::{DEFAULT_PRECEDENCE, FRAMEWORKPACK_MAGIC, SCHEMA_VERSION};

pub const ROUTER_SKILL_NAME: &str = "lucid";
pub const UPDATER_SKILL_NAME: &str = "lucid-updater";
const OWNERSHIP_MARKER: &str = "lucid: framework";
const ROUTER_MARKER: &str = "lucid: router";
const UPDATER_MARKER: &str = "lucid: updater";

/// Ownership marker written into every Lucid-rendered skill. An existing folder
/// without this marker is foreign and is never overwritten or removed.
pub fn ownership_marker() -> &'static str {
    OWNERSHIP_MARKER
}

/// Find the Lucid ownership marker in a rendered `SKILL.md`. Returns `None` for a
/// file we did not write, which is how an existing foreign skill is detected and
/// refused rather than overwritten.
pub fn find_ownership_marker(skill_md_text: &str) -> Option<&'static str> {
    for line in skill_md_text.lines() {
        let trimmed = line.trim();
        if trimmed.contains(OWNERSHIP_MARKER)
            || trimmed.contains(ROUTER_MARKER)
            || trimmed.contains(UPDATER_MARKER)
        {
            return Some(OWNERSHIP_MARKER);
        }
    }
    None
}

pub fn router_marker() -> &'static str {
    ROUTER_MARKER
}

pub fn updater_marker() -> &'static str {
    UPDATER_MARKER
}

/// Render `<framework-id>/SKILL.md`. The file contains the frontmatter
/// description a harness reads first, the bind command, the substrate index for
/// this framework, and the exact retrieve commands for every guide.
pub fn render_framework_skill_md(framework: &Framework, pack_path: &str) -> String {
    let mut out = String::with_capacity(8_192);
    out.push_str("---\n");
    out.push_str(&format!("name: {}\n", framework.id));
    out.push_str(&format!("description: {}\n", summon_description(framework)));
    out.push_str(&format!(
        "metadata: {{ \"{OWNERSHIP_MARKER}\": \"{}\", \"lucid: field\": \"{}\", \"lucid: substrate\": \"{}\" }}\n",
        framework.id,
        framework.field.as_str_name().to_ascii_lowercase().replace("field_", ""),
        framework.substrate
    ));
    out.push_str("---\n\n");

    out.push_str(&format!("# {} — {}\n\n", framework.title, framework.id));
    out.push_str(&format!(
        "**Substrate governed:** {}\n\n",
        framework.substrate
    ));

    out.push_str("## Bind first\n\n");
    out.push_str("Run the binder before writing or reviewing. It reports which ");
    out.push_str("obligations bind because the substrate is present.\n\n");
    out.push_str("```sh\n");
    out.push_str(&format!(
        "lucid binds \"<artifact text>\" --pack {pack_path}\n"
    ));
    out.push_str("```\n\n");
    out.push_str("If the binder reports `none`, no obligation in this framework ");
    out.push_str("applies; do not read further. If it reports `engaged`, read the ");
    out.push_str("listed guides before producing output.\n\n");

    out.push_str("## Precedence\n\n");
    out.push_str(&format!(
        "{}\n\n",
        if framework.precedence.trim().is_empty() {
            DEFAULT_PRECEDENCE
        } else {
            framework.precedence.trim()
        }
    ));

    out.push_str("## Substrate index for this framework\n\n");
    out.push_str("| Substrate | Detection | Guide |\n");
    out.push_str("|---|---|---|\n");
    for (component_id, guide_id, trigger) in framework.all_triggers() {
        let guide = if guide_id.is_empty() {
            "(framework level)".to_string()
        } else {
            guide_id.clone()
        };
        let _ = component_id;
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            trigger.substrate,
            describe_detection(
                trigger.detection.as_str_name(),
                &trigger.token,
                &trigger.pattern
            ),
            guide
        ));
    }
    out.push('\n');

    out.push_str("## Obligation index\n\n");
    for component in &framework.components {
        out.push_str(&format!("### {} — {}\n\n", component.title, component.id));
        if !component.summary.trim().is_empty() {
            out.push_str(&format!("{}\n\n", one_line(&component.summary, 400)));
        }
        out.push_str(&format!(
            "*Boundary:* {}\n\n",
            one_line(&component.boundary, 400)
        ));
        for guide in &component.guides {
            out.push_str(&format!("- `{}` — {}\n", guide.id, guide.title));
        }
        out.push('\n');
    }

    out.push_str("## Retrieve a guide\n\n");
    out.push_str("```sh\n");
    let guide_ids: Vec<&str> = framework
        .components
        .iter()
        .flat_map(|c| c.guides.iter())
        .map(|g| g.id.as_str())
        .collect();
    out.push_str(&format!(
        "lucid retrieve {} --pack {pack_path}\n",
        if guide_ids.is_empty() {
            "<guide-id>".to_string()
        } else {
            guide_ids.join(",")
        }
    ));
    out.push_str("```\n\n");
    out.push_str("Retrieve one guide at a time. Each render carries the obligation, ");
    out.push_str("its verification, and the verbatim knowledge quotes behind it.\n\n");

    out.push_str("## Out of scope\n\n");
    for oos in collect_out_of_scope(framework) {
        let redirect = if oos.redirect.trim().is_empty() {
            String::new()
        } else {
            format!(" Governed by `{}`.", oos.redirect)
        };
        out.push_str(&format!(
            "- **{}** — {}{redirect}\n",
            oos.topic,
            one_line(&oos.reason, 300)
        ));
    }
    out.push('\n');

    if !framework.adjacencies.is_empty() {
        out.push_str("## Adjacent frameworks\n\n");
        out.push_str("Reported by the binder when a shared substrate engages. ");
        out.push_str("These are never loaded automatically.\n\n");
        for adj in &framework.adjacencies {
            out.push_str(&format!(
                "- `{}` — shared substrate `{}`: {}\n",
                adj.framework_id, adj.shared_substrate, adj.note
            ));
        }
        out.push('\n');
    }

    out.push_str("## Knowledge\n\n");
    for k in &framework.knowledge {
        out.push_str(&format!(
            "- `{}` — {} — {}\n",
            k.id,
            one_line(&k.title, 200),
            k.locator
        ));
    }
    out.push('\n');

    out.push_str(&format!(
        "---\nSchema v{SCHEMA_VERSION} · pack magic `{FRAMEWORKPACK_MAGIC}` · {} component(s), {} guide(s), {} knowledge record(s)\n",
        framework.components.len(),
        guide_ids.len(),
        framework.knowledge.len()
    ));
    out
}

/// Build the frontmatter description a harness reads before deciding whether to
/// load this skill. It states the substrate, the trigger phrases, and the
/// out-of-scope boundaries, because a summary alone gives a model nothing to
/// match a task against.
fn summon_description(framework: &Framework) -> String {
    let mut parts: Vec<String> = vec![one_line(&framework.summary, 420)];
    if !framework.summon_triggers.is_empty() {
        parts.push(format!(
            "Trigger for: {}.",
            framework
                .summon_triggers
                .iter()
                .map(|s| one_line(s, 60))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !framework.do_not_trigger.is_empty() {
        parts.push(format!(
            "DO NOT trigger for: {}.",
            framework
                .do_not_trigger
                .iter()
                .map(|s| one_line(s, 80))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    parts.join(" ")
}

/// Describe a detection row compactly for the index table.
fn describe_detection(kind: &str, token: &str, pattern: &str) -> String {
    match kind {
        "DETECTION_KIND_LITERAL" => format!("literal `{token}`"),
        "DETECTION_KIND_PATTERN" => format!("pattern `{pattern}`"),
        "DETECTION_KIND_CARDINAL" => {
            if !token.is_empty() {
                format!("count `{token}`")
            } else {
                format!("count `{pattern}`")
            }
        }
        _ => "unspecified".to_string(),
    }
}

fn collect_out_of_scope(framework: &Framework) -> Vec<super::generated::OutOfScope> {
    let mut out = Vec::new();
    for c in &framework.components {
        for g in &c.guides {
            out.extend(g.out_of_scope.clone());
        }
    }
    out
}

/// Render an obligation as markdown for guide output.
pub fn render_obligation(o: &Obligation) -> String {
    let mut s = String::new();
    s.push_str(&format!("### {}\n\n", o.id));
    s.push_str(&format!("**Rule:** {}\n\n", o.statement));
    s.push_str(&format!("**Detect:** {}\n\n", o.detection));
    s.push_str(&format!("**Violation:** {}\n\n", o.violation));
    s.push_str(&format!("**Consequence:** {}\n\n", o.consequence));
    if !o.citations.is_empty() {
        s.push_str("**Grounded in:** ");
        let cites: Vec<&str> = o.citations.iter().map(|c| c.source_id.as_str()).collect();
        s.push_str(&cites.join(", "));
        s.push_str("\n\n");
    }
    s
}

/// Render a guide body for `lucid retrieve`. Carries the obligation, the
/// verification with its declared limit, and the verbatim knowledge quotes.
pub fn render_guide(framework: &Framework, guide: &Guide, component: &Component) -> String {
    let mut out = String::with_capacity(4_096);
    out.push_str(&format!("# {} — {}\n\n", framework.title, guide.title));
    out.push_str(&format!(
        "**Framework:** {} (substrate: {})\n",
        framework.id, framework.substrate
    ));
    out.push_str(&format!(
        "**Component:** {} — {}\n",
        component.id, component.title
    ));
    out.push_str(&format!("**Guide:** `{}`\n\n", guide.id));

    out.push_str(&format!(
        "**Obligation summary:** {}\n\n",
        guide.obligation_summary
    ));

    out.push_str("## Obligations\n\n");
    for o in &guide.obligations {
        out.push_str(&render_obligation(o));
    }

    out.push_str("## Verification\n\n");
    match &guide.verify {
        None => out.push_str("No verify check declared.\n\n"),
        Some(v) => {
            out.push_str(&format!(
                "- **Form:** {}\n",
                verify_form_name(v.form.as_str_name())
            ));
            out.push_str(&format!("- **Criterion:** {}\n", v.criterion));
            out.push_str(&format!("- **Pass:** {}\n", v.pass_condition));
            out.push_str(&format!("- **Limit:** {}\n", v.limit));
            if !v.command.trim().is_empty() {
                out.push_str(&format!("- **Command:** `{}`\n", v.command));
            }
            out.push('\n');
        }
    }

    out.push_str("## Substrate triggers\n\n");
    for t in &guide.triggers {
        out.push_str(&format!(
            "- `{}` — {} — {}\n",
            t.substrate,
            describe_detection(t.detection.as_str_name(), &t.token, &t.pattern),
            t.rationale
        ));
    }
    out.push('\n');

    if !guide.fallbacks.is_empty() {
        out.push_str("## Fallbacks\n\n");
        for f in &guide.fallbacks {
            out.push_str(&format!("- When {}: {}\n", f.condition, f.strategy));
        }
        out.push('\n');
    }

    if !guide.out_of_scope.is_empty() {
        out.push_str("## Out of scope\n\n");
        for oos in &guide.out_of_scope {
            let redirect = if oos.redirect.trim().is_empty() {
                String::new()
            } else {
                format!(" Governed by `{}`.", oos.redirect)
            };
            out.push_str(&format!(
                "- **{}** — {}{redirect}\n",
                oos.topic,
                one_line(&oos.reason, 300)
            ));
        }
        out.push('\n');
    }

    if !guide.citations.is_empty() {
        out.push_str("## Knowledge\n\n");
        for cite in &guide.citations {
            let record = framework.find_knowledge(&cite.source_id);
            match record {
                Some(k) => {
                    out.push_str(&format!("### `{}` — {}\n\n", k.id, k.title));
                    out.push_str(&format!("> {}\n\n", k.quote));
                    out.push_str(&format!(
                        "*Locator:* {} · *Supports:* {}\n\n",
                        k.locator, cite.supports
                    ));
                }
                None => out.push_str(&format!("- `{}` (absent from pack)\n", cite.source_id)),
            }
        }
    }

    if !guide.see_also.is_empty() {
        out.push_str("## See also\n\n");
        for id in &guide.see_also {
            out.push_str(&format!("- `{id}`\n"));
        }
        out.push('\n');
    }
    out
}

fn verify_form_name(kind: &str) -> &'static str {
    match kind {
        "VERIFY_FORM_NUMERIC" => "numeric",
        "VERIFY_FORM_STRUCTURAL" => "structural",
        "VERIFY_FORM_CATEGORICAL" => "categorical",
        _ => "unspecified",
    }
}

/// Render a knowledge record for standalone display.
pub fn render_knowledge(k: &Knowledge) -> String {
    let mut s = String::new();
    s.push_str(&format!("### `{}` — {}\n\n", k.id, k.title));
    s.push_str(&format!("> {}\n\n", k.quote));
    s.push_str(&format!("- **Kind:** {}\n", k.kind.as_str_name()));
    if !k.url.trim().is_empty() {
        s.push_str(&format!("- **URL:** {}\n", k.url));
    }
    if !k.path.trim().is_empty() {
        s.push_str(&format!("- **Path:** {}\n", k.path));
    }
    s.push_str(&format!("- **Locator:** {}\n", k.locator));
    if !k.retrieved_at.trim().is_empty() {
        s.push_str(&format!("- **Retrieved:** {}\n", k.retrieved_at));
    }
    if !k.sha256.trim().is_empty() {
        s.push_str(&format!("- **SHA-256:** {}\n", k.sha256));
    }
    s
}

/// Render the optional gateway router skill. It stays small and embeds no
/// framework craft knowledge; it only routes to installed packs and enforces
/// the bind-then-retrieve loop.
pub fn render_router_skill_md(installed: &[String], packs_dir: &str) -> String {
    let mut out = String::with_capacity(2_048);
    out.push_str("---\n");
    out.push_str(&format!("name: {ROUTER_SKILL_NAME}\n"));
    out.push_str("description: Route a task to installed Lucid substrate frameworks. Use to select the framework whose substrate an artifact contains, then pull its binding obligations from the compiled pack instead of guessing.\n");
    out.push_str(&format!("metadata: {{ \"{ROUTER_MARKER}\": \"true\" }}\n"));
    out.push_str("---\n\n");

    out.push_str("# Lucid router\n\n");
    out.push_str("Frameworks govern substrates, not topics. Selection is by what the ");
    out.push_str("artifact contains, never by how the task is described.\n\n");

    out.push_str("## Step 1 — Bind\n\n");
    out.push_str("```sh\n");
    out.push_str(&format!(
        "lucid binds \"<artifact text>\" --root {packs_dir}\n"
    ));
    out.push_str("```\n\n");
    out.push_str("The binder scans the compiled substrate index first. Only frameworks ");
    out.push_str("whose substrate is present are loaded. If it reports `none`, no ");
    out.push_str("framework obligation applies; proceed without them.\n\n");

    out.push_str("## Step 2 — Retrieve\n\n");
    out.push_str("```sh\n");
    out.push_str("lucid retrieve <guide-id> --pack <framework>/framework.pb\n");
    out.push_str("```\n\n");
    out.push_str("Retrieve one framework at a time. Read the obligation and its ");
    out.push_str("verification before producing output.\n\n");

    out.push_str("## Step 3 — Verify\n\n");
    out.push_str("Run each engaged guide's verify check. A guide that declares no ");
    out.push_str("check does not compile, so every engaged guide has one. State the ");
    out.push_str("check's declared limit alongside the result.\n\n");

    out.push_str("## Fallback ladder\n\n");
    out.push_str("1. Binder reports `none` — proceed; no substrate is present.\n");
    out.push_str("2. Binder reports `candidate` — rephrase the artifact with a concrete noun and re-bind once.\n");
    out.push_str("3. Still nothing — run `lucid list --root <dir>` to browse components.\n");
    out.push_str("4. No match — proceed without the framework rather than forcing a bad bind.\n\n");

    out.push_str("## Installed frameworks\n\n");
    if installed.is_empty() {
        out.push_str("None installed. Install explicitly with `lucid install --frameworks a,b`.\n");
    } else {
        for id in installed {
            out.push_str(&format!("- `{id}`\n"));
        }
    }
    out.push('\n');
    out
}

/// Render the single updater skill. One updater exists; per-framework updaters
/// are banned.
pub fn render_updater_skill_md() -> String {
    let mut out = String::with_capacity(1_024);
    out.push_str("---\n");
    out.push_str(&format!("name: {UPDATER_SKILL_NAME}\n"));
    out.push_str("description: Update installed Lucid substrate frameworks from upstream truth in one pass. Fetches a pinned ref, gates and recompiles with the running binary, and swaps atomically with rollback.\n");
    out.push_str(&format!("metadata: {{ \"{UPDATER_MARKER}\": \"true\" }}\n"));
    out.push_str("---\n\n");

    out.push_str("# Lucid updater\n\n");
    out.push_str("```sh\n");
    out.push_str("lucid update --auto\n");
    out.push_str("```\n\n");
    out.push_str("The updater fetches upstream truth into a temporary checkout. It never ");
    out.push_str("rewrites stale local files, never executes fetched scripts, and verifies ");
    out.push_str("the pack schema hash against the running binary before swapping. Replaced ");
    out.push_str("files are backed up until every write succeeds; any failure rolls back.\n\n");
    out.push_str("Only skills carrying a Lucid ownership marker are removed. Foreign skill ");
    out.push_str("folders are never touched.\n");
    out
}

/// Collapse whitespace and cap length for single-line fields.
fn one_line(s: &str, limit: usize) -> String {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= limit {
        return collapsed;
    }
    let mut out: String = collapsed.chars().take(limit.saturating_sub(1)).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::v7::generated::{
        DetectionKind, Field, FrameworkStatus, SubstrateTrigger, VerifyForm,
    };

    fn sample() -> Framework {
        let mut fw = Framework {
            id: "color-theory".into(),
            title: "Color Theory".into(),
            summary: "Governs the perception of light as hue, value, and chroma, and the relations between them.".into(),
            field: Field::Perception,
            status: FrameworkStatus::Active,
            substrate: "perceived light".into(),
            schema_version: SCHEMA_VERSION.into(),
            ..Framework::default()
        };
        fw.triggers.push(SubstrateTrigger {
            substrate: "color".into(),
            detection: DetectionKind::Pattern,
            pattern: "hex-color".into(),
            min_count: 2,
            rationale: "Hex literals mean the artifact carries chromatic values.".into(),
            token: String::new(),
        });
        fw
    }

    #[test]
    fn renders_frontmatter_and_bind_command() {
        let md = render_framework_skill_md(&sample(), "/tmp/packs/color-theory.framework.pb");
        assert!(md.starts_with("---\n"));
        assert!(md.contains("name: color-theory"));
        assert!(md.contains(OWNERSHIP_MARKER));
        assert!(md.contains("lucid binds"));
        assert!(md.contains("## Bind first"));
        assert!(md.contains("## Substrate index for this framework"));
        assert!(md.contains("pattern `hex-color`"));
    }

    #[test]
    fn one_line_collapses_and_caps() {
        assert_eq!(one_line("a  b\n c", 10), "a b c");
        let long = "x".repeat(50);
        let out = one_line(&long, 10);
        assert_eq!(out.chars().count(), 10);
        assert!(out.ends_with('…'));
    }

    #[test]
    fn describe_detection_names_each_kind() {
        assert_eq!(
            describe_detection("DETECTION_KIND_LITERAL", "hue", ""),
            "literal `hue`"
        );
        assert_eq!(
            describe_detection("DETECTION_KIND_PATTERN", "", "oklch"),
            "pattern `oklch`"
        );
        assert_eq!(
            describe_detection("DETECTION_KIND_CARDINAL", "node", ""),
            "count `node`"
        );
    }

    #[test]
    fn verify_form_names_map() {
        assert_eq!(verify_form_name("VERIFY_FORM_NUMERIC"), "numeric");
        assert_eq!(verify_form_name("VERIFY_FORM_STRUCTURAL"), "structural");
        assert_eq!(verify_form_name("VERIFY_FORM_CATEGORICAL"), "categorical");
        assert_eq!(verify_form_name("VERIFY_FORM_UNSPECIFIED"), "unspecified");
    }

    #[test]
    fn unused_form_constant_is_referenced() {
        // Keeps the VerifyForm import meaningful in tests.
        let v = crate::v7::generated::Verify {
            form: VerifyForm::Numeric,
            criterion: "contrast >= 4.5:1".into(),
            pass_condition: "meets threshold".into(),
            limit: "does not measure perceived weight".into(),
            command: String::new(),
        };
        assert_eq!(v.form, VerifyForm::Numeric);
    }
}
