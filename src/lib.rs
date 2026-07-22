//! Minimal recursive RLP encoder for nested byte arrays.
//!
//! Input uses a tiny textual form: hex strings such as `0x01` and lists such
//! as `(0x01,0x02)`. Commas separate items at the top level and inside lists.

use std::fmt;

/// One RLP item: a byte string or an ordered list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// Raw byte string payload.
    Bytes(Vec<u8>),
    /// Nested list of items.
    List(Vec<Item>),
}

/// Problems found while reading the textual form.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// An item was expected but the input ended.
    EmptyItem(usize),
    /// A token was not a `0x` prefixed even-length hex string.
    BadHex(usize, String),
    /// A list was opened but never closed.
    UnclosedList(usize),
    /// Characters followed a complete expression.
    TrailingInput(usize),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyItem(pos) => write!(f, "expected an item at byte {pos}"),
            ParseError::BadHex(pos, token) => write!(f, "bad hex token {token:?} at byte {pos}"),
            ParseError::UnclosedList(pos) => write!(f, "unclosed list near byte {pos}"),
            ParseError::TrailingInput(pos) => write!(f, "unexpected input at byte {pos}"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Parse a textual expression into an [`Item`].
pub fn parse(input: &str) -> Result<Item, ParseError> {
    let mut parser = Parser::new(input);
    if parser.peek().is_none() {
        return Err(ParseError::EmptyItem(0));
    }
    let mut items = Vec::new();
    loop {
        items.push(parser.parse_item()?);
        match parser.peek() {
            Some(b',') => parser.pos += 1,
            Some(_) => return Err(ParseError::TrailingInput(parser.pos)),
            None => break,
        }
    }
    if items.len() == 1 {
        Ok(items.remove(0))
    } else {
        Ok(Item::List(items))
    }
}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(input: &'a str) -> Self {
        Parser {
            input: input.as_bytes(),
            pos: 0,
        }
    }

    fn peek(&mut self) -> Option<u8> {
        while let Some(byte) = self.input.get(self.pos) {
            if byte.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.input.get(self.pos).copied()
    }

    fn parse_item(&mut self) -> Result<Item, ParseError> {
        match self.peek() {
            Some(b'(') => {
                self.pos += 1;
                self.parse_list_body()
            }
            Some(_) => self.parse_hex(),
            None => Err(ParseError::EmptyItem(self.pos)),
        }
    }

    fn parse_list_body(&mut self) -> Result<Item, ParseError> {
        let mut items = Vec::new();
        if self.peek() == Some(b')') {
            self.pos += 1;
            return Ok(Item::List(items));
        }
        loop {
            items.push(self.parse_item()?);
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b')') => {
                    self.pos += 1;
                    return Ok(Item::List(items));
                }
                _ => return Err(ParseError::UnclosedList(self.pos)),
            }
        }
    }

    fn parse_hex(&mut self) -> Result<Item, ParseError> {
        let start = self.pos;
        while let Some(byte) = self.input.get(self.pos) {
            if matches!(*byte, b',' | b'(' | b')') || byte.is_ascii_whitespace() {
                break;
            }
            self.pos += 1;
        }
        let token = std::str::from_utf8(&self.input[start..self.pos])
            .map_err(|_| ParseError::BadHex(start, String::from("<invalid utf8>")))?;
        let body = token
            .strip_prefix("0x")
            .or_else(|| token.strip_prefix("0X"))
            .ok_or_else(|| ParseError::BadHex(start, token.to_string()))?;
        if body.len() % 2 != 0 {
            return Err(ParseError::BadHex(start, token.to_string()));
        }
        let digits = body.as_bytes();
        let mut bytes = Vec::with_capacity(digits.len() / 2);
        let mut index = 0;
        while index < digits.len() {
            let high = hex_value(digits[index])
                .ok_or_else(|| ParseError::BadHex(start, token.to_string()))?;
            let low = hex_value(digits[index + 1])
                .ok_or_else(|| ParseError::BadHex(start, token.to_string()))?;
            bytes.push(high * 16 + low);
            index += 2;
        }
        Ok(Item::Bytes(bytes))
    }
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Encode an item, including nested lists, as RLP bytes.
pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) => encode_bytes(bytes),
        Item::List(items) => {
            let mut payload = Vec::new();
            for child in items {
                payload.extend(encode(child));
            }
            let mut out = header(0xc0, 0xf7, payload.len());
            out.extend_from_slice(&payload);
            out
        }
    }
}

fn encode_bytes(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        return bytes.to_vec();
    }
    let mut out = header(0x80, 0xb7, bytes.len());
    out.extend_from_slice(bytes);
    out
}

fn header(short_base: u8, long_base: u8, len: usize) -> Vec<u8> {
    if len <= 55 {
        return vec![short_base + len as u8];
    }
    let big_endian = len.to_be_bytes();
    let trimmed: Vec<u8> = big_endian
        .iter()
        .copied()
        .skip_while(|byte| *byte == 0)
        .collect();
    let mut out = vec![long_base + trimmed.len() as u8];
    out.extend_from_slice(&trimmed);
    out
}

/// Render bytes as a lowercase `0x` prefixed hex string.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(input: &[u8]) -> Item {
        Item::Bytes(input.to_vec())
    }

    #[test]
    fn single_low_byte_is_itself() {
        assert_eq!(to_hex(&encode(&bytes(&[0x0f]))), "0x0f");
    }

    #[test]
    fn single_high_byte_gets_prefix() {
        assert_eq!(to_hex(&encode(&bytes(&[0x80]))), "0x8180");
    }

    #[test]
    fn empty_values() {
        assert_eq!(to_hex(&encode(&bytes(&[]))), "0x80");
        assert_eq!(to_hex(&encode(&Item::List(Vec::new()))), "0xc0");
    }

    #[test]
    fn short_string_and_list() {
        assert_eq!(to_hex(&encode(&bytes(b"dog"))), "0x83646f67");
        let list = Item::List(vec![bytes(b"cat"), bytes(b"dog")]);
        assert_eq!(to_hex(&encode(&list)), "0xc88363617483646f67");
    }

    #[test]
    fn long_string_uses_length_of_length() {
        let text = b"rlp keeps nested byte arrays compact and easy to inspect on the console";
        let encoded = encode(&bytes(text));
        assert_eq!(encoded[0], 0xb8);
        assert_eq!(encoded[1] as usize, text.len());
        assert_eq!(&encoded[2..], &text[..]);
    }

    #[test]
    fn parses_nested_expression() {
        let item = parse("(0x01,0x02),0x03").expect("valid expression");
        let expected = Item::List(vec![
            Item::List(vec![bytes(&[1]), bytes(&[2])]),
            bytes(&[3]),
        ]);
        assert_eq!(item, expected);
    }

    #[test]
    fn rejects_odd_hex_and_junk() {
        assert!(matches!(parse("0x1"), Err(ParseError::BadHex(..))));
        assert!(matches!(
            parse("0x01 0x02"),
            Err(ParseError::TrailingInput(..))
        ));
        assert!(matches!(parse("(0x01"), Err(ParseError::UnclosedList(..))));
        assert!(matches!(parse("   "), Err(ParseError::EmptyItem(..))));
    }
}
