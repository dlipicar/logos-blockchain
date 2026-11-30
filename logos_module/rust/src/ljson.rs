//! Strict RFC 8259 JSON reader (stepN-5-plan.md §4.2; DECISIONS G470).
//!
//! Keeps exact integer literals (full `u64::MAX`), rejects duplicate object keys,
//! rejects comments / trailing commas / leading zeros / lone surrogates / non-UTF-8,
//! enforces depth <= 64, and packs arrays of `0..=255` integers into `Vec<u8>`.

use std::collections::HashSet;

pub const MAX_DEPTH: usize = 64;

#[derive(Clone, Debug)]
pub enum JVal {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<JVal>),
    Bytes(Vec<u8>),
    Obj(Vec<(String, JVal)>),
}

struct Parser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Parser<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            b: s.as_bytes(),
            i: 0,
        }
    }

    fn fail(&self, what: &str) -> String {
        format!("{what} at byte {}", self.i)
    }

    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err(self.fail("a short \\u escape"));
        }
        let mut v: u16 = 0;
        for k in 0..4 {
            let d = match self.b[self.i + k] {
                b'0'..=b'9' => (self.b[self.i + k] - b'0') as u16,
                b'a'..=b'f' => (self.b[self.i + k] - b'a' + 10) as u16,
                b'A'..=b'F' => (self.b[self.i + k] - b'A' + 10) as u16,
                _ => return Err(self.fail("a \\u escape that is not hex")),
            };
            v = v * 16 + d;
        }
        self.i += 4;
        Ok(v)
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err(self.fail("expected string"));
        }
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            if c == b'"' {
                self.i += 1;
                return Ok(out);
            }
            if c < 0x20 {
                return Err(self.fail("an unescaped control character in a string"));
            }
            if c == b'\\' {
                self.i += 1;
                if self.i >= self.b.len() {
                    return Err(self.fail("an unfinished escape"));
                }
                let esc = self.b[self.i];
                self.i += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0C'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u1 = self.hex4()?;
                        let cp: u32 = if (0xD800..=0xDBFF).contains(&u1) {
                            if self.i + 2 > self.b.len()
                                || self.b[self.i] != b'\\'
                                || self.b[self.i + 1] != b'u'
                            {
                                return Err(self.fail("a lone high surrogate"));
                            }
                            self.i += 2;
                            let u2 = self.hex4()?;
                            if !(0xDC00..=0xDFFF).contains(&u2) {
                                return Err(self.fail("an invalid low surrogate"));
                            }
                            0x10000
                                + ((u32::from(u1) - 0xD800) << 10)
                                + (u32::from(u2) - 0xDC00)
                        } else if (0xDC00..=0xDFFF).contains(&u1) {
                            return Err(self.fail("a lone low surrogate"));
                        } else {
                            u32::from(u1)
                        };
                        let ch = char::from_u32(cp)
                            .ok_or_else(|| self.fail("an invalid Unicode scalar"))?;
                        out.push(ch);
                    }
                    _ => return Err(self.fail("an unknown escape")),
                }
                continue;
            }
            // Regular UTF-8 char (input is already validated &str).
            let rest = std::str::from_utf8(&self.b[self.i..])
                .map_err(|_| self.fail("invalid UTF-8"))?;
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            self.i += ch.len_utf8();
        }
        Err(self.fail("an unclosed string"))
    }

    fn parse_number(&mut self) -> Result<String, String> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.i += 1;
                if matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err(self.fail("a leading zero in a number"));
                }
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.i += 1;
                }
            }
            _ => return Err(self.fail("expected digit in number")),
        }
        if self.peek() == Some(b'.') {
            self.i += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.fail("expected fraction digit"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.fail("expected exponent digit"));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.i += 1;
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i])
            .map_err(|_| self.fail("invalid UTF-8 in number"))?;
        Ok(s.to_owned())
    }

    fn parse_small_byte(num: &str) -> Option<u8> {
        if num.is_empty() || num.len() > 3 {
            return None;
        }
        if !num.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let v: u16 = num.parse().ok()?;
        u8::try_from(v).ok()
    }

    fn parse_array(&mut self, depth: usize) -> Result<JVal, String> {
        self.i += 1; // '['
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(JVal::Arr(Vec::new()));
        }
        let mut packed_bytes: Option<Vec<u8>> = Some(Vec::new());
        let mut items: Vec<JVal> = Vec::new();
        loop {
            self.skip_ws();
            let v = self.parse_value(depth + 1)?;
            if let Some(ref mut pb) = packed_bytes {
                if let JVal::Num(ref s) = v {
                    if let Some(byte) = Self::parse_small_byte(s) {
                        pb.push(byte);
                    } else {
                        for &x in pb.iter() {
                            items.push(JVal::Num(x.to_string()));
                        }
                        packed_bytes = None;
                        items.push(v);
                    }
                } else {
                    for &x in pb.iter() {
                        items.push(JVal::Num(x.to_string()));
                    }
                    packed_bytes = None;
                    items.push(v);
                }
            } else {
                items.push(v);
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b']') => {
                    self.i += 1;
                    return Ok(match packed_bytes {
                        Some(pb) => JVal::Bytes(pb),
                        None => JVal::Arr(items),
                    });
                }
                _ => return Err(self.fail("expected `,` or `]`")),
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JVal, String> {
        self.i += 1; // '{'
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(JVal::Obj(Vec::new()));
        }
        let mut entries: Vec<(String, JVal)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.fail("expected object key"));
            }
            let key = self.parse_string()?;
            if !seen.insert(key.clone()) {
                return Err(self.fail(&format!("a duplicate key `{key}`")));
            }
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.fail("expected `:`"));
            }
            self.i += 1;
            self.skip_ws();
            let val = self.parse_value(depth + 1)?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => {
                    self.i += 1;
                }
                Some(b'}') => {
                    self.i += 1;
                    return Ok(JVal::Obj(entries));
                }
                _ => return Err(self.fail("expected `,` or `}`")),
            }
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JVal, String> {
        if depth > MAX_DEPTH {
            return Err(self.fail("JSON nested past the depth limit"));
        }
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                if self.b[self.i..].starts_with(b"null") {
                    self.i += 4;
                    Ok(JVal::Null)
                } else {
                    Err(self.fail("unexpected token"))
                }
            }
            Some(b't') => {
                if self.b[self.i..].starts_with(b"true") {
                    self.i += 4;
                    Ok(JVal::Bool(true))
                } else {
                    Err(self.fail("unexpected token"))
                }
            }
            Some(b'f') => {
                if self.b[self.i..].starts_with(b"false") {
                    self.i += 5;
                    Ok(JVal::Bool(false))
                } else {
                    Err(self.fail("unexpected token"))
                }
            }
            Some(b'"') => Ok(JVal::Str(self.parse_string()?)),
            Some(b'[') => self.parse_array(depth),
            Some(b'{') => self.parse_object(depth),
            Some(b'-' | b'0'..=b'9') => Ok(JVal::Num(self.parse_number()?)),
            _ => Err(self.fail("unexpected byte")),
        }
    }
}

/// Strictly parses RFC 8259 JSON with no trailing non-whitespace bytes.
pub fn parse_strict(text: &str) -> Result<JVal, String> {
    let mut p = Parser::new(text);
    let val = p.parse_value(0)?;
    p.skip_ws();
    if p.i != p.b.len() {
        return Err(p.fail("trailing characters"));
    }
    Ok(val)
}

impl JVal {
    pub fn is_null(&self) -> bool {
        matches!(self, JVal::Null)
    }

    pub fn as_obj(&self, what: &str) -> Result<&[(String, JVal)], String> {
        match self {
            JVal::Obj(entries) => Ok(entries.as_slice()),
            _ => Err(format!("{what} is not an object")),
        }
    }

    pub fn only(&self, allowed: &[&str], what: &str) -> Result<(), String> {
        let entries = self.as_obj(what)?;
        for (k, _) in entries {
            if !allowed.contains(&k.as_str()) {
                return Err(format!("{what} has an unknown member `{k}`"));
            }
        }
        Ok(())
    }

    pub fn field(&self, key: &str, what: &str) -> Result<&JVal, String> {
        let entries = self.as_obj(what)?;
        entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or_else(|| format!("{what} is missing `{key}`"))
    }

    pub fn as_bool(&self, what: &str) -> Result<bool, String> {
        match self {
            JVal::Bool(b) => Ok(*b),
            _ => Err(format!("{what} is not a boolean")),
        }
    }

    pub fn as_str(&self, what: &str) -> Result<&str, String> {
        match self {
            JVal::Str(s) => Ok(s.as_str()),
            _ => Err(format!("{what} is not a string")),
        }
    }

    pub fn as_u64(&self, what: &str) -> Result<u64, String> {
        let JVal::Num(s) = self else {
            return Err(format!("{what} is not an unsigned integer"));
        };
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("{what} is not an unsigned integer: `{s}`"));
        }
        s.parse::<u64>()
            .map_err(|_| format!("{what} is past 2^64-1: `{s}`"))
    }

    pub fn as_u32(&self, what: &str) -> Result<u32, String> {
        let v = self.as_u64(what)?;
        u32::try_from(v).map_err(|_| format!("{what} is past 2^32-1: {v}"))
    }

    pub fn as_u16(&self, what: &str) -> Result<u16, String> {
        let v = self.as_u64(what)?;
        u16::try_from(v).map_err(|_| format!("{what} is past 65535: {v}"))
    }

    pub fn as_u8(&self, what: &str) -> Result<u8, String> {
        let v = self.as_u64(what)?;
        u8::try_from(v).map_err(|_| format!("{what} is past 255: {v}"))
    }

    pub fn as_list(&self, what: &str) -> Result<Vec<&JVal>, String> {
        match self {
            JVal::Arr(items) => Ok(items.iter().collect()),
            JVal::Bytes(b) if b.is_empty() => Ok(Vec::new()),
            JVal::Bytes(_) => Err(format!("{what} is a byte array, not a list of objects")),
            _ => Err(format!("{what} is not a list")),
        }
    }

    pub fn raw_arr_len(&self) -> Option<usize> {
        match self {
            JVal::Arr(items) => Some(items.len()),
            JVal::Bytes(b) => Some(b.len()),
            _ => None,
        }
    }

    pub fn as_byte_array(&self, what: &str, exact_size: Option<usize>) -> Result<Vec<u8>, String> {
        let bytes = match self {
            JVal::Bytes(b) => b.clone(),
            JVal::Arr(items) if items.is_empty() => Vec::new(),
            JVal::Arr(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    out.push(item.as_u8(&format!("{what}[{i}]"))?);
                }
                out
            }
            _ => return Err(format!("{what} is not a byte array")),
        };
        if let Some(sz) = exact_size {
            if bytes.len() != sz {
                return Err(format!("{what} is {} bytes, not {sz}", bytes.len()));
            }
        }
        Ok(bytes)
    }

    pub fn as_hex_bytes(&self, what: &str, exact_size: Option<usize>) -> Result<Vec<u8>, String> {
        let s = self.as_str(what)?;
        if s.len() % 2 != 0 {
            return Err(format!("{what} has odd hex length"));
        }
        if let Some(sz) = exact_size {
            if s.len() != sz * 2 {
                return Err(format!("{what} is {} hex digits, not {}", s.len(), sz * 2));
            }
        }
        hex::decode(s).map_err(|_| format!("{what} is not hex"))
    }

    pub fn as_hex_fixed<const N: usize>(&self, what: &str) -> Result<[u8; N], String> {
        let v = self.as_hex_bytes(what, Some(N))?;
        let mut out = [0u8; N];
        out.copy_from_slice(&v);
        Ok(out)
    }

    pub fn as_byte_array_fixed<const N: usize>(&self, what: &str) -> Result<[u8; N], String> {
        let v = self.as_byte_array(what, Some(N))?;
        let mut out = [0u8; N];
        out.copy_from_slice(&v);
        Ok(out)
    }
}
