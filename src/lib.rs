//! Minimal RLP encoder for nested byte arrays.

/// One RLP item: a byte string or an ordered list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// Raw byte string payload.
    Bytes(Vec<u8>),
    /// Nested list of items.
    List(Vec<Item>),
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
    fn short_list_matches_known_vector() {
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
}
