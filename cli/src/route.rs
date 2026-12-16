//! Ranking, `lucid brief` payload, and session state (DELIVERY.md §3.2–3.3).

use crate::embed::corpus;
use crate::index::Index;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Below this best-guide score the router says no (exit 3). Override with LUCID_TAU.
/// Recalibrated on the 16-domain corpus (Wave 0 + Wave 1 + database) with
/// `plan/tools/route_probes.py`: 61 in-domain probes all route to the intended domain,
/// best-guide scores 9.1–62.9; 6 off-domain probes score ≤ 7.4. τ = 9.0 sits mid-gap.
/// Hyphenated `from` terms are avoided: they tokenize into generic words and misfire.
/// Re-run the battery after every wave.
pub const TAU_DEFAULT: f64 = 9.0;
pub const SESSION_TTL_SECS: u64 = 24 * 3600;

pub fn tau() -> f64 {
    std::env::var("LUCID_TAU")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| *v >= 0.0)
        .unwrap_or(TAU_DEFAULT)
}

#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub domain: String,
    pub component: String,
    pub id: String,
    pub title: String,
    pub score: f64,
}

pub fn rank(index: &Index, q: &str) -> Vec<Hit> {
    let scores = index.score_guides(q);
    let mut hits: Vec<Hit> = scores
        .iter()
        .enumerate()
        .filter(|(_, s)| **s > 0.0)
        .map(|(i, s)| {
            let g = index.guide(i);
            Hit {
                domain: g.domain.clone(),
                component: g.component.clone(),
                id: g.id.clone(),
                title: g.title.clone(),
                score: *s,
            }
        })
        .collect();
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.domain.cmp(&b.domain))
            .then_with(|| a.id.cmp(&b.id))
    });
    hits
}

/// Domain score = sum of the top 2 guide scores in that domain, descending.
pub fn domain_scores(hits: &[Hit]) -> Vec<(String, f64)> {
    let mut by_domain: HashMap<&str, Vec<f64>> = HashMap::new();
    for h in hits {
        by_domain
            .entry(h.domain.as_str())
            .or_default()
            .push(h.score);
    }
    let mut out: Vec<(String, f64)> = by_domain
        .into_iter()
        .map(|(d, mut v)| {
            v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
            let s: f64 = v.iter().take(2).sum();
            (d.to_string(), s)
        })
        .collect();
    out.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });
    out
}

/// Component score = max guide score per (domain, component), descending.
pub fn component_scores(hits: &[Hit]) -> Vec<(String, String, f64)> {
    let mut map: HashMap<(String, String), f64> = HashMap::new();
    for h in hits {
        let e = map
            .entry((h.domain.clone(), h.component.clone()))
            .or_insert(0.0);
        if h.score > *e {
            *e = h.score;
        }
    }
    let mut out: Vec<(String, String, f64)> =
        map.into_iter().map(|((d, c), s)| (d, c, s)).collect();
    out.sort_by(|a, b| {
        b.2.partial_cmp(&a.2)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
            .then_with(|| a.1.cmp(&b.1))
    });
    out
}

// ---- session state -------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionEntry {
    pub domain: String,
    pub component: String,
    pub guide: String,
    pub score: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionState {
    pub ts: u64,
    pub top: Vec<SessionEntry>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SessionDelta {
    pub had_previous: bool,
    pub previous_primary: Option<String>,
    pub primary: String,
    pub primary_changed: bool,
    pub promoted: Vec<String>,
    pub demoted: Vec<String>,
}

pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn state_dir() -> PathBuf {
    if let Ok(d) = std::env::var("LUCID_STATE_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    #[cfg(windows)]
    {
        if let Ok(d) = std::env::var("LOCALAPPDATA") {
            if !d.trim().is_empty() {
                return PathBuf::from(d).join("lucid").join("sessions");
            }
        }
    }
    if let Ok(d) = std::env::var("XDG_STATE_HOME") {
        if !d.trim().is_empty() {
            return PathBuf::from(d).join("lucid").join("sessions");
        }
    }
    crate::install::home_dir()
        .join(".local")
        .join("state")
        .join("lucid")
        .join("sessions")
}

pub fn session_path(id: &str) -> Result<PathBuf, String> {
    if id.is_empty() || id.len() > 64 {
        return Err(format!("invalid session id '{}' (1-64 chars)", id));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!(
            "invalid session id '{}' (letters, digits, '-' and '_' only)",
            id
        ));
    }
    Ok(state_dir().join(format!("{}.json", id)))
}

fn load_session(id: &str, now: u64) -> Result<Option<SessionState>, String> {
    let path = session_path(id)?;
    if !path.is_file() {
        return Ok(None);
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(_) => return Ok(None),
    };
    let st: SessionState = match serde_json::from_str(&text) {
        Ok(s) => s,
        Err(_) => return Ok(None),
    };
    if now.saturating_sub(st.ts) > SESSION_TTL_SECS || st.ts > now + 300 {
        return Ok(None);
    }
    Ok(Some(st))
}

/// Compare the new top-3 with the session's previous top-3, then persist the new state.
pub fn update_session(id: &str, hits: &[Hit]) -> Result<SessionDelta, String> {
    let now = now_secs();
    let prev = load_session(id, now)?;
    let new_top: Vec<SessionEntry> = hits
        .iter()
        .take(3)
        .map(|h| SessionEntry {
            domain: h.domain.clone(),
            component: h.component.clone(),
            guide: h.id.clone(),
            score: (h.score * 100.0).round() / 100.0,
        })
        .collect();
    let primary = new_top.first().map(|e| e.guide.clone()).unwrap_or_default();
    let prev_guides: Vec<String> = prev
        .as_ref()
        .map(|p| p.top.iter().map(|e| e.guide.clone()).collect())
        .unwrap_or_default();
    let new_guides: Vec<String> = new_top.iter().map(|e| e.guide.clone()).collect();
    let promoted: Vec<String> = new_guides
        .iter()
        .filter(|g| !prev_guides.contains(g))
        .cloned()
        .collect();
    let demoted: Vec<String> = prev_guides
        .iter()
        .filter(|g| !new_guides.contains(g))
        .cloned()
        .collect();
    let previous_primary = prev
        .as_ref()
        .and_then(|p| p.top.first().map(|e| e.guide.clone()));
    let delta = SessionDelta {
        had_previous: prev.is_some(),
        primary_changed: previous_primary
            .as_ref()
            .map(|p| *p != primary)
            .unwrap_or(false),
        previous_primary,
        primary,
        promoted,
        demoted,
    };
    let state = SessionState {
        ts: now,
        top: new_top,
    };
    let path = session_path(id)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {}", parent.display(), e))?;
    }
    let text = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("cannot write {}: {}", path.display(), e))?;
    Ok(delta)
}

impl SessionDelta {
    pub fn line(&self) -> String {
        if !self.had_previous {
            return format!("SESSION: new (primary {})", self.primary);
        }
        let mut s = if self.primary_changed {
            format!(
                "SESSION: primary_changed {} -> {}",
                self.previous_primary.clone().unwrap_or_default(),
                self.primary
            )
        } else {
            format!("SESSION: primary unchanged ({})", self.primary)
        };
        if !self.promoted.is_empty() {
            s.push_str(&format!(" | promoted: {}", self.promoted.join(", ")));
        }
        if !self.demoted.is_empty() {
            s.push_str(&format!(" | demoted: {}", self.demoted.join(", ")));
        }
        s
    }
}

// ---- brief ---------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub struct Brief {
    pub query: String,
    pub domain: String,
    pub component: String,
    pub match_score: f64,
    pub laws: String,
    pub guides: Vec<Hit>,
    pub next: String,
    pub other: Vec<(String, f64)>,
    pub session: Option<SessionDelta>,
}

/// Build the brief for `task`. `Ok(None)` = best score below tau (router says no).
pub fn build_brief(
    index: &Index,
    task: &str,
    session: Option<&str>,
) -> Result<Option<Brief>, String> {
    let hits = rank(index, task);
    brief_from_hits(task, &hits, session)
}

/// Build the brief from an existing ranking. `Ok(None)` = best score below tau.
pub fn brief_from_hits(
    task: &str,
    hits: &[Hit],
    session: Option<&str>,
) -> Result<Option<Brief>, String> {
    let best = match hits.first() {
        Some(h) => h,
        None => return Ok(None),
    };
    if best.score < tau() {
        return Ok(None);
    }
    let top: Vec<Hit> = hits.iter().take(3).cloned().collect();
    let domain = best.domain.clone();
    let component = best.component.clone();
    let c = corpus();
    let laws_full = c
        .payloads
        .domains
        .get(&domain)
        .and_then(|d| d.laws.get(&component))
        .cloned()
        .unwrap_or_default();
    // Drop the payload header line (`domain/Component | N laws | guides: ...`).
    let laws = match laws_full.find('\n') {
        Some(i) => laws_full[i + 1..].trim_end().to_string(),
        None => String::new(),
    };
    let dscores = domain_scores(hits);
    let other: Vec<(String, f64)> = dscores
        .into_iter()
        .filter(|(d, _)| *d != domain)
        .take(3)
        .collect();
    let next = format!("lucid guide show {}/{}", best.domain, best.id);
    let session_delta = match session {
        Some(id) if !id.is_empty() => Some(update_session(id, hits)?),
        _ => None,
    };
    Ok(Some(Brief {
        query: task.to_string(),
        domain,
        component,
        match_score: best.score,
        laws,
        guides: top,
        next,
        other,
        session: session_delta,
    }))
}

impl Brief {
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("lucid brief | \"{}\"\n", self.query));
        out.push_str(&format!(
            "domain: {} | component: {} | match: {:.1}\n",
            self.domain, self.component, self.match_score
        ));
        out.push_str(&format!(
            "LAWS {}/{} — apply by default; break only on purpose, name the law + reason\n",
            self.domain, self.component
        ));
        out.push_str(&self.laws);
        out.push_str("\nGUIDES\n");
        for h in &self.guides {
            if h.domain == self.domain {
                out.push_str(&format!("{} = {}  ({:.1})\n", h.id, h.title, h.score));
            } else {
                out.push_str(&format!(
                    "{}/{} = {}  ({:.1})\n",
                    h.domain, h.id, h.title, h.score
                ));
            }
        }
        out.push_str(&format!("NEXT: {}\n", self.next));
        if !self.other.is_empty() {
            let parts: Vec<String> = self
                .other
                .iter()
                .map(|(d, s)| format!("{} {:.1}", d, s))
                .collect();
            out.push_str(&format!("OTHER: {}\n", parts.join(" · ")));
        }
        if let Some(s) = &self.session {
            out.push_str(&s.line());
            out.push('\n');
        }
        out
    }
}
