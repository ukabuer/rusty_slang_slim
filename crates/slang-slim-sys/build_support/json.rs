use std::str::FromStr;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Debug, PartialEq)]
pub enum Value<'a> {
    Null,
    True,
    False,
    Number(&'a str),
    String(String),
    Array(Vec<Self>),
    Object(Vec<(String, Self)>),
}

impl<'a> Value<'a> {
    pub fn string(self) -> Result<String> {
        match self {
            Self::String(value) => Ok(value),
            _ => Err("expected a string".into()),
        }
    }

    pub fn integer<T: FromStr>(self) -> Result<T> {
        if let Self::Number(value) = self {
            return value
                .parse()
                .map_err(|_| format!("invalid integer {value}"));
        }
        Err("expected an integer".into())
    }

    pub fn array<T>(self, parse: impl Fn(Self) -> Result<T>) -> Result<Vec<T>> {
        match self {
            Self::Array(values) => values.into_iter().map(parse).collect(),
            _ => Err("expected an array".into()),
        }
    }

    pub fn object(self) -> Result<Object<'a>> {
        match self {
            Self::Object(fields) => Ok(Object(fields)),
            _ => Err("expected an object".into()),
        }
    }
}

pub struct Object<'a>(Vec<(String, Value<'a>)>);

impl<'a> Object<'a> {
    fn take(&mut self, key: &str) -> Result<Option<Value<'a>>> {
        let mut matching = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| name == key);
        let Some((index, _)) = matching.next() else {
            return Ok(None);
        };
        if matching.next().is_some() {
            return Err(format!("duplicate JSON field {key:?}"));
        }
        Ok(Some(self.0.swap_remove(index).1))
    }

    pub fn required<T>(
        &mut self,
        key: &str,
        parse: impl FnOnce(Value<'a>) -> Result<T>,
    ) -> Result<T> {
        let value = self
            .take(key)?
            .ok_or_else(|| format!("missing JSON field {key:?}"))?;
        parse(value).map_err(|error| format!("field {key:?}: {error}"))
    }

    pub fn optional_string(&mut self, key: &str) -> Result<Option<String>> {
        match self.take(key)? {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .string()
                .map(Some)
                .map_err(|error| format!("field {key:?}: {error}")),
        }
    }
}

pub fn parse(input: &str) -> Result<Value<'_>> {
    let mut parser = Parser { input, offset: 0 };
    let value = parser.value(0)?;
    parser.whitespace();
    if parser.peek().is_some() {
        return Err(parser.error("trailing characters"));
    }
    Ok(value)
}

struct Parser<'a> {
    input: &'a str,
    offset: usize,
}

impl<'a> Parser<'a> {
    fn value(&mut self, depth: usize) -> Result<Value<'a>> {
        self.whitespace();
        if depth >= 128 {
            return Err(self.error("nesting limit exceeded"));
        }
        match self.peek() {
            Some(b'{') => self
                .sequence(b'}', |parser| {
                    let key = parser.string()?;
                    parser.whitespace();
                    if !parser.take(b':') {
                        return Err(parser.error("expected ':' after object key"));
                    }
                    Ok((key, parser.value(depth + 1)?))
                })
                .map(Value::Object),
            Some(b'[') => self
                .sequence(b']', |parser| parser.value(depth + 1))
                .map(Value::Array),
            Some(b'"') => self.string().map(Value::String),
            Some(b'-' | b'0'..=b'9') => self.number().map(Value::Number),
            Some(b'n') => self.literal("null", Value::Null),
            Some(b't') => self.literal("true", Value::True),
            Some(b'f') => self.literal("false", Value::False),
            _ => Err(self.error("expected a value")),
        }
    }

    fn sequence<T>(
        &mut self,
        end: u8,
        mut item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        self.offset += 1;
        self.whitespace();
        let mut values = Vec::new();
        if self.take(end) {
            return Ok(values);
        }
        loop {
            values.push(item(self)?);
            self.whitespace();
            if self.take(end) {
                return Ok(values);
            }
            if !self.take(b',') {
                return Err(self.error("expected ',' or a closing delimiter"));
            }
            self.whitespace();
        }
    }

    fn string(&mut self) -> Result<String> {
        if !self.take(b'"') {
            return Err(self.error("expected a quoted string"));
        }
        let mut decoded = String::new();
        let mut start = self.offset;
        // ASCII delimiters cannot occur inside a UTF-8 code point.
        while let Some(byte) = self.peek() {
            match byte {
                b'"' => {
                    decoded.push_str(&self.input[start..self.offset]);
                    self.offset += 1;
                    return Ok(decoded);
                }
                b'\\' => {
                    decoded.push_str(&self.input[start..self.offset]);
                    self.offset += 1;
                    decoded.push(self.escape()?);
                    start = self.offset;
                }
                0..=0x1f => return Err(self.error("unescaped control character")),
                _ => self.offset += 1,
            }
        }
        Err(self.error("unterminated string"))
    }

    fn escape(&mut self) -> Result<char> {
        let byte = self
            .peek()
            .ok_or_else(|| self.error("unterminated escape"))?;
        self.offset += 1;
        match byte {
            b'"' | b'\\' | b'/' => Ok(char::from(byte)),
            b'b' => Ok('\x08'),
            b'f' => Ok('\x0c'),
            b'n' => Ok('\n'),
            b'r' => Ok('\r'),
            b't' => Ok('\t'),
            b'u' => {
                let mut code = self.hex_quad()?;
                if (0xd800..=0xdbff).contains(&code) {
                    if !self.take(b'\\') || !self.take(b'u') {
                        return Err(self.error("expected a low surrogate"));
                    }
                    let low = self.hex_quad()?;
                    if !(0xdc00..=0xdfff).contains(&low) {
                        return Err(self.error("invalid low surrogate"));
                    }
                    code = 0x10000 + ((code - 0xd800) << 10) + low - 0xdc00;
                }
                char::from_u32(code).ok_or_else(|| self.error("invalid Unicode scalar value"))
            }
            _ => Err(self.error("invalid string escape")),
        }
    }

    fn hex_quad(&mut self) -> Result<u32> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = self
                .peek()
                .and_then(|byte| char::from(byte).to_digit(16))
                .ok_or_else(|| self.error("expected four hexadecimal digits"))?;
            value = value * 16 + digit;
            self.offset += 1;
        }
        Ok(value)
    }

    fn number(&mut self) -> Result<&'a str> {
        let start = self.offset;
        self.take(b'-');
        if !self.take(b'0') {
            self.digits()?;
        }
        if self.take(b'.') {
            self.digits()?;
        }
        if self.take(b'e') || self.take(b'E') {
            if !self.take(b'+') {
                self.take(b'-');
            }
            self.digits()?;
        }
        Ok(&self.input[start..self.offset])
    }

    fn digits(&mut self) -> Result<()> {
        let start = self.offset;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.offset += 1;
        }
        if self.offset == start {
            return Err(self.error("expected a digit"));
        }
        Ok(())
    }

    fn literal(&mut self, text: &str, value: Value<'a>) -> Result<Value<'a>> {
        if !self.input[self.offset..].starts_with(text) {
            return Err(self.error("invalid literal"));
        }
        self.offset += text.len();
        Ok(value)
    }

    fn whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.offset += 1;
        }
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.offset += 1;
            return true;
        }
        false
    }

    fn peek(&self) -> Option<u8> {
        self.input.as_bytes().get(self.offset).copied()
    }

    fn error(&self, message: &str) -> String {
        format!("invalid JSON at byte {}: {message}", self.offset)
    }
}
