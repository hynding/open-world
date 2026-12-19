//! A small JSON reader and writer using only the standard library.

use ow_port_codec::{CodecError, Value};

/// The deepest nesting of arrays and objects accepted.
const MAX_DEPTH: u32 = 64;
/// The largest input accepted, in bytes.
pub(crate) const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;

struct Parser<'a> {
    bytes: &'a [u8],
    position: usize,
    line: u32,
}

/// Parses JSON text into a value.
pub(crate) fn parse(bytes: &[u8]) -> Result<Value, CodecError> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(CodecError::LimitExceeded(format!(
            "JSON input of {} bytes",
            bytes.len()
        )));
    }
    let mut parser = Parser {
        bytes,
        position: 0,
        line: 1,
    };
    let value = parser.value(0)?;
    parser.skip_whitespace();
    if parser.position != bytes.len() {
        return Err(parser.error("unexpected text after the end of the value"));
    }
    Ok(value)
}

impl Parser<'_> {
    fn error(&self, message: &str) -> CodecError {
        CodecError::Malformed {
            line: self.line,
            message: message.to_owned(),
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.position += 1;
        if byte == b'\n' {
            self.line += 1;
        }
        Some(byte)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.bump();
        }
    }

    fn expect(&mut self, byte: u8, message: &str) -> Result<(), CodecError> {
        if self.bump() == Some(byte) {
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn literal(&mut self, text: &str, value: Value) -> Result<Value, CodecError> {
        let end = self.position + text.len();
        if self.bytes.get(self.position..end) == Some(text.as_bytes()) {
            self.position = end;
            Ok(value)
        } else {
            Err(self.error("unrecognised literal"))
        }
    }

    fn value(&mut self, depth: u32) -> Result<Value, CodecError> {
        if depth > MAX_DEPTH {
            return Err(CodecError::LimitExceeded(format!(
                "JSON nested deeper than {MAX_DEPTH}"
            )));
        }
        self.skip_whitespace();
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b't') => self.literal("true", Value::Bool(true)),
            Some(b'f') => self.literal("false", Value::Bool(false)),
            Some(b'n') => self.literal("null", Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.error("unexpected character")),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn object(&mut self, depth: u32) -> Result<Value, CodecError> {
        self.bump();
        let mut fields = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.bump();
            return Ok(Value::Map(fields));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return Err(self.error("expected a field name in quotes"));
            }
            let name = self.string()?;
            self.skip_whitespace();
            self.expect(b':', "expected ':' after a field name")?;
            fields.push((name, self.value(depth + 1)?));
            self.skip_whitespace();
            match self.bump() {
                Some(b',') => {}
                Some(b'}') => return Ok(Value::Map(fields)),
                _ => return Err(self.error("expected ',' or '}' in an object")),
            }
        }
    }

    fn array(&mut self, depth: u32) -> Result<Value, CodecError> {
        self.bump();
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.bump();
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_whitespace();
            match self.bump() {
                Some(b',') => {}
                Some(b']') => return Ok(Value::Array(items)),
                _ => return Err(self.error("expected ',' or ']' in an array")),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, CodecError> {
        let mut code = 0u32;
        for _ in 0..4 {
            let digit = self
                .bump()
                .and_then(|b| (b as char).to_digit(16))
                .ok_or_else(|| self.error("bad \\u escape"))?;
            code = code * 16 + digit;
        }
        Ok(code)
    }

    fn unicode_escape(&mut self) -> Result<char, CodecError> {
        let first = self.hex4()?;
        let code = if (0xD800..0xDC00).contains(&first) {
            if self.bump() != Some(b'\\') || self.bump() != Some(b'u') {
                return Err(self.error("unpaired surrogate in \\u escape"));
            }
            let second = self.hex4()?;
            if !(0xDC00..0xE000).contains(&second) {
                return Err(self.error("unpaired surrogate in \\u escape"));
            }
            0x10000 + ((first - 0xD800) << 10) + (second - 0xDC00)
        } else {
            first
        };
        char::from_u32(code).ok_or_else(|| self.error("invalid character in \\u escape"))
    }

    fn string(&mut self) -> Result<String, CodecError> {
        self.bump();
        let mut out = Vec::new();
        loop {
            match self.bump() {
                None => return Err(self.error("unterminated string")),
                Some(b'"') => break,
                Some(b'\\') => {
                    let escaped = match self.bump() {
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => self.unicode_escape()?,
                        _ => return Err(self.error("unknown escape in string")),
                    };
                    let mut buffer = [0u8; 4];
                    out.extend_from_slice(escaped.encode_utf8(&mut buffer).as_bytes());
                }
                Some(byte) if byte < 0x20 => return Err(self.error("control character in string")),
                Some(byte) => out.push(byte),
            }
        }
        String::from_utf8(out).map_err(|_| self.error("string is not valid UTF-8"))
    }

    fn number(&mut self) -> Result<Value, CodecError> {
        let start = self.position;
        let mut is_float = false;
        while let Some(byte) = self.peek() {
            match byte {
                b'0'..=b'9' | b'-' | b'+' => {}
                b'.' | b'e' | b'E' => is_float = true,
                _ => break,
            }
            self.position += 1;
        }
        let text = std::str::from_utf8(&self.bytes[start..self.position])
            .map_err(|_| self.error("bad number"))?;
        if !is_float && let Ok(int) = text.parse::<i64>() {
            return Ok(Value::Int(int));
        }
        match text.parse::<f64>() {
            Ok(float) if float.is_finite() => Ok(Value::Float(float)),
            _ => Err(self.error("bad number")),
        }
    }
}

/// Writes a value as JSON text, indented by two spaces.
pub(crate) fn write(value: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_value(value, 0, &mut out);
    out.push('\n');
    out.into_bytes()
}

fn indent(level: usize, out: &mut String) {
    out.push('\n');
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn write_string(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_value(value: &Value, level: usize, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(i) => out.push_str(&i.to_string()),
        // JSON has no way to write infinity or NaN, so they become null.
        Value::Float(f) if !f.is_finite() => out.push_str("null"),
        Value::Float(f) if f.fract() == 0.0 && f.abs() < 1e15 => out.push_str(&format!("{f:.1}")),
        Value::Float(f) => out.push_str(&f.to_string()),
        Value::String(s) => write_string(s, out),
        Value::Array(items) if items.is_empty() => out.push_str("[]"),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(level + 1, out);
                write_value(item, level + 1, out);
            }
            indent(level, out);
            out.push(']');
        }
        Value::Map(fields) if fields.is_empty() => out.push_str("{}"),
        Value::Map(fields) => {
            out.push('{');
            for (i, (name, field)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                indent(level + 1, out);
                write_string(name, out);
                out.push_str(": ");
                write_value(field, level + 1, out);
            }
            indent(level, out);
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_parses_into_the_expected_tree() {
        let text = br#"{"name": "Santa Monica", "cells": [1, 2.5, -3e2], "ok": true, "none": null, "s": "a\"b\n\u00e9\ud83d\ude00"}"#;
        let value = parse(text).unwrap();
        assert_eq!(
            value.get("name").and_then(Value::as_str),
            Some("Santa Monica")
        );
        assert_eq!(
            value.get("cells"),
            Some(&Value::Array(vec![
                Value::Int(1),
                Value::Float(2.5),
                Value::Float(-300.0)
            ]))
        );
        assert_eq!(value.get("ok"), Some(&Value::Bool(true)));
        assert_eq!(value.get("none"), Some(&Value::Null));
        assert_eq!(
            value.get("s").and_then(Value::as_str),
            Some("a\"b\n\u{e9}\u{1F600}")
        );
    }

    #[test]
    fn writing_then_parsing_gives_the_same_tree() {
        let value = Value::map([
            ("text", "line\none \"quoted\" \\ tab\t".into()),
            ("int", Value::Int(i64::MIN)),
            ("float", Value::Float(0.1)),
            ("whole", Value::Float(3.0)),
            (
                "list",
                Value::Array(vec![
                    Value::Null,
                    Value::Bool(false),
                    Value::Array(vec![]),
                    Value::Map(vec![]),
                ]),
            ),
        ]);
        assert_eq!(parse(&write(&value)).unwrap(), value);
    }

    #[test]
    fn malformed_documents_report_their_line() {
        let error = parse(b"{\n  \"a\": 1,\n  \"b\" 2\n}").unwrap_err();
        assert!(
            matches!(error, CodecError::Malformed { line: 3, .. }),
            "{error:?}"
        );
        for bad in [
            "",
            "{",
            "[1,]",
            "{\"a\":}",
            "tru",
            "\"abc",
            "1 2",
            "{\"a\":1,}",
            "\"\\x\"",
            "\"\\ud800\"",
            "--1",
            "1e999",
        ] {
            assert!(parse(bad.as_bytes()).is_err(), "{bad} was accepted");
        }
    }

    #[test]
    fn deep_nesting_is_refused_without_overflowing_the_stack() {
        let deep = "[".repeat(100_000);
        assert!(matches!(
            parse(deep.as_bytes()),
            Err(CodecError::LimitExceeded(_))
        ));
    }

    #[test]
    fn arbitrary_bytes_never_panic() {
        let mut state = 0xABCDEFu64;
        for _ in 0..3_000 {
            let mut data = Vec::new();
            for _ in 0..(state % 40) {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                data.push(b"{}[]\":,-0123456789.eEtrufalsn\\ \n\xff"[(state >> 33) as usize % 33]);
            }
            let _ = parse(&data);
        }
    }
}
