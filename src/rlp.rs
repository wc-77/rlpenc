//! Recursive Length Prefix encoding for byte strings and nested lists.

use std::fmt;

/// A parsed RLP input value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

impl Item {
    /// Encode this item into its RLP byte representation.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Item::Bytes(data) => encode_bytes(data),
            Item::List(items) => {
                let mut payload = Vec::new();
                for item in items {
                    payload.extend_from_slice(&item.encode());
                }
                encode_payload(&payload, 0xc0, 0xf7)
            }
        }
    }
}

/// Errors raised while parsing an input expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    EmptyInput,
    EmptyHex,
    OddHex(String),
    BadHexDigit(char),
    UnexpectedClose,
    UnclosedList,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyInput => write!(f, "no input items found"),
            ParseError::EmptyHex => write!(f, "hex token has no digits"),
            ParseError::OddHex(text) => write!(f, "hex token {text} has an odd digit count"),
            ParseError::BadHexDigit(ch) => write!(f, "invalid hex digit {ch:?}"),
            ParseError::UnexpectedClose => write!(f, "closing bracket without an opening bracket"),
            ParseError::UnclosedList => write!(f, "list is missing its closing bracket"),
        }
    }
}

impl std::error::Error for ParseError {}

fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    encode_payload(data, 0x80, 0xb7)
}

fn encode_payload(payload: &[u8], short_base: u8, long_base: u8) -> Vec<u8> {
    let len = payload.len();
    let mut out = Vec::with_capacity(len + 9);
    if len <= 55 {
        out.push(short_base + len as u8);
    } else {
        let len_bytes = be_bytes(len);
        out.push(long_base + len_bytes.len() as u8);
        out.extend_from_slice(&len_bytes);
    }
    out.extend_from_slice(payload);
    out
}

fn be_bytes(mut value: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    while value > 0 {
        buf.push((value & 0xff) as u8);
        value >>= 8;
    }
    buf.reverse();
    buf
}

/// Render bytes as a lowercase hex string with a `0x` prefix.
pub fn to_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push(DIGITS[(byte >> 4) as usize] as char);
        out.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    out
}

enum Token {
    Open,
    Close,
    Hex(Vec<u8>),
}

/// Parse an input expression such as `0x01,0x02` or `[0x01,[0x02]]`.
///
/// A top level sequence with more than one item is wrapped in a list.
pub fn parse(input: &str) -> Result<Item, ParseError> {
    let tokens = tokenize(input)?;
    let mut pos = 0;
    let mut items = Vec::new();
    while pos < tokens.len() {
        items.push(parse_item(&tokens, &mut pos)?);
    }
    match items.len() {
        0 => Err(ParseError::EmptyInput),
        1 => Ok(items.remove(0)),
        _ => Ok(Item::List(items)),
    }
}

fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    for ch in input.chars() {
        match ch {
            '[' => {
                flush_token(&mut buf, &mut tokens)?;
                tokens.push(Token::Open);
            }
            ']' => {
                flush_token(&mut buf, &mut tokens)?;
                tokens.push(Token::Close);
            }
            ',' => flush_token(&mut buf, &mut tokens)?,
            _ => buf.push(ch),
        }
    }
    flush_token(&mut buf, &mut tokens)?;
    Ok(tokens)
}

fn flush_token(buf: &mut String, tokens: &mut Vec<Token>) -> Result<(), ParseError> {
    let text = buf.trim();
    if !text.is_empty() {
        tokens.push(Token::Hex(parse_hex(text)?));
    }
    buf.clear();
    Ok(())
}

fn parse_hex(text: &str) -> Result<Vec<u8>, ParseError> {
    let digits = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    if digits.is_empty() {
        return Err(ParseError::EmptyHex);
    }
    if digits.len() % 2 != 0 {
        return Err(ParseError::OddHex(text.to_string()));
    }
    let raw = digits.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    let mut idx = 0;
    while idx < raw.len() {
        let high = hex_digit(raw[idx] as char)?;
        let low = hex_digit(raw[idx + 1] as char)?;
        out.push(high * 16 + low);
        idx += 2;
    }
    Ok(out)
}

fn hex_digit(ch: char) -> Result<u8, ParseError> {
    match ch {
        '0'..='9' => Ok(ch as u8 - b'0'),
        'a'..='f' => Ok(ch as u8 - b'a' + 10),
        'A'..='F' => Ok(ch as u8 - b'A' + 10),
        _ => Err(ParseError::BadHexDigit(ch)),
    }
}

fn parse_item(tokens: &[Token], pos: &mut usize) -> Result<Item, ParseError> {
    match tokens.get(*pos) {
        None => Err(ParseError::EmptyInput),
        Some(Token::Hex(data)) => {
            *pos += 1;
            Ok(Item::Bytes(data.clone()))
        }
        Some(Token::Open) => {
            *pos += 1;
            let mut items = Vec::new();
            loop {
                match tokens.get(*pos) {
                    None => return Err(ParseError::UnclosedList),
                    Some(Token::Close) => {
                        *pos += 1;
                        return Ok(Item::List(items));
                    }
                    Some(_) => items.push(parse_item(tokens, pos)?),
                }
            }
        }
        Some(Token::Close) => Err(ParseError::UnexpectedClose),
    }
}
