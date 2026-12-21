use crate::error::{Error, Result};
use crate::model::{CodeBlock, Component, Guide, Principle, Skill, Source};

const WT_VARINT: u8 = 0;
const WT_BYTES: u8 = 2;

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let byte = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

fn put_tag(out: &mut Vec<u8>, field: u32, wire_type: u8) {
    put_varint(out, ((field as u64) << 3) | wire_type as u64);
}

fn put_str(out: &mut Vec<u8>, field: u32, value: &str) {
    if value.is_empty() {
        return;
    }
    put_tag(out, field, WT_BYTES);
    put_varint(out, value.len() as u64);
    out.extend_from_slice(value.as_bytes());
}

fn put_msg(out: &mut Vec<u8>, field: u32, body: &[u8]) {
    if body.is_empty() {
        return;
    }
    put_tag(out, field, WT_BYTES);
    put_varint(out, body.len() as u64);
    out.extend_from_slice(body);
}

pub fn encode_skill(skill: &Skill) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, 1, &skill.domain);
    put_str(&mut out, 2, &skill.description);
    put_str(&mut out, 3, &skill.preamble);
    for component in &skill.components {
        put_msg(&mut out, 4, &encode_component(component));
    }
    for language in &skill.code_languages {
        put_str(&mut out, 5, language);
    }
    for standard in &skill.standards {
        put_msg(&mut out, 6, &encode_source(standard));
    }
    for note in &skill.practitioner_notes {
        put_msg(&mut out, 7, &encode_source(note));
    }
    out
}

fn encode_component(c: &Component) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, 1, &c.id);
    put_str(&mut out, 2, &c.summary);
    for principle in &c.principles {
        put_msg(&mut out, 3, &encode_principle(principle));
    }
    out
}

fn encode_principle(p: &Principle) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, 1, &p.id);
    put_str(&mut out, 2, &p.name);
    put_str(&mut out, 3, &p.law);
    put_str(&mut out, 4, &p.why);
    put_str(&mut out, 5, &p.how);
    put_str(&mut out, 6, &p.deliberate_break);
    for guide in &p.guides {
        put_msg(&mut out, 7, &encode_guide(guide));
    }
    for standard in &p.standards {
        put_str(&mut out, 8, standard);
    }
    for note in &p.practitioner_notes {
        put_str(&mut out, 9, note);
    }
    out
}

fn encode_guide(g: &Guide) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, 1, &g.id);
    put_str(&mut out, 2, &g.title);
    put_str(&mut out, 3, &g.when);
    for step in &g.steps {
        put_str(&mut out, 4, step);
    }
    for code in &g.code {
        let mut body = Vec::new();
        put_str(&mut body, 1, &code.language);
        put_str(&mut body, 2, &code.body);
        put_msg(&mut out, 5, &body);
    }
    for pitfall in &g.pitfalls {
        put_str(&mut out, 6, pitfall);
    }
    for verify in &g.verify {
        put_str(&mut out, 7, verify);
    }
    for source in &g.sources {
        put_str(&mut out, 8, source);
    }
    out
}

fn encode_source(s: &Source) -> Vec<u8> {
    let mut out = Vec::new();
    put_str(&mut out, 1, &s.id);
    put_str(&mut out, 2, &s.title);
    put_str(&mut out, 3, &s.url);
    put_str(&mut out, 4, &s.locator);
    put_str(&mut out, 5, &s.quote);
    put_str(&mut out, 6, &s.path);
    out
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Reader<'a> {
        Reader { buf, pos: 0 }
    }

    fn done(&self) -> bool {
        self.pos >= self.buf.len()
    }

    fn varint(&mut self) -> Result<u64> {
        let mut result: u64 = 0;
        let mut shift = 0u32;
        loop {
            if self.pos >= self.buf.len() {
                return Err(Error::Wire("truncated varint".into()));
            }
            let byte = self.buf[self.pos];
            self.pos += 1;
            if shift == 63 && byte > 1 {
                return Err(Error::Wire("varint overflow".into()));
            }
            result |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
            if shift >= 64 {
                return Err(Error::Wire("varint too long".into()));
            }
        }
    }

    fn key(&mut self) -> Result<(u32, u8)> {
        let raw = self.varint()?;
        let field = (raw >> 3) as u32;
        let wt = (raw & 7) as u8;
        if field == 0 {
            return Err(Error::Wire("field number 0".into()));
        }
        Ok((field, wt))
    }

    fn bytes(&mut self) -> Result<&'a [u8]> {
        let len = self.varint()? as usize;
        if len > self.buf.len() - self.pos {
            return Err(Error::Wire("truncated length-delimited field".into()));
        }
        let out = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(out)
    }

    fn string(&mut self) -> Result<String> {
        let raw = self.bytes()?;
        std::str::from_utf8(raw)
            .map(|s| s.to_string())
            .map_err(|_| Error::Wire("invalid UTF-8 in string field".into()))
    }

    fn skip(&mut self, wt: u8) -> Result<()> {
        match wt {
            WT_VARINT => {
                self.varint()?;
            }
            WT_BYTES => {
                self.bytes()?;
            }
            1 => {
                if self.buf.len() - self.pos < 8 {
                    return Err(Error::Wire("truncated fixed64".into()));
                }
                self.pos += 8;
            }
            5 => {
                if self.buf.len() - self.pos < 4 {
                    return Err(Error::Wire("truncated fixed32".into()));
                }
                self.pos += 4;
            }
            _ => return Err(Error::Wire(format!("unsupported wire type {wt}"))),
        }
        Ok(())
    }
}

fn expect_bytes(wt: u8, what: &str) -> Result<()> {
    if wt != WT_BYTES {
        return Err(Error::Wire(format!("{what} needs wire type 2, got {wt}")));
    }
    Ok(())
}

pub fn decode_skill(buf: &[u8]) -> Result<Skill> {
    let mut r = Reader::new(buf);
    let mut skill = Skill::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "domain")?;
                skill.domain = r.string()?;
            }
            2 => {
                expect_bytes(wt, "description")?;
                skill.description = r.string()?;
            }
            3 => {
                expect_bytes(wt, "preamble")?;
                skill.preamble = r.string()?;
            }
            4 => {
                expect_bytes(wt, "component")?;
                let body = r.bytes()?;
                skill.components.push(decode_component(body)?);
            }
            5 => {
                expect_bytes(wt, "code language")?;
                skill.code_languages.push(r.string()?);
            }
            6 => {
                expect_bytes(wt, "standard")?;
                let body = r.bytes()?;
                skill.standards.push(decode_source(body)?);
            }
            7 => {
                expect_bytes(wt, "practitioner note")?;
                let body = r.bytes()?;
                skill.practitioner_notes.push(decode_source(body)?);
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(skill)
}

fn decode_component(buf: &[u8]) -> Result<Component> {
    let mut r = Reader::new(buf);
    let mut c = Component::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "component id")?;
                c.id = r.string()?;
            }
            2 => {
                expect_bytes(wt, "component summary")?;
                c.summary = r.string()?;
            }
            3 => {
                expect_bytes(wt, "principle")?;
                let body = r.bytes()?;
                c.principles.push(decode_principle(body)?);
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(c)
}

fn decode_principle(buf: &[u8]) -> Result<Principle> {
    let mut r = Reader::new(buf);
    let mut p = Principle::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "principle id")?;
                p.id = r.string()?;
            }
            2 => {
                expect_bytes(wt, "principle name")?;
                p.name = r.string()?;
            }
            3 => {
                expect_bytes(wt, "law")?;
                p.law = r.string()?;
            }
            4 => {
                expect_bytes(wt, "why")?;
                p.why = r.string()?;
            }
            5 => {
                expect_bytes(wt, "how")?;
                p.how = r.string()?;
            }
            6 => {
                expect_bytes(wt, "deliberate_break")?;
                p.deliberate_break = r.string()?;
            }
            7 => {
                expect_bytes(wt, "guide")?;
                let body = r.bytes()?;
                p.guides.push(decode_guide(body)?);
            }
            8 => {
                expect_bytes(wt, "standard id")?;
                p.standards.push(r.string()?);
            }
            9 => {
                expect_bytes(wt, "practitioner note id")?;
                p.practitioner_notes.push(r.string()?);
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(p)
}

fn decode_guide(buf: &[u8]) -> Result<Guide> {
    let mut r = Reader::new(buf);
    let mut g = Guide::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "guide id")?;
                g.id = r.string()?;
            }
            2 => {
                expect_bytes(wt, "guide title")?;
                g.title = r.string()?;
            }
            3 => {
                expect_bytes(wt, "when")?;
                g.when = r.string()?;
            }
            4 => {
                expect_bytes(wt, "step")?;
                g.steps.push(r.string()?);
            }
            5 => {
                expect_bytes(wt, "code block")?;
                let body = r.bytes()?;
                g.code.push(decode_code_block(body)?);
            }
            6 => {
                expect_bytes(wt, "pitfall")?;
                g.pitfalls.push(r.string()?);
            }
            7 => {
                expect_bytes(wt, "verify")?;
                g.verify.push(r.string()?);
            }
            8 => {
                expect_bytes(wt, "source id")?;
                g.sources.push(r.string()?);
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(g)
}

fn decode_code_block(buf: &[u8]) -> Result<CodeBlock> {
    let mut r = Reader::new(buf);
    let mut c = CodeBlock::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "code language")?;
                c.language = r.string()?;
            }
            2 => {
                expect_bytes(wt, "code body")?;
                c.body = r.string()?;
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(c)
}

fn decode_source(buf: &[u8]) -> Result<Source> {
    let mut r = Reader::new(buf);
    let mut s = Source::default();
    while !r.done() {
        let (field, wt) = r.key()?;
        match field {
            1 => {
                expect_bytes(wt, "source id")?;
                s.id = r.string()?;
            }
            2 => {
                expect_bytes(wt, "source title")?;
                s.title = r.string()?;
            }
            3 => {
                expect_bytes(wt, "source url")?;
                s.url = r.string()?;
            }
            4 => {
                expect_bytes(wt, "source locator")?;
                s.locator = r.string()?;
            }
            5 => {
                expect_bytes(wt, "source quote")?;
                s.quote = r.string()?;
            }
            6 => {
                expect_bytes(wt, "source path")?;
                s.path = r.string()?;
            }
            _ => r.skip(wt)?,
        }
    }
    Ok(s)
}
