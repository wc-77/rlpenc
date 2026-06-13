use rlpenc::rlp::{parse, to_hex, Item};

fn encode(input: &str) -> String {
    let item = parse(input).expect("input should parse");
    to_hex(&item.encode())
}

#[test]
fn single_low_byte_is_itself() {
    assert_eq!(encode("0x00"), "0x00");
    assert_eq!(encode("0x7f"), "0x7f");
}

#[test]
fn single_high_byte_gets_prefix() {
    assert_eq!(encode("0x80"), "0x8180");
}

#[test]
fn empty_bytes_encode_to_0x80() {
    assert_eq!(to_hex(&Item::Bytes(Vec::new()).encode()), "0x80");
}

#[test]
fn short_bytes_use_length_prefix() {
    assert_eq!(encode("0x646f67"), "0x83646f67");
}

#[test]
fn several_tokens_become_a_list() {
    assert_eq!(encode("0x01,0x02,0x03"), "0xc3010203");
}

#[test]
fn brackets_nest() {
    assert_eq!(encode("[0x01,[0x02,0x03]]"), "0xc401c20203");
}

#[test]
fn empty_list_is_c0() {
    assert_eq!(to_hex(&Item::List(Vec::new()).encode()), "0xc0");
}

#[test]
fn long_payload_uses_two_length_bytes() {
    let encoded = Item::Bytes(vec![0x61; 56]).encode();
    assert_eq!(encoded.len(), 58);
    assert_eq!(&encoded[..2], &[0xb8, 0x38]);
}

#[test]
fn odd_hex_is_rejected() {
    assert!(parse("0x1").is_err());
}

#[test]
fn unbalanced_brackets_are_rejected() {
    assert!(parse("[0x01").is_err());
    assert!(parse("0x01]").is_err());
}
