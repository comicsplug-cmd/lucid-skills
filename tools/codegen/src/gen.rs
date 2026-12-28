//! Code generator emitting Rust structs, proto3 wire codecs, and textproto mappings.

use crate::proto::{EnumDef, Field, FieldType, Message, ScalarType, Schema};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const RUST_KEYWORDS: &[&str] = &[
    "as", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async",
];

fn field_ident(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

pub fn pascal_to_upper_snake(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(ch.to_ascii_uppercase());
    }
    out
}

pub fn upper_snake_to_pascal(name: &str) -> String {
    name.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let lower = part.to_ascii_lowercase();
            let mut chars = lower.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn enum_prefix(enum_name: &str) -> String {
    format!("{}_", pascal_to_upper_snake(enum_name))
}

fn enum_variant_name(enum_name: &str, value_name: &str) -> Result<String, String> {
    let prefix = enum_prefix(enum_name);
    if !value_name.starts_with(&prefix) {
        return Err(format!(
            "enum {enum_name} value {value_name} must start with '{prefix}'"
        ));
    }
    let stripped = &value_name[prefix.len()..];
    if stripped.is_empty() {
        return Err(format!("enum value {value_name} has empty stripped name"));
    }
    Ok(upper_snake_to_pascal(stripped))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FieldKind {
    Str,
    Bool,
    Uint32,
    Int64,
    Enum(String),
    Msg(String),
}

fn resolve_kind(
    f: &Field,
    msg_names: &BTreeSet<String>,
    enum_names: &BTreeSet<String>,
) -> Result<FieldKind, String> {
    Ok(match &f.ty {
        FieldType::Scalar(s) => match s {
            ScalarType::String => FieldKind::Str,
            ScalarType::Bool => FieldKind::Bool,
            ScalarType::Uint32 => FieldKind::Uint32,
            ScalarType::Int64 => FieldKind::Int64,
        },
        FieldType::Named(n) if enum_names.contains(n) => FieldKind::Enum(n.clone()),
        FieldType::Named(n) if msg_names.contains(n) => FieldKind::Msg(n.clone()),
        FieldType::Named(n) => return Err(format!("field '{}' has unknown type '{n}'", f.name)),
    })
}

fn sorted_fields(m: &Message) -> Vec<&Field> {
    let mut v: Vec<&Field> = m.fields.iter().collect();
    v.sort_by_key(|f| f.number);
    v
}

struct Validated {
    msg_names: BTreeSet<String>,
    enum_names: BTreeSet<String>,
}

fn validate_schema(schema: &Schema) -> Result<Validated, String> {
    let mut msg_names = BTreeSet::new();
    for m in &schema.messages {
        if !msg_names.insert(m.name.clone()) {
            return Err(format!("duplicate message name {}", m.name));
        }
    }
    let mut enum_names = BTreeSet::new();
    for e in &schema.enums {
        if !enum_names.insert(e.name.clone()) {
            return Err(format!("duplicate enum name {}", e.name));
        }
        if msg_names.contains(&e.name) {
            return Err(format!("name {} is used for both message and enum", e.name));
        }
        let mut nums = BTreeSet::new();
        let mut variants = BTreeSet::new();
        for v in &e.values {
            if !nums.insert(v.number) {
                return Err(format!("enum {} duplicate value {}", e.name, v.number));
            }
            let variant = enum_variant_name(&e.name, &v.name)?;
            if !variants.insert(variant) {
                return Err(format!("enum {} duplicate Rust variant", e.name));
            }
        }
    }
    let name_to_idx: BTreeMap<String, usize> = schema
        .messages
        .iter()
        .enumerate()
        .map(|(i, m)| (m.name.clone(), i))
        .collect();
    let mut adj = vec![Vec::new(); schema.messages.len()];
    for (i, m) in schema.messages.iter().enumerate() {
        let mut nums = BTreeSet::new();
        let mut names = BTreeSet::new();
        for f in &m.fields {
            if !nums.insert(f.number) {
                return Err(format!(
                    "message {} duplicate field number {}",
                    m.name, f.number
                ));
            }
            if !names.insert(&f.name) {
                return Err(format!(
                    "message {} duplicate field name {}",
                    m.name, f.name
                ));
            }
            if matches!(f.name.as_str(), "self" | "Self" | "crate") {
                return Err(format!("field name '{}' is reserved", f.name));
            }
            let kind = resolve_kind(f, &msg_names, &enum_names)?;
            if let FieldKind::Msg(target) = kind {
                adj[i].push(name_to_idx[&target]);
            }
        }
    }
    fn visit(
        idx: usize,
        names: &[String],
        adj: &[Vec<usize>],
        state: &mut [u8],
    ) -> Result<(), String> {
        match state[idx] {
            2 => return Ok(()),
            1 => {
                return Err(format!(
                    "recursive message reference cycle at '{}'",
                    names[idx]
                ))
            }
            _ => {}
        }
        state[idx] = 1;
        for &next in &adj[idx] {
            visit(next, names, adj, state)?;
        }
        state[idx] = 2;
        Ok(())
    }
    let msg_order: Vec<String> = schema.messages.iter().map(|m| m.name.clone()).collect();
    let mut state = vec![0u8; schema.messages.len()];
    for i in 0..schema.messages.len() {
        visit(i, &msg_order, &adj, &mut state)?;
    }
    Ok(Validated {
        msg_names,
        enum_names,
    })
}

/// Emit `let e = <call>;` at the given indent, wrapping across two lines when the
/// single-line form would exceed rustfmt's 100-column limit. Generated output must
/// already be rustfmt-clean, or `cargo fmt` and the codegen sync check contradict
/// each other.
fn write_wrapped_enum_line(out: &mut String, indent: usize, call: &str) {
    let indent_str = " ".repeat(indent);
    let single = format!("{indent_str}let e = {call}");
    if single.len() <= 100 {
        writeln!(out, "{single}").unwrap();
        return;
    }
    // rustfmt emits `let e =` then indents the wrapped call four further spaces.
    writeln!(out, "{indent_str}let e =").unwrap();
    writeln!(out, "{indent_str}    {call}").unwrap();
}

fn rust_ty(kind: &FieldKind, repeated: bool) -> String {
    let base = match kind {
        FieldKind::Str => "String".to_string(),
        FieldKind::Bool => "bool".to_string(),
        FieldKind::Uint32 => "u32".to_string(),
        FieldKind::Int64 => "i64".to_string(),
        FieldKind::Enum(n) | FieldKind::Msg(n) => n.clone(),
    };
    if repeated {
        format!("Vec<{base}>")
    } else if matches!(kind, FieldKind::Msg(_)) {
        format!("Option<{base}>")
    } else {
        base
    }
}

fn gen_enum(out: &mut String, e: &EnumDef) -> Result<(), String> {
    let prefix = enum_prefix(&e.name);
    let default_number = e.values[0].number;
    if default_number != 0 {
        return Err(format!("enum {} first value must be 0", e.name));
    }
    writeln!(
        out,
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]"
    )
    .unwrap();
    writeln!(out, "pub enum {} {{", e.name).unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        if v.number == 0 {
            writeln!(out, "    #[default]").unwrap();
        }
        writeln!(out, "    {var},").unwrap();
    }
    writeln!(out, "}}\n").unwrap();

    writeln!(out, "impl {} {{", e.name).unwrap();
    writeln!(out, "    pub fn value(&self) -> i32 {{").unwrap();
    writeln!(out, "        match self {{").unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        writeln!(out, "            Self::{var} => {},", v.number).unwrap();
    }
    writeln!(out, "        }}\n    }}\n").unwrap();

    writeln!(out, "    pub fn from_i32(value: i32) -> Option<Self> {{").unwrap();
    writeln!(out, "        match value {{").unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        writeln!(out, "            {} => Some(Self::{var}),", v.number).unwrap();
    }
    writeln!(out, "            _ => None,\n        }}\n    }}\n").unwrap();

    writeln!(out, "    pub fn as_str_name(&self) -> &'static str {{").unwrap();
    writeln!(out, "        match self {{").unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        writeln!(out, "            Self::{var} => \"{}\",", v.name).unwrap();
    }
    writeln!(out, "        }}\n    }}\n").unwrap();

    writeln!(out, "    pub fn short_name(&self) -> &'static str {{").unwrap();
    writeln!(out, "        match self {{").unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        let short = &v.name[prefix.len()..];
        writeln!(out, "            Self::{var} => \"{short}\",").unwrap();
    }
    writeln!(out, "        }}\n    }}\n").unwrap();

    writeln!(
        out,
        "    pub fn from_text_name(s: &str) -> crate::Result<Self> {{"
    )
    .unwrap();
    writeln!(out, "        let up = s.to_ascii_uppercase();").unwrap();
    writeln!(out, "        match up.as_str() {{").unwrap();
    for v in &e.values {
        let var = enum_variant_name(&e.name, &v.name)?;
        let short = &v.name[prefix.len()..];
        if short == v.name {
            writeln!(out, "            \"{}\" => Ok(Self::{var}),", v.name).unwrap();
        } else {
            writeln!(
                out,
                "            \"{}\" | \"{short}\" => Ok(Self::{var}),",
                v.name
            )
            .unwrap();
        }
    }
    writeln!(
        out,
        "            _ => Err(rt::unknown_enum_err(\"{}\", s)),\n        }}\n    }}",
        e.name
    )
    .unwrap();
    writeln!(out, "}}\n").unwrap();

    writeln!(out, "impl rt::ProtoEnum for {} {{", e.name).unwrap();
    writeln!(out, "    fn value(&self) -> i32 {{").unwrap();
    writeln!(out, "        self.value()").unwrap();
    writeln!(out, "    }}").unwrap();
    writeln!(out, "    fn as_str_name(&self) -> &'static str {{").unwrap();
    writeln!(out, "        self.as_str_name()").unwrap();
    writeln!(out, "    }}\n}}\n").unwrap();
    Ok(())
}

fn gen_encode(
    out: &mut String,
    m: &Message,
    msg_names: &BTreeSet<String>,
    enum_names: &BTreeSet<String>,
) {
    writeln!(out, "    pub fn encode_to_vec(&self) -> Vec<u8> {{").unwrap();
    writeln!(out, "        let mut out = Vec::new();").unwrap();
    for f in sorted_fields(m) {
        let fi = field_ident(&f.name);
        let kind = resolve_kind(f, msg_names, enum_names).unwrap();
        let n = f.number;
        if f.repeated {
            match &kind {
                FieldKind::Str => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::put_string(&mut out, {n}, item);").unwrap();
                }
                FieldKind::Bool => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::put_bool(&mut out, {n}, *item);").unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::put_uint32(&mut out, {n}, *item);").unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::put_int64(&mut out, {n}, *item);").unwrap();
                }
                FieldKind::Enum(_) => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::put_penum(&mut out, {n}, *item);").unwrap();
                }
                FieldKind::Msg(_) => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::put_msg(&mut out, {n}, &item.encode_to_vec());"
                    )
                    .unwrap();
                }
            }
            writeln!(out, "        }}").unwrap();
        } else {
            match &kind {
                FieldKind::Str => {
                    writeln!(out, "        rt::put_string(&mut out, {n}, &self.{fi});").unwrap();
                }
                FieldKind::Bool => {
                    writeln!(out, "        rt::put_bool(&mut out, {n}, self.{fi});").unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(out, "        rt::put_uint32(&mut out, {n}, self.{fi});").unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(out, "        rt::put_int64(&mut out, {n}, self.{fi});").unwrap();
                }
                FieldKind::Enum(_) => {
                    writeln!(out, "        rt::put_penum(&mut out, {n}, self.{fi});").unwrap();
                }
                FieldKind::Msg(_) => {
                    writeln!(out, "        if let Some(m) = &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::put_msg(&mut out, {n}, &m.encode_to_vec());"
                    )
                    .unwrap();
                    writeln!(out, "        }}").unwrap();
                }
            }
        }
    }
    writeln!(out, "        out\n    }}\n").unwrap();
}

fn gen_decode(
    out: &mut String,
    m: &Message,
    msg_names: &BTreeSet<String>,
    enum_names: &BTreeSet<String>,
) {
    writeln!(
        out,
        "    pub fn decode(buf: &[u8]) -> crate::Result<Self> {{"
    )
    .unwrap();
    writeln!(out, "        let mut r = rt::Reader::new(buf);").unwrap();
    writeln!(out, "        let mut out = Self::default();").unwrap();
    writeln!(out, "        while !r.done() {{").unwrap();
    writeln!(out, "            let (field, wt) = r.key()?;").unwrap();
    writeln!(out, "            match field {{").unwrap();
    for f in sorted_fields(m) {
        let fi = field_ident(&f.name);
        let label = format!("{}.{}", m.name, f.name);
        let kind = resolve_kind(f, msg_names, enum_names).unwrap();
        let n = f.number;
        if f.repeated {
            match &kind {
                FieldKind::Str => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let v = r.string(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(out, "                    out.{fi}.push(v);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Bool => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let v = r.boolean(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(out, "                    out.{fi}.push(v);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let v = r.uint32(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(out, "                    out.{fi}.push(v);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let v = r.int64(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(out, "                    out.{fi}.push(v);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Enum(en) => {
                    writeln!(out, "                {n} => {{").unwrap();
                    write_wrapped_enum_line(
                        out,
                        20,
                        &format!("r.enum_value(wt, \"{label}\", {en}::from_i32)?;"),
                    );
                    writeln!(out, "                    out.{fi}.push(e);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Msg(mn) => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let b = r.message_bytes(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(out, "                    out.{fi}.push({mn}::decode(b)?);").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
            }
        } else {
            match &kind {
                FieldKind::Str => {
                    writeln!(
                        out,
                        "                {n} => out.{fi} = r.string(wt, \"{label}\")?,"
                    )
                    .unwrap();
                }
                FieldKind::Bool => {
                    writeln!(
                        out,
                        "                {n} => out.{fi} = r.boolean(wt, \"{label}\")?,"
                    )
                    .unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(
                        out,
                        "                {n} => out.{fi} = r.uint32(wt, \"{label}\")?,"
                    )
                    .unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(
                        out,
                        "                {n} => out.{fi} = r.int64(wt, \"{label}\")?,"
                    )
                    .unwrap();
                }
                FieldKind::Enum(en) => {
                    writeln!(out, "                {n} => {{").unwrap();
                    write_wrapped_enum_line(
                        out,
                        20,
                        &format!("r.enum_value(wt, \"{label}\", {en}::from_i32)?;"),
                    );
                    writeln!(out, "                    out.{fi} = e;").unwrap();
                    writeln!(out, "                }}").unwrap();
                }
                FieldKind::Msg(mn) => {
                    writeln!(out, "                {n} => {{").unwrap();
                    writeln!(
                        out,
                        "                    let b = r.message_bytes(wt, \"{label}\")?;"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "                    out.{fi} = Some({mn}::decode(b)?);"
                    )
                    .unwrap();
                    writeln!(out, "                }}").unwrap();
                }
            }
        }
    }
    writeln!(out, "                _ => r.skip(wt)?,").unwrap();
    writeln!(out, "            }}\n        }}\n        Ok(out)\n    }}\n").unwrap();
}

fn gen_from_textproto(
    out: &mut String,
    m: &Message,
    msg_names: &BTreeSet<String>,
    enum_names: &BTreeSet<String>,
) {
    writeln!(
        out,
        "    pub fn from_textproto(input: &str) -> crate::Result<Self> {{"
    )
    .unwrap();
    writeln!(
        out,
        "        let mut r = crate::textproto::Record::parse(input)?;"
    )
    .unwrap();
    writeln!(out, "        Self::from_record(&mut r)").unwrap();
    writeln!(out, "    }}\n").unwrap();

    writeln!(
        out,
        "    pub fn from_record(r: &mut crate::textproto::Record) -> crate::Result<Self> {{"
    )
    .unwrap();
    for f in sorted_fields(m) {
        let fi = field_ident(&f.name);
        let name = f.name.as_str();
        let kind = resolve_kind(f, msg_names, enum_names).unwrap();
        if f.repeated {
            match &kind {
                FieldKind::Str => {
                    writeln!(
                        out,
                        "        let {fi} = r.take_repeated_string(\"{name}\")?;"
                    )
                    .unwrap();
                }
                FieldKind::Bool => {
                    writeln!(
                        out,
                        "        let {fi} = rt::take_repeated_bool(r, \"{name}\")?;"
                    )
                    .unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(
                        out,
                        "        let {fi} = rt::take_repeated_uint32(r, \"{name}\")?;"
                    )
                    .unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(
                        out,
                        "        let {fi} = rt::take_repeated_int64(r, \"{name}\")?;"
                    )
                    .unwrap();
                }
                FieldKind::Enum(en) => {
                    writeln!(out, "        let mut {fi} = Vec::new();").unwrap();
                    writeln!(
                        out,
                        "        for s in r.take_repeated_string(\"{name}\")? {{"
                    )
                    .unwrap();
                    writeln!(out, "            {fi}.push({en}::from_text_name(&s)?);").unwrap();
                    writeln!(out, "        }}").unwrap();
                }
                FieldKind::Msg(mn) => {
                    writeln!(out, "        let mut {fi} = Vec::new();").unwrap();
                    writeln!(
                        out,
                        "        for mut sub in r.take_repeated_message(\"{name}\")? {{"
                    )
                    .unwrap();
                    writeln!(out, "            {fi}.push({mn}::from_record(&mut sub)?);").unwrap();
                    writeln!(out, "        }}").unwrap();
                }
            }
        } else {
            match &kind {
                FieldKind::Str => {
                    writeln!(
                        out,
                        "        let {fi} = r.take_string(\"{name}\")?.unwrap_or_default();"
                    )
                    .unwrap();
                }
                FieldKind::Bool => {
                    writeln!(out, "        let {fi} = rt::take_bool(r, \"{name}\")?;").unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(out, "        let {fi} = rt::take_uint32(r, \"{name}\")?;").unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(out, "        let {fi} = rt::take_int64(r, \"{name}\")?;").unwrap();
                }
                FieldKind::Enum(en) => {
                    writeln!(
                        out,
                        "        let {fi} = match r.take_string(\"{name}\")? {{"
                    )
                    .unwrap();
                    writeln!(out, "            Some(s) => {en}::from_text_name(&s)?,").unwrap();
                    writeln!(out, "            None => Default::default(),").unwrap();
                    writeln!(out, "        }};").unwrap();
                }
                FieldKind::Msg(mn) => {
                    writeln!(
                        out,
                        "        let {fi} = match r.take_message(\"{name}\")? {{"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "            Some(mut sub) => Some({mn}::from_record(&mut sub)?),"
                    )
                    .unwrap();
                    writeln!(out, "            None => None,").unwrap();
                    writeln!(out, "        }};").unwrap();
                }
            }
        }
    }
    let allowed: Vec<String> = m.fields.iter().map(|f| format!("\"{}\"", f.name)).collect();
    let inline = format!("        r.check_unknown(&[{}])?;", allowed.join(", "));
    if inline.len() <= 90 {
        writeln!(out, "{inline}").unwrap();
    } else {
        writeln!(out, "        r.check_unknown(&[").unwrap();
        for a in &allowed {
            writeln!(out, "            {a},").unwrap();
        }
        writeln!(out, "        ])?;").unwrap();
    }
    let inits: Vec<String> = sorted_fields(m)
        .iter()
        .map(|f| {
            let fi = field_ident(&f.name);
            if fi.starts_with("r#") {
                format!("{fi}: {fi}")
            } else {
                fi
            }
        })
        .collect();
    let inner = inits.join(", ");
    if inner.len() <= 18 {
        writeln!(out, "        Ok(Self {{ {inner} }})\n    }}\n").unwrap();
    } else {
        writeln!(out, "        Ok(Self {{").unwrap();
        for init in &inits {
            writeln!(out, "            {init},").unwrap();
        }
        writeln!(out, "        }})\n    }}\n").unwrap();
    }
}

fn gen_to_textproto(
    out: &mut String,
    m: &Message,
    msg_names: &BTreeSet<String>,
    enum_names: &BTreeSet<String>,
) {
    writeln!(out, "    pub fn to_textproto(&self) -> String {{").unwrap();
    writeln!(out, "        let mut out = String::new();").unwrap();
    writeln!(out, "        self.write_textproto_fields(&mut out, 0);").unwrap();
    writeln!(out, "        out\n    }}\n").unwrap();

    writeln!(
        out,
        "    pub fn write_textproto_fields(&self, out: &mut String, depth: usize) {{"
    )
    .unwrap();
    for f in sorted_fields(m) {
        let fi = field_ident(&f.name);
        let name = f.name.as_str();
        let kind = resolve_kind(f, msg_names, enum_names).unwrap();
        if f.repeated {
            match &kind {
                FieldKind::Str => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_repeated_str(out, depth, \"{name}\", item);"
                    )
                    .unwrap();
                }
                FieldKind::Bool => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_repeated_bool(out, depth, \"{name}\", *item);"
                    )
                    .unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_repeated_uint32(out, depth, \"{name}\", *item);"
                    )
                    .unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_repeated_int64(out, depth, \"{name}\", *item);"
                    )
                    .unwrap();
                }
                FieldKind::Enum(_) => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(out, "            rt::emit_repeated_enum(out, depth, \"{name}\", item.as_str_name());").unwrap();
                }
                FieldKind::Msg(_) => {
                    writeln!(out, "        for item in &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_msg_start(out, depth, \"{name}\");"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "            item.write_textproto_fields(out, depth + 1);"
                    )
                    .unwrap();
                    writeln!(out, "            rt::emit_msg_end(out, depth);").unwrap();
                }
            }
            writeln!(out, "        }}").unwrap();
        } else {
            match &kind {
                FieldKind::Str => {
                    writeln!(
                        out,
                        "        rt::emit_str(out, depth, \"{name}\", &self.{fi});"
                    )
                    .unwrap();
                }
                FieldKind::Bool => {
                    writeln!(
                        out,
                        "        rt::emit_bool(out, depth, \"{name}\", self.{fi});"
                    )
                    .unwrap();
                }
                FieldKind::Uint32 => {
                    writeln!(
                        out,
                        "        rt::emit_uint32(out, depth, \"{name}\", self.{fi});"
                    )
                    .unwrap();
                }
                FieldKind::Int64 => {
                    writeln!(
                        out,
                        "        rt::emit_int64(out, depth, \"{name}\", self.{fi});"
                    )
                    .unwrap();
                }
                FieldKind::Enum(_) => {
                    writeln!(
                        out,
                        "        rt::emit_penum(out, depth, \"{name}\", self.{fi});"
                    )
                    .unwrap();
                }
                FieldKind::Msg(_) => {
                    writeln!(out, "        if let Some(item) = &self.{fi} {{").unwrap();
                    writeln!(
                        out,
                        "            rt::emit_msg_start(out, depth, \"{name}\");"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "            item.write_textproto_fields(out, depth + 1);"
                    )
                    .unwrap();
                    writeln!(out, "            rt::emit_msg_end(out, depth);").unwrap();
                    writeln!(out, "        }}").unwrap();
                }
            }
        }
    }
    writeln!(out, "    }}").unwrap();
}

fn gen_message(out: &mut String, m: &Message, v: &Validated) {
    writeln!(out, "#[derive(Debug, Clone, PartialEq, Eq, Default)]").unwrap();
    writeln!(out, "pub struct {} {{", m.name).unwrap();
    for f in sorted_fields(m) {
        let kind = resolve_kind(f, &v.msg_names, &v.enum_names).unwrap();
        let ty = rust_ty(&kind, f.repeated);
        let fi = field_ident(&f.name);
        writeln!(out, "    pub {fi}: {ty},").unwrap();
    }
    writeln!(out, "}}\n").unwrap();
    writeln!(out, "impl {} {{", m.name).unwrap();
    gen_encode(out, m, &v.msg_names, &v.enum_names);
    gen_decode(out, m, &v.msg_names, &v.enum_names);
    gen_from_textproto(out, m, &v.msg_names, &v.enum_names);
    gen_to_textproto(out, m, &v.msg_names, &v.enum_names);
    writeln!(out, "}}\n").unwrap();
}

pub fn generate_rust_inner(schema: &Schema, schema_hash: &str) -> Result<String, String> {
    generate_rust_for(schema, schema_hash, "Schema/lucid.proto", "v6")
}

/// Generate model/wire/textproto Rust for any schema, targeting the named
/// runtime module. Used by both the v6 and v7 generators so the codec surface
/// stays single-sourced.
pub fn generate_rust_for(
    schema: &Schema,
    schema_hash: &str,
    schema_label: &str,
    runtime_module: &str,
) -> Result<String, String> {
    let v = validate_schema(schema)?;
    let mut out = String::with_capacity(32_768);
    out.push_str(&format!(
        "// @generated by lucid-codegen from {schema_label} -- DO NOT EDIT.\n"
    ));
    out.push_str("// Regenerate: cargo run -p lucid-codegen -- --write\n");
    out.push_str("// Verify sync: cargo run -p lucid-codegen -- --check\n\n");
    out.push_str(&format!("use crate::{runtime_module}::runtime as rt;\n\n"));
    writeln!(out, "pub const SCHEMA_HASH: &str = \"{schema_hash}\";").unwrap();
    writeln!(
        out,
        "pub const SCHEMA_PACKAGE: &str = \"{}\";\n",
        schema.package
    )
    .unwrap();
    for e in &schema.enums {
        gen_enum(&mut out, e)?;
    }
    for m in &schema.messages {
        gen_message(&mut out, m, &v);
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    Ok(out)
}
