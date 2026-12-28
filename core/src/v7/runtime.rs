//! Shared runtime helpers called by generated v7 wire and textproto codecs.
//! Hand-written, small, and unit-tested. Not part of the schema surface.
//! Copied from `v6::runtime` because the codec surface is substrate agnostic.

use crate::error::{Error, Result};
use crate::textproto::Record;

pub const WT_VARINT: u8 = 0;
pub const WT_BYTES: u8 = 2;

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

pub fn put_string(out: &mut Vec<u8>, field: u32, value: &str) {
    if value.is_empty() {
        return;
    }
    put_tag(out, field, WT_BYTES);
    put_varint(out, value.len() as u64);
    out.extend_from_slice(value.as_bytes());
}

pub fn put_bool(out: &mut Vec<u8>, field: u32, value: bool) {
    if value {
        put_tag(out, field, WT_VARINT);
        out.push(1);
    }
}

pub fn put_uint32(out: &mut Vec<u8>, field: u32, value: u32) {
    if value != 0 {
        put_tag(out, field, WT_VARINT);
        put_varint(out, value as u64);
    }
}

pub fn put_int64(out: &mut Vec<u8>, field: u32, value: i64) {
    if value != 0 {
        put_tag(out, field, WT_VARINT);
        put_varint(out, value as u64);
    }
}

pub fn put_enum(out: &mut Vec<u8>, field: u32, value: i32) {
    if value != 0 {
        put_tag(out, field, WT_VARINT);
        // Negative enum numbers are legal in proto3 and use 10-byte varints.
        put_varint(out, value as i64 as u64);
    }
}

/// Message fields (singular `Some` and each `repeated` element) always emit
/// their tag and length, even when the encoded body is empty, preserving
/// proto3 submessage presence semantics.
pub fn put_msg(out: &mut Vec<u8>, field: u32, body: &[u8]) {
    put_tag(out, field, WT_BYTES);
    put_varint(out, body.len() as u64);
    out.extend_from_slice(body);
}

pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    pub fn done(&self) -> bool {
        self.pos >= self.buf.len()
    }

    pub fn varint(&mut self) -> Result<u64> {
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

    pub fn key(&mut self) -> Result<(u32, u8)> {
        let raw = self.varint()?;
        let field = (raw >> 3) as u32;
        let wt = (raw & 7) as u8;
        if field == 0 {
            return Err(Error::Wire("field number 0".into()));
        }
        Ok((field, wt))
    }

    pub fn bytes(&mut self) -> Result<&'a [u8]> {
        let raw_len = self.varint()?;
        let len: usize = raw_len
            .try_into()
            .map_err(|_| Error::Wire("length-delimited size overflow".into()))?;
        if len > self.buf.len().saturating_sub(self.pos) {
            return Err(Error::Wire("truncated length-delimited field".into()));
        }
        let out = &self.buf[self.pos..self.pos + len];
        self.pos += len;
        Ok(out)
    }

    fn expect_wt(wt: u8, want: u8, label: &str) -> Result<()> {
        if wt != want {
            return Err(Error::Wire(format!(
                "{label}: expected wire type {want}, got {wt}"
            )));
        }
        Ok(())
    }

    pub fn string(&mut self, wt: u8, label: &str) -> Result<String> {
        Self::expect_wt(wt, WT_BYTES, label)?;
        let raw = self.bytes()?;
        std::str::from_utf8(raw)
            .map(|s| s.to_string())
            .map_err(|_| Error::Wire(format!("{label}: invalid UTF-8 in string field")))
    }

    pub fn boolean(&mut self, wt: u8, label: &str) -> Result<bool> {
        Self::expect_wt(wt, WT_VARINT, label)?;
        Ok(self.varint()? != 0)
    }

    pub fn uint32(&mut self, wt: u8, label: &str) -> Result<u32> {
        Self::expect_wt(wt, WT_VARINT, label)?;
        let v = self.varint()?;
        u32::try_from(v).map_err(|_| Error::Wire(format!("{label}: uint32 overflow ({v})")))
    }

    pub fn int64(&mut self, wt: u8, label: &str) -> Result<i64> {
        Self::expect_wt(wt, WT_VARINT, label)?;
        Ok(self.varint()? as i64)
    }

    pub fn enum_i32(&mut self, wt: u8, label: &str) -> Result<i32> {
        Self::expect_wt(wt, WT_VARINT, label)?;
        let v = self.varint()?;
        // Proto3 enums accept any i32 value on the wire; unknown values are preserved.
        Ok(v as i64 as i32)
    }

    pub fn message_bytes(&mut self, wt: u8, label: &str) -> Result<&'a [u8]> {
        Self::expect_wt(wt, WT_BYTES, label)?;
        self.bytes()
    }

    pub fn enum_value<T>(
        &mut self,
        wt: u8,
        label: &str,
        from_i32: fn(i32) -> Option<T>,
    ) -> Result<T> {
        let v = self.enum_i32(wt, label)?;
        from_i32(v).ok_or_else(|| Error::Wire(format!("{label}: unknown enum number {v}")))
    }

    pub fn skip(&mut self, wt: u8) -> Result<()> {
        match wt {
            WT_VARINT => {
                self.varint()?;
            }
            WT_BYTES => {
                self.bytes()?;
            }
            1 => {
                if self.buf.len().saturating_sub(self.pos) < 8 {
                    return Err(Error::Wire("truncated fixed64".into()));
                }
                self.pos += 8;
            }
            5 => {
                if self.buf.len().saturating_sub(self.pos) < 4 {
                    return Err(Error::Wire("truncated fixed32".into()));
                }
                self.pos += 4;
            }
            _ => return Err(Error::Wire(format!("unsupported wire type {wt}"))),
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Textproto helpers
// ---------------------------------------------------------------------------

pub fn escape_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

pub fn emit_str(out: &mut String, depth: usize, name: &str, value: &str) {
    if value.is_empty() {
        return;
    }
    indent(out, depth);
    out.push_str(name);
    out.push_str(": \"");
    out.push_str(&escape_string(value));
    out.push_str("\"\n");
}

pub fn emit_bool(out: &mut String, depth: usize, name: &str, value: bool) {
    if !value {
        return;
    }
    indent(out, depth);
    out.push_str(name);
    out.push_str(": true\n");
}

pub fn emit_uint32(out: &mut String, depth: usize, name: &str, value: u32) {
    if value == 0 {
        return;
    }
    indent(out, depth);
    out.push_str(&format!("{name}: {value}\n"));
}

pub fn emit_int64(out: &mut String, depth: usize, name: &str, value: i64) {
    if value == 0 {
        return;
    }
    indent(out, depth);
    out.push_str(&format!("{name}: {value}\n"));
}

pub fn emit_enum(out: &mut String, depth: usize, name: &str, value: i32, full_name: &str) {
    if value == 0 {
        return;
    }
    indent(out, depth);
    out.push_str(&format!("{name}: {full_name}\n"));
}

pub fn emit_msg_start(out: &mut String, depth: usize, name: &str) {
    indent(out, depth);
    out.push_str(name);
    out.push_str(" {\n");
}

pub fn emit_msg_end(out: &mut String, depth: usize) {
    indent(out, depth);
    out.push_str("}\n");
}

pub fn take_bool(r: &mut Record, name: &str) -> Result<bool> {
    match r.take_string(name)? {
        None => Ok(false),
        Some(s) if s == "true" => Ok(true),
        Some(s) if s == "false" => Ok(false),
        Some(other) => Err(Error::Model(format!(
            "field '{name}' needs true or false, got '{other}'"
        ))),
    }
}

pub fn take_uint32(r: &mut Record, name: &str) -> Result<u32> {
    Ok(r.take_uint32(name)?.unwrap_or(0))
}

pub fn take_int64(r: &mut Record, name: &str) -> Result<i64> {
    match r.take_string(name)? {
        None => Ok(0),
        Some(s) => s
            .parse::<i64>()
            .map_err(|_| Error::Model(format!("field '{name}' needs an int64, got '{s}'"))),
    }
}

pub fn take_repeated_bool(r: &mut Record, name: &str) -> Result<Vec<bool>> {
    let mut out = Vec::new();
    for s in r.take_repeated_string(name)? {
        match s.as_str() {
            "true" => out.push(true),
            "false" => out.push(false),
            other => {
                return Err(Error::Model(format!(
                    "field '{name}' needs true or false, got '{other}'"
                )))
            }
        }
    }
    Ok(out)
}

pub fn take_repeated_uint32(r: &mut Record, name: &str) -> Result<Vec<u32>> {
    r.take_repeated_uint32(name)
}

pub fn take_repeated_int64(r: &mut Record, name: &str) -> Result<Vec<i64>> {
    let mut out = Vec::new();
    for s in r.take_repeated_string(name)? {
        out.push(
            s.parse::<i64>()
                .map_err(|_| Error::Model(format!("field '{name}' needs an int64, got '{s}'")))?,
        );
    }
    Ok(out)
}

pub fn emit_repeated_str(out: &mut String, depth: usize, name: &str, value: &str) {
    indent(out, depth);
    out.push_str(name);
    out.push_str(": \"");
    out.push_str(&escape_string(value));
    out.push_str("\"\n");
}

pub fn emit_repeated_bool(out: &mut String, depth: usize, name: &str, value: bool) {
    indent(out, depth);
    out.push_str(&format!("{name}: {value}\n"));
}

pub fn emit_repeated_uint32(out: &mut String, depth: usize, name: &str, value: u32) {
    indent(out, depth);
    out.push_str(&format!("{name}: {value}\n"));
}

pub fn emit_repeated_int64(out: &mut String, depth: usize, name: &str, value: i64) {
    indent(out, depth);
    out.push_str(&format!("{name}: {value}\n"));
}

pub fn emit_repeated_enum(out: &mut String, depth: usize, name: &str, full_name: &str) {
    indent(out, depth);
    out.push_str(&format!("{name}: {full_name}\n"));
}

pub trait ProtoEnum: Copy {
    fn value(&self) -> i32;
    fn as_str_name(&self) -> &'static str;
}

pub fn put_penum<E: ProtoEnum>(out: &mut Vec<u8>, field: u32, value: E) {
    put_enum(out, field, value.value());
}

pub fn emit_penum<E: ProtoEnum>(out: &mut String, depth: usize, name: &str, value: E) {
    emit_enum(out, depth, name, value.value(), value.as_str_name());
}

pub fn emit_repeated_penum<E: ProtoEnum>(out: &mut String, depth: usize, name: &str, value: E) {
    emit_repeated_enum(out, depth, name, value.as_str_name());
}

pub fn unknown_enum_err(ty: &str, value: &str) -> Error {
    Error::Model(format!("unknown {ty} value '{value}'"))
}
