//! JSON, exact: ordered values, a strict parser, the compact and the indented writer.
//!
//! Written here, with no library, because the system fixes every byte of the JSON a program
//! prints (SPEC rule 84) and what it accepts (rule 99): the keys keep the order they were
//! given in, `/ < > &` and the characters outside ASCII are written as they are, a number
//! with no fractional part has none (`3`, not `3.0`), a repeated key keeps its first place
//! and its last value.

/// A JSON value. An object keeps its keys in order: nothing here is a hash map.
#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    /// A number written without fraction and exponent: it fits 64 bits (rule 110).
    Int(i64),
    /// Any other number. One with no fractional part fits 64 bits too, and is printed
    /// without it.
    Float(f64),
    Str(String),
    List(Vec<Value>),
    Object(Object),
}

/// The pairs of a JSON object, in the order they were added.
#[derive(Clone, Debug, Default)]
pub struct Object(Vec<(String, Value)>);

impl Object {
    pub fn new() -> Object {
        Object(Vec::new())
    }

    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &str) -> Option<&mut Value> {
        self.0.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Sets a key: one that is already there keeps its place and takes the new value.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<Value>) {
        let (key, value) = (key.into(), value.into());
        match self.get_mut(&key) {
            Some(old) => *old = value,
            None => self.0.push((key, value)),
        }
    }

    /// `set`, for building an object in one expression.
    pub fn with(mut self, key: &str, value: impl Into<Value>) -> Object {
        self.set(key, value);
        self
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.0.iter().map(|(k, _)| k.as_str())
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Value {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&Object> {
        match self {
            Value::Object(o) => Some(o),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(l) => Some(l),
            _ => None,
        }
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// The number as an integer, when it has no fractional part (`3`, `3.0`).
    pub fn as_integer(&self) -> Option<i64> {
        match *self {
            Value::Int(n) => Some(n),
            Value::Float(f) if fits_an_integer(f) => Some(f as i64),
            _ => None,
        }
    }
}

/// A number with no fractional part, from -2^63 to 2^63-1.
pub fn fits_an_integer(f: f64) -> bool {
    f.fract() == 0.0 && (-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&f)
}

/// Equal as data: numbers by value (`1` and `1.0`), objects whatever the order of the keys.
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => *a as f64 == *b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Object(a), Value::Object(b)) => a == b,
            _ => false,
        }
    }
}

impl PartialEq for Object {
    fn eq(&self, other: &Object) -> bool {
        self.len() == other.len() && self.iter().all(|(k, v)| other.get(k) == Some(v))
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Value {
        Value::Str(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Value {
        Value::Str(s)
    }
}

impl From<&String> for Value {
    fn from(s: &String) -> Value {
        Value::Str(s.clone())
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Value {
        Value::Bool(b)
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Value {
        Value::Int(n)
    }
}

impl From<usize> for Value {
    fn from(n: usize) -> Value {
        Value::Int(n as i64)
    }
}

impl From<Object> for Value {
    fn from(o: Object) -> Value {
        Value::Object(o)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(items: Vec<T>) -> Value {
        Value::List(items.into_iter().map(Into::into).collect())
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Value {
        v.map_or(Value::Null, Into::into)
    }
}

// ---- writing ------------------------------------------------------------------------------

/// JSON on one line, no spaces (rule 84, "compact").
pub fn compact(v: &Value) -> String {
    let mut out = String::new();
    write(&mut out, v, None);
    out
}

/// JSON indented by 2 spaces, one item per line, `[]` and `{}` when empty (rule 84, "indented").
pub fn indented(v: &Value) -> String {
    let mut out = String::new();
    write(&mut out, v, Some(0));
    out
}

fn write(out: &mut String, v: &Value, level: Option<usize>) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Float(f) => write_float(out, *f),
        Value::Str(s) => write_string(out, s),
        Value::List(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                separator(out, i, level);
                write(out, x, level.map(|n| n + 1));
            }
            close(out, items.is_empty(), level);
            out.push(']');
        }
        Value::Object(o) => {
            out.push('{');
            for (i, (k, x)) in o.iter().enumerate() {
                separator(out, i, level);
                write_string(out, k);
                out.push_str(if level.is_some() { ": " } else { ":" });
                write(out, x, level.map(|n| n + 1));
            }
            close(out, o.is_empty(), level);
            out.push('}');
        }
    }
}

fn separator(out: &mut String, i: usize, level: Option<usize>) {
    if i > 0 {
        out.push(',');
    }
    if let Some(n) = level {
        out.push('\n');
        out.push_str(&"  ".repeat(n + 1));
    }
}

fn close(out: &mut String, empty: bool, level: Option<usize>) {
    if let (Some(n), false) = (level, empty) {
        out.push('\n');
        out.push_str(&"  ".repeat(n));
    }
}

/// Without a fractional part when there is none; otherwise the shortest form that reads back
/// the same, without exponent (rule 100).
fn write_float(out: &mut String, f: f64) {
    if f == 0.0 {
        out.push('0');
    } else if f.fract() == 0.0 {
        out.push_str(&format!("{f:.0}"));
    } else {
        out.push_str(&f.to_string());
    }
}

fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

// ---- reading ------------------------------------------------------------------------------

/// The text is not JSON.
#[derive(Debug, PartialEq)]
pub struct NotJson;

/// How deep lists and objects may be, one inside the other (rule 111).
const DEPTH: usize = 100;

/// Strict JSON (rules 99, 110, 111, 112): no `NaN`, no `Infinity`, no number too large for a
/// 64-bit floating point number, no number with no fractional part that does not fit 64 bits,
/// no more than 100 levels, no half surrogate pair, no comment, no comma at the end; one
/// value, with white space around it.
pub fn parse(text: &str) -> Result<Value, NotJson> {
    let mut p = Parser { text, bytes: text.as_bytes(), at: 0, depth: 0 };
    p.space();
    let v = p.value()?;
    p.space();
    if p.at == p.bytes.len() {
        Ok(v)
    } else {
        Err(NotJson)
    }
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn take(&mut self, c: u8) -> Result<(), NotJson> {
        if self.peek() == Some(c) {
            self.at += 1;
            Ok(())
        } else {
            Err(NotJson)
        }
    }

    fn word(&mut self, word: &str, v: Value) -> Result<Value, NotJson> {
        if self.bytes[self.at..].starts_with(word.as_bytes()) {
            self.at += word.len();
            Ok(v)
        } else {
            Err(NotJson)
        }
    }

    fn value(&mut self) -> Result<Value, NotJson> {
        match self.peek() {
            Some(b'"') => self.string().map(Value::Str),
            Some(b'{') => self.nested(Parser::object),
            Some(b'[') => self.nested(Parser::list),
            Some(b'n') => self.word("null", Value::Null),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(NotJson),
        }
    }

    fn nested(&mut self, inner: fn(&mut Self) -> Result<Value, NotJson>) -> Result<Value, NotJson> {
        self.depth += 1;
        if self.depth > DEPTH {
            return Err(NotJson);
        }
        self.at += 1;
        self.space();
        let v = inner(self)?;
        self.depth -= 1;
        Ok(v)
    }

    fn object(&mut self) -> Result<Value, NotJson> {
        let mut o = Object::new();
        if self.peek() == Some(b'}') {
            self.at += 1;
            return Ok(Value::Object(o));
        }
        loop {
            let key = self.string()?;
            self.space();
            self.take(b':')?;
            self.space();
            let v = self.value()?;
            o.set(key, v);   // a repeated key: the first place, the last value
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b'}') => {
                    self.at += 1;
                    return Ok(Value::Object(o));
                }
                _ => return Err(NotJson),
            }
            self.space();
        }
    }

    fn list(&mut self) -> Result<Value, NotJson> {
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.at += 1;
            return Ok(Value::List(items));
        }
        loop {
            items.push(self.value()?);
            self.space();
            match self.peek() {
                Some(b',') => self.at += 1,
                Some(b']') => {
                    self.at += 1;
                    return Ok(Value::List(items));
                }
                _ => return Err(NotJson),
            }
            self.space();
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.at;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.at += 1;
        }
        self.at - start
    }

    /// `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`
    fn number(&mut self) -> Result<Value, NotJson> {
        let start = self.at;
        if self.peek() == Some(b'-') {
            self.at += 1;
        }
        match self.peek() {
            Some(b'0') => self.at += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(NotJson),
        }
        let mut whole = true;
        if self.peek() == Some(b'.') {
            self.at += 1;
            if self.digits() == 0 {
                return Err(NotJson);
            }
            whole = false;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.at += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.at += 1;
            }
            if self.digits() == 0 {
                return Err(NotJson);
            }
            whole = false;
        }
        let written = &self.text[start..self.at];
        if whole {
            // digits that do not fit 64 bits are not JSON
            return written.parse::<i64>().map(Value::Int).map_err(|_| NotJson);
        }
        match written.parse::<f64>() {
            // nor is a number with no fractional part that does not fit, however it is written
            Ok(f) if f.is_finite() && (f.fract() != 0.0 || fits_an_integer(f)) => Ok(Value::Float(f)),
            _ => Err(NotJson),
        }
    }

    fn string(&mut self) -> Result<String, NotJson> {
        self.take(b'"')?;
        let mut s = String::new();
        loop {
            let start = self.at;
            while !matches!(self.peek(), None | Some(b'"' | b'\\' | 0..=0x1f)) {
                self.at += 1;
            }
            s.push_str(&self.text[start..self.at]);
            match self.peek() {
                Some(b'"') => {
                    self.at += 1;
                    return Ok(s);
                }
                Some(b'\\') => {
                    self.at += 1;
                    s.push(self.escape()?);
                }
                _ => return Err(NotJson),   // the end of the text, or a control character as it is
            }
        }
    }

    fn escape(&mut self) -> Result<char, NotJson> {
        let c = self.peek().ok_or(NotJson)?;
        self.at += 1;
        Ok(match c {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let first = self.hex4()?;
                let code = if (0xd800..0xdc00).contains(&first) {
                    // the first half of a pair: the second half must follow
                    self.take(b'\\')?;
                    self.take(b'u')?;
                    let second = self.hex4()?;
                    if !(0xdc00..0xe000).contains(&second) {
                        return Err(NotJson);
                    }
                    0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                } else {
                    first
                };
                char::from_u32(code).ok_or(NotJson)?
            }
            _ => return Err(NotJson),
        })
    }

    fn hex4(&mut self) -> Result<u32, NotJson> {
        let four = self.bytes.get(self.at..self.at + 4).ok_or(NotJson)?;
        let mut code = 0;
        for &c in four {
            code = code * 16 + (c as char).to_digit(16).ok_or(NotJson)?;
        }
        self.at += 4;
        Ok(code)
    }
}
