//! Minimal, strict RFC 8259 JSON parser with zero external dependencies.

const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float,
    Str(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

impl Value {
    pub(crate) fn as_object(&self) -> Option<&[(String, Value)]> {
        match self {
            Self::Object(entries) => Some(entries),
            _ => None,
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&Value> {
        self.as_object()?.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub(crate) fn as_array(&self) -> Option<&[Value]> {
        match self {
            Self::Array(arr) => Some(arr),
            _ => None,
        }
    }

    pub(crate) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s),
            _ => None,
        }
    }

    pub(crate) fn as_usize(&self) -> Option<usize> {
        match self {
            Self::Int(n) => usize::try_from(*n).ok(),
            _ => None,
        }
    }
}

pub(crate) fn parse(bytes: &[u8]) -> Result<Value, &'static str> {
    let text = std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 in JSON")?;
    let mut parser = Parser { bytes: text.as_bytes(), pos: 0, depth: 0 };
    parser.skip_ws();
    let value = parser.parse_value()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() {
        return Err("trailing data after JSON value");
    }
    Ok(value)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.peek()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    fn expect_bytes(&mut self, literal: &[u8]) -> Result<(), &'static str> {
        if self.bytes.get(self.pos..self.pos + literal.len()) == Some(literal) {
            self.pos += literal.len();
            Ok(())
        } else {
            Err("unexpected JSON token")
        }
    }

    fn parse_value(&mut self) -> Result<Value, &'static str> {
        self.skip_ws();
        match self.peek().ok_or("unexpected end of JSON")? {
            b'n' => {
                self.expect_bytes(b"null")?;
                Ok(Value::Null)
            }
            b't' => {
                self.expect_bytes(b"true")?;
                Ok(Value::Bool(true))
            }
            b'f' => {
                self.expect_bytes(b"false")?;
                Ok(Value::Bool(false))
            }
            b'"' => self.parse_string().map(Value::Str),
            b'[' => self.parse_array(),
            b'{' => self.parse_object(),
            b'-' | b'0'..=b'9' => self.parse_number(),
            _ => Err("invalid JSON value"),
        }
    }

    fn parse_array(&mut self) -> Result<Value, &'static str> {
        if self.depth >= MAX_DEPTH {
            return Err("JSON nesting depth exceeded");
        }
        self.depth += 1;
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.next() {
                Some(b',') => {}
                Some(b']') => break,
                _ => return Err("expected ',' or ']' in JSON array"),
            }
        }
        self.depth -= 1;
        Ok(Value::Array(items))
    }

    fn parse_object(&mut self) -> Result<Value, &'static str> {
        if self.depth >= MAX_DEPTH {
            return Err("JSON nesting depth exceeded");
        }
        self.depth += 1;
        self.pos += 1; // '{'
        let mut map = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Value::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err("expected string key in JSON object");
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next() != Some(b':') {
                return Err("expected ':' after JSON object key");
            }
            let val = self.parse_value()?;
            map.push((key, val));
            self.skip_ws();
            match self.next() {
                Some(b',') => {}
                Some(b'}') => break,
                _ => return Err("expected ',' or '}' in JSON object"),
            }
        }
        self.depth -= 1;
        Ok(Value::Object(map))
    }

    fn parse_hex4(&mut self) -> Result<u16, &'static str> {
        let slice = self.bytes.get(self.pos..self.pos + 4).ok_or("truncated unicode escape")?;
        if !slice.iter().all(u8::is_ascii_hexdigit) {
            return Err("invalid unicode escape");
        }
        let s = std::str::from_utf8(slice).map_err(|_| "invalid unicode escape")?;
        self.pos += 4;
        u16::from_str_radix(s, 16).map_err(|_| "invalid unicode escape")
    }

    fn parse_string(&mut self) -> Result<String, &'static str> {
        if self.next() != Some(b'"') {
            return Err("expected '\"'");
        }
        let mut out = String::new();
        let mut start = self.pos;
        while let Some(b) = self.peek() {
            match b {
                b'"' => {
                    let chunk = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "invalid UTF-8")?;
                    out.push_str(chunk);
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    let chunk = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "invalid UTF-8")?;
                    out.push_str(chunk);
                    self.pos += 1;
                    match self.next().ok_or("unterminated JSON escape")? {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let code = self.parse_hex4()?;
                            if (0xDC00..=0xDFFF).contains(&code) {
                                return Err("unpaired low surrogate");
                            }
                            let scalar = if (0xD800..=0xDBFF).contains(&code) {
                                self.expect_bytes(b"\\u")?;
                                let low = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&low) {
                                    return Err("invalid UTF-16 surrogate pair");
                                }
                                0x10000 + ((u32::from(code - 0xD800)) << 10) + u32::from(low - 0xDC00)
                            } else {
                                u32::from(code)
                            };
                            let ch = char::from_u32(scalar).ok_or("invalid unicode scalar")?;
                            out.push(ch);
                        }
                        _ => return Err("unsupported JSON escape"),
                    }
                    start = self.pos;
                }
                0x00..=0x1F => return Err("unescaped control character in JSON string"),
                _ => self.pos += 1,
            }
        }
        Err("unterminated JSON string")
    }

    fn parse_number(&mut self) -> Result<Value, &'static str> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err("invalid JSON number"),
        }
        let mut is_float = false;
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err("missing digits after decimal point");
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err("missing exponent digits");
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|_| "invalid number")?;
        if is_float {
            Ok(Value::Float)
        } else if let Ok(n) = raw.parse::<i64>() {
            Ok(Value::Int(n))
        } else {
            Ok(Value::Float)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_escapes_surrogates_numbers_and_containers() {
        let v = parse(br#"{"s":"a\nb\"\\\u0041\uD83D\uDE00","n":[-1,0,42,3.5,1e2],"b":[true,false,null]}"#).unwrap();
        assert_eq!(v.get("s").and_then(Value::as_str), Some("a\nb\"\\A😀"));
        assert_eq!(v.get("n").and_then(Value::as_array).unwrap()[2].as_usize(), Some(42));
        assert_eq!(v.get("n").and_then(Value::as_array).unwrap()[3], Value::Float);
        assert_eq!(v.get("b").and_then(Value::as_array).unwrap()[0], Value::Bool(true));
        assert_eq!(v.get("b").and_then(Value::as_array).unwrap()[2], Value::Null);
    }

    #[test]
    fn rejects_malformed_json() {
        for bad in [
            b"" as &[u8],
            b"{} trailing",
            b"{\"a\":01}",
            b"\"unterminated",
            b"\"ctrl\nchar\"",
            b"\"\\uD800\"",
            b"[1,]",
        ] {
            assert!(parse(bad).is_err(), "expected error for {:?}", std::str::from_utf8(bad));
        }
        let deep = format!("{}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
        assert!(parse(deep.as_bytes()).is_err());
    }
}
