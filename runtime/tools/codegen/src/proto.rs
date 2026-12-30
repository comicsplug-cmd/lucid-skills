//! Minimal, strict proto3 parser for `schema/lucid.proto`.
//! Supports: syntax, package, enum, message, scalar/message/enum fields,
//! `repeated` label, `optional` on message fields, comments.
//! Explicitly rejects map, oneof, group, service, extensions (banned or unsupported).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarType {
    String,
    Bool,
    Uint32,
    Int64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    Scalar(ScalarType),
    Named(String),
}

#[derive(Debug, Clone)]
pub struct Field {
    pub name: String,
    pub number: u32,
    pub repeated: bool,
    pub ty: FieldType,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub name: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone)]
pub struct EnumValue {
    pub name: String,
    pub number: i32,
}

#[derive(Debug, Clone)]
pub struct EnumDef {
    pub name: String,
    pub values: Vec<EnumValue>,
}

#[derive(Debug, Clone)]
pub struct Schema {
    pub package: String,
    pub enums: Vec<EnumDef>,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Ident(String),
    Number(i64),
    Str(String),
    Sym(char),
}

struct Lexer<'a> {
    bytes: &'a [u8],
    pos: usize,
    line: usize,
}

impl<'a> Lexer<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
            line: 1,
        }
    }

    fn err<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("proto line {}: {msg}", self.line))
    }

    fn skip_ws_comments(&mut self) -> Result<(), String> {
        loop {
            while let Some(&b) = self.bytes.get(self.pos) {
                if b.is_ascii_whitespace() {
                    if b == b'\n' {
                        self.line += 1;
                    }
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if self.bytes.get(self.pos) == Some(&b'/')
                && self.bytes.get(self.pos + 1) == Some(&b'/')
            {
                while let Some(&b) = self.bytes.get(self.pos) {
                    self.pos += 1;
                    if b == b'\n' {
                        self.line += 1;
                        break;
                    }
                }
            } else if self.bytes.get(self.pos) == Some(&b'/')
                && self.bytes.get(self.pos + 1) == Some(&b'*')
            {
                self.pos += 2;
                loop {
                    if self.pos >= self.bytes.len() {
                        return self.err("unterminated block comment");
                    }
                    if self.bytes[self.pos] == b'*' && self.bytes.get(self.pos + 1) == Some(&b'/') {
                        self.pos += 2;
                        break;
                    }
                    if self.bytes[self.pos] == b'\n' {
                        self.line += 1;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
        Ok(())
    }

    fn next(&mut self) -> Result<Option<Token>, String> {
        self.skip_ws_comments()?;
        let Some(&b) = self.bytes.get(self.pos) else {
            return Ok(None);
        };
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = self.pos;
            while let Some(&c) = self.bytes.get(self.pos) {
                if c.is_ascii_alphanumeric() || c == b'_' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let s = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
            return Ok(Some(Token::Ident(s.to_string())));
        }
        if b.is_ascii_digit() || b == b'-' {
            let start = self.pos;
            if b == b'-' {
                self.pos += 1;
            }
            while matches!(self.bytes.get(self.pos), Some(c) if c.is_ascii_digit()) {
                self.pos += 1;
            }
            let s = std::str::from_utf8(&self.bytes[start..self.pos]).unwrap();
            let n = s
                .parse::<i64>()
                .map_err(|_| format!("proto line {}: invalid integer '{s}'", self.line))?;
            return Ok(Some(Token::Number(n)));
        }
        if b == b'"' || b == b'\'' {
            let q = b;
            self.pos += 1;
            let mut s = String::new();
            while let Some(&c) = self.bytes.get(self.pos) {
                self.pos += 1;
                if c == q {
                    return Ok(Some(Token::Str(s)));
                }
                if c == b'\\' {
                    let esc =
                        self.bytes.get(self.pos).copied().ok_or_else(|| {
                            format!("proto line {}: bad string escape", self.line)
                        })?;
                    self.pos += 1;
                    s.push(match esc {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'"' => '"',
                        b'\'' => '\'',
                        b'\\' => '\\',
                        _ => return self.err("unsupported escape in proto string"),
                    });
                } else {
                    s.push(c as char);
                }
            }
            return self.err("unterminated string in proto");
        }
        if matches!(
            b,
            b'{' | b'}' | b'=' | b';' | b'[' | b']' | b'(' | b')' | b'.' | b','
        ) {
            self.pos += 1;
            return Ok(Some(Token::Sym(b as char)));
        }
        self.err(&format!("unexpected character '{}'", b as char))
    }

    fn tokenize(src: &str) -> Result<Vec<Token>, String> {
        let mut lex = Lexer::new(src);
        let mut out = Vec::new();
        while let Some(t) = lex.next()? {
            out.push(t);
        }
        Ok(out)
    }
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn bump(&mut self) -> Result<Token, String> {
        let t = self
            .tokens
            .get(self.pos)
            .cloned()
            .ok_or_else(|| "unexpected end of proto file".to_string())?;
        self.pos += 1;
        Ok(t)
    }

    fn expect_sym(&mut self, c: char) -> Result<(), String> {
        match self.bump()? {
            Token::Sym(s) if s == c => Ok(()),
            other => Err(format!("expected '{c}', got {other:?}")),
        }
    }

    fn parse_ident(&mut self) -> Result<String, String> {
        match self.bump()? {
            Token::Ident(s) => Ok(s),
            other => Err(format!("expected identifier, got {other:?}")),
        }
    }

    fn parse_dotted_ident(&mut self) -> Result<String, String> {
        let mut s = self.parse_ident()?;
        while self.peek() == Some(&Token::Sym('.')) {
            self.bump()?;
            s.push('.');
            s.push_str(&self.parse_ident()?);
        }
        Ok(s)
    }

    fn parse_number_i32(&mut self) -> Result<i32, String> {
        match self.bump()? {
            Token::Number(n) => {
                i32::try_from(n).map_err(|_| format!("number {n} out of i32 range"))
            }
            other => Err(format!("expected integer, got {other:?}")),
        }
    }

    fn skip_bracket_options(&mut self) -> Result<(), String> {
        if self.peek() == Some(&Token::Sym('[')) {
            self.bump()?;
            let mut depth = 1usize;
            while depth > 0 {
                match self.bump()? {
                    Token::Sym('[') => depth += 1,
                    Token::Sym(']') => depth -= 1,
                    _ => {}
                }
            }
        }
        Ok(())
    }

    fn skip_statement(&mut self) -> Result<(), String> {
        loop {
            match self.bump()? {
                Token::Sym(';') => return Ok(()),
                Token::Sym('{') => {
                    let mut depth = 1usize;
                    while depth > 0 {
                        match self.bump()? {
                            Token::Sym('{') => depth += 1,
                            Token::Sym('}') => depth -= 1,
                            _ => {}
                        }
                    }
                    return Ok(());
                }
                other => {
                    let _ = other;
                }
            }
        }
    }

    fn parse_enum(&mut self) -> Result<EnumDef, String> {
        let name = self.parse_ident()?;
        self.expect_sym('{')?;
        let mut values = Vec::new();
        while self.peek() != Some(&Token::Sym('}')) {
            if self.peek().is_none() {
                return Err(format!("unterminated enum {name}"));
            }
            match self.peek() {
                Some(Token::Ident(kw)) if kw == "option" => {
                    self.bump()?;
                    self.skip_statement()?;
                    continue;
                }
                _ => {}
            }
            let vname = self.parse_ident()?;
            self.expect_sym('=')?;
            let number = self.parse_number_i32()?;
            self.skip_bracket_options()?;
            self.expect_sym(';')?;
            values.push(EnumValue {
                name: vname,
                number,
            });
        }
        self.bump()?; // '}'
        if values.is_empty() {
            return Err(format!("enum {name} has no values"));
        }
        if values[0].number != 0 {
            return Err(format!("proto3 enum {name} must have first value = 0"));
        }
        Ok(EnumDef { name, values })
    }

    fn parse_message(&mut self) -> Result<Message, String> {
        let name = self.parse_ident()?;
        self.expect_sym('{')?;
        let mut fields = Vec::new();
        while self.peek() != Some(&Token::Sym('}')) {
            if self.peek().is_none() {
                return Err(format!("unterminated message {name}"));
            }
            let first = self.parse_ident()?;
            if first == "option" || first == "reserved" {
                self.skip_statement()?;
                continue;
            }
            if matches!(first.as_str(), "map" | "oneof" | "group" | "extensions") {
                return Err(format!(
                    "message {name}: '{first}' is not supported by canonical Lucid codegen"
                ));
            }
            let mut repeated = false;
            let mut optional_label = false;
            let ty_name = if first == "repeated" {
                repeated = true;
                self.parse_dotted_ident()?
            } else if first == "optional" {
                optional_label = true;
                self.parse_dotted_ident()?
            } else {
                // first was the type; support simple names (our schema is single-file)
                first
            };
            let fname = self.parse_ident()?;
            self.expect_sym('=')?;
            let num = self.parse_number_i32()?;
            if !(1..=536_870_911).contains(&num) || (19_000..=19_999).contains(&num) {
                return Err(format!(
                    "field {name}.{fname} has invalid field number {num}"
                ));
            }
            self.skip_bracket_options()?;
            self.expect_sym(';')?;
            let ty = match ty_name.as_str() {
                "string" => {
                    if optional_label {
                        return Err(format!(
                            "field {name}.{fname}: optional scalar not used; use plain string (defaults to empty)"
                        ));
                    }
                    FieldType::Scalar(ScalarType::String)
                }
                "bool" => {
                    if optional_label {
                        return Err(format!(
                            "field {name}.{fname}: optional scalar not used; use plain bool"
                        ));
                    }
                    FieldType::Scalar(ScalarType::Bool)
                }
                "uint32" => {
                    if optional_label {
                        return Err(format!(
                            "field {name}.{fname}: optional scalar not used; use plain uint32"
                        ));
                    }
                    FieldType::Scalar(ScalarType::Uint32)
                }
                "int64" => {
                    if optional_label {
                        return Err(format!(
                            "field {name}.{fname}: optional scalar not used; use plain int64"
                        ));
                    }
                    FieldType::Scalar(ScalarType::Int64)
                }
                other => {
                    if optional_label && repeated {
                        return Err(format!("repeated field {name}.{fname} cannot be optional"));
                    }
                    let _ = optional_label;
                    if other.contains('.') {
                        return Err(format!(
                            "qualified type '{other}' not supported; reference schema types by local name"
                        ));
                    }
                    FieldType::Named(other.to_string())
                }
            };
            fields.push(Field {
                name: fname,
                number: num as u32,
                repeated,
                ty,
            });
        }
        self.bump()?; // '}'
        Ok(Message { name, fields })
    }

    fn parse_schema(mut self) -> Result<Schema, String> {
        let mut syntax_ok = false;
        let mut package = String::new();
        let mut enums = Vec::new();
        let mut messages = Vec::new();
        while self.peek().is_some() {
            match self.peek() {
                Some(Token::Ident(kw)) if kw == "syntax" => {
                    self.bump()?;
                    self.expect_sym('=')?;
                    match self.bump()? {
                        Token::Str(s) if s == "proto3" => syntax_ok = true,
                        other => return Err(format!("syntax must be \"proto3\", got {other:?}")),
                    }
                    self.expect_sym(';')?;
                }
                Some(Token::Ident(kw)) if kw == "package" => {
                    self.bump()?;
                    package = self.parse_dotted_ident()?;
                    self.expect_sym(';')?;
                }
                Some(Token::Ident(kw)) if kw == "option" || kw == "import" => {
                    self.bump()?;
                    self.skip_statement()?;
                }
                Some(Token::Ident(kw)) if kw == "enum" => {
                    self.bump()?;
                    enums.push(self.parse_enum()?);
                }
                Some(Token::Ident(kw)) if kw == "message" => {
                    self.bump()?;
                    messages.push(self.parse_message()?);
                }
                Some(Token::Ident(kw)) if kw == "service" => {
                    return Err("service definitions are not supported in lucid.proto".into());
                }
                other => return Err(format!("unexpected top-level token {other:?}")),
            }
        }
        if !syntax_ok {
            return Err("missing `syntax = \"proto3\";`".into());
        }
        if package.is_empty() {
            return Err("missing package declaration".into());
        }
        Ok(Schema {
            package,
            enums,
            messages,
        })
    }
}

pub fn parse_proto(src: &str) -> Result<Schema, String> {
    let tokens = Lexer::tokenize(src)?;
    Parser { tokens, pos: 0 }.parse_schema()
}
