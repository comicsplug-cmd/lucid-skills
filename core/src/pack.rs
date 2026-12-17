use crate::error::{Error, Result};
use crate::model::Skill;

pub const SCHEMA_VERSION: &str = "lucid.v5";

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

fn put_str(out: &mut Vec<u8>, field: u32, value: &str) {
    if value.is_empty() {
        return;
    }
    put_varint(out, ((field as u64) << 3) | 2);
    put_varint(out, value.len() as u64);
    out.extend_from_slice(value.as_bytes());
}

fn put_msg(out: &mut Vec<u8>, field: u32, body: &[u8]) {
    if body.is_empty() {
        return;
    }
    put_varint(out, ((field as u64) << 3) | 2);
    put_varint(out, body.len() as u64);
    out.extend_from_slice(body);
}

/// Deterministic corpus payload: schema version followed by skills in name order.
pub fn encode_corpus(skills: &[Skill]) -> Vec<u8> {
    let mut ordered: Vec<&Skill> = skills.iter().collect();
    ordered.sort_by(|a, b| a.domain.cmp(&b.domain));
    let mut out = Vec::new();
    put_str(&mut out, 1, SCHEMA_VERSION);
    for skill in ordered {
        put_msg(&mut out, 2, &crate::wire::encode_skill(skill));
    }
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
        let mut result = 0u64;
        let mut shift = 0u32;
        loop {
            if self.pos >= self.buf.len() {
                return Err(Error::Wire("truncated varint".into()));
            }
            let byte = self.buf[self.pos];
            self.pos += 1;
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
    fn bytes(&mut self) -> Result<&'a [u8]> {
        let len = self.varint()? as usize;
        if len > self.buf.len() - self.pos {
            return Err(Error::Wire("truncated field".into()));
        }
        let out = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(out)
    }
    fn string(&mut self) -> Result<String> {
        std::str::from_utf8(self.bytes()?)
            .map(|s| s.to_string())
            .map_err(|_| Error::Wire("invalid UTF-8".into()))
    }
}

pub fn decode_corpus(buf: &[u8]) -> Result<(String, Vec<Skill>)> {
    let mut r = Reader::new(buf);
    let mut version = String::new();
    let mut skills = Vec::new();
    while !r.done() {
        let raw = r.varint()?;
        let field = (raw >> 3) as u32;
        let wt = (raw & 7) as u8;
        if wt != 2 {
            return Err(Error::Wire(format!("unsupported wire type {wt}")));
        }
        match field {
            1 => version = r.string()?,
            2 => {
                let body = r.bytes()?;
                skills.push(crate::wire::decode_skill(body)?);
            }
            _ => {
                r.bytes()?;
            }
        }
    }
    Ok((version, skills))
}
