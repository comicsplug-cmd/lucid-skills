use crate::error::{Error, Result};
use crate::textproto::{Record, Value};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Skill {
    pub domain: String,
    pub description: String,
    pub preamble: String,
    pub components: Vec<Component>,
    pub code_languages: Vec<String>,
    pub standards: Vec<Source>,
    pub practitioner_notes: Vec<Source>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Component {
    pub id: String,
    pub summary: String,
    pub principles: Vec<Principle>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Principle {
    pub id: String,
    pub name: String,
    pub law: String,
    pub why: String,
    pub how: String,
    pub deliberate_break: String,
    pub guides: Vec<Guide>,
    pub standards: Vec<String>,
    pub practitioner_notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Guide {
    pub id: String,
    pub title: String,
    pub when: String,
    pub steps: Vec<String>,
    pub code: Vec<CodeBlock>,
    pub pitfalls: Vec<String>,
    pub verify: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CodeBlock {
    pub language: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Source {
    pub id: String,
    pub title: String,
    pub url: String,
    pub locator: String,
    pub quote: String,
    pub path: String,
}

fn req(record: &mut Record, name: &str) -> Result<String> {
    match record.take_string(name)? {
        Some(s) if !s.trim().is_empty() => Ok(s),
        Some(_) => Err(Error::Model(format!("field '{name}' is empty"))),
        None => Err(Error::Model(format!("field '{name}' is missing"))),
    }
}

fn opt(record: &mut Record, name: &str) -> Result<String> {
    Ok(record.take_string(name)?.unwrap_or_default())
}

fn require_ident(value: &str, what: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::Model(format!("{what} is empty")));
    }
    let ok = value
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !ok {
        return Err(Error::Model(format!(
            "{what} '{value}' must use lowercase letters, digits, '-' or '_'"
        )));
    }
    Ok(())
}

impl Skill {
    pub fn from_textproto(input: &str) -> Result<Skill> {
        let mut r = Record::parse(input)?;
        let skill = Skill {
            domain: req(&mut r, "domain")?,
            description: req(&mut r, "description")?,
            preamble: req(&mut r, "preamble")?,
            components: Vec::new(),
            code_languages: r.take_repeated_string("code_languages")?,
            standards: Vec::new(),
            practitioner_notes: Vec::new(),
        };
        r.check_unknown(&["domain", "description", "preamble", "code_languages"])?;
        require_ident(&skill.domain, "domain")?;
        Ok(skill)
    }
}

impl Component {
    pub fn from_textproto(input: &str) -> Result<Component> {
        let mut r = Record::parse(input)?;
        let component = Component {
            id: req(&mut r, "id")?,
            summary: req(&mut r, "summary")?,
            principles: Vec::new(),
        };
        r.check_unknown(&["id", "summary"])?;
        require_ident(&component.id, "component id")?;
        Ok(component)
    }
}

impl Principle {
    pub fn from_textproto(input: &str) -> Result<Principle> {
        let mut r = Record::parse(input)?;
        let principle = Principle {
            id: req(&mut r, "id")?,
            name: req(&mut r, "name")?,
            law: req(&mut r, "law")?,
            why: req(&mut r, "why")?,
            how: req(&mut r, "how")?,
            deliberate_break: req(&mut r, "deliberate_break")?,
            guides: Vec::new(),
            standards: r.take_repeated_string("standards")?,
            practitioner_notes: r.take_repeated_string("practitioner_notes")?,
        };
        r.check_unknown(&[
            "id",
            "name",
            "law",
            "why",
            "how",
            "deliberate_break",
            "standards",
            "practitioner_notes",
        ])?;
        require_ident(&principle.id, "principle id")?;
        Ok(principle)
    }
}

impl Guide {
    pub fn from_textproto(input: &str) -> Result<Guide> {
        let mut r = Record::parse(input)?;
        let mut code = Vec::new();
        for c in r.take_repeated_message("code")? {
            let mut c = c;
            let block = CodeBlock {
                language: opt(&mut c, "language")?,
                body: req(&mut c, "body")?,
            };
            c.check_unknown(&["language", "body"])?;
            code.push(block);
        }
        let guide = Guide {
            id: req(&mut r, "id")?,
            title: req(&mut r, "title")?,
            when: req(&mut r, "when")?,
            steps: r.take_repeated_string("steps")?,
            code,
            pitfalls: r.take_repeated_string("pitfalls")?,
            verify: r.take_repeated_string("verify")?,
            sources: r.take_repeated_string("sources")?,
        };
        r.check_unknown(&[
            "id", "title", "when", "steps", "code", "pitfalls", "verify", "sources",
        ])?;
        require_ident(&guide.id, "guide id")?;
        Ok(guide)
    }
}

impl Source {
    pub fn from_textproto(input: &str) -> Result<Source> {
        let mut r = Record::parse(input)?;
        let source = Source {
            id: req(&mut r, "id")?,
            title: req(&mut r, "title")?,
            url: opt(&mut r, "url")?,
            locator: req(&mut r, "locator")?,
            quote: req(&mut r, "quote")?,
            path: opt(&mut r, "path")?,
        };
        r.check_unknown(&["id", "title", "url", "locator", "quote", "path"])?;
        require_ident(&source.id, "source id")?;
        Ok(source)
    }
}

impl Skill {
    pub fn component(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) | Value::Ident(s) => Some(s),
            Value::Int(_) | Value::Message(_) => None,
        }
    }
}
