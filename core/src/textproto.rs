use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub fields: Vec<(String, Value)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Ident(String),
    Int(i64),
    Message(Record),
}

impl Record {
    pub fn parse(input: &str) -> Result<Record> {
        Parser::new(input).parse_document()
    }

    pub fn check_unknown(&self, allowed: &[&str]) -> Result<()> {
        for (name, _) in &self.fields {
            if !allowed.contains(&name.as_str()) {
                return Err(Error::Model(format!("unknown field '{name}'")));
            }
        }
        Ok(())
    }

    pub fn take_string(&mut self, name: &str) -> Result<Option<String>> {
        let mut found: Option<String> = None;
        let mut kept = Vec::with_capacity(self.fields.len());
        for (n, v) in self.fields.drain(..) {
            if n == name {
                if found.is_some() {
                    return Err(Error::Model(format!("duplicate field '{name}'")));
                }
                match v {
                    Value::Str(s) | Value::Ident(s) => found = Some(s),
                    Value::Int(n) => found = Some(n.to_string()),
                    Value::Message(_) => {
                        return Err(Error::Model(format!("field '{name}' needs a string")));
                    }
                }
            } else {
                kept.push((n, v));
            }
        }
        self.fields = kept;
        Ok(found)
    }

    pub fn take_repeated_string(&mut self, name: &str) -> Result<Vec<String>> {
        let mut out = Vec::new();
        let mut kept = Vec::with_capacity(self.fields.len());
        for (n, v) in self.fields.drain(..) {
            if n == name {
                match v {
                    Value::Str(s) | Value::Ident(s) => out.push(s),
                    Value::Int(n) => out.push(n.to_string()),
                    Value::Message(_) => {
                        return Err(Error::Model(format!("field '{name}' needs a string")));
                    }
                }
            } else {
                kept.push((n, v));
            }
        }
        self.fields = kept;
        Ok(out)
    }

    pub fn take_message(&mut self, name: &str) -> Result<Option<Record>> {
        let mut found: Option<Record> = None;
        let mut kept = Vec::with_capacity(self.fields.len());
        for (n, v) in self.fields.drain(..) {
            if n == name {
                if found.is_some() {
                    return Err(Error::Model(format!("duplicate field '{name}'")));
                }
                match v {
                    Value::Message(r) => found = Some(r),
                    _ => return Err(Error::Model(format!("field '{name}' needs a message"))),
                }
            } else {
                kept.push((n, v));
            }
        }
        self.fields = kept;
        Ok(found)
    }

    pub fn take_repeated_message(&mut self, name: &str) -> Result<Vec<Record>> {
        let mut out = Vec::new();
        let mut kept = Vec::with_capacity(self.fields.len());
        for (n, v) in self.fields.drain(..) {
            if n == name {
                match v {
                    Value::Message(r) => out.push(r),
                    _ => return Err(Error::Model(format!("field '{name}' needs a message"))),
                }
            } else {
                kept.push((n, v));
            }
        }
        self.fields = kept;
        Ok(out)
    }

    pub fn take_uint32(&mut self, name: &str) -> Result<Option<u32>> {
        match self.take_string(name)? {
            None => Ok(None),
            Some(s) => s.parse::<u32>().map(Some).map_err(|_| {
                Error::Model(format!(
                    "field '{name}' needs an unsigned integer, got '{s}'"
                ))
            }),
        }
    }

    pub fn take_repeated_uint32(&mut self, name: &str) -> Result<Vec<u32>> {
        let mut out = Vec::new();
        for s in self.take_repeated_string(name)? {
            out.push(s.parse::<u32>().map_err(|_| {
                Error::Model(format!(
                    "field '{name}' needs an unsigned integer, got '{s}'"
                ))
            })?);
        }
        Ok(out)
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
}

impl Parser {
    fn new(input: &str) -> Parser {
        Parser {
            chars: input.chars().collect(),
            pos: 0,
            line: 1,
        }
    }

    fn err<T>(&self, message: impl Into<String>) -> Result<T> {
        self.err_at(self.line, message)
    }

    fn err_at<T>(&self, line: usize, message: impl Into<String>) -> Result<T> {
        Err(Error::Text {
            line,
            message: message.into(),
        })
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        if c == '\n' {
            self.line += 1;
        }
        Some(c)
    }

    fn skip_trivia(&mut self) {
        loop {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.bump();
            }
            if self.peek() == Some('#') {
                while let Some(c) = self.bump() {
                    if c == '\n' {
                        break;
                    }
                }
            } else {
                break;
            }
        }
    }

    fn parse_document(&mut self) -> Result<Record> {
        let record = self.parse_fields(false)?;
        self.skip_trivia();
        if self.peek().is_some() {
            return self.err("unexpected text after record");
        }
        Ok(record)
    }

    fn parse_fields(&mut self, nested: bool) -> Result<Record> {
        let mut fields = Vec::new();
        loop {
            self.skip_trivia();
            match self.peek() {
                None => {
                    if nested {
                        return self.err("missing '}'");
                    }
                    break;
                }
                Some('}') => {
                    if nested {
                        self.bump();
                        break;
                    }
                    return self.err("unexpected '}'");
                }
                Some(_) => {}
            }
            let name = self.parse_ident()?;
            self.skip_trivia();
            if self.peek() == Some(':') {
                self.bump();
                self.skip_trivia();
            }
            let value = self.parse_value()?;
            fields.push((name, value));
            self.skip_trivia();
            while matches!(self.peek(), Some(',') | Some(';')) {
                self.bump();
                self.skip_trivia();
            }
        }
        Ok(Record { fields })
    }

    fn parse_value(&mut self) -> Result<Value> {
        self.skip_trivia();
        match self.peek() {
            Some('{') => {
                self.bump();
                Ok(Value::Message(self.parse_fields(true)?))
            }
            Some('"') | Some('\'') => {
                let mut s = self.parse_string()?;
                // Adjacent strings concatenate, as in protobuf text format.
                loop {
                    let save_pos = self.pos;
                    let save_line = self.line;
                    self.skip_trivia();
                    if matches!(self.peek(), Some('"') | Some('\'')) {
                        s.push_str(&self.parse_string()?);
                    } else {
                        self.pos = save_pos;
                        self.line = save_line;
                        break;
                    }
                }
                Ok(Value::Str(s))
            }
            Some(c) if c.is_ascii_alphabetic() || c == '_' => Ok(Value::Ident(self.parse_ident()?)),
            Some(c) if c.is_ascii_digit() || c == '-' => {
                let start = self.pos;
                if c == '-' {
                    self.bump();
                }
                let mut digits = 0;
                while matches!(self.peek(), Some(d) if d.is_ascii_digit()) {
                    self.bump();
                    digits += 1;
                }
                if digits == 0 {
                    return self.err("expected digits after '-' in integer value");
                }
                if matches!(self.peek(), Some(d) if d.is_alphanumeric() || d == '_' || d == '.') {
                    return self.err("invalid character in integer value");
                }
                let raw: String = self.chars[start..self.pos].iter().collect();
                match raw.parse::<i64>() {
                    Ok(n) => Ok(Value::Int(n)),
                    Err(_) => self.err(format!("integer '{raw}' out of 64-bit range")),
                }
            }
            Some(c) => self.err(format!("unexpected character '{c}' in value")),
            None => self.err("missing value"),
        }
    }

    fn parse_ident(&mut self) -> Result<String> {
        let start = self.pos;
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() || c == '_' => {
                self.bump();
            }
            _ => return self.err("expected identifier"),
        }
        while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == '_') {
            self.bump();
        }
        Ok(self.chars[start..self.pos].iter().collect())
    }

    fn parse_string(&mut self) -> Result<String> {
        let start_line = self.line;
        let quote = match self.bump() {
            Some(c @ ('"' | '\'')) => c,
            _ => return self.err_at(start_line, "expected string"),
        };
        let mut out = String::new();
        loop {
            let c = match self.bump() {
                Some(c) => c,
                None => return self.err_at(start_line, "unterminated string"),
            };
            if c == quote {
                return Ok(out);
            }
            if c == '\n' {
                return self.err_at(start_line, "newline inside string; use \\n");
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let esc = match self.bump() {
                Some(c) => c,
                None => return self.err("unterminated escape"),
            };
            match esc {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                '\'' => out.push('\''),
                '0' => out.push('\0'),
                'x' => {
                    let hi = self.hex_digit()?;
                    let lo = self.hex_digit()?;
                    let byte = hi * 16 + lo;
                    if byte > 0x7f {
                        return self.err("\\x escape above 0x7f is not valid UTF-8");
                    }
                    out.push(byte as char);
                }
                other => return self.err(format!("unknown escape '\\{other}'")),
            }
        }
    }

    fn hex_digit(&mut self) -> Result<u8> {
        match self.bump() {
            Some(c) => match c.to_digit(16) {
                Some(d) => Ok(d as u8),
                None => self.err("bad hex escape"),
            },
            None => self.err("unterminated hex escape"),
        }
    }
}
